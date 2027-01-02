use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn randomDropYaw(&self) -> f32 {
        ((self.randomFraction() * 2.0f32) * 3.1415927410125732f32) - 3.1415927410125732f32
    }
    pub(crate) fn dropNextItem(&self, actor: i32) {
        let item: i32 = self.createHeldObject(
            actor,
            self.i16(actor + field::Actor_throwItem) as i32,
            5,
            1,
            self.i32(actor + field::Actor_action) as i16,
        );
        self.put_f32(
            item + field::HeldObject_dropYaw,
            self.put_f32(
                actor + field::Actor_dropYaw,
                self.wrapAngle(
                    self.f32(actor + field::Actor_dropYaw) + (40.0f32 * 0.01745329238474369f32),
                ),
            ),
        );
    }
    pub(crate) fn dropMissionItem(&self, actor: i32) -> i32 {
        self.put_i16(actor + field::Actor_throwItem, self.missionEventId() as i16);
        self.put_f32(actor + field::Actor_dropYaw, self.randomDropYaw());
        if self.isPlayer(actor) != 0 {
            if self.missionEventCount(
                self.i16(actor + field::Actor_slot) as i32,
                self.i16(actor + field::Actor_throwItem) as i32,
            ) != 0
            {
                self.decrementMissionEvent(
                    self.i16(actor + field::Actor_slot) as i32,
                    self.i16(actor + field::Actor_throwItem) as i32,
                );
                self.dropNextItem(actor);
                return 0;
            }
        } else if self.removeItem(
            self.i16(actor + field::Actor_throwItem) as i32,
            actor + field::Actor_inventory,
        ) != 0
        {
            self.dropNextItem(actor);
            return 0;
        }
        1
    }
    pub(crate) fn dropActorInventory(&self, actor: i32) -> i32 {
        let mut choice1 = self.i16(actor + field::Actor_dropStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    if self.isPlayer(actor) != 0 {
                        self.put_i16(actor + field::Actor_throwItem, self.missionEventId() as i16);
                        if self.missionEventCount(
                            self.i16(actor + field::Actor_slot) as i32,
                            self.i16(actor + field::Actor_throwItem) as i32,
                        ) != 0
                        {
                            self.decrementMissionEvent(
                                self.i16(actor + field::Actor_slot) as i32,
                                self.i16(actor + field::Actor_throwItem) as i32,
                            );
                            self.put_f32(actor + field::Actor_dropYaw, self.randomDropYaw());
                            self.dropNextItem(actor);
                            return 0;
                        }
                        return 1;
                    }
                    self.put_i16(actor + field::Actor_throwItem, 0x2711);
                    self.put_f32(actor + field::Actor_dropYaw, self.randomDropYaw());
                    self.put_i16(
                        actor + field::Actor_dropStep,
                        self.i16(actor + field::Actor_dropStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.put_i16(
                        actor + field::Actor_dropStep,
                        self.i16(actor + field::Actor_dropStep).wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    'cycle2: loop {
                        match self.i16(actor + field::Actor_throwItem) as i32 {
                            0x276b => {
                                if !(({
                                    let place = actor + field::Actor_throwItem;
                                    let prior_value = self.i16(place);
                                    let changed = self.put_i16(place, prior_value.wrapping_add(1));
                                    changed
                                } as i32)
                                    < 0x2788)
                                {
                                    break 'cycle2;
                                }
                                continue 'cycle2;
                            }
                            0x2742 | 0x274d => {
                                if (((self.u16(
                                    self.i32(actor + field::Actor_profile) + field::ActorProfile_id,
                                ) as i32)
                                    == 105)
                                    || ((self.u16(
                                        self.i32(actor + field::Actor_profile)
                                            + field::ActorProfile_id,
                                    ) as i32)
                                        == 107))
                                    || ((self.u16(
                                        self.i32(actor + field::Actor_profile)
                                            + field::ActorProfile_id,
                                    ) as i32)
                                        == 108)
                                {
                                    if !(({
                                        let place = actor + field::Actor_throwItem;
                                        let prior_value = self.i16(place);
                                        let changed =
                                            self.put_i16(place, prior_value.wrapping_add(1));
                                        changed
                                    } as i32)
                                        < 0x2788)
                                    {
                                        break 'cycle2;
                                    }
                                    continue 'cycle2;
                                }
                            }
                            _ => {}
                        }
                        if self.removeItem(
                            self.i16(actor + field::Actor_throwItem) as i32,
                            actor + field::Actor_inventory,
                        ) != 0
                        {
                            self.dropNextItem(actor);
                            return 0;
                        }
                        if !(({
                            let place = actor + field::Actor_throwItem;
                            let prior_value = self.i16(place);
                            let changed = self.put_i16(place, prior_value.wrapping_add(1));
                            changed
                        } as i32)
                            < 0x2788)
                        {
                            break 'cycle2;
                        }
                    }
                    self.put_i16(
                        actor + field::Actor_dropStep,
                        self.i16(actor + field::Actor_dropStep).wrapping_add(1),
                    );
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        1
    }
}
