//! F6 uses the same hero and stack limits as mission rooms.
use super::{Action, FIRST_BAG, Hero, Launcher};
use crate::randomizer::Source;
use tenchu_kurenai::practice::{self, SUPPLIES};

impl Launcher {
    pub(super) fn bag_hero(&self, row: usize) -> Hero {
        if row == FIRST_BAG {
            self.request.hero
        } else {
            self.request.hero.other()
        }
    }

    pub(super) fn pack_action(&mut self, action: Action) {
        let Some(i) = self.supply else { return };
        let hero = self.bag_hero(self.row);
        let bag = &mut self.bags[hero as usize];
        match action {
            Action::Up | Action::Down => {
                let delta = if matches!(action, Action::Up) {
                    SUPPLIES.len() - 1
                } else {
                    1
                };
                let mut next = i;
                loop {
                    next = (next + delta) % SUPPLIES.len();
                    if practice::allows(hero, SUPPLIES[next]) {
                        break;
                    }
                }
                self.supply = Some(next);
                self.scroll = true;
            }
            Action::Left => bag.remove(SUPPLIES[i]),
            Action::Right => {
                let _ = bag.add(hero, SUPPLIES[i]);
            }
            Action::Back | Action::Confirm | Action::Start => {
                self.supply = None;
                self.scroll = true;
            }
            _ => (),
        }
    }

    pub(super) fn pack_ui(&mut self, ui: &mut egui::Ui) {
        let hero = self.bag_hero(self.row);
        let bag = &mut self.bags[hero as usize];
        let names = Source::Kurenai.item_names();
        ui.heading(format!("{hero:?} supplies · {}/7", bag.items().len()));
        ui.weak("Up to five types plus the grappling hook. Practice uses a temporary supply.");
        ui.horizontal(|ui| {
            if ui.button("Done").clicked() {
                self.supply = None;
                self.scroll = true;
            }
            if ui.button("Clear bag").clicked() {
                *bag = Default::default();
            }
        });
        ui.separator();
        ui.weak("Use Left and Right to adjust. Press Enter to return.");
        egui::Grid::new("kurenai-quick-bag")
            .min_row_height(28.)
            .show(ui, |ui| {
                for (i, id) in SUPPLIES.into_iter().enumerate() {
                    if !practice::allows(hero, id) {
                        continue;
                    }
                    let n = bag
                        .stacks()
                        .find_map(|(code, n)| (code == id).then_some(n))
                        .unwrap_or(0);
                    let label = ui.selectable_label(self.supply == Some(i), names[usize::from(id)]);
                    if self.scroll && self.supply == Some(i) {
                        label.scroll_to_me(None);
                    }
                    if label.clicked() {
                        self.supply = Some(i);
                    }
                    if ui.add_enabled(n > 0, egui::Button::new("−")).clicked() {
                        self.supply = Some(i);
                        bag.remove(id);
                    }
                    ui.monospace(n.to_string());
                    if ui
                        .add_enabled(bag.can_add(hero, id), egui::Button::new("+"))
                        .clicked()
                    {
                        self.supply = Some(i);
                        bag.add(hero, id).unwrap();
                    }
                    ui.end_row();
                }
            });
        self.scroll = false;
    }
}
