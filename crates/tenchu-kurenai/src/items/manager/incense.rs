use super::{HitEvent, Item, Manager, State, Update, Vec3};

impl Manager {
    pub(super) fn update_incense(&mut self, id: usize, enter: bool) {
        if !enter {
            for slot in &mut self.incense {
                if *slot == Some(id) {
                    *slot = None;
                }
            }
            return;
        }
        let mut least = 481;
        let mut replace = 0;
        for (index, slot) in self.incense.iter().enumerate() {
            let Some(item) = slot.and_then(|n| self.item(n)) else {
                replace = index;
                break;
            };
            if item.frames < least {
                least = item.frames;
                replace = index;
            }
        }
        self.incense[replace] = Some(id);
    }

    pub fn nearest_incense(&self, origin: Vec3) -> Option<Vec3> {
        let mut closest = 90000.;
        let mut position = None;
        for &id in self.incense.iter().flatten() {
            let Some(item) = self.item(id) else {
                continue;
            };
            let p = item.body.position;
            let d = (origin - p).length_squared();
            if d < closest {
                closest = d;
                position = Some(p);
            }
        }
        position
    }
}

impl Item {
    pub(super) fn incense(&mut self, ctx: &mut Update) {
        match self.step {
            2 => {
                self.frames -= 1;
                if self.frames <= 0 {
                    ctx.events.push(HitEvent::Effect {
                        actor: self.id,
                        kind: 0x84,
                        position: self.body.position,
                        angles: Vec3::NEG_Y,
                    });
                    ctx.events.push(HitEvent::Sound(self.id, 0x4a));
                    ctx.incense_change = Some(true);
                    self.frames = 480;
                    self.step = 4;
                }
            }
            4 => {
                self.frames -= 1;
                if self.frames <= 0 {
                    ctx.incense_change = Some(false);
                    self.step = 5;
                }
            }
            5 => {
                self.blink();
                return;
            }
            _ => (),
        }
        // A broken support starts DangoMove, including poison rice registration.
        self.support_broke(ctx, State::Release);
        if self.hit_phase(ctx) {
            self.pickup_body(ctx.combat, true);
        }
        self.visible = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn incense_evicts_first_shortest_and_reuses_vacancy() {
        let mut m = Manager::default();
        for (i, frames) in [60, 20, 70, 20, 80, 60, 45, 40, 50].into_iter().enumerate() {
            m.items.push(Item {
                id: i,
                frames,
                ..Default::default()
            });
            m.update_incense(i, true);
        }
        assert_eq!(m.incense, [0, 8, 2, 3, 4, 5, 6, 7].map(Some));
        m.update_incense(4, false);
        m.update_incense(1, true);
        assert_eq!(m.incense, [0, 8, 2, 3, 1, 5, 6, 7].map(Some));
    }
}
