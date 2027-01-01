//! F7 suspends the complete running session, including unfinished menus,
//! cinematics, local co-op and rewind. The seed editor is the only auto-save.
use super::{Campaign, Pads, Result, Session};
use crate::{
    randomizer::{Catalog, Editor, Event, Run, Source},
    storage::UserFile,
    window::rewind::native::Rewind,
};
use std::path::PathBuf;

struct Suspended {
    campaign: Campaign,
    pads: Pads,
    rewind: Rewind<Session>,
    debug: crate::debug::Debug,
    orbit: crate::navigation::Orbit,
    paused: bool,
    keyboard_first: bool,
    reset_tools: bool,
    notice: Option<String>,
}

struct Setup {
    path: PathBuf,
    editor: Editor,
    catalog: Catalog,
}

#[derive(Default)]
pub(super) struct Randomizer {
    setup: Option<Box<Setup>>,
    previous: Option<Box<Suspended>>,
    finished: bool,
}

impl Randomizer {
    pub(super) fn open(&self) -> bool {
        self.setup.as_ref().is_some_and(|s| s.editor.open)
    }
    pub(super) fn active(&self) -> bool {
        self.previous.is_some()
    }

    pub(super) fn reset_tools_on_return(&mut self) {
        if let Some(previous) = &mut self.previous {
            previous.reset_tools = true;
        }
    }

    pub(super) fn slot_path(&self, slot: u8) -> Option<PathBuf> {
        if !self.active() {
            return None;
        }
        Some(
            self.setup
                .as_ref()?
                .path
                .with_extension(format!("slot-{slot}.tstate")),
        )
    }

    fn prepare(&mut self, game: &Campaign, path: PathBuf) -> Result<()> {
        self.setup = Some(Box::new(Setup {
            editor: Editor::for_source(path.clone(), Source::Kurenai),
            path,
            catalog: game.randomizer_catalog()?,
        }));
        Ok(())
    }
}

impl Session {
    pub(super) fn toggle_randomizer(&mut self) -> Result<()> {
        if self.multiplayer.active() {
            return Err("Leave the network room before opening the Kurenai randomizer.".into());
        }
        if self.randomizer.setup.is_none() {
            self.randomizer
                .prepare(&self.campaign, UserFile::KurenaiRandomizer.path()?)?;
        }
        self.restore_death()?;
        let editor = &mut self.randomizer.setup.as_mut().unwrap().editor;
        if editor.open {
            editor.open = false;
            if self.randomizer.finished {
                self.end_randomizer();
            }
        } else {
            editor.open = true;
            self.debug.frame_step = false;
            self.close();
        }
        self.reset_input();
        Ok(())
    }

    fn start_roll(&mut self, run: Run) -> Result<()> {
        let setup = self
            .randomizer
            .setup
            .as_mut()
            .ok_or("Open the Kurenai randomizer first.")?;
        let game = self.campaign.for_challenge(run.kurenai(&setup.catalog)?)?;
        let old = std::mem::replace(&mut self.campaign, game);
        self.cinematic = Default::default();
        self.motion = Default::default();
        if self.randomizer.previous.is_none() {
            self.randomizer.previous = Some(Box::new(Suspended {
                campaign: old,
                pads: std::mem::take(&mut self.pads),
                rewind: std::mem::take(&mut self.rewind),
                debug: std::mem::take(&mut self.debug),
                orbit: std::mem::take(&mut self.orbit),
                paused: self.paused,
                keyboard_first: self.controls.keyboard_first(),
                reset_tools: false,
                notice: self.notice.take(),
            }));
        }
        self.randomizer.finished = false;
        setup.editor.notice.clear();
        setup.editor.started(&run);
        self.controls
            .reserve_keyboard(self.campaign.coop && self.controls.keyboard_first());
        self.pads = Default::default();
        self.debug = Default::default();
        self.orbit = Default::default();
        self.paused = false;
        self.notice = None;
        self.clear_history();
        self.close();
        Ok(())
    }

    pub(super) fn end_randomizer(&mut self) {
        if let Some(setup) = &mut self.randomizer.setup {
            setup.editor.open = false;
            setup.editor.notice.clear();
        }
        self.randomizer.finished = false;
        if let Some(previous) = self.randomizer.previous.take() {
            self.campaign = previous.campaign;
            self.cinematic = Default::default();
            self.motion = Default::default();
            self.pads = previous.pads;
            self.rewind = previous.rewind;
            self.debug = previous.debug;
            self.orbit = previous.orbit;
            self.paused = previous.paused;
            self.controls.reserve_keyboard(previous.keyboard_first);
            self.notice = previous.notice;
            if previous.reset_tools {
                self.campaign
                    .install_patrols(&self.settings.enemy_replacements);
                self.reset_tools();
            }
        }
        self.close();
    }

    pub(super) fn offer_next_roll(&mut self) -> bool {
        if self.randomizer.active() && self.campaign.world().is_none() {
            self.randomizer.finished = true;
            let editor = &mut self.randomizer.setup.as_mut().unwrap().editor;
            editor.notice="Attempt finished. Retry, choose Next roll or close F7 to return to your previous game.".into();
            editor.open = true;
            self.close();
            return true;
        }
        false
    }

    pub(super) fn show_randomizer(&mut self, ctx: &egui::Context) {
        let Some(setup) = &mut self.randomizer.setup else {
            return;
        };
        let active = self.campaign.challenge.as_ref().map(|s| (&s.run, &s.plan));
        match setup.editor.show(ctx, Some(&setup.catalog), active, true) {
            Some(Event::Start(run)) => {
                if let Err(error) = self.start_roll(*run) {
                    let editor = &mut self.randomizer.setup.as_mut().unwrap().editor;
                    editor.notice = error;
                    editor.open = true;
                }
            }
            Some(Event::End) => self.end_randomizer(),
            None if !setup.editor.open => {
                if self.randomizer.finished {
                    self.end_randomizer();
                }
                self.reset_input();
            }
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Disc, Players, Settings, Storage, Store};
    use super::*;
    use crate::{
        randomizer::{Document, Range},
        rewind::Recorder,
        settings::overlay::Edit,
    };

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_randomizer_session() -> Result<()> {
        let root = std::env::temp_dir().join(format!("tenchu-krn-seeds-{}", std::process::id()));
        std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
        let disc_path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let disc = Disc::open(crate::source::open_disc(disc_path.as_ref())?)?;
        let card = root.join(tenchu_kurenai::save::CARD_FILE);
        let prefs = root.join("run.json");
        let normal = Campaign::open(disc, Storage::at(card.clone()), Some((3, 0)), true)?;
        let mut s = Session::with_campaign(
            normal,
            Settings::default(),
            Store {
                path: root.join("settings.json"),
            },
            Players::Keyboard,
            None,
            crate::settings::library::Manager::new(root.join("presets.json")),
        );
        s.settings.rewind_seconds = 2;
        let snapshot = |s: &Session| {
            s.campaign
                .checkpoint(&s.pads, &s.settings, &mut Recorder::default())
        };
        for _ in 0..8 {
            s.campaign.tick(&mut s.pads.ports, &mut || 7)?;
            s.record_state();
        }
        s.paused = true;
        let baseline = snapshot(&s)?;
        assert!(s.controls.keyboard_first());
        assert!(s.randomizer.setup.is_none());
        s.randomizer.prepare(&s.campaign, prefs.clone())?;
        s.edit(Edit::Randomizer);
        assert!(s.randomizer.open() && s.menu_active());
        let mut run = Run::new(Document::for_source(Source::Kurenai));
        run.document.seed = "jp-kurenai-test".into();
        run.document.rules.health = Some(Range::new(123, 123));
        run.document.rules.random_facing = true;
        run.round = 19;
        let ctx = egui::Context::default();
        for tab in 0..7 {
            s.randomizer
                .setup
                .as_mut()
                .unwrap()
                .editor
                .stage_showcase(&run, Some(tab));
            let _ = ctx.run(Default::default(), |ctx| s.show_randomizer(ctx));
        }
        s.settings.keep_enemies_active = true;
        s.settings.sight_percent = 200;
        s.settings.experiment.remember = true;
        s.settings.experiment.god_mode = true;
        s.start_roll(run.clone())?;
        s.sync_practice(false);
        assert_eq!(
            s.campaign.world().unwrap().mission.practice,
            tenchu_kurenai::practice::Options::default()
        );
        s.edit(Edit::GameplayPreset(3));
        let options = s.campaign.world().unwrap().mission.practice;
        assert_eq!(options.sight_percent, 75);
        assert!(options.keep_active);
        s.edit(Edit::GameplayPreset(0));
        assert!(s.settings.keep_enemies_active && s.settings.experiment.god_mode);
        s.edit(Edit::Change(crate::settings::menu::Item::SightDistance, 1));
        assert_eq!(s.debug.sight_percent, 125);
        assert_eq!(s.settings.sight_percent, 200);
        assert!(!s.store.path.exists());
        assert!(!s.randomizer.open() && s.randomizer.active());
        assert!(s.controls.keyboard_first() && !s.paused);
        let world = s.campaign.world().unwrap();
        let partner = world.partner.as_deref().unwrap();
        assert_eq!(partner.player.actor.life, 123.);
        assert_eq!(
            partner.data.definition.hero,
            world.data.definition.hero.other()
        );
        let supplies = run.starting_items(
            Source::Kurenai,
            world.mission.episode as usize,
            partner.data.definition.hero as i16,
        );
        for (index, &count) in supplies.iter().enumerate().skip(1) {
            assert_eq!(
                partner.player.actor.inventory.count(10000 + index as i16),
                count
            );
        }
        assert_eq!(s.campaign.world().unwrap().player.actor.life, 123.);
        assert_eq!(s.rewind.tick, 0);
        assert_eq!(
            Editor::for_source(prefs, Source::Kurenai).current,
            Some(run.clone())
        );
        let diagnostic: serde_json::Value = serde_json::from_slice(&s.report()?).unwrap();
        assert_eq!(
            diagnostic["randomizer"],
            serde_json::to_value(&run).unwrap()
        );
        s.edit(Edit::Multiplayer);
        assert!(s.multiplayer.open);
        assert_eq!(
            s.multiplayer.configuration.randomizer.as_deref(),
            Some(&run)
        );
        s.room_action(crate::window::multiplayer::Event::Close);
        assert!(!s.multiplayer.active());
        let initial = snapshot(&s)?.bytes()?;
        assert!(
            s.campaign
                .restore(baseline.decode()?, false, false)
                .is_err()
        );
        for _ in 0..10 {
            s.campaign.tick(&mut s.pads.ports, &mut || 7)?;
        }
        s.state_slot(true)?;
        let practice = snapshot(&s)?;
        assert!(root.join("run.slot-1.tstate").is_file());
        s.campaign.retry()?;
        s.pads = Default::default();
        assert!(snapshot(&s)?.bytes()? == initial);
        s.state_slot(false)?;
        assert!(snapshot(&s)?.bytes()? == practice.bytes()?);
        s.start_roll(run.next()?)?;
        assert!(s.state_slot(false).is_err());
        s.campaign.main_menu()?;
        assert!(s.offer_next_roll() && s.randomizer.open());
        s.toggle_randomizer()?;
        assert!(!s.randomizer.active() && !s.randomizer.open());
        assert!(s.controls.keyboard_first() && s.paused);
        assert_eq!(s.rewind.tick, 8);
        assert!(s.campaign.restore(practice.decode()?, true, true).is_err());
        assert!(snapshot(&s)?.bytes()? == baseline.bytes()?);

        // Restore defaults in a challenge. The suspended campaign must
        // resume with its own items and per-player reset targets intact.
        use crate::settings::menu::Item;
        s.sync_practice(false);
        let skills = s.debug.kurenai.initial_skills;
        for item in [
            Item::GodMode,
            Item::KurenaiPlayer,
            Item::KurenaiSkills,
            Item::GiveItems,
            Item::Armor,
        ] {
            s.edit(Edit::Change(item, 1));
        }
        let loadout = |s: &Session| {
            let w = s.campaign.world().unwrap();
            [&w.player, &w.partner.as_ref().unwrap().player].map(|p| {
                let c = &p.actor;
                (c.status & 1, c.abilities, c.inventory.count(10001))
            })
        };
        let gear = loadout(&s);
        assert_ne!(skills[1], gear[1].1);
        assert_eq!(gear[1].2, 10);
        s.start_roll(run)?;
        s.sync_practice(false);
        use tenchu_kurenai::practice::StealthStyle;
        s.edit(Edit::Change(Item::KurenaiRepeatJumps, 1));
        assert!(
            s.campaign
                .world()
                .unwrap()
                .mission
                .practice
                .actions
                .repeat_jumps
        );
        assert!(!s.store.load()?.kurenai_actions.repeat_jumps);
        s.edit(Edit::Reset(Item::KurenaiRepeatJumps));
        assert!(
            !s.campaign
                .world()
                .unwrap()
                .mission
                .practice
                .actions
                .repeat_jumps
        );
        s.edit(Edit::Change(Item::StealthChoice, -1));
        let style = |s: &Session| {
            s.campaign
                .world()
                .unwrap()
                .mission
                .practice
                .actions
                .stealth_style
        };
        assert_eq!(style(&s), StealthStyle::Uneven);
        assert_eq!(
            s.store.load()?.kurenai_actions.stealth_style,
            StealthStyle::Approach
        );
        s.edit(Edit::Reset(Item::StealthChoice));
        assert_eq!(style(&s), StealthStyle::Approach);
        s.edit(Edit::GameplayPreset(4));
        assert!(s.debug.god_mode);
        s.edit(Edit::Change(Item::Reset, 1));
        assert!(s.randomizer.active() && s.debug.kurenai.seeded);
        assert!(!s.debug.god_mode && !s.store.load()?.experiment.remember);
        assert_eq!(s.campaign.world().unwrap().player.actor.life, 123.);
        s.end_randomizer();
        assert_eq!(s.rewind.tick, 0);
        assert!(s.controls.keyboard_first() && s.paused);
        assert_eq!(loadout(&s), gear);
        assert_eq!(s.debug.kurenai.initial_skills, skills);
        assert_eq!(
            s.campaign.world().unwrap().mission.practice,
            tenchu_kurenai::practice::Options::default()
        );
        s.edit(Edit::Change(Item::KurenaiPlayer, 1));
        s.edit(Edit::Reset(Item::KurenaiSkills));
        assert_eq!(loadout(&s)[1].1, skills[1]);
        assert!(!card.exists());
        std::fs::remove_dir_all(root).map_err(|e| e.to_string())
    }
}
