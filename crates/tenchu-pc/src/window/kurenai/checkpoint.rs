//! Mission checkpoints retain the campaign in memory. A recording borrowed from
//! another player can never replace the local campaign file.
use super::*;
use crate::{
    rewind::{Recorder, Snapshot},
    settings::{Graphics as Options, KurenaiSplit, Settings},
};
use tenchu_assets::checkpoint::Capture;
use tenchu_kurenai::checkpoint::{AudioSnapshot, WorldSnapshot};

// Keep the two original boolean bytes for unmodified campaigns.
#[derive(serde::Serialize, serde::Deserialize)]
enum Launch<T> {
    Campaign,
    Quick,
    Patrols { quick: bool, guards: T },
}

const SIGNATURE: &str = "kurenai-jp-19";

// Keep jp-19's array length and the optional tracks position. Older readers
// ignore the new member inside the graphics object. Default views (including
// room sync) still write the original bytes.
#[derive(Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct Players {
    split: KurenaiSplit,
    hide_partner: bool,
    bodies: [Option<u16>; 2],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    imported: Option<[String; 2]>,
    weapons: [Option<u16>; 2],
    all_areas: bool,
}

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
struct Picture<G> {
    #[serde(flatten)]
    graphics: G,
    #[serde(skip_serializing_if = "Option::is_none")]
    kurenai_view: Option<Players>,
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub(in crate::window::kurenai) struct Visuals<G, T>(
    Picture<G>,
    bool,
    bool,
    bool,
    u16,
    #[serde(default, skip_serializing_if = "Option::is_none")] Option<T>,
);

impl<G, T> Visuals<G, T> {
    fn capture(s: &Settings, graphics: G, tracks: Option<T>) -> Self {
        let players = Players {
            split: s.kurenai_split,
            hide_partner: !s.kurenai_partner_marker,
            bodies: s.kurenai_bodies,
            imported: s
                .kurenai_imported_bodies
                .iter()
                .any(|id| !id.is_empty())
                .then(|| s.kurenai_imported_bodies.clone()),
            weapons: s.kurenai_weapons,
            all_areas: s.kurenai_all_areas,
        };
        Self(
            Picture {
                graphics,
                kurenai_view: (players != Players::default()).then_some(players),
            },
            s.retro,
            s.sharp_text,
            s.kurenai_widescreen,
            s.kurenai_hud_size,
            tracks,
        )
    }
}

pub(in crate::window::kurenai) type View = Visuals<Options, ()>;

impl View {
    pub(in crate::window::kurenai) fn local(settings: &Settings) -> Self {
        Self::capture(settings, settings.graphics.clone(), None)
    }

    pub(in crate::window::kurenai) fn apply(self, s: &mut Settings) {
        let Visuals(picture, retro, sharp, widescreen, size, _) = self;
        s.graphics = picture.graphics;
        s.graphics.validate();
        s.retro = retro;
        s.sharp_text = sharp;
        s.kurenai_widescreen = widescreen;
        s.kurenai_hud_size = size;
        let players = picture.kurenai_view.unwrap_or_default();
        s.kurenai_split = players.split;
        s.kurenai_partner_marker = !players.hide_partner;
        s.kurenai_bodies = players.bodies;
        s.kurenai_imported_bodies = players.imported.unwrap_or_default();
        s.kurenai_weapons = players.weapons;
        s.kurenai_all_areas = players.all_areas;
        s.validate_kurenai_view();
    }
}

#[test]
fn jp19_graphics_compatibility() {
    let s = Settings::default();
    let old = serde_json::to_string(&(
        &s.graphics,
        s.retro,
        s.sharp_text,
        s.kurenai_widescreen,
        s.kurenai_hud_size,
    ))
    .unwrap();
    assert_eq!(serde_json::to_string(&View::local(&s)).unwrap(), old);
    let mut changed = Settings {
        kurenai_split: KurenaiSplit::Stacked,
        kurenai_weapons: [Some(0), Some(21)],
        ..s.clone()
    };
    let new = serde_json::to_string(&View::local(&changed)).unwrap();
    let (graphics, ..): (Options, bool, bool, bool, u16) = serde_json::from_str(&new).unwrap();
    assert_eq!(graphics, s.graphics);
    serde_json::from_str::<View>(&old)
        .unwrap()
        .apply(&mut changed);
    assert_eq!(changed, s);
}

#[derive(serde::Deserialize)]
pub(in crate::window::kurenai) struct Checkpoint {
    signature: String,
    save: Save,
    launch: Launch<crate::enemy_replacements::Lineup>,
    coop: bool,
    round_dirty: bool,
    random: Random,
    flags: u32,
    request: Request,
    loadout: Loadout,
    pause: Pause,
    result: Option<RoundResult>,
    story_after_tutorial: bool,
    pub(in crate::window::kurenai) pads: Pads,
    #[serde(with = "crate::savestate::json")]
    graphics: Visuals<crate::settings::Graphics, Tracks>,
    world: Box<WorldSnapshot>,
    audio: Box<AudioSnapshot>,
}

impl Checkpoint {
    pub(in crate::window::kurenai) fn take_graphics(&mut self) -> View {
        let Visuals(picture, retro, sharp, widescreen, size, _) = &mut self.graphics;
        Visuals(
            std::mem::take(picture),
            *retro,
            *sharp,
            *widescreen,
            *size,
            None,
        )
    }
}

impl Campaign {
    fn state_signature(&self) -> std::borrow::Cow<'static, str> {
        match &self.challenge {
            Some(seed) if self.coop => format!("{SIGNATURE}/coop/{}", seed.seed_digest).into(),
            Some(seed) => format!("{SIGNATURE}/{}", seed.seed_digest).into(),
            None => SIGNATURE.into(),
        }
    }

    pub(in crate::window::kurenai) fn decode_checkpoint(
        &self,
        payload: &[u8],
    ) -> Result<Checkpoint> {
        // A previous stream cursor can be shorter than the current one.
        // Reject its version before decoding any version-dependent fields.
        let (signature, _) = postcard::take_from_bytes::<&str>(payload)
            .map_err(|_| "Invalid Kurenai state header.")?;
        if signature != self.state_signature() {
            return Err("Incompatible Kurenai state.".into());
        }
        crate::savestate::deserialize_payload(payload)
    }

    pub(in crate::window::kurenai) fn checkpoint(
        &self,
        pads: &Pads,
        settings: &crate::settings::Settings,
        out: &mut Recorder,
    ) -> Result<Snapshot> {
        self.capture_checkpoint(pads, settings, true, out)
    }

    pub(in crate::window::kurenai) fn network_checkpoint(&self, pads: &Pads) -> Result<Snapshot> {
        // Preserve the existing room format with neutral graphics metadata.
        // Even with default settings the run can contain local stains and spray.
        self.capture_checkpoint(pads, &Default::default(), false, &mut Recorder::default())
    }

    fn capture_checkpoint(
        &self,
        pads: &Pads,
        settings: &crate::settings::Settings,
        include_tracks: bool,
        out: &mut Recorder,
    ) -> Result<Snapshot> {
        let Process::Game(run) = &self.process else {
            return Err(
                "Start a Kurenai mission or training session before saving a state.".into(),
            );
        };
        out.begin();
        out.value(self.state_signature().as_ref())?;
        out.shared(&self.save)?;
        let quick = self.backup.is_some();
        let launch = if !run.guards.is_empty() {
            Launch::Patrols {
                quick,
                guards: &run.guards,
            }
        } else if quick {
            Launch::Quick
        } else {
            Launch::Campaign
        };
        out.value(&launch)?;
        out.value(&self.coop)?;
        out.value(&self.round_dirty)?;
        out.value(&self.random)?;
        out.value(&self.flags)?;
        out.value(&run.request)?;
        out.value(&run.loadout)?;
        out.value(&run.pause)?;
        out.value(&run.result)?;
        out.value(&run.story_after_tutorial)?;
        out.value(pads)?;
        let tracks = (include_tracks
            && (run.tracks.previewing()
                || Tracks::active(&settings.graphics.weather) && !run.tracks.empty()
                || settings.graphics.effects.scatter && run.tracks.scattering()
                || !run.tracks.stains.empty()
                || !run.tracks.spray.empty()))
        .then_some(&run.tracks);
        let visuals =
            serde_json::to_string(&Visuals::capture(settings, &settings.graphics, tracks))
                .map_err(|e| e.to_string())?;
        if tracks.is_some() {
            // The weather clock changes every field. Keep those changes in
            // rewind deltas instead of retaining an entire new shared block.
            out.value(&visuals)?;
        } else {
            out.shared(&visuals)?;
        }
        run.world.capture(out)?;
        self.audio.capture(out)?;
        out.finish()
    }

    pub(in crate::window::kurenai) fn restore(
        &mut self,
        state: Checkpoint,
        imported: bool,
        rewind: bool,
    ) -> Result<()> {
        let Checkpoint {
            signature,
            save,
            launch,
            coop,
            round_dirty,
            random,
            flags,
            request,
            loadout,
            pause,
            result,
            story_after_tutorial,
            graphics,
            world,
            audio,
            ..
        } = state;
        if signature != self.state_signature() || request.hero != loadout.hero || request.layout > 2
        {
            return Err("Incompatible Kurenai state.".into());
        }
        let (quick, guards) = match launch {
            Launch::Campaign => (false, Default::default()),
            Launch::Quick => (true, Default::default()),
            Launch::Patrols { quick, guards } if self.challenge.is_none() && !guards.is_empty() => {
                (quick, guards)
            }
            _ => return Err("Invalid Kurenai patrol state.".into()),
        };
        let tracks = graphics.5.unwrap_or_default();
        if rewind
            && let Process::Game(run) = &mut self.process
            && run.request == request
            && run.guards == guards
            && world.compatible(&run.world)
        {
            run.world.restore(*world)?;
            self.audio.restore(&self.assets, *audio)?;
            run.loadout = loadout;
            run.pause = pause;
            run.tracks = tracks;
            run.result = result;
            run.story_after_tutorial = story_after_tutorial;
            run.loading = None;
        } else {
            // Earlier co-op campaigns could launch solo extra modes. Restore
            // the saved cast while keeping the lobby setting for later rounds.
            let paired = coop && world.has_partner();
            let mut loaded = self.load_world(request, &loadout, &save, paired)?;
            patrols::apply(&mut loaded, &guards)?;
            loaded.restore(*world)?;
            let mut sound = Audio::load(&self.assets)?;
            sound.restore(&self.assets, *audio)?;
            self.audio = sound;
            self.process = Process::Game(Box::new(Run {
                guards,
                request,
                loadout,
                world: loaded,
                tracks,
                pause,
                result,
                story_after_tutorial,
                loading: None,
            }));
        }
        if quick || imported {
            self.backup
                .get_or_insert_with(|| Box::new(self.save.clone()));
        } else {
            self.backup = None;
        }
        self.save = save;
        self.coop = coop;
        self.round_dirty = round_dirty;
        self.random = random;
        self.flags = flags;
        self.events.clear();
        self.disconnected = false;
        self.art = None;
        self.movie = None;
        self.playhouse = None;
        Ok(())
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_snow_recording() -> Result<()> {
    use crate::settings::{Settings, WeatherMode};
    use tenchu_kurenai::input::Pad;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut c = Campaign::open(assets, Storage::volatile(), Some((0, 0)), true)?;
    let w = c.world_mut().unwrap();
    w.story = None;
    w.mission.game.cutscene_status = 0;
    w.mission.game.cutscene_mode = 0;
    w.mission.game.hidden = false;
    w.mission.practice.stealth = true;
    let mut snow = Settings::default();
    snow.graphics.weather.mode = WeatherMode::Snow;
    snow.graphics.weather.amount = 200;
    snow.graphics.weather.footprint_seconds = 10;
    snow.graphics.effects.scatter = true;
    let mut pads = Pads::default();
    let tick = |c: &mut Campaign, pads: &mut Pads| -> Result<()> {
        c.read(
            pads,
            [254, 0].map(|y| {
                Some(Pad {
                    left: [127, y],
                    ..Default::default()
                })
            }),
        );
        c.tick(&mut pads.ports, &mut || 7)?;
        c.advance_tracks(&snow.graphics, &Default::default());
        Ok(())
    };
    for _ in 0..100 {
        tick(&mut c, &mut pads)?;
    }
    let snapshot =
        |c: &Campaign, pads: &Pads, s: &Settings| c.checkpoint(pads, s, &mut Recorder::default());
    let point = snapshot(&c, &pads, &snow)?;
    let normal = snapshot(&c, &pads, &Settings::default())?;
    let saved = c.decode_checkpoint(&point.bytes()?)?;
    assert!(saved.graphics.5.as_ref().unwrap().scattering());
    let plain = c.decode_checkpoint(&normal.bytes()?)?;
    assert!(plain.graphics.5.is_none());
    c.clear_tracks();
    assert!(snapshot(&c, &pads, &snow)?.bytes()? != point.bytes()?);
    assert!(snapshot(&c, &pads, &Settings::default())?.bytes()? == normal.bytes()?);
    c.restore(saved, false, true)?;
    assert!(snapshot(&c, &pads, &snow)?.bytes()? == point.bytes()?);
    let raw = c.weather_fields().unwrap();
    c.preview_weather(3600)?;
    assert_eq!(c.weather_fields(), Some(216000));
    let preview = snapshot(&c, &pads, &snow)?;
    let saved = c.decode_checkpoint(&preview.bytes()?)?;
    let tracks = saved.graphics.5.as_ref().unwrap();
    assert!(tracks.empty() && !tracks.scattering());
    c.preview_weather(0)?;
    assert_eq!(c.weather_fields(), Some(0));
    c.restore(saved, false, true)?;
    assert!(snapshot(&c, &pads, &snow)?.bytes()? == preview.bytes()?);
    tick(&mut c, &mut pads)?;
    assert_eq!(c.weather_fields(), Some(216001));
    let mut first = None;
    for _ in 0..2 {
        let mut restored = c.decode_checkpoint(&point.bytes()?)?;
        let mut pads = std::mem::take(&mut restored.pads);
        c.restore(restored, false, true)?;
        assert_eq!(c.weather_fields(), Some(raw));
        for _ in 0..40 {
            tick(&mut c, &mut pads)?;
        }
        let data = snapshot(&c, &pads, &snow)?.bytes()?;
        if let Some(bytes) = first.replace(data.clone()) {
            assert!(bytes == data);
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_retained_floor_marks() -> Result<()> {
    use crate::settings::Settings;
    use tenchu_kurenai::{input::Port, player::Control};
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut c = Campaign::open(assets, Storage::volatile(), Some((3, 0)), true)?;
    let mut s = Settings::default();
    s.graphics.blood.retain_original = true;
    let w = c.world_mut().unwrap();
    w.story = None;
    w.mission.game.cutscene_status = 0;
    w.mission.game.cutscene_mode = 0;
    w.mission.game.hidden = false;
    w.mission.particles.no_blood = false;
    let step = |c: &mut Campaign, settings: &Settings| -> Result<()> {
        c.world_mut().unwrap().tick_coop(
            [&Port::default(); 2],
            [Control::default(); 2],
            &mut || 7,
        )?;
        c.advance_tracks(&settings.graphics, &Default::default());
        Ok(())
    };
    let snapshot = |c: &Campaign| c.checkpoint(&Pads::default(), &s, &mut Recorder::default());
    let count = |c: &Campaign, settings: &Settings| {
        let Process::Game(run) = &c.process else {
            unreachable!()
        };
        run.tracks.stains.visible(&settings.graphics.blood).count()
    };
    for _ in 0..90 {
        step(&mut c, &s)?;
    }
    assert!(
        c.decode_checkpoint(&snapshot(&c)?.bytes()?)?
            .graphics
            .5
            .is_none()
    );
    let start = snapshot(&c)?;
    let victim = &mut c
        .world_mut()
        .unwrap()
        .partner
        .as_mut()
        .unwrap()
        .player
        .actor;
    victim.life = 0.;
    victim.change_action(0x20);
    for _ in 0..225 {
        step(&mut c, &s)?;
    }
    // One mark from the hit, then four ground contacts for the pool.
    assert_eq!(count(&c, &s), 5);
    let point = snapshot(&c)?;
    assert!(c.decode_checkpoint(&point.bytes()?)?.graphics.5.is_some());
    c.clear_blood();
    step(&mut c, &s)?;
    assert_eq!(count(&c, &s), 0);
    assert_eq!(
        tenchu_kurenai::particles::render::stains(c.world().unwrap()).count(),
        5
    );

    c.restore(point.decode()?, false, true)?;
    assert!(snapshot(&c)?.bytes()? == point.bytes()?);
    let mut limited = s.clone();
    limited.graphics.blood.marks = 2;
    step(&mut c, &limited)?;
    assert_eq!(count(&c, &s), 2);
    c.restore(point.decode()?, false, true)?;
    let mut timed = s.clone();
    timed.graphics.blood.retain_original = false;
    timed.graphics.blood.fade_seconds = 1;
    for _ in 0..65 {
        step(&mut c, &timed)?;
    }
    assert_eq!(count(&c, &timed), 0);
    c.restore(point.decode()?, false, true)?;
    c.world_mut()
        .unwrap()
        .mission
        .particles
        .kill_practice_blood();
    step(&mut c, &s)?;
    assert_eq!(count(&c, &s), 0);

    // Rewind an active wall trickle. Only the contacts and flow cursors
    // travel with the save. The terrain index is rebuilt from the disc.
    c.restore(start.decode()?, false, true)?;
    let mut runoff = s.clone();
    runoff.graphics.blood.runoff = true;
    let snapshot = |c: &Campaign| c.checkpoint(&Pads::default(), &runoff, &mut Recorder::default());
    let trails = |c: &Campaign| {
        let Process::Game(run) = &c.process else {
            unreachable!()
        };
        run.tracks.stains.trails(&runoff.graphics.blood).count()
    };
    let w = c.world_mut().unwrap();
    super::super::graphics::runoff_tests::hit(w, glam::Vec3::new(17226., -1000., -8800.))?;
    for _ in 0..32 {
        step(&mut c, &runoff)?;
    }
    let first = snapshot(&c)?;
    let count = trails(&c);
    assert!(count > 0);
    let saved = c.decode_checkpoint(&first.bytes()?)?;
    assert!(saved.graphics.0.graphics.blood.runoff);
    for _ in 0..48 {
        step(&mut c, &runoff)?;
    }
    assert!(trails(&c) > count);
    let later = snapshot(&c)?.bytes()?;
    c.restore(saved, false, true)?;
    assert!(snapshot(&c)?.bytes()? == first.bytes()?);
    for _ in 0..48 {
        step(&mut c, &runoff)?;
    }
    assert!(snapshot(&c)?.bytes()? == later);
    step(&mut c, &limited)?;
    assert_eq!(trails(&c), 2);
    c.clear_blood();
    step(&mut c, &runoff)?;
    assert_eq!(trails(&c), 0);
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_weapon_recording() -> Result<()> {
    use crate::settings::Settings;
    use tenchu_assets::kurenai::sequence::Event;
    use tenchu_kurenai::{input::Port, player::Control};
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut c = Campaign::open(assets, Storage::volatile(), Some((3, 0)), true)?;
    let mut s = Settings::default();
    s.graphics.blood.model_stains = true;
    s.graphics.blood.weapons = true;
    s.graphics.blood.weapon_flow = 150;
    s.graphics.weapon_reflections = 65;
    let w = c.world_mut().unwrap();
    w.story = None;
    w.mission.game.cutscene_status = 0;
    w.mission.game.cutscene_mode = 0;
    w.mission.game.hidden = false;
    w.mission.particles.no_blood = false;
    let step = |c: &mut Campaign| -> Result<()> {
        c.world_mut().unwrap().tick_coop(
            [&Port::default(); 2],
            [Control::default(); 2],
            &mut || 7,
        )?;
        c.advance_tracks(&s.graphics, &Default::default());
        Ok(())
    };
    let snapshot = |c: &Campaign| c.checkpoint(&Pads::default(), &s, &mut Recorder::default());
    for _ in 0..90 {
        step(&mut c)?;
    }
    let w = c.world_mut().unwrap();
    let attacker = &mut w.player;
    attacker
        .weapons
        .event(Event::Weapon(true), &attacker.actor, &mut attacker.model);
    let victim = &mut w.partner.as_mut().unwrap().player.actor;
    victim.life = 0.;
    victim.change_action(0x20);
    victim.damage.flags = 1;
    victim.damage.source = Some(attacker.actor.id);
    victim.damage.owner = victim.damage.source;
    victim.damage.category = attacker.actor.category;
    step(&mut c)?;
    let first = snapshot(&c)?;
    let saved = c.decode_checkpoint(&first.bytes()?)?;
    assert_eq!(saved.graphics.0.graphics.weapon_reflections, 65);
    assert!(saved.graphics.0.graphics.blood.model_stains);
    assert!(
        saved
            .graphics
            .5
            .as_ref()
            .is_some_and(|t| !t.spray.bodies.empty() && !t.spray.blades.empty())
    );
    c.clear_blood();
    assert!(
        c.decode_checkpoint(&snapshot(&c)?.bytes()?)?
            .graphics
            .5
            .is_none()
    );
    let mut repeat = None;
    for _ in 0..2 {
        c.restore(first.decode()?, false, true)?;
        assert!(snapshot(&c)?.bytes()? == first.bytes()?);
        for _ in 0..45 {
            step(&mut c)?;
        }
        let later = snapshot(&c)?.bytes()?;
        if let Some(previous) = repeat.replace(later.clone()) {
            assert!(later == previous);
        }
    }

    let mut old = serde_json::to_value(Tracks::default()).unwrap();
    old.as_object_mut().unwrap().remove("preview").unwrap();
    for field in ["blades", "bodies"] {
        old["spray"].as_object_mut().unwrap().remove(field).unwrap();
    }
    let old: Tracks = serde_json::from_value(old).unwrap();
    assert!(old.spray.empty() && !old.previewing());
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_round_fog_recording() -> Result<()> {
    use tenchu_kurenai::results::RoundStatus;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut c = Campaign::open(assets, Storage::volatile(), None, true)?;
    let frame = |c: &mut Campaign| {
        c.tick(&mut [Port::default(), Port::default()], &mut || 7)
            .map(|_| ())
    };
    let snapshot = |c: &Campaign| {
        c.checkpoint(
            &Pads::default(),
            &Default::default(),
            &mut Recorder::default(),
        )?
        .bytes()
    };
    for (episode, first, resume) in [
        (25, 88_750_000., 86_250_000.),
        (33, 72_400_000., 72_400_000.),
        (34, 72_400_000., 72_400_000.),
    ] {
        let mut request = if episode == 25 {
            Menu::practice()
        } else {
            Menu::survival()
        }
        .request;
        request.episode = episode;
        c.start(request, c.save.loadout(request.hero))?;
        let initial = c.world().unwrap().display.fog.current;
        for _ in 0..600 {
            frame(&mut c)?;
            let w = c.world().unwrap();
            let f = w.display.fog.current;
            assert_eq!(w.partner.as_ref().unwrap().fog.current, f);
            if w.round.as_ref().unwrap().status == RoundStatus::Fighting {
                break;
            }
            assert_eq!(f, initial);
        }
        assert_eq!(c.world().unwrap().display.fog.current.depth, first);
        // Only the pause retry in Boss Practice leaves the active
        // application state set while the arena restarts.
        c.restart_round(true)?;
        for _ in 0..2 {
            frame(&mut c)?;
        }
        let w = c.world().unwrap();
        let retry = if episode == 25 {
            RoundStatus::PracticeRetry
        } else {
            RoundStatus::Waiting
        };
        assert_eq!(w.round.as_ref().unwrap().status, retry);
        assert_eq!(w.display.fog.current.depth, resume);
        let at_retry = snapshot(&c)?;
        for _ in 0..12 {
            frame(&mut c)?;
        }
        let expected = snapshot(&c)?;
        for rewind in [true, false] {
            let checkpoint = c.decode_checkpoint(&at_retry)?;
            c.restore(checkpoint, false, rewind)?;
            assert_eq!(c.world().unwrap().round.as_ref().unwrap().status, retry);
            for _ in 0..12 {
                frame(&mut c)?;
            }
            assert!(snapshot(&c)? == expected);
        }
    }
    Ok(())
}
