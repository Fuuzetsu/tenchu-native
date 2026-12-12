use super::*;

impl Application {
    pub(super) fn wrath_action(&mut self, action: crate::wrath::menu::Event) -> Result<()> {
        use crate::wrath::menu::Event;
        let menu = &mut self.tenchu2.wrath;
        match action {
            Event::Refresh => menu.refresh(),
            Event::AreaList => menu.area_list(),
            Event::Play => {
                let path = menu
                    .path
                    .clone()
                    .ok_or("Connect your Wrath of Heaven ISO first")?;
                let native = menu.native;
                let hero = menu.hero;
                let options = crate::session::Options {
                    character: i16::from(hero == 1),
                    ..self.campaign.options
                };
                let mission = crate::wrath::stages::prepare(
                    &path,
                    menu.stage,
                    menu.area,
                    menu.guards,
                    &self.assets,
                    options,
                )?;
                let music = crate::tenchu2::Music {
                    disc: path,
                    tracks: menu.tracks.clone(),
                    selected: menu.music,
                    custom: None,
                    ambience: tenchu_assets::tenchu2::music::Ambience {
                        bank: Arc::new(tenchu_assets::audio::bank::Bank {
                            volume: 127,
                            pan: 64,
                            programs: Vec::new(),
                            samples: Vec::new(),
                        }),
                        interval: -1,
                        ticks_per_second: 30,
                        ship_variants: false,
                    },
                };
                if native {
                    return self.start_native_tenchu2(Entry::Wrath {
                        mission,
                        hero,
                        music,
                    });
                }
                let previous = self.campaign.options;
                self.campaign.options = options;
                if let Err(error) = self.campaign.start_sandbox(
                    crate::sandbox::Sandbox::Wrath { mission, music },
                    &self.assets,
                ) {
                    self.campaign.options = previous;
                    return Err(error);
                }
                self.finish_recording();
                self.tenchu2.open = false;
                self.reload_game()
            }
        }
    }
}
