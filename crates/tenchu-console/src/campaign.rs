use crate::audio::Command;
use std::sync::Arc;
use tenchu_assets::{
    ReadAt, Result,
    audio::{bank::Bank, catalog::Catalog},
    executable::Executable,
    game::{GameAssets, Stage},
    script::Language,
    shop::Shop,
    stage::MissionAssets,
};
use tenchu_core::{
    game::{Game, events::Outcome},
    input::*,
    progress::{Completion, LOCKED, Loadout, Results, save::Save},
};

pub enum Screen {
    Missions,
    Inventory(Loadout),
    Playing,
    Paused,
    Results(Results),
    Defeat,
}

pub struct Campaign<S> {
    pub assets: GameAssets<S>,
    pub save: Save,
    pub screen: Screen,
    pub cursor: usize,
    pub game: Option<Box<Game>>,
    pub stages: Vec<Stage>,
    pub shop: Shop,
    catalog: Catalog,
}

impl<S: ReadAt> Campaign<S> {
    pub fn new(assets: GameAssets<S>, save: Save) -> Result<Self> {
        let stages = assets.stages()?;
        let shop = Shop::load(&Executable::new(&assets.executable)?)?;
        let catalog = Catalog::load(&assets.executable, save.selection.language)?;
        Ok(Self {
            assets,
            save,
            stages,
            shop,
            catalog,
            game: None,
            screen: Screen::Missions,
            cursor: 0,
        })
    }

    pub fn stage(&self) -> &Stage {
        &self.stages[usize::from(self.save.selection.stage)]
    }

    fn select_mission(&mut self, order: i32) {
        let stage = self.stages.iter().find(|s| s.order == order).unwrap().id;
        let sel = &mut self.save.selection;
        sel.stage = stage as u8;
        sel.layout = self
            .save
            .progress
            .next_layout(usize::from(sel.character), stage)
            .map_or(255, |n| n as u8);
    }

    fn inventory(&mut self) {
        self.game = None;
        let stock = self.save.progress.stock[usize::from(self.save.selection.character)];
        let items = Loadout::new(stock, &self.shop, self.stage().order == 0);
        self.cursor = self
            .shop
            .order
            .iter()
            .position(|&i| items.stock[i] != LOCKED)
            .unwrap_or(0);
        self.screen = Screen::Inventory(items);
    }

    pub fn launch(&mut self, persist: impl FnOnce(&Save) -> Result<()>) -> Result<Arc<Bank>> {
        let Screen::Inventory(items) = &self.screen else {
            return Err("Choose equipment first".into());
        };
        let (stock, inventory) = items.clone().finish();
        let sel = self.save.selection;
        let hero = i16::from(sel.character);
        let stage = usize::from(sel.stage);
        let mission = MissionAssets::load_equipped(
            &self.assets,
            stage,
            hero,
            usize::from(sel.layout.wrapping_add(1)),
            sel.language,
            inventory[19],
        )?;
        let exe = Executable::new(&self.assets.executable)?;
        let game = Game::equipped(
            mission,
            &exe,
            hero,
            self.save.seed,
            sel.difficulty,
            inventory,
        )?;
        let bank = Arc::new(Bank::load(&self.assets, stage, hero, sel.language)?);
        self.catalog = Catalog::load(&self.assets.executable, sel.language)?;
        self.save.selection.layout = game.mission.layout_index as u8;
        persist(&self.save)?;
        self.save.progress.stock[usize::from(sel.character)] = stock;
        self.game = Some(Box::new(game));
        self.screen = Screen::Playing;
        Ok(bank)
    }

    // Returns true when the next operation needs disc loading.
    pub fn menu(&mut self, pressed: u16) -> bool {
        let forward = pressed & (CROSS | START) != 0;
        let back = pressed & CIRCLE != 0;
        let vertical = i32::from(pressed & DOWN != 0) - i32::from(pressed & UP != 0);
        let delta = i32::from(pressed & RIGHT != 0) - i32::from(pressed & LEFT != 0);
        match &mut self.screen {
            Screen::Missions => {
                self.cursor = (self.cursor as i32 + vertical).rem_euclid(5) as usize;
                if forward {
                    self.inventory();
                } else if delta != 0 {
                    let order = self.stage().order;
                    let sel = &mut self.save.selection;
                    match self.cursor {
                        0 => self.select_mission((order + delta).rem_euclid(11)),
                        1 => {
                            sel.character ^= 1;
                            self.select_mission(order);
                        }
                        2 => sel.difficulty = sel.difficulty.cycle(delta),
                        3 => {
                            sel.layout = (i32::from(sel.layout.wrapping_add(1)) + delta)
                                .rem_euclid(4)
                                .wrapping_sub(1) as u8
                        }
                        _ => {
                            let languages = [
                                Language::English,
                                Language::French,
                                Language::Italian,
                                Language::Japanese,
                            ];
                            let index = languages.iter().position(|&v| v == sel.language).unwrap();
                            sel.language = languages[(index as i32 + delta).rem_euclid(4) as usize];
                        }
                    }
                }
            }
            Screen::Inventory(items) => {
                if back {
                    self.screen = Screen::Missions;
                    self.cursor = 0;
                } else if forward {
                    return true;
                } else {
                    if vertical != 0 {
                        for _ in 0..self.shop.order.len() {
                            self.cursor = (self.cursor as i32 + vertical)
                                .rem_euclid(self.shop.order.len() as i32)
                                as usize;
                            if items.stock[self.shop.order[self.cursor]] != LOCKED {
                                break;
                            }
                        }
                    }
                    let item = self.shop.order[self.cursor];
                    if delta > 0 {
                        items.take(item);
                    }
                    if delta < 0 {
                        items.put_back(item);
                    }
                }
            }
            Screen::Playing => {
                if pressed & START != 0 {
                    self.screen = Screen::Paused;
                    self.cursor = 0;
                }
            }
            Screen::Paused => {
                self.cursor = (self.cursor as i32 + vertical).rem_euclid(3) as usize;
                if back || pressed & START != 0 || (forward && self.cursor == 0) {
                    self.screen = Screen::Playing;
                } else if forward {
                    self.save.seed = self.game.take().unwrap().random.seed;
                    if self.cursor == 1 {
                        self.inventory();
                    } else {
                        self.screen = Screen::Missions;
                        self.cursor = 0;
                    }
                }
            }
            Screen::Defeat | Screen::Results(_) => {
                if forward {
                    self.inventory();
                } else if back {
                    self.screen = Screen::Missions;
                    self.cursor = 0;
                }
            }
        }
        false
    }

    pub fn tick(
        &mut self,
        held: u16,
        persist: impl FnOnce(&Save) -> Result<()>,
        mut send: impl FnMut(Command),
    ) -> Result<()> {
        if !matches!(self.screen, Screen::Playing) {
            return Ok(());
        }
        let game = self.game.as_mut().unwrap();
        game.step(held)?;
        for cue in &game.music {
            send(Command::Track(
                cue.and_then(|id| self.catalog.event(id)).cloned(),
            ));
        }
        let sounds = game.sounds()?;
        if !sounds.is_empty() {
            send(Command::Sounds(sounds));
        }
        let order = game.mission.stage.order;
        match game.events.outcome {
            Outcome::Running => return Ok(()),
            Outcome::GameOver => self.screen = Screen::Defeat,
            Outcome::Complete => {
                let completion = Completion {
                    stage: &game.mission.stage,
                    character: usize::from(self.save.selection.character),
                    layout: game.mission.layout_index,
                    language: self.save.selection.language,
                    record: game.record(),
                    remaining: game.player().inventory[..20].try_into().unwrap(),
                };
                self.screen =
                    Screen::Results(self.save.progress.complete(completion, &mut game.random));
            }
        }
        self.save.seed = game.random.seed;
        self.game = None;
        if matches!(self.screen, Screen::Results(_)) && (1..10).contains(&order) {
            self.select_mission(order + 1);
        }
        send(Command::Stop);
        persist(&self.save)
    }
}
