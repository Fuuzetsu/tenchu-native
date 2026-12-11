use super::Player;
use crate::{recording::Start, session::Options, source::DiscSource};
use tenchu_assets::{Result, game::GameAssets};
use tenchu_core::game::Game;

impl Player {
    pub(super) fn load_recording(
        &mut self,
        assets: &GameAssets<DiscSource>,
    ) -> Result<(Game, Options)> {
        let clip = self.clip();
        let recording = clip.recording.as_ref().unwrap();
        let text = std::fs::read_to_string(&recording.path)
            .map_err(|e| format!("{}: {e}", recording.path.display()))?;
        if text.trim_start().starts_with('{') {
            let data: crate::recording::network::Recording =
                serde_json::from_str(&text).map_err(|e| e.to_string())?;
            data.validate()?;
            let options = data.configuration.options;
            if options.mission != clip.mission || options.character != clip.character {
                return Err("Multiplayer recording does not match demo mission/character".into());
            }
            let end = recording.start_tick as usize + usize::from(clip.seconds) * 30;
            if data.frames.len() < end {
                return Err(format!("Multiplayer demo needs {end} recorded frames"));
            }
            let mut game = data.configuration.load(assets)?;
            data.verify(0, &mut game)?;
            let initial = crate::netplay::rollback::capture(
                &mut game,
                &mut crate::rewind::Recorder::default(),
            )?;
            let replay = crate::recording::network::Replay {
                recording: data,
                initial,
                start: recording.start_tick as usize,
            };
            for frame in 0..replay.start {
                replay.recording.frames[frame].advance(&mut game, &replay.initial)?;
                replay.recording.verify(frame + 1, &mut game)?;
            }
            self.network = Some(replay);
            return Ok((game, options));
        }
        let start = Start::parse(&text)?.ok_or("Demo recordings need a self-contained header")?;
        if start.options.mission != clip.mission || start.options.character != clip.character {
            return Err(format!(
                "Demo '{}' mission/character differ from its recording",
                clip.id
            ));
        }
        let runs = crate::session::parse_inputs(&text)?;
        let end = u64::from(recording.start_tick) + u64::from(clip.seconds) * 30;
        if runs.iter().map(|(count, _)| u64::from(*count)).sum::<u64>() < end {
            return Err(format!(
                "Demo '{}' needs recorded inputs through tick {end}",
                clip.id
            ));
        }
        let mut inputs = runs
            .into_iter()
            .flat_map(|(count, buttons)| std::iter::repeat_n(buttons, count as usize));
        let mut game = start.load(assets)?;
        for buttons in inputs.by_ref().take(recording.start_tick as usize) {
            game.step(buttons)?;
        }
        self.inputs = Some(inputs.take(usize::from(clip.seconds) * 30).collect());
        Ok((game, start.options))
    }
}
