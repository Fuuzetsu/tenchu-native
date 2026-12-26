//! Spoken scene tracks decoded from the supplied source disc. Repeating source
//! music is excluded so ordinary play can use RFD's soundtrack selection.
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};
use tenchu_assets::{
    ReadAt, Result,
    audio::{
        catalog::Catalog,
        stream::{Clip, Stream, Track},
    },
    checkpoint::Capture,
    disc::Disc,
    game::GameAssets,
    script::Command,
};

#[derive(Default, Serialize, Deserialize)]
pub struct Dialogue {
    clips: BTreeMap<i16, Clip>,
}

impl Dialogue {
    pub fn gaisen(
        assets: &GameAssets<impl ReadAt>,
        game: &tenchu_core::game::Game,
    ) -> Result<Self> {
        let scripts = &game.mission.scripts;
        let catalog = Catalog::load(&assets.executable, scripts.language)?;
        let mut cues = BTreeSet::new();
        for command in &scripts.cutscenes.commands {
            if let Command::Sequence { music, .. } = command {
                cues.insert(*music);
            }
        }
        cues.extend(
            scripts
                .events
                .iter()
                .filter(|e| e.mode == 8)
                .map(|e| e.value),
        );
        let mut clips = BTreeMap::new();
        for cue in cues {
            let Some(track) = catalog.event(cue).filter(|t| !t.repeat) else {
                continue;
            };
            let clip = decode(&assets.disc, track)?;
            if !clip.frames.is_empty() {
                clips.insert(cue, clip);
            }
        }
        Ok(Self { clips })
    }

    pub fn tenchu2(
        disc: &Disc<impl ReadAt>,
        resources: &tenchu_assets::tenchu2::story::Resources,
    ) -> Result<Self> {
        let mut clips = BTreeMap::new();
        if let Some(track) = resources.audio.as_ref().filter(|track| !track.repeat) {
            let clip = decode(disc, track)?;
            if !clip.frames.is_empty() {
                clips.insert(0, clip);
            }
        }
        Ok(Self { clips })
    }
}

fn decode(disc: &Disc<impl ReadAt>, track: &Track) -> Result<Clip> {
    let mut stream = Stream::open(disc, track)?;
    let mut clip = Clip {
        rate: 0,
        frames: Vec::new(),
    };
    while let Some(part) = stream.next(disc)? {
        if clip.rate != 0 && clip.rate != part.rate {
            return Err("Scene voice changes sample rate".into());
        }
        clip.rate = part.rate;
        clip.frames.extend(part.frames);
    }
    Ok(clip)
}

#[derive(Default, Serialize, Deserialize)]
pub(crate) struct Playback {
    bank: Arc<Dialogue>,
    cue: Option<i16>,
    phase: u64,
    source_tick: u64,
    native_frame: Option<u32>,
}

impl Playback {
    pub fn new(bank: Dialogue) -> Self {
        Self {
            bank: Arc::new(bank),
            ..Self::default()
        }
    }

    pub fn capture<C: Capture>(&self, out: &mut C) -> std::result::Result<(), C::Error> {
        out.shared_arc(&self.bank, true)?;
        out.value(&self.cue)?;
        out.value(&self.phase)?;
        out.value(&self.source_tick)?;
        out.value(&self.native_frame)
    }

    pub fn synchronize(&mut self, tick: u64, cues: &[Option<i16>]) {
        if self.source_tick == tick {
            return;
        }
        self.source_tick = tick;
        for cue in cues {
            self.cue = cue.filter(|id| self.bank.clips.contains_key(id));
            self.phase = 0;
        }
    }

    /// Mix one native tick. Paused/repeated frames neither emit nor consume
    /// dialogue; checkpoints retain the exact fractional resampling phase.
    pub fn mix(&mut self, frame: u32, output: &mut [[f32; 2]], gain: f32) -> bool {
        if self.native_frame == Some(frame) {
            return false;
        }
        self.native_frame = Some(frame);
        let Some(clip) = self.cue.and_then(|id| self.bank.clips.get(&id)) else {
            return false;
        };
        let mut played = false;
        for sample in output {
            let index = (self.phase / 48_000) as usize;
            let Some(&a) = clip.frames.get(index) else {
                self.cue = None;
                break;
            };
            let b = clip.frames.get(index + 1).copied().unwrap_or(a);
            let fraction = (self.phase % 48_000) as f32 / 48_000.;
            for channel in 0..2 {
                let a = f32::from(a[channel]);
                sample[channel] += (a + (f32::from(b[channel]) - a) * fraction) * (gain / 32768.);
            }
            self.phase += u64::from(clip.rate);
            played = true;
        }
        played
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires T2/RFD discs; native scene voice and paused sample cursor"]
    fn tenchu2_scene_dialogue_plays_and_pauses_in_native_rfd() -> Result<()> {
        use crate::{
            Game, Pad,
            campaign::Hero,
            extra::{
                source, tenchu2,
                tests::{disc, floor},
            },
            fixtures::EndMovies,
        };
        let disc2 = disc("TENCHU2_DISC")?;
        let scene = tenchu2::Scene::load(&disc2, 0, 201)?;
        assert!(!scene.dialogue.as_ref().unwrap().clips.is_empty());
        let mut map = floor();
        map.surfaces = source::tenchu2_surfaces(&scene.level.collision, "");
        let mut game = Game::open(disc("TENCHU_RFD_DISC")?, None, Box::new(EndMovies))?;
        game.advance_to_title()?;
        game.start_extra_tenchu2_scene(map, scene, Hero::Rikimaru, 1)?;
        let input = [Some(Pad::default()), None, None, None];
        let mut heard = false;
        for _ in 0..2400 {
            game.tick(input)?;
            let voice = &game.host.extra.as_ref().unwrap().dialogue;
            heard |= voice.cue.is_some()
                && voice.phase > 0
                && game.samples().iter().flatten().any(|v| v.abs() > 0.0001);
            if heard {
                break;
            }
        }
        assert!(heard, "T2 scene voice never reached native audio");
        game.tick([
            Some(Pad {
                buttons: Pad::START,
                ..Default::default()
            }),
            None,
            None,
            None,
        ])?;
        let phase = game.host.extra.as_ref().unwrap().dialogue.phase;
        for _ in 0..20 {
            game.tick(input)?;
        }
        assert_eq!(game.host.extra.as_ref().unwrap().dialogue.phase, phase);
        game.tick([
            Some(Pad {
                buttons: Pad::A,
                ..Default::default()
            }),
            None,
            None,
            None,
        ])?;
        for _ in 0..4 {
            game.tick(input)?;
        }
        assert!(game.host.extra.as_ref().unwrap().dialogue.phase > phase);
        Ok(())
    }

    #[test]
    #[ignore = "requires T1 disc; decode every mission's four localized dialogue banks"]
    fn all_gaisen_routes_decode_their_localized_dialogue() -> Result<()> {
        use tenchu_assets::{executable::Executable, script::Language, stage::MissionAssets};
        let assets = GameAssets::open(crate::extra::tests::disc("TENCHU_DISC")?)?;
        let exe = Executable::new(&assets.executable)?;
        let mut tracks = 0;
        for stage in 0..11 {
            for hero in 0..2 {
                for language in [
                    Language::English,
                    Language::French,
                    Language::Italian,
                    Language::Japanese,
                ] {
                    let source = tenchu_core::game::Game::new(
                        MissionAssets::load_localized(&assets, stage, hero, 1, language)?,
                        &exe,
                        hero,
                        0x1234,
                    )?;
                    let dialogue = Dialogue::gaisen(&assets, &source)?;
                    assert!(
                        dialogue
                            .clips
                            .values()
                            .all(|c| c.rate > 0 && !c.frames.is_empty())
                    );
                    tracks += dialogue.clips.len();
                }
            }
        }
        assert!(tracks > 0);
        eprintln!("Decoded {tracks} localized T1 route dialogue tracks");
        Ok(())
    }

    #[test]
    fn pause_duplicate_observation_and_stereo_resampling_keep_the_scene_clock() {
        let mut playback = Playback::new(Dialogue {
            clips: BTreeMap::from([(
                7,
                Clip {
                    rate: 24_000,
                    frames: vec![[0, 16384], [16384, 0], [0, -16384]],
                },
            )]),
        });
        playback.synchronize(1, &[Some(7)]);
        let mut output = [[0.; 2]; 2];
        assert!(playback.mix(2, &mut output, 1.));
        assert_eq!(output, [[0., 0.5], [0.25, 0.25]]);
        let phase = playback.phase;
        output.fill([0.; 2]);
        playback.synchronize(1, &[Some(7)]);
        assert!(!playback.mix(2, &mut output, 1.));
        assert_eq!(playback.phase, phase);
        assert_eq!(output, [[0.; 2]; 2]);
        assert!(playback.mix(3, &mut output, 1.));
        assert_eq!(output, [[0.5, 0.], [0.25, -0.25]]);
        playback.synchronize(2, &[None]);
        assert!(!playback.mix(4, &mut output, 1.));
    }

    #[test]
    #[ignore = "requires T1/RFD discs; all four source subtitle/voice languages inside native scenes"]
    fn localized_dialogue_and_captions_play_and_pause_in_native_rfd() -> Result<()> {
        use crate::{
            Game, Pad,
            campaign::Hero,
            extra::{
                source,
                tests::{disc, floor},
            },
            fixtures::EndMovies,
        };
        use tenchu_assets::{executable::Executable, script::Language, stage::MissionAssets};
        let assets = GameAssets::open(disc("TENCHU_DISC")?)?;
        let exe = Executable::new(&assets.executable)?;
        let map = source::GaisenMap::load(&assets, 1)?;
        let input = [Some(Pad::default()), None, None, None];
        for language in [
            Language::English,
            Language::French,
            Language::Italian,
            Language::Japanese,
        ] {
            let source = tenchu_core::game::Game::new(
                MissionAssets::load_localized(&assets, 1, 0, 1, language)?,
                &exe,
                0,
                0x1234,
            )?;
            let dialogue = Dialogue::gaisen(&assets, &source)?;
            assert!(!dialogue.clips.is_empty());
            let samples: usize = dialogue.clips.values().map(|c| c.frames.len()).sum();
            let mut prepared = floor();
            prepared.surfaces = source::gaisen_surfaces(&map.terrain, "")?;
            let mut game = Game::open(disc("TENCHU_RFD_DISC")?, None, Box::new(EndMovies))?;
            game.advance_to_title()?;
            game.start_extra_gaisen_mission(prepared, source, Hero::Rikimaru, 1)?;
            game.set_extra_dialogue(dialogue)?;
            let mut heard = false;
            let mut caption = false;
            for _ in 0..1200 {
                game.tick(input)?;
                let extra = game.host.extra.as_ref().unwrap();
                let director = extra.gaisen.as_ref().unwrap();
                heard |= extra.dialogue.cue.is_some()
                    && extra.dialogue.phase > 0
                    && game.samples().iter().flatten().any(|v| v.abs() > 0.0001);
                if director.presenting && !director.source.cinematic.sprites.is_empty() {
                    caption = game.frame().commands.iter().any(|c| matches!(c, crate::Command::Draw(d) if d.layer == crate::EffectLayer::Glyph));
                    assert!(caption, "{language:?}: subtitle was not submitted");
                    assert_eq!(
                        game.frame()
                            .commands
                            .iter()
                            .filter(|c| matches!(c, crate::Command::Draw(d) if d.letterbox))
                            .count(),
                        2
                    );
                }
                if heard && caption {
                    break;
                }
            }
            assert!(
                heard && caption,
                "{language:?}: missing localized scene presentation"
            );
            #[cfg(feature = "gpu")]
            if let Some(path) = std::env::var_os("TENCHU_RFD_FRAMES") {
                let mut capture = crate::tests::Capture::new(path.into(), false);
                capture.render(&game)?;
                let pixels = capture.capture(&format!("t1-dialogue-{language:?}"));
                let source = game.extra_gaisen_director().unwrap();
                let caption = crate::extra::captions::compose(
                    &source.mission.vram,
                    &source.cinematic.sprites,
                )?
                .unwrap();
                let [left, top, right, _] = caption.bounds.map(usize::from);
                let mut bright = 0;
                let mut visible = 0;
                for (i, texel) in caption.pixels.chunks_exact(4).enumerate() {
                    if texel[3] == 255 && texel[..3].iter().all(|&v| v > 200) {
                        bright += 1;
                        let x = 2 * (left + i % (right - left));
                        let y = 2 * (top + i / (right - left));
                        visible += usize::from((0..2).any(|dy| {
                            (0..2).any(|dx| {
                                let at = ((y + dy) * 640 + x + dx) * 4;
                                pixels[at..at + 3].iter().all(|&v| v > 160)
                            })
                        }));
                    }
                }
                assert!(
                    bright > 20 && visible * 4 >= bright * 3,
                    "{language:?}: only {visible}/{bright} bright source glyph pixels reached the frame"
                );
            }
            game.tick([
                Some(Pad {
                    buttons: Pad::START,
                    ..Default::default()
                }),
                None,
                None,
                None,
            ])?;
            let extra = game.host.extra.as_ref().unwrap();
            let phase = extra.dialogue.phase;
            let tick = extra.gaisen.as_ref().unwrap().source.tick;
            for _ in 0..20 {
                game.tick(input)?;
            }
            let extra = game.host.extra.as_ref().unwrap();
            assert_eq!(extra.dialogue.phase, phase);
            assert_eq!(extra.gaisen.as_ref().unwrap().source.tick, tick);
            #[cfg(feature = "gpu")]
            if let Some(path) = std::env::var_os("TENCHU_RFD_FRAMES") {
                let mut capture = crate::tests::Capture::new(path.into(), false);
                capture.render(&game)?;
                capture.capture(&format!("t1-dialogue-paused-{language:?}"));
            }
            game.tick([
                Some(Pad {
                    buttons: Pad::A,
                    ..Default::default()
                }),
                None,
                None,
                None,
            ])?;
            for _ in 0..4 {
                game.tick(input)?;
            }
            assert!(game.host.extra.as_ref().unwrap().dialogue.phase > phase);
            eprintln!(
                "T1 {language:?}: {samples} decoded voice frames, native subtitle/voice playback and paused clock passed"
            );
        }
        Ok(())
    }
}
