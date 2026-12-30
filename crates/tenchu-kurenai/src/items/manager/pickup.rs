use super::{Character, Combat, Hit, Item, Manager, State, Update, Vec3};

impl Manager {
    pub(crate) fn reserved_pickup(&mut self, c: &Character, id: usize) -> Option<&mut Item> {
        self.item_mut(id).filter(|i| {
            i.owner == Some(c.id)
                && i.user_action == c.action
                && i.body.flags & 0x20 != 0
                && i.state != State::Kill
        })
    }

    // DropWeapon_Run can release the task before Player_GetItemSet.
    // DelItemTask leaves the weapon category and taker in that free slot
    // until GetItemTask allocates it again.
    pub(crate) fn retired_weapon(&self, owner: usize, id: usize) -> Option<i16> {
        self.free
            .iter()
            .find(|slot| {
                slot.id == id && slot.owner == Some(owner) && matches!(slot.code, 0x2765..=0x2767)
            })
            .map(|slot| slot.code)
    }
}

impl Item {
    pub(super) fn drop_set(&mut self, ctx: &mut Update) {
        self.body.flags |= 4;
        self.pickup_body(ctx.combat, true);
        if let Some(o) = ctx.combat.object_mut(Some(self.id)) {
            o.strike.hits[0] = Hit::None;
        }
    }

    pub(super) fn pickup_body(&mut self, combat: &mut Combat, enabled: bool) {
        if let Some(object) = combat.object_mut(Some(self.id)) {
            object.owner = self.owner;
            object.position = self.body.position;
            object.item_flags = self.body.flags;
            object.body = if enabled {
                Hit::Cylinder {
                    center: self.body.position,
                    offset: Vec3::Y * self.body.offset,
                    radius: self.body.radius,
                    height: -10.,
                }
            } else {
                Hit::None
            };
        }
    }

    pub(crate) fn reserve(&mut self, c: &Character) {
        if matches!(self.code, 0x2765..=0x2767) {
            if self.step > 1 {
                return;
            }
            self.step = 1;
        } else {
            self.step = 0;
            self.state = State::PickingUp;
        }
        self.owner = Some(c.id);
        self.user_action = c.action;
        self.body.flags |= 0x20;
    }

    pub(super) fn picking_up(&mut self, ctx: &mut Update) {
        if self.code == 0x2719 && self.user_action == 0x63 {
            let c = &ctx.owner.actor;
            if self.user_action != c.action || c.action_flags2 & 0x1000000 != 0 {
                self.body.flags &= !0x24;
                self.state = State::KickedRice;
                self.step = 0;
            }
            self.visible = true;
            return;
        }
        if self.step == 0 {
            self.pickup_body(ctx.combat, false);
            self.step = 1;
        }
        let c = &ctx.owner.actor;
        if self.user_action != c.action || c.action_flags2 & 0x1000000 != 0 {
            self.body.flags = (self.body.flags & !0x20) | 4;
            self.state = if self.scroll() {
                State::Expiring
            } else {
                State::Stationary
            };
            self.step = 0;
            self.pickup_body(ctx.combat, true);
        }
        self.visible = true;
    }

    pub(super) fn stationary(&mut self, ctx: &mut Update) {
        if self.state != State::DropStay {
            let next = if self.state == State::Stay && self.code == 0x2719 {
                State::Release
            } else {
                State::Falling
            };
            self.support_broke(ctx, next);
        }
        let enabled = self.hit_phase(ctx);
        self.pickup_body(ctx.combat, enabled);
        self.visible = true;
    }

    pub(super) fn expiring(&mut self, ctx: &mut Update) {
        if self.step == 0 {
            self.frames = self.frames.wrapping_sub(1);
            if self.frames < 0 && self.body.flags & 0x20 == 0 {
                self.remove(ctx.combat);
                self.step = 1;
            }
            self.stationary(ctx);
        } else if self.frames >= 40 {
            self.body.flags |= 8;
        } else {
            let interval = self.frames / 10 + 1;
            self.visible = self.frames % interval == 0;
            self.frames += 1;
        }
    }
}
