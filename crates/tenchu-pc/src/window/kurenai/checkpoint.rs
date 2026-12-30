//! Mission checkpoints retain the campaign in memory. A recording borrowed from
//! another player can never replace the local campaign file.
use super::*;
use crate::rewind::{Recorder, Snapshot};
use tenchu_assets::checkpoint::Capture;
use tenchu_kurenai::checkpoint::{AudioSnapshot, WorldSnapshot};

const SIGNATURE: &str = "kurenai-jp-19";

#[derive(serde::Deserialize)]
pub(in crate::window::kurenai) struct Checkpoint {
    signature: String,
    save: Save,
    quick: bool,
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
    pub(in crate::window::kurenai) graphics: (crate::settings::Graphics, bool, bool, bool, u16),
    world: Box<WorldSnapshot>,
    audio: Box<AudioSnapshot>,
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
        let Process::Game(run) = &self.process else {
            return Err(
                "Start a Kurenai mission or training session before saving a state.".into(),
            );
        };
        out.begin();
        out.value(self.state_signature().as_ref())?;
        out.shared(&self.save)?;
        out.value(&self.backup.is_some())?;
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
        out.shared(
            &serde_json::to_string(&(
                &settings.graphics,
                settings.retro,
                settings.sharp_text,
                settings.kurenai_widescreen,
                settings.kurenai_hud_size,
            ))
            .map_err(|e| e.to_string())?,
        )?;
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
            quick,
            coop,
            round_dirty,
            random,
            flags,
            request,
            loadout,
            pause,
            result,
            story_after_tutorial,
            world,
            audio,
            ..
        } = state;
        if signature != self.state_signature() || request.hero != loadout.hero || request.layout > 2
        {
            return Err("Incompatible Kurenai state.".into());
        }
        if rewind
            && let Process::Game(run) = &mut self.process
            && run.request == request
            && world.compatible(&run.world)
        {
            run.world.restore(*world)?;
            self.audio.restore(&self.assets, *audio)?;
            run.loadout = loadout;
            run.pause = pause;
            run.result = result;
            run.story_after_tutorial = story_after_tutorial;
            run.loading = None;
        } else {
            // Earlier co-op campaigns could launch solo extra modes. Restore
            // the saved cast while keeping the lobby setting for later rounds.
            let paired = coop && world.has_partner();
            let mut loaded = self.load_world(request, &loadout, &save, paired)?;
            loaded.restore(*world)?;
            let mut sound = Audio::load(&self.assets)?;
            sound.restore(&self.assets, *audio)?;
            self.audio = sound;
            self.process = Process::Game(Box::new(Run {
                request,
                loadout,
                world: loaded,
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
