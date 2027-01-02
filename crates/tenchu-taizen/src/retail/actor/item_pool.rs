use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn runAlternateItems(&self, task: i32) {
        let pool: i32 = task;
        let mut item: i32 = self.i32(pool + field::ItemPool_tail);
        'cycle1: while item != 0 {
            if self.i32(item + field::Task_alternate) != 0 {
                self.dispatch(self.i32(item + field::Task_alternate), &[item as i32]);
            }
            item = self.i32(item + field::Task_prev);
        }
    }
    pub(crate) fn runItems(&self, task: i32) -> i32 {
        let mut item: i32 = 0;
        let mut i: u32 = 0;
        let pool: i32 = task;
        if ((self.u32(data::missionRules) & 4) != 0) && ((self.u32(data::controlMask) & 64) != 0) {
            return 0;
        }
        i = 0;
        'cycle1: while i < 8 {
            if (self.i16((pool + field::ItemPool_cooldown) + (i as i32) * 2) as i32) > 0 {
                {
                    let place = (pool + field::ItemPool_cooldown) + (i as i32) * 2;
                    self.put_i16(place, self.i16(place).wrapping_sub(1));
                };
            }
            i = i.wrapping_add(1);
        }
        if (self.i16(pool + field::ItemPool_timer) as i32) > 0 {
            self.put_i16(
                pool + field::ItemPool_timer,
                self.i16(pool + field::ItemPool_timer).wrapping_sub(1),
            );
        }
        if (self.i16(data::roster + field::ActorRoster_soundMode) as i32) != 4 {
            {
                let place = self.i32(data::itemPool) + field::ItemPool_sound;
                self.put_u16(place, ((self.u16(place) as i32) & 0x7fff) as u16);
            };
        }
        self.put_u8(
            pool + field::ItemPool_frame,
            self.u8(pool + field::ItemPool_frame).wrapping_add(1),
        );
        self.put_u8(
            pool + field::ItemPool_hitPhase,
            self.u8(pool + field::ItemPool_frame),
        );
        self.put_u8(pool + field::ItemPool_checkedGround, 0);
        item = self.i32(pool + field::ItemPool_tail);
        'cycle2: while item != 0 {
            self.dispatch(self.i32(item + field::Task_update), &[item as i32]);
            item = self.i32(item + field::Task_prev);
        }
        let mut choice3 = self.u16(pool + field::ItemPool_step) as i32;
        'cases3: loop {
            match choice3 {
                0 => {
                    if (self.i8(data::itemDelay) as i32) > 0 {
                        self.put_i8(data::itemDelay, self.i8(data::itemDelay).wrapping_sub(1));
                    }
                    if !(self.i8(data::stopMapTraps) != 0) {
                        break 'cases3;
                    }
                    self.put_u16(
                        pool + field::ItemPool_step,
                        self.u16(pool + field::ItemPool_step).wrapping_add(1),
                    );
                    choice3 = 1;
                    continue 'cases3;
                }
                1 => {
                    if (self.i16(pool + field::ItemPool_count) as i32) == 0 {
                        self.endTask(task);
                        self.put_i32(data::itemPool, 0);
                        return 1;
                    }
                    break 'cases3;
                }
                _ => {}
            }
            break;
        }
        0
    }
    pub(crate) fn updateItems(&self, task: i32) {
        self.runItems(task);
    }
    pub(crate) fn cleanupItems(&self, task: i32) -> i32 {
        self.put_i8(data::stopMapTraps, 1);
        self.runItems(task)
    }
    pub(crate) fn stopItems(&self) {
        self.put_i8(data::stopMapTraps, 1);
    }
    pub(crate) fn startItems(&self) -> i32 {
        let mut i: i32 = 0;
        let mut object: i32 = 0;
        self.put_i32(
            data::itemPool,
            self.createTask(
                data::updateItems,
                10000,
                0x180a0,
                0,
                17,
                data::itemPoolName,
                data::cleanupItems,
                data::cleanupItems,
                0,
            ),
        );
        self.put_i8(data::stopMapTraps, 0);
        self.put_i8(data::itemDelay, 0);
        if self.i32(data::itemPool) != 0 {
            self.put_i32(self.i32(data::itemPool) + field::ItemPool_tail, 0);
            self.put_i32(self.i32(data::itemPool) + field::ItemPool_head, 0);
            self.put_i32(
                self.i32(data::itemPool) + field::ItemPool_available,
                self.i32(data::itemPool) + field::ItemPool_items,
            );
            self.put_i16(self.i32(data::itemPool) + field::ItemPool_count, 0);
            self.put_u16(self.i32(data::itemPool) + field::ItemPool_step, 0);
            self.put_u8(self.i32(data::itemPool) + field::ItemPool_frame, 0);
            self.put_u8(self.i32(data::itemPool) + field::ItemPool_hitPhase, 0);
            self.put_i16(self.i32(data::itemPool) + field::ItemPool_reserved4E, 0);
            i = 0;
            'cycle1: while i < 8 {
                self.put_i16(
                    (self.i32(data::itemPool) + field::ItemPool_cooldown) + i * 2,
                    0,
                );
                i = i.wrapping_add(1);
            }
            self.put_i16(self.i32(data::itemPool) + field::ItemPool_colorIndex, 0);
            self.put_i32(
                (self.i32(data::itemPool) + field::ItemPool_task) + field::Task_alternate,
                data::runAlternateItems,
            );
            self.put_i32(self.i32(data::itemPool) + field::ItemPool_source, 0);
            self.put_i16(self.i32(data::itemPool) + field::ItemPool_timer, 0);
            self.put_u16(self.i32(data::itemPool) + field::ItemPool_sound, 0);
            self.put_u8(self.i32(data::itemPool) + field::ItemPool_activeEffects, 0);
            self.put_i16(self.i32(data::itemPool) + field::ItemPool_active10085, 0);
            i = 0;
            'cycle2: while i <= (128 - 1) {
                object = (self.i32(data::itemPool) + field::ItemPool_items) + i * 768;
                self.put_i32(
                    ((object + field::HeldObject_hit) + field::Hitbox_task) + field::Task_next,
                    if i == (128 - 1) {
                        0
                    } else {
                        ((self.i32(data::itemPool) + field::ItemPool_items) + i * 768) + 768
                    },
                );
                i = i.wrapping_add(1);
            }
            i = 0;
            'cycle3: while i < 8 {
                self.put_i32(
                    (self.i32(data::itemPool) + field::ItemPool_tracked) + i * 4,
                    0,
                );
                i = i.wrapping_add(1);
            }
            self.allocateItem(data::updateItemController, data::updateItemController, 1);
            self.startItemLoopSound(58, 0);
            self.startItemLoopSound(66, 1);
            self.startItemLoopSound(68, 2);
            self.startItemLoopSound(69, 3);
            self.startItemLoopSound(55, 4);
        }
        self.i32(data::itemPool)
    }
    pub(crate) fn releaseItem(&self, item: i32) {
        let pool: i32 = self.i32(data::itemPool);
        if item != 0 {
            if self.i32(((item + field::HeldObject_hit) + field::Hitbox_task) + field::Task_prev)
                != 0
            {
                self.put_i32(
                    self.i32(
                        ((item + field::HeldObject_hit) + field::Hitbox_task) + field::Task_prev,
                    ) + field::Task_next,
                    self.i32(
                        ((item + field::HeldObject_hit) + field::Hitbox_task) + field::Task_next,
                    ),
                );
            } else {
                self.put_i32(
                    pool + field::ItemPool_head,
                    self.i32(
                        ((item + field::HeldObject_hit) + field::Hitbox_task) + field::Task_next,
                    ),
                );
            }
            if self.i32(((item + field::HeldObject_hit) + field::Hitbox_task) + field::Task_next)
                != 0
            {
                self.put_i32(
                    self.i32(
                        ((item + field::HeldObject_hit) + field::Hitbox_task) + field::Task_next,
                    ) + field::Task_prev,
                    self.i32(
                        ((item + field::HeldObject_hit) + field::Hitbox_task) + field::Task_prev,
                    ),
                );
            } else {
                self.put_i32(
                    pool + field::ItemPool_tail,
                    self.i32(
                        ((item + field::HeldObject_hit) + field::Hitbox_task) + field::Task_prev,
                    ),
                );
            }
            self.put_i32(
                ((item + field::HeldObject_hit) + field::Hitbox_task) + field::Task_next,
                self.i32(pool + field::ItemPool_available),
            );
            self.put_i32(pool + field::ItemPool_available, item);
            self.put_i16(
                pool + field::ItemPool_count,
                self.i16(pool + field::ItemPool_count).wrapping_sub(1),
            );
        }
    }
    pub(crate) fn playItemSound(&self, actor: i32, sound: i16, channel: i16, duration: i16) -> i32 {
        if (self.i32(data::itemPool) != 0)
            && !(self
                .i16((self.i32(data::itemPool) + field::ItemPool_cooldown) + (channel as i32) * 2)
                != 0)
        {
            self.playSoundAtActor((sound as u16) as u32, actor);
            self.put_i16(
                (self.i32(data::itemPool) + field::ItemPool_cooldown) + (channel as i32) * 2,
                (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                    (((duration as i32) / 2) * 50) / 60
                } else {
                    (duration as i32) / 2
                }) as i16,
            );
            return 1;
        }
        0
    }
    pub(crate) fn nextItemHitPhase(&self, object: i32) -> i32 {
        let phase: u8 = (({
            let place = self.i32(data::itemPool) + field::ItemPool_hitPhase;
            let prior_value = self.u8(place);
            let changed = self.put_u8(place, prior_value.wrapping_add(1));
            changed
        } as i32)
            & 3) as u8;
        if phase != 0 {
            self.put_i32(
                ((object + field::HeldObject_hit) + 80) + field::Hitbox_mode,
                0,
            );
            self.clearHitVolume(object + field::HeldObject_hit, 0);
        }
        phase as i32
    }
    pub(crate) fn startItemTimer(&self, frames: i16, source: i32) {
        if self.i32(data::itemPool) != 0 {
            self.put_i16(self.i32(data::itemPool) + field::ItemPool_timer, frames);
            self.put_i32(self.i32(data::itemPool) + field::ItemPool_source, source);
        }
    }
    pub(crate) fn itemTimer(&self) -> i32 {
        let mut timer: i32 = 0;
        if self.i32(data::itemPool) != 0 {
            timer = self.i16(self.i32(data::itemPool) + field::ItemPool_timer) as i32;
        }
        timer
    }
    pub(crate) fn itemSoundStarted(&self) -> i32 {
        let mut started: i32 = 0;
        if self.i32(data::itemPool) != 0 {
            started = (self.u16(self.i32(data::itemPool) + field::ItemPool_sound) as i32) & 0x8000;
        }
        started
    }
    pub(crate) fn playRandomItemSound(&self, actor: i32, group: i16) -> i32 {
        let locals = self.locals(32);
        let sounds = locals.at(0);
        let durations = locals.at(16);
        let mut channel: i16 = 0;
        self.memset(sounds, 0, 8);
        self.put_i16(sounds + 0, 70);
        self.put_i16(sounds + 2, 71);
        self.put_i16(sounds + 4, 72);
        self.put_i16(sounds + 6, 72);
        self.memset(durations, 0, 8);
        self.put_i16(durations + 0, 40);
        self.put_i16(durations + 2, 60);
        self.put_i16(durations + 4, 100);
        self.put_i16(durations + 6, 100);
        if self.i32(data::itemPool) != 0 {
            channel = (if (group as i32) == 0 { 4 } else { 5 }) as i16;
            if !(self
                .i16((self.i32(data::itemPool) + field::ItemPool_cooldown) + (channel as i32) * 2)
                != 0)
            {
                self.put_u16(
                    self.i32(data::itemPool) + field::ItemPool_sound,
                    self.randomBelow(3) as u16,
                );
                self.playItemSound(
                    actor,
                    self.i16(
                        sounds
                            + (self.u16(self.i32(data::itemPool) + field::ItemPool_sound) as i32)
                                * 2,
                    ),
                    channel,
                    self.i16(
                        durations
                            + (self.u16(self.i32(data::itemPool) + field::ItemPool_sound) as i32)
                                * 2,
                    ),
                );
                {
                    let place = self.i32(data::itemPool) + field::ItemPool_sound;
                    self.put_u16(place, ((self.u16(place) as i32) | 0x8000) as u16);
                };
                return 1;
            }
        }
        0
    }
    pub(crate) fn trackItem(&self, item: i32) -> i32 {
        let mut i: i32 = 0;
        let mut shortest: i16 = 481;
        let mut slot: i32 = 0;
        if self.i32(data::itemPool) != 0 {
            i = 0;
            'cycle1: while i < 8 {
                if !(self.i32((self.i32(data::itemPool) + field::ItemPool_tracked) + i * 4) != 0) {
                    self.put_i32(
                        (self.i32(data::itemPool) + field::ItemPool_tracked) + i * 4,
                        item,
                    );
                    return 1;
                }
                if (self.i16(
                    self.i32((self.i32(data::itemPool) + field::ItemPool_tracked) + i * 4)
                        + field::HeldObject_timer,
                ) as i32)
                    < (shortest as i32)
                {
                    shortest = self.i16(
                        self.i32((self.i32(data::itemPool) + field::ItemPool_tracked) + i * 4)
                            + field::HeldObject_timer,
                    );
                    slot = i;
                }
                i = i.wrapping_add(1);
            }
            self.put_i32(
                (self.i32(data::itemPool) + field::ItemPool_tracked) + slot * 4,
                item,
            );
            return 1;
        }
        0
    }
    pub(crate) fn untrackItem(&self, item: i32) {
        let mut i: i32 = 0;
        if self.i32(data::itemPool) != 0 {
            i = 0;
            'cycle1: while i < 8 {
                if self.i32((self.i32(data::itemPool) + field::ItemPool_tracked) + i * 4) == item {
                    self.put_i32(
                        (self.i32(data::itemPool) + field::ItemPool_tracked) + i * 4,
                        0,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
    }
    pub(crate) fn itemReady(&self, item: i32) -> i32 {
        1
    }
    pub(crate) fn itemPending(&self, item: i32) -> i32 {
        0
    }
    pub(crate) fn nearestTrackedItem(&self, out: i32, actor: i32) -> i32 {
        let mut distance: f32 = 0.0f32;
        let mut object: i32 = 0;
        let mut i: i32 = 0;
        let mut found: i32 = 0;
        let mut nearest: f32 = 90000.0f32;
        if self.i32(data::itemPool) != 0 {
            i = 0;
            'cycle1: while i < 8 {
                object = self.i32((self.i32(data::itemPool) + field::ItemPool_tracked) + i * 4);
                if object != 0 {
                    distance = self.distanceSquaredXYZ(
                        (actor + 80) + field::Actor_collisionCenter,
                        ((object + field::HeldObject_hit) + 80) + field::Hitbox_position,
                    );
                    if distance < nearest {
                        self.storeVector(
                            out,
                            ((object + field::HeldObject_hit) + 80) + field::Hitbox_position,
                        );
                        nearest = distance;
                        found = 1;
                    }
                }
                i = i.wrapping_add(1);
            }
        }
        found
    }
    pub(crate) fn initStageObjects(&self) {
        self.readStageItems();
        self.put_i32(data::activeStageItems, data::stageItems);
    }
    pub(crate) fn updateItemController(&self, task: i32) {
        let mut list: i32 = 0;
        let mut entry: i32 = 0;
        let mut id: i32 = 0;
        let mut item: i32 = 0;
        let mut quantity: i32 = 0;
        let controller: i32 = task;
        let mut choice1 = self.i16(controller + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    if !(self.i32(data::primaryPlayer) != 0) {
                        break 'cases1;
                    }
                    self.put_i16(controller + field::HeldObject_stageIndex, 0);
                    self.put_i16(
                        controller + field::HeldObject_step,
                        self.i16(controller + field::HeldObject_step)
                            .wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if self.i32(data::activeStageItems) != 0 {
                        list = self.i32(data::activeStageItems);
                        entry =
                            self.i32(self.i32(data::activeStageItems) + field::StageItemList_items);
                        if (self.i16(controller + field::HeldObject_stageIndex) as i32)
                            < (self.i16(list + field::StageItemList_count) as i32)
                        {
                            entry = entry
                                + (self.i16(controller + field::HeldObject_stageIndex) as i32) * 20;
                            id = self.i16(entry + field::StageItem_id) as i32;
                            item = self.i16(entry + field::StageItem_item) as i32;
                            if (id == 0x2774) && (item == 0x2774) {
                                item = self.i16(
                                    (list + field::StageItemList_choices) + self.randomBelow(4) * 2,
                                ) as i32;
                            }
                            if (self.i8(entry + field::StageItem_minimum) as i32)
                                >= (self.i8(entry + field::StageItem_maximum) as i32)
                            {
                                quantity = self.i8(entry + field::StageItem_minimum) as i32;
                            } else if (self.i8(entry + field::StageItem_maximum) as i32)
                                == (self.i8(entry + field::StageItem_minimum) as i32)
                            {
                                quantity = self.i8(entry + field::StageItem_minimum) as i32;
                            } else {
                                quantity = (self.i8(entry + field::StageItem_minimum) as i32)
                                    + self.randomBelow(
                                        (self.i8(entry + field::StageItem_maximum) as i32)
                                            - (self.i8(entry + field::StageItem_minimum) as i32),
                                    )
                            }
                            if (id == 0x2774) && (item == -1) {
                                id = -1;
                            }
                            if id != -1 {
                                self.createStageItem(
                                    id,
                                    self.f32(entry + field::StageItem_x),
                                    self.f32(entry + field::StageItem_y),
                                    self.f32(entry + field::StageItem_z),
                                    item,
                                    quantity,
                                    13,
                                    self.i16(entry + field::StageItem_direction) as i32,
                                );
                            }
                            self.put_i16(
                                controller + field::HeldObject_stageIndex,
                                self.i16(controller + field::HeldObject_stageIndex)
                                    .wrapping_add(1),
                            );
                            break 'cases1;
                        }
                    }
                    self.put_i16(
                        controller + field::HeldObject_step,
                        self.i16(controller + field::HeldObject_step)
                            .wrapping_add(1),
                    );
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    self.freeStageItems();
                    self.releaseItem(controller);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn freeStageItems(&self) -> i32 {
        if self.i32(data::activeStageItems) != 0 {
            if self.i32(data::stageItems + field::StageItemList_items) != 0 {
                self.gameFree(self.i32(data::stageItems + field::StageItemList_items));
                self.put_i32(data::stageItems + field::StageItemList_items, 0);
            }
            self.put_i32(data::activeStageItems, 0);
        }
        1
    }
    pub(crate) fn cleanupItem(&self, task: i32) {
        let mut parent: i32 = 0;
        let item: i32 = task;
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    {
                        let place = item + field::HeldObject_flags;
                        self.put_u32(place, self.u32(place) | 0x200008);
                    };
                    self.put_i32(
                        ((item + field::HeldObject_hit) + field::Hitbox_task)
                            + field::Task_alternate,
                        0,
                    );
                    let mut choice2 =
                        self.i16((item + field::HeldObject_hit) + field::Hitbox_id) as i32;
                    'cases2: loop {
                        match choice2 {
                            0x2719 => {
                                self.disableNearbyItem(item);
                                break 'cases2;
                            }
                            0x2714 => {
                                parent = self.i32(item + field::HeldObject_parent);
                                if parent != 0 {
                                    self.put_i32(
                                        ((parent + field::HeldObject_volley)
                                            + field::HeldObject_shots)
                                            + (self.i16(item + field::HeldObject_shotIndex) as i32)
                                                * 4,
                                        0,
                                    );
                                }
                                break 'cases2;
                            }
                            0x2765 => {
                                if (self.i16(self.i32(data::itemPool) + field::ItemPool_active10085)
                                    as i32)
                                    > 0
                                {
                                    {
                                        let place =
                                            self.i32(data::itemPool) + field::ItemPool_active10085;
                                        self.put_i16(place, self.i16(place).wrapping_sub(1));
                                    };
                                }
                                self.disableItemHit(item);
                                break 'cases2;
                            }
                            0x2769 => {
                                {
                                    let place =
                                        self.i32(data::itemPool) + field::ItemPool_activeEffects;
                                    self.put_u8(place, ((self.u8(place) as i32) & !4) as u8);
                                };
                                self.disableItemHit(item);
                                break 'cases2;
                            }
                            0x2736 => {
                                {
                                    let place = item + field::HeldObject_flags;
                                    self.put_u32(place, self.u32(place) | 0x10000);
                                };
                                self.disableItemHit(item);
                                break 'cases2;
                            }
                            0x271c => {
                                {
                                    let place =
                                        self.i32(data::itemPool) + field::ItemPool_activeEffects;
                                    self.put_u8(place, ((self.u8(place) as i32) & !1) as u8);
                                };
                                choice2 = 999;
                                continue 'cases2;
                            }
                            _ => {
                                self.disableItemHit(item);
                                break 'cases2;
                            }
                        }
                        break;
                    }
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    break 'cases1;
                }
                1 => {
                    if !((self.u32(item + field::HeldObject_flags) & 2) != 0) {
                        self.releaseItemModel(item + field::HeldObject_model);
                    }
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    self.put_i16(item + field::HeldObject_step, 3);
                    choice1 = 3;
                    continue 'cases1;
                }
                3 => {
                    self.releaseItem(item);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn setupItem(&self, task: i32) {
        let mut weapon: i32 = 0;
        let mut start: i32 = 0;
        let item: i32 = task;
        let owner: i32 = self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner);
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    match self.i16((item + field::HeldObject_hit) + field::Hitbox_id) as i32 {
                        0x2760 | 0x2764 | 0x2765 | 0x274d | 0x2766 | 0x2767 | 0x276c | 0x276d
                        | 0x276e | 0x276f | 0x2772 | 0x2781 => {
                            weapon = data::weaponModels
                                + self.i32(
                                    (data::itemTypes
                                        + ((self
                                            .i16((item + field::HeldObject_hit) + field::Hitbox_id)
                                            as i32)
                                            - 10000)
                                            * 12)
                                        + field::ItemType_resource,
                                ) * 48;
                            if !(self.initItemModel(
                                item + field::HeldObject_model,
                                69,
                                self.i32(weapon + field::WeaponModel_resource),
                            ) != 0)
                            {
                                return;
                            }
                        }
                        _ => {
                            if !(self.initItemModel(
                                item + field::HeldObject_model,
                                70,
                                self.i32(
                                    (data::itemTypes
                                        + ((self
                                            .i16((item + field::HeldObject_hit) + field::Hitbox_id)
                                            as i32)
                                            - 10000)
                                            * 12)
                                        + field::ItemType_resource,
                                ) - 10000,
                            ) != 0)
                            {
                                return;
                            }
                        }
                    }
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.put_i32(
                        ((item + field::HeldObject_hit) + field::Hitbox_task) + field::Task_update,
                        data::updateItem,
                    );
                    self.put_i32(
                        ((item + field::HeldObject_hit) + field::Hitbox_task)
                            + field::Task_alternate,
                        data::drawItemAlternate,
                    );
                    self.put_i32(item + field::HeldObject_visibilityCell, 0);
                    self.put_i8(item + field::HeldObject_lineMode, 0);
                    self.put_f32(item + field::HeldObject_speed, 0.0f32);
                    self.put_f32(item + field::HeldObject_spinSpeed, 0.0f32);
                    self.put_i16(item + field::HeldObject_volleySerial, 0);
                    self.put_i16(item + field::HeldObject_timer, 0);
                    self.put_f32(
                        item + field::HeldObject_distance,
                        self.put_f32(
                            item + field::HeldObject_lineSideAccel,
                            self.put_f32(item + field::HeldObject_modelYaw, 0.0f32),
                        ),
                    );
                    self.put_f32(
                        item + field::HeldObject_lineVerticalSpeed,
                        self.put_f32(
                            item + field::HeldObject_lineVerticalAccel,
                            self.put_f32(item + field::HeldObject_bounceSpeed, 0.0f32),
                        ),
                    );
                    self.put_f32(
                        item + field::HeldObject_drag,
                        self.put_f32(item + field::HeldObject_startDistance, 0.0f32),
                    );
                    self.put_i32(item + field::HeldObject_drawLine, 0);
                    self.put_i16(item + field::HeldObject_evenShot, 0);
                    self.put_i16(item + field::HeldObject_bounces, 0);
                    self.put_i16(item + field::HeldObject_groundTimer, 0);
                    self.put_i32(item + field::HeldObject_afterUpdate, data::noItemUpdate);
                    self.put_i32(item + field::HeldObject_attachedTo, 0);
                    self.put_i32(item + field::HeldObject_reserved2F4, 0);
                    self.put_i32(item + field::HeldObject_reserved2F8, 0);
                    self.put_f32(item + field::HeldObject_scale, 1.0f32);
                    self.defaultVector((item + 592) + field::HeldObject_direction);
                    self.defaultVector(item + field::HeldObject_contactNormal);
                    self.defaultVector(item + field::HeldObject_velocity);
                    let mut choice3 = self.i8(item + field::HeldObject_mode) as i32;
                    'cases3: loop {
                        match choice3 {
                            11 | 15 => {
                                self.put_u32(item + field::HeldObject_flags, 0);
                                self.put_f32(item + field::HeldObject_turnPerFrame, 0.0f32);
                                self.setItemAction(
                                    item,
                                    self.i32(
                                        self.i32(
                                            (data::itemTypes
                                                + ((self.i16(
                                                    (item + field::HeldObject_hit)
                                                        + field::Hitbox_id,
                                                )
                                                    as i32)
                                                    - 10000)
                                                    * 12)
                                                + field::ItemType_actions,
                                        ) + 4,
                                    ),
                                );
                                self.setItemRotation(
                                    item + field::HeldObject_model,
                                    (item + field::HeldObject_hit) + field::Hitbox_rotation,
                                    item,
                                );
                                self.setItemPosition(
                                    item + field::HeldObject_model,
                                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                                    item,
                                );
                                break 'cases3;
                            }
                            3 => {
                                self.put_u32(item + field::HeldObject_flags, 0);
                                self.put_f32(item + field::HeldObject_turnPerFrame, 0.0f32);
                                self.setItemAction(
                                    item,
                                    self.i32(
                                        self.i32(
                                            (data::itemTypes
                                                + ((self.i16(
                                                    (item + field::HeldObject_hit)
                                                        + field::Hitbox_id,
                                                )
                                                    as i32)
                                                    - 10000)
                                                    * 12)
                                                + field::ItemType_actions,
                                        ) + 4,
                                    ),
                                );
                                self.setItemPosition(
                                    item + field::HeldObject_model,
                                    self.i32(owner + field::Actor_view) + field::ActorView_eye,
                                    item,
                                );
                                break 'cases3;
                            }
                            19 | 13 => {
                                self.enableItemHit(item);
                                self.initPickupVolume(item);
                                choice3 = 14;
                                continue 'cases3;
                            }
                            14 => {
                                self.put_f32(item + field::HeldObject_turnPerFrame, 0.0f32);
                                self.put_i32(
                                    item + field::HeldObject_update,
                                    data::updateStageItem,
                                );
                                self.setItemPosition(
                                    item + field::HeldObject_model,
                                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                                    item,
                                );
                                break 'cases3;
                            }
                            7 => {
                                self.put_f32(item + field::HeldObject_dropYaw, 0.0f32);
                                choice3 = 5;
                                continue 'cases3;
                            }
                            5 => {
                                self.put_u32(item + field::HeldObject_flags, 0);
                                self.setItemAction(
                                    item,
                                    self.i32(
                                        self.i32(
                                            (data::itemTypes
                                                + ((self.i16(
                                                    (item + field::HeldObject_hit)
                                                        + field::Hitbox_id,
                                                )
                                                    as i32)
                                                    - 10000)
                                                    * 12)
                                                + field::ItemType_actions,
                                        ) + 16,
                                    ),
                                );
                                self.jointPosition(
                                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                                    owner + field::Actor_model,
                                    self.i16(item + field::HeldObject_joint) as i32,
                                );
                                self.setItemPosition(
                                    item + field::HeldObject_model,
                                    ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                                    item,
                                );
                                self.put_f32(
                                    item + field::HeldObject_dropYaw,
                                    self.addYaw(
                                        self.f32(
                                            (owner + field::Actor_collisionRotation)
                                                + field::Vec4_y,
                                        ),
                                        self.f32(item + field::HeldObject_dropYaw)
                                            + 3.1415927410125732f32,
                                    ),
                                );
                                break 'cases3;
                            }
                            _ => {
                                self.put_u32(item + field::HeldObject_flags, 0);
                                self.put_f32(item + field::HeldObject_turnPerFrame, 0.0f32);
                                self.setItemAction(
                                    item,
                                    self.i32(
                                        self.i32(
                                            (data::itemTypes
                                                + ((self.i16(
                                                    (item + field::HeldObject_hit)
                                                        + field::Hitbox_id,
                                                )
                                                    as i32)
                                                    - 10000)
                                                    * 12)
                                                + field::ItemType_actions,
                                        ) + 0,
                                    ),
                                );
                                break 'cases3;
                            }
                        }
                        break;
                    }
                    match self.i16((item + field::HeldObject_hit) + field::Hitbox_id) as i32 {
                        0x2718 => {
                            self.advanceItemColor();
                            self.setItemColor(item + field::HeldObject_model);
                        }
                        0x272f => {
                            self.createHeldObject(item, 0x272e, 0, 7, 0);
                        }
                        0x2765 => {
                            if ({
                                let place = self.i32(data::itemPool) + field::ItemPool_active10085;
                                let prior_value = self.i16(place);
                                let changed = self.put_i16(place, prior_value.wrapping_add(1));
                                changed
                            } as i32)
                                > 12
                            {
                                {
                                    let place =
                                        self.i32(data::itemPool) + field::ItemPool_activeEffects;
                                    self.put_u8(place, ((self.u8(place) as i32) | 2) as u8);
                                };
                            }
                        }
                        0x2760 | 0x2781 => {
                            {
                                let place = item + field::HeldObject_flags;
                                self.put_u32(place, self.u32(place) | 1);
                            };
                        }
                        0x2769 => {
                            {
                                let place =
                                    self.i32(data::itemPool) + field::ItemPool_activeEffects;
                                self.put_u8(place, ((self.u8(place) as i32) | 4) as u8);
                            };
                        }
                        0x2777 | 0x2782 => {
                            if (self.i8(item + field::HeldObject_mode) as i32) == 13 {
                                self.createEffect(74, 0, 0, item, 0);
                                self.registerMissionObject(
                                    item,
                                    self.i16((item + field::HeldObject_hit) + field::Hitbox_id)
                                        as i32,
                                    1,
                                );
                            }
                        }
                        _ => {}
                    }
                    start = item + field::HeldObject_startPosition;
                    self.storeVector(
                        start,
                        ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                    );
                    {
                        let place = item + field::HeldObject_flags;
                        self.put_u32(place, self.u32(place) & ((!0x20000) as u32));
                    };
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn noItemUpdate(&self, item: i32) {}
    pub(crate) fn initPickupVolume(&self, item: i32) {
        self.preparePickup(item);
    }
    pub(crate) fn setItemColor(&self, model: i32) {
        let index: i32 =
            (self.i16(self.i32(data::itemPool) + field::ItemPool_colorIndex) as i32) % 5;
        let color: i32 = model + field::ItemModel_color;
        self.storeVector(color, data::itemColors + index * 16);
    }
    pub(crate) fn advanceItemColor(&self) {
        if ({
            let place = self.i32(data::itemPool) + field::ItemPool_colorIndex;
            let prior_value = self.i16(place);
            let changed = self.put_i16(place, prior_value.wrapping_add(1));
            changed
        } as i32)
            >= 100
        {
            self.put_i16(self.i32(data::itemPool) + field::ItemPool_colorIndex, 0);
        }
    }
    pub(crate) fn checkItemGround(&self, item: i32) -> i32 {
        let locals = self.locals(32);
        let position = locals.at(0);
        let mut contact: i32 = 0;
        let probe = locals.at(16);
        self.defaultVector(position);
        if (((self.u32(item + field::HeldObject_flags) & 0x20000) != 0)
            && !(self.u8(self.i32(data::itemPool) + field::ItemPool_checkedGround) != 0))
            && (({
                let place = item + field::HeldObject_groundTimer;
                let prior_value = self.i16(place);
                let changed = self.put_i16(place, prior_value.wrapping_add(1));
                changed
            } as i32)
                > 20)
        {
            self.memset(probe, 0, 16);
            self.put_f32(probe + 0, 0.0f32);
            self.put_f32(probe + 4, 40.0f32);
            self.put_f32(probe + 8, 0.0f32);
            self.put_f32(probe + 12, 0.0f32);
            self.put_u8(self.i32(data::itemPool) + field::ItemPool_checkedGround, 1);
            self.put_i16(item + field::HeldObject_groundTimer, 0);
            contact = self.moveItem(
                item,
                probe,
                position,
                item + field::HeldObject_contactNormal,
                item + field::HeldObject_flags,
            );
            self.setItemRotation(
                item + field::HeldObject_model,
                (item + field::HeldObject_hit) + field::Hitbox_rotation,
                item,
            );
            self.setItemPosition(item + field::HeldObject_model, position, item);
            return if (contact & 2) != 0 { 1 } else { 2 };
        }
        0
    }
    pub(crate) fn fadeWeaponShot(&self, item: i32, attached: i32) {
        let mut choice1 = self.i16(item + field::HeldObject_step) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_i16(
                        item + field::HeldObject_timer,
                        (if attached != 0 {
                            ((if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                50
                            } else {
                                60
                            }) * 30)
                                / 2
                        } else {
                            5
                        }) as i16,
                    );
                    self.put_i16(
                        item + field::HeldObject_step,
                        self.i16(item + field::HeldObject_step).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    if ({
                        let place = item + field::HeldObject_timer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32)
                        < 0
                    {
                        self.put_i16(item + field::HeldObject_timer, 15);
                        self.put_i16(
                            item + field::HeldObject_step,
                            self.i16(item + field::HeldObject_step).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                2 => {
                    if ({
                        let place = item + field::HeldObject_timer;
                        let prior_value = self.i16(place);
                        let changed = self.put_i16(place, prior_value.wrapping_sub(1));
                        changed
                    } as i32)
                        < 0
                    {
                        self.markItemForRemoval(item);
                    } else {
                        {
                            let place = ((item + field::HeldObject_model) + field::ItemModel_color)
                                + field::Vec4_w;
                            self.put_f32(
                                place,
                                self.f32(place)
                                    * (if attached != 0 {
                                        0.800000011920929f32
                                    } else {
                                        0.5f32
                                    }),
                            );
                        };
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn ricochetItem10085(&self, item: i32) {
        self.fadeWeaponShot(item, 0);
        self.drawWeaponShot(item);
    }
    pub(crate) fn landItem10085(&self, item: i32) {
        self.disableItemHit(item);
        if !(self.i32((item + field::HeldObject_model) + field::ItemModel_parent) != 0) {
            self.fadeWeaponShot(item, 0);
            self.drawWeaponShot(item);
            return;
        }
        if ((self.u8(self.i32(data::itemPool) + field::ItemPool_activeEffects) as i32) & 2) != 0 {
            self.markItemForRemoval(item);
            {
                let place = self.i32(data::itemPool) + field::ItemPool_activeEffects;
                self.put_u8(place, ((self.u8(place) as i32) & !2) as u8);
            };
            return;
        }
        if self.i32(item + field::HeldObject_attachedTo) != 0 {
            if (self.u64(self.i32(item + field::HeldObject_attachedTo) + field::Actor_statusFlags)
                & 0x40801000000)
                != 0
            {
                self.markItemForRemoval(item);
                return;
            }
        } else {
            self.markItemForRemoval(item);
            return;
        }
        self.fadeWeaponShot(item, 1);
        self.drawItem(item);
    }
    pub(crate) fn allocateItem(&self, update: i32, alternate: i32, flags: u16) -> i32 {
        let mut pool: i32 = 0;
        let mut item: i32 = 0;
        let mut block_id = 19;
        'jump: loop {
            match block_id {
                0 => {
                    break;
                }
                1 => {
                    block_id = 12;
                    continue 'jump;
                    block_id = 0;
                    continue 'jump;
                }
                2 => {
                    item = self.i32(
                        ((item + field::HeldObject_hit) + field::Hitbox_task) + field::Task_prev,
                    );
                    block_id = 1;
                    continue 'jump;
                }
                3 => {
                    return 0;
                    block_id = 2;
                    continue 'jump;
                }
                4 => {
                    self.put_i32(
                        ((item + field::HeldObject_hit) + field::Hitbox_task) + field::Task_update,
                        update,
                    );
                    self.put_i32(
                        ((item + field::HeldObject_hit) + field::Hitbox_task)
                            + field::Task_alternate,
                        alternate,
                    );
                    self.put_i16(item + field::HeldObject_step, 0);
                    self.put_u32(item + field::HeldObject_flags, flags as u32);
                    self.put_i16(
                        pool + field::ItemPool_count,
                        self.i16(pool + field::ItemPool_count).wrapping_add(1),
                    );
                    return item;
                    block_id = 3;
                    continue 'jump;
                }
                5 => {
                    self.put_i32(
                        self.i32(
                            ((item + field::HeldObject_hit) + field::Hitbox_task)
                                + field::Task_next,
                        ) + field::Task_prev,
                        item,
                    );
                    block_id = 4;
                    continue 'jump;
                }
                6 => {
                    self.put_i32(pool + field::ItemPool_tail, item);
                    block_id = 4;
                    continue 'jump;
                }
                7 => {
                    block_id = if self.i32(
                        ((item + field::HeldObject_hit) + field::Hitbox_task) + field::Task_next,
                    ) != 0
                    {
                        5
                    } else {
                        6
                    };
                }
                8 => {
                    item = self.i32(pool + field::ItemPool_available);
                    self.put_i32(
                        pool + field::ItemPool_available,
                        if self.i32(
                            ((item + field::HeldObject_hit) + field::Hitbox_task)
                                + field::Task_next,
                        ) != 0
                        {
                            self.i32(
                                ((item + field::HeldObject_hit) + field::Hitbox_task)
                                    + field::Task_next,
                            )
                        } else {
                            0
                        },
                    );
                    self.put_i32(
                        ((item + field::HeldObject_hit) + field::Hitbox_task) + field::Task_prev,
                        0,
                    );
                    self.put_i32(
                        ((item + field::HeldObject_hit) + field::Hitbox_task) + field::Task_next,
                        self.i32(pool + field::ItemPool_head),
                    );
                    self.put_i32(pool + field::ItemPool_head, item);
                    block_id = 7;
                    continue 'jump;
                }
                9 => {
                    block_id = if self.i32(pool + field::ItemPool_available) != 0 {
                        8
                    } else {
                        3
                    };
                }
                10 => {
                    block_id = 9;
                    continue 'jump;
                }
                11 => {
                    block_id = 10;
                    continue 'jump;
                }
                12 => block_id = if item != 0 { 16 } else { 11 },
                13 => {
                    {
                        let place = item + field::HeldObject_flags;
                        self.put_u32(place, self.u32(place) | 8);
                    };
                    block_id = 11;
                    continue 'jump;
                    block_id = 12;
                    continue 'jump;
                }
                14 => {
                    block_id = 2;
                    continue 'jump;
                    block_id = 13;
                    continue 'jump;
                }
                15 => {
                    block_id = if ((self.u32(item + field::HeldObject_flags) & 1) != 0)
                        || ((self.u32(item + field::HeldObject_flags) & 40) != 0)
                    {
                        14
                    } else {
                        13
                    };
                }
                16 => {
                    block_id = 15;
                    continue 'jump;
                }
                17 => {
                    item = self.i32(pool + field::ItemPool_tail);
                    block_id = 12;
                    continue 'jump;
                }
                18 => {
                    block_id = if (self.i16(pool + field::ItemPool_count) as i32) >= (128 - 4) {
                        17
                    } else {
                        10
                    };
                }
                19 => {
                    pool = self.i32(data::itemPool);
                    block_id = 18;
                    continue 'jump;
                }
                _ => unreachable!(),
            }
        }
        0
    }
}
