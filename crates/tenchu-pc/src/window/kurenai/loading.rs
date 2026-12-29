use super::{
    Arc, Campaign, Disc, GameMode, Hero, Loadout, Mission, Process, Random, Request, Result, Save,
    World, menu,
};
use std::sync::mpsc::{self, Receiver, TryRecvError};

pub(super) fn world(
    assets: &Disc,
    random: Random,
    request: Request,
    loadout: &Loadout,
    save: &Save,
    coop: bool,
) -> Result<Box<World>> {
    let mut m = Mission::new(request.episode.into(), request.difficulty);
    m.mode = request.mode;
    m.random = random;
    let mut world = loadout.load_world(assets, request.layout, m, save)?;
    if coop
        && matches!(
            request.mode,
            tenchu_kurenai::mission::GameMode::Story
                | tenchu_kurenai::mission::GameMode::AllMissions
        )
    {
        let id = usize::from(request.hero == Hero::Rin);
        let saved = &save.game.characters[id];
        let costume = loadout.practice_costumes[id].unwrap_or_else(|| save.game.costumes()[id]);
        world.enable_coop(assets, costume)?;
        let partner = world.partner.as_deref_mut().unwrap();
        partner.player.actor.abilities =
            tenchu_kurenai::player::unlocked_abilities(partner.data.definition.hero, saved.unlocks);
    }
    Ok(Box::new(world))
}

pub(super) struct Pending {
    pub request: Request,
    pub screen: menu::Loading,
    ready: Receiver<Result<(Loadout, Box<World>)>>,
}

impl Pending {
    pub fn poll(&mut self) -> Result<Option<(Loadout, Box<World>)>> {
        let next = match self.ready.try_recv() {
            Ok(result) => Some(result?),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => {
                return Err("Kurenai mission loader exited early".into());
            }
        };
        self.screen.tick(next.is_some());
        Ok(next)
    }
}

impl Campaign {
    pub(super) fn prepare(&mut self, request: Request, loadout: Loadout) -> Result<()> {
        if self.backup.is_some()
            || self.challenge.is_some()
            || request.episode >= 18
            || !matches!(request.mode, GameMode::Story | GameMode::AllMissions)
        {
            return self.start(request, loadout);
        }
        let art = self
            .assets
            .menu_art(super::Page::Loading(request.episode))?;
        let assets = Arc::clone(&self.assets);
        let save = self.save.clone();
        let (random, coop) = (self.random, self.coop);
        let (send, ready) = mpsc::channel();
        std::thread::Builder::new()
            .name("Kurenai mission".into())
            .stack_size(8 * 1024 * 1024)
            .spawn(move || {
                let next =
                    world(&assets, random, request, &loadout, &save, coop).map(|w| (loadout, w));
                let _ = send.send(next);
            })
            .map_err(|e| format!("Could not start the Kurenai mission loader: {e}"))?;
        let mut screen = menu::Loading::default();
        screen.tick(false);
        self.process = Process::Loading(Box::new(Pending {
            request,
            screen,
            ready,
        }));
        self.art = Some(art);
        Ok(())
    }
}
