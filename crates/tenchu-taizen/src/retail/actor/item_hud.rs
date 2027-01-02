use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn cleanupItemCursor(&self, task: i32) -> i32 {
        let cursor: i32 = task;
        self.finishItemCursor(task);
        if self.u32(self.i32(cursor + field::ItemCursor_children)) != 0 {
            return 0;
        }
        if (self.i16(cursor + field::ItemCursor_stopped) as i32) == 1 {
            1
        } else {
            0
        }
    }
    pub(crate) fn drawPausedItemCursor(&self, task: i32) {
        let cursor: i32 = task;
        if (((self.u16(data::stageState) as i32) != 13)
            && ((self.u16(data::stageState) as i32) != 14))
            && ((self.u16(data::stageState) as i32) != 17)
        {
            return;
        }
        if !(self.playerHudVisible() != 0) {
            return;
        }
        if !(self.isHudPlayer(self.i32(cursor + field::ItemCursor_player)) != 0) {
            return;
        }
        if (self.i8(self.i32(cursor + field::ItemCursor_inventory) + field::Inventory_selected)
            as i32)
            == -1
        {
            return;
        }
        self.bindTexture(11);
        self.setBlendMode(1);
        self.sceGuEnable(9);
        self.sceGuDrawArray(4, 0x80011e, 4, 0, cursor + field::ItemCursor_vertices);
    }
    pub(crate) fn initItemCursor(&self, task: i32) {
        let cursor: i32 = task;
        self.updateItemCursor(task);
        self.put_i32(
            (cursor + field::ItemCursor_task) + field::Task_alternate,
            data::drawPausedItemCursor,
        );
        self.put_i32(
            (cursor + field::ItemCursor_task) + field::Task_update,
            data::updateItemCursor,
        );
    }
    pub(crate) fn startItemCursor(&self, bar: i32) {
        let cursor: i32 = self.createTask(
            data::initItemCursor,
            0x61a8,
            176,
            1,
            17,
            data::itemCursorName,
            data::cleanupItemCursor,
            data::cleanupItemCursor,
            0,
        );
        if cursor != 0 {
            self.put_i16(cursor + field::ItemCursor_step, 0);
            self.put_i16(cursor + field::ItemCursor_stopped, 0);
            self.put_i32(
                cursor + field::ItemCursor_children,
                bar + field::ItemBar_children,
            );
            self.put_i32(
                cursor + field::ItemCursor_moving,
                bar + field::ItemBar_moving,
            );
            self.put_i32(
                cursor + field::ItemCursor_inventory,
                self.i32(bar + field::ItemBar_inventory),
            );
            self.put_i32(
                cursor + field::ItemCursor_player,
                self.i32(bar + field::ItemBar_player),
            );
            self.put_u32(bar + field::ItemBar_children, 1);
            self.put_i32(cursor + field::ItemCursor_x, 464);
            self.put_i32(cursor + field::ItemCursor_y, 242);
            self.put_u16(cursor + field::ItemCursor_origin, 464);
            self.put_f32(cursor + field::ItemCursor_angle, 0.0f32);
            self.put_u16(cursor + field::ItemCursor_pulse, 0);
            self.put_u16(cursor + field::ItemCursor_reserved56, 0);
        }
    }
    pub(crate) fn cleanupItemBar(&self, task: i32) -> i32 {
        let bar: i32 = task;
        if !(self.u32(bar + field::ItemBar_children) != 0) {
            self.finishItemBar(task);
            return ((self.i16(bar + field::ItemBar_stopped) as i32) == 1) as i32;
        }
        0
    }
    pub(crate) fn drawPausedItemBar(&self, task: i32) {
        let bar: i32 = task;
        if (((self.u16(data::stageState) as i32) != 13)
            && ((self.u16(data::stageState) as i32) != 14))
            && ((self.u16(data::stageState) as i32) != 17)
        {
            return;
        }
        if !(self.isHudPlayer(self.i32(bar + field::ItemBar_player)) != 0) {
            return;
        }
        if self.playerHudVisible() != 0 {
            self.put_i32(bar + field::ItemBar_paused, 1);
            if self.isHudPlayer(self.i32(bar + field::ItemBar_player)) != 0 {
                self.drawStaticMissionDisplay(
                    self.i32(bar + field::ItemBar_inventory) + field::Inventory_display,
                );
            }
            self.drawItemMessage(bar);
            self.drawItemIcons(bar);
            self.checkItemHudPlayer(bar);
        }
    }
    pub(crate) fn initItemBar(&self, task: i32) {
        let bar: i32 = task;
        self.updateItemBar(task);
        self.put_i32(
            (bar + field::ItemBar_task) + field::Task_alternate,
            data::drawPausedItemBar,
        );
        self.put_i32(
            (bar + field::ItemBar_task) + field::Task_update,
            data::updateItemBar,
        );
    }
    pub(crate) fn loadPlayerItems(&self, inventory: i32, items: i32) {
        let mut excluded: i32 = 0;
        let mut slot: i32 = 0;
        self.put_u8(inventory + field::Inventory_count, 0);
        'cycle1: while (self.u8(inventory + field::Inventory_count) as i32) < 6 {
            if !(self.i16(
                (items + field::SelectedItems_id)
                    + (self.u8(inventory + field::Inventory_count) as i32) * 2,
            ) != 0)
            {
                break 'cycle1;
            }
            if ((self.i16(
                (items + field::SelectedItems_id)
                    + (self.u8(inventory + field::Inventory_count) as i32) * 2,
            ) as i32)
                == 0x2732)
                || ((self.i16(
                    (items + field::SelectedItems_id)
                        + (self.u8(inventory + field::Inventory_count) as i32) * 2,
                ) as i32)
                    == 0x2733)
            {
                excluded = 1;
            } else {
                self.put_u8(
                    ((inventory + field::Inventory_items) + slot * 4) + field::ItemStack_quantity,
                    self.u8((items + field::SelectedItems_count)
                        + (self.u8(inventory + field::Inventory_count) as i32) * 1),
                );
                self.put_i16(
                    ((inventory + field::Inventory_items) + slot * 4) + field::ItemStack_id,
                    self.i16(
                        (items + field::SelectedItems_id)
                            + (self.u8(inventory + field::Inventory_count) as i32) * 2,
                    ),
                );
                self.put_u8(
                    ((inventory + field::Inventory_items) + slot * 4) + field::ItemStack_iconSize,
                    16,
                );
                slot = slot.wrapping_add(1);
            }
            self.put_u8(
                inventory + field::Inventory_count,
                self.u8(inventory + field::Inventory_count).wrapping_add(1),
            );
        }
        {
            let place = inventory + field::Inventory_count;
            self.put_u8(
                place,
                ((self.u8(place) as i32) - ((excluded as u8) as i32)) as u8,
            );
        };
        self.put_i8(inventory + field::Inventory_selected, 0);
        self.put_i8(inventory + field::Inventory_firstVisible, 0);
        self.put_i8(inventory + field::Inventory_cursorSlot, 0);
        self.put_u32(inventory + field::Inventory_pending, 0);
        self.put_i16(inventory + field::Inventory_messageTimer, 0);
        self.put_i16(inventory + field::Inventory_lastSelection, -1);
        self.put_i32(inventory + field::Inventory_checkUse, 0);
        self.put_i32(inventory + field::Inventory_upItem, 10000);
        self.put_i32(inventory + field::Inventory_downItem, 0x2711);
    }
    pub(crate) fn startPlayerItems(&self, actor: i32, items: i32) -> i32 {
        let mut bar: i32 = 0;
        if !(actor != 0) {
            return 0;
        }
        bar = self.createTask(
            data::initItemBar,
            0x61a9,
            112,
            1,
            17,
            data::itemBarName,
            data::cleanupItemBar,
            data::cleanupItemBar,
            0,
        );
        if !(bar != 0) {
            return 0;
        }
        self.put_i16(bar + field::ItemBar_step, 0);
        self.put_i16(bar + field::ItemBar_stopped, 0);
        self.put_u32(bar + field::ItemBar_children, 0);
        self.put_i16(bar + field::ItemBar_moving, 0);
        self.put_i32(bar + field::ItemBar_player, actor);
        self.put_i32(
            bar + field::ItemBar_inventory,
            actor + field::Actor_inventory,
        );
        self.put_u16(bar + field::ItemBar_x, 464);
        self.put_u16(bar + field::ItemBar_y, 242);
        self.put_u8(bar + field::ItemBar_repeatDelay, 0);
        self.put_i16(bar + field::ItemBar_removeItem, -1);
        self.startItemCursor(bar);
        self.resetMissionDisplay(
            self.i32(bar + field::ItemBar_inventory) + field::Inventory_display,
        );
        self.loadPlayerItems(actor + field::Actor_inventory, items);
        1
    }
    pub(crate) fn finishItemBar(&self, task: i32) {
        let bar: i32 = task;
        match self.i16(bar + field::ItemBar_stopped) as i32 {
            0 => {
                self.endTask(bar + field::ItemBar_task);
                self.put_i16(
                    bar + field::ItemBar_stopped,
                    self.i16(bar + field::ItemBar_stopped).wrapping_add(1),
                );
            }
            _ => {}
        }
    }
    pub(crate) fn finishItemCursor(&self, task: i32) {
        let cursor: i32 = task;
        match self.i16(cursor + field::ItemCursor_stopped) as i32 {
            0 => {
                self.endTask(cursor + field::ItemCursor_task);
                {
                    let place = self.i32(cursor + field::ItemCursor_children);
                    self.put_u32(place, self.u32(place) & ((!1) as u32));
                };
                self.put_i16(
                    cursor + field::ItemCursor_stopped,
                    self.i16(cursor + field::ItemCursor_stopped).wrapping_add(1),
                );
            }
            _ => {}
        }
    }
    pub(crate) fn itemSelectSound(&self, bar: i32) {
        if self.isLocalPlayer(self.i32(bar + field::ItemBar_player)) != 0 {
            self.playSound(27, 4095, 4095);
        }
    }
    pub(crate) fn itemButtons(&self, bar: i32, mut buttons: u32, analog: i32) -> u32 {
        if self.i32(
            (self.i32(bar + field::ItemBar_player) + field::Actor_bindings)
                + field::PlayerBindings_useDpad,
        ) != 0
        {
            buttons = buttons & ((!240) as u32);
            buttons = buttons | (self.u32(analog) & 240);
        }
        buttons
    }
    pub(crate) fn updateItemBar(&self, task: i32) {
        let mut i: i32 = 0;
        let mut id: i32 = 0;
        let mut count: i32 = 0;
        let bar: i32 = task;
        let mut direction: i32 = 0;
        let mut buttons: u32 = 0;
        if (self.u32(data::stageExitFlags) & 1) != 0 {
            self.put_i32(
                (bar + field::ItemBar_task) + field::Task_update,
                data::finishItemBar,
            );
            self.put_i32((bar + field::ItemBar_task) + field::Task_alternate, 0);
            return;
        }
        if (((self.u16(data::stageState) as i32) != 13)
            && ((self.u16(data::stageState) as i32) != 14))
            && ((self.u16(data::stageState) as i32) != 17)
        {
            return;
        }
        if self.i16(self.i32(bar + field::ItemBar_inventory) + field::Inventory_messageTimer) != 0 {
            {
                let place =
                    self.i32(bar + field::ItemBar_inventory) + field::Inventory_messageTimer;
                self.put_i16(place, self.i16(place).wrapping_sub(1));
            };
            self.drawItemMessage(bar);
        }
        if ((self.u64(self.i32(bar + field::ItemBar_player) + field::Actor_actionFlags)
            & 0x200000028280)
            != 0)
            || ((self.u32(data::controlMask)
                & ((1 as i32).wrapping_shl(
                    (self.i16(self.i32(bar + field::ItemBar_player) + field::Actor_slot) as i32)
                        as u32,
                ) as u32))
                != 0)
        {
            if self.playerHudVisible() != 0 {
                self.put_i32(bar + field::ItemBar_paused, 0);
                self.drawItemIcons(bar);
                self.checkItemHudPlayer(bar);
                if self.isHudPlayer(self.i32(bar + field::ItemBar_player)) != 0 {
                    self.drawStaticMissionDisplay(
                        self.i32(bar + field::ItemBar_inventory) + field::Inventory_display,
                    );
                }
            }
            return;
        }
        if !(self.u8(bar + field::ItemBar_repeatDelay) != 0)
            && (((self.i16(bar + field::ItemBar_moving) as i32) & 1) != 0)
        {
            self.put_u8(bar + field::ItemBar_repeatDelay, 15);
        } else if self.u8(bar + field::ItemBar_repeatDelay) != 0 {
            self.put_u8(
                bar + field::ItemBar_repeatDelay,
                self.u8(bar + field::ItemBar_repeatDelay).wrapping_sub(1),
            );
            if !(((self.i16(bar + field::ItemBar_moving) as i32) & 1) != 0) {
                buttons = self.u32(
                    self.i32(self.i32(bar + field::ItemBar_player) + field::Actor_controller)
                        + field::Controller_pressed,
                ) & 240;
                buttons = self.itemButtons(
                    bar,
                    buttons,
                    self.i32(self.i32(bar + field::ItemBar_player) + field::Actor_controller)
                        + field::Controller_analogPressed,
                );
                if buttons != 0 {
                    self.put_u8(bar + field::ItemBar_repeatDelay, 0);
                }
            }
        } else {
            buttons = self.u32(
                self.i32(self.i32(bar + field::ItemBar_player) + field::Actor_controller)
                    + field::Controller_held,
            ) & 240;
            buttons = self.itemButtons(
                bar,
                buttons,
                self.i32(self.i32(bar + field::ItemBar_player) + field::Actor_controller)
                    + field::Controller_analogHeld,
            );
        }
        if buttons == 32 {
            direction = 1;
        } else if buttons == 128 {
            direction = 2;
        } else if buttons == 64 {
            direction = 3;
            id = self.i32(self.i32(bar + field::ItemBar_inventory) + field::Inventory_downItem);
            i = 0;
            'cycle1: while i
                < (self.u8(self.i32(bar + field::ItemBar_inventory) + field::Inventory_count)
                    as i32)
            {
                if (self.i16(
                    ((self.i32(bar + field::ItemBar_inventory) + field::Inventory_items) + i * 4)
                        + field::ItemStack_id,
                ) as i32)
                    == id
                {
                    break 'cycle1;
                }
                i = i.wrapping_add(1);
            }
            if i != (self.u8(self.i32(bar + field::ItemBar_inventory) + field::Inventory_count)
                as i32)
            {
                self.itemSelectSound(bar);
                self.put_i8(
                    self.i32(bar + field::ItemBar_inventory) + field::Inventory_cursorSlot,
                    i as i8,
                );
                self.put_i8(
                    self.i32(bar + field::ItemBar_inventory) + field::Inventory_selected,
                    i as i8,
                );
                self.put_i8(
                    self.i32(bar + field::ItemBar_inventory) + field::Inventory_removed,
                    -128,
                );
            }
        } else if buttons == 16 {
            if (self.i16(
                ((self.i32(bar + field::ItemBar_inventory) + field::Inventory_items) + 0)
                    + field::ItemStack_id,
            ) as i32)
                == 10000
            {
                self.itemSelectSound(bar);
                self.put_i8(
                    self.i32(bar + field::ItemBar_inventory) + field::Inventory_cursorSlot,
                    0,
                );
                self.put_i8(
                    self.i32(bar + field::ItemBar_inventory) + field::Inventory_selected,
                    0,
                );
                self.put_i8(
                    self.i32(bar + field::ItemBar_inventory) + field::Inventory_removed,
                    -128,
                );
            }
        }
        if direction != 0 {
            self.put_u8(bar + field::ItemBar_repeatDelay, 0);
        }
        if direction != 2 {
            self.put_i32(bar + field::ItemBar_soundDelay, 0);
        }
        if (self.u8(self.i32(bar + field::ItemBar_inventory) + field::Inventory_count) as i32) <= 7
        {
            count =
                self.u8(self.i32(bar + field::ItemBar_inventory) + field::Inventory_count) as i32;
        } else {
            count = 7
        }
        if !((self.u32(self.i32(bar + field::ItemBar_inventory) + field::Inventory_pending)
            & 0xc0000000)
            != 0)
        {
            if (self.i8(self.i32(bar + field::ItemBar_inventory) + field::Inventory_selected)
                as i32)
                == -1
            {
                if direction != 0 {
                    self.itemSelectSound(bar);
                    if (self.i8(self.i32(bar + field::ItemBar_inventory) + field::Inventory_removed)
                        as i32)
                        >= (self
                            .u8(self.i32(bar + field::ItemBar_inventory) + field::Inventory_count)
                            as i32)
                    {
                        self.put_i8(
                            self.i32(bar + field::ItemBar_inventory) + field::Inventory_cursorSlot,
                            (count - 1) as i8,
                        );
                        self.put_i8(
                            self.i32(bar + field::ItemBar_inventory) + field::Inventory_selected,
                            self.i8(self.i32(bar + field::ItemBar_inventory)
                                + field::Inventory_cursorSlot),
                        );
                    } else {
                        self.put_i8(
                            self.i32(bar + field::ItemBar_inventory) + field::Inventory_cursorSlot,
                            self.i8(
                                self.i32(bar + field::ItemBar_inventory) + field::Inventory_removed
                            ),
                        );
                        self.put_i8(
                            self.i32(bar + field::ItemBar_inventory) + field::Inventory_selected,
                            self.i8(self.i32(bar + field::ItemBar_inventory)
                                + field::Inventory_cursorSlot),
                        );
                    }
                    self.put_i8(
                        self.i32(bar + field::ItemBar_inventory) + field::Inventory_removed,
                        -128,
                    );
                }
            } else {
                if direction == 2 {
                    if (self.u8(self.i32(bar + field::ItemBar_inventory) + field::Inventory_count)
                        as i32)
                        > 1
                    {
                        self.itemSelectSound(bar);
                        if (self
                            .u8(self.i32(bar + field::ItemBar_inventory) + field::Inventory_count)
                            as i32)
                            <= 7
                        {
                            {
                                let place = self.i32(bar + field::ItemBar_inventory)
                                    + field::Inventory_cursorSlot;
                                self.put_i8(place, self.i8(place).wrapping_add(1));
                            };
                            if (self.i8(self.i32(bar + field::ItemBar_inventory)
                                + field::Inventory_cursorSlot)
                                as i32)
                                >= count
                            {
                                self.put_i8(
                                    self.i32(bar + field::ItemBar_inventory)
                                        + field::Inventory_cursorSlot,
                                    0,
                                );
                            }
                        } else if (self
                            .i8(self.i32(bar + field::ItemBar_inventory)
                                + field::Inventory_cursorSlot)
                            as i32)
                            >= (7 - 1)
                        {
                            {
                                let place = self.i32(bar + field::ItemBar_inventory)
                                    + field::Inventory_firstVisible;
                                self.put_i8(place, self.i8(place).wrapping_add(1));
                            };
                            if (self.i8(self.i32(bar + field::ItemBar_inventory)
                                + field::Inventory_firstVisible)
                                as i32)
                                >= (self.u8(self.i32(bar + field::ItemBar_inventory)
                                    + field::Inventory_count)
                                    as i32)
                            {
                                self.put_i8(
                                    self.i32(bar + field::ItemBar_inventory)
                                        + field::Inventory_firstVisible,
                                    0,
                                );
                            }
                        } else {
                            {
                                let place = self.i32(bar + field::ItemBar_inventory)
                                    + field::Inventory_cursorSlot;
                                self.put_i8(place, self.i8(place).wrapping_add(1));
                            };
                        }
                    } else if self.i32(bar + field::ItemBar_soundDelay) != 0 {
                        self.put_i32(
                            bar + field::ItemBar_soundDelay,
                            self.i32(bar + field::ItemBar_soundDelay).wrapping_sub(1),
                        );
                    } else {
                        self.put_i32(bar + field::ItemBar_soundDelay, 15);
                        self.itemSelectSound(bar);
                    }
                } else if direction == 1 {
                    self.itemSelectSound(bar);
                    if (self.u8(self.i32(bar + field::ItemBar_inventory) + field::Inventory_count)
                        as i32)
                        <= 7
                    {
                        {
                            let place = self.i32(bar + field::ItemBar_inventory)
                                + field::Inventory_cursorSlot;
                            self.put_i8(place, self.i8(place).wrapping_sub(1));
                        };
                        if (self
                            .i8(self.i32(bar + field::ItemBar_inventory)
                                + field::Inventory_cursorSlot) as i32)
                            < 0
                        {
                            self.put_i8(
                                self.i32(bar + field::ItemBar_inventory)
                                    + field::Inventory_cursorSlot,
                                (count - 1) as i8,
                            );
                        }
                    } else if (self
                        .i8(self.i32(bar + field::ItemBar_inventory) + field::Inventory_cursorSlot)
                        as i32)
                        <= 0
                    {
                        self.put_i8(
                            self.i32(bar + field::ItemBar_inventory) + field::Inventory_cursorSlot,
                            0,
                        );
                        {
                            let place = self.i32(bar + field::ItemBar_inventory)
                                + field::Inventory_firstVisible;
                            self.put_i8(place, self.i8(place).wrapping_sub(1));
                        };
                        if (self.i8(self.i32(bar + field::ItemBar_inventory)
                            + field::Inventory_firstVisible) as i32)
                            < 0
                        {
                            self.put_i8(
                                self.i32(bar + field::ItemBar_inventory)
                                    + field::Inventory_firstVisible,
                                ((self.u8(self.i32(bar + field::ItemBar_inventory)
                                    + field::Inventory_count)
                                    as i32)
                                    - 1) as i8,
                            );
                        }
                    } else {
                        {
                            let place = self.i32(bar + field::ItemBar_inventory)
                                + field::Inventory_cursorSlot;
                            self.put_i8(place, self.i8(place).wrapping_sub(1));
                        };
                    }
                }
                self.put_i8(
                    self.i32(bar + field::ItemBar_inventory) + field::Inventory_selected,
                    ((self
                        .i8(self.i32(bar + field::ItemBar_inventory)
                            + field::Inventory_firstVisible) as i32)
                        + (self
                            .i8(self.i32(bar + field::ItemBar_inventory)
                                + field::Inventory_cursorSlot) as i32)) as i8,
                );
            }
            if (self.i8(self.i32(bar + field::ItemBar_inventory) + field::Inventory_selected)
                as i32)
                >= (self.u8(self.i32(bar + field::ItemBar_inventory) + field::Inventory_count)
                    as i32)
            {
                {
                    let place =
                        self.i32(bar + field::ItemBar_inventory) + field::Inventory_selected;
                    self.put_i8(
                        place,
                        ((self.i8(place) as i32)
                            - ((self
                                .u8(self.i32(bar + field::ItemBar_inventory)
                                    + field::Inventory_count) as i8)
                                as i32)) as i8,
                    );
                };
            }
        } else if (self.u32(self.i32(bar + field::ItemBar_inventory) + field::Inventory_pending)
            & 0x40000000)
            != 0
        {
            {
                let place = self.i32(bar + field::ItemBar_inventory) + field::Inventory_pending;
                self.put_u32(place, self.u32(place) & 0x3fffffff);
            };
            {
                let place = self.i32(bar + field::ItemBar_inventory) + field::Inventory_pending;
                self.put_u32(place, self.u32(place) | 0x80000000);
            };
            self.put_u16(bar + field::ItemBar_removeTimer, 24);
            self.put_i16(
                bar + field::ItemBar_removeItem,
                (self.u32(self.i32(bar + field::ItemBar_inventory) + field::Inventory_pending) & 63)
                    as i16,
            );
        } else if !(self.u16(bar + field::ItemBar_removeTimer) != 0) {
            {
                let place = self.i32(bar + field::ItemBar_inventory) + field::Inventory_pending;
                self.put_u32(place, self.u32(place) & 0x3fffffff);
            };
            self.consumeItem(
                ((self.u32(self.i32(bar + field::ItemBar_inventory) + field::Inventory_pending)
                    & 63) as u32)
                    .wrapping_add(10000) as i32,
                self.i32(bar + field::ItemBar_inventory),
            );
            self.put_i16(bar + field::ItemBar_removeItem, -1);
        }
        if self.playerHudVisible() != 0 {
            self.put_i32(bar + field::ItemBar_paused, 0);
            self.drawMissionDisplay(
                self.i32(bar + field::ItemBar_inventory) + field::Inventory_display,
            );
            self.drawItemIcons(bar);
            self.checkItemHudPlayer(bar);
        }
    }
    pub(crate) fn checkItemHudPlayer(&self, bar: i32) {
        self.isHudPlayer(self.i32(bar + field::ItemBar_player));
    }
    pub(crate) fn drawItemMessage(&self, bar: i32) {
        if !(self.isHudPlayer(self.i32(bar + field::ItemBar_player)) != 0) {
            return;
        }
        if (self.i16(self.i32(bar + field::ItemBar_inventory) + field::Inventory_messageTimer)
            as i32)
            > 0
        {
            self.spriteVertices();
            if !(self.i16(self.i32(bar + field::ItemBar_inventory) + field::Inventory_message) != 0)
            {
                self.setDepthMode(0, 0);
                self.setBlendMode(1);
                self.drawSpriteList(data::itemMessages, 1, 2, 0);
            } else if (self.i16(self.i32(bar + field::ItemBar_inventory) + field::Inventory_message)
                as i32)
                == 2
            {
                self.setDepthMode(0, 0);
                self.setBlendMode(1);
                self.drawSpriteList(data::itemMessages, 2, 3, 0);
            }
            self.setDepthMode(0, 0);
            self.setBlendMode(1);
            self.drawSpriteList(data::itemMessages, 0, 1, 0);
        }
    }
    pub(crate) fn snapItemCursor(&self, cursor: i32, x: i32) {
        self.put_i32(cursor + field::ItemCursor_x, x);
        self.put_u16(cursor + field::ItemCursor_pulse, 1);
        self.put_f32(cursor + field::ItemCursor_scale, 1.399999976158142f32);
    }
    pub(crate) fn scaleCursorPoint(&self, out: i32, corner: i32, cursor: i32) {
        let scale: f32 = self.f32(cursor + field::ItemCursor_scale);
        let dst: i32 = out;
        self.scaleXYZ(dst, scale, corner);
    }
    pub(crate) fn placeCursorPoint(&self, cursor: i32, index: i32, point: i32, screen: i32) {
        self.put_i32(screen + 0, self.f32(point + field::Vec4_x) as i32);
        self.put_i32(screen + 4, self.f32(point + field::Vec4_y) as i32);
        self.put_i16(
            ((cursor + field::ItemCursor_vertices) + index * 16) + field::SpriteVertex_x,
            (self.i32(screen + 0) + self.i32(cursor + field::ItemCursor_x)) as i16,
        );
        self.put_i16(
            ((cursor + field::ItemCursor_vertices) + index * 16) + field::SpriteVertex_y,
            (self.i32(screen + 4) + self.i32(cursor + field::ItemCursor_y)) as i16,
        );
    }
    pub(crate) fn updateItemCursor(&self, task: i32) {
        let locals = self.locals(208);
        let mut cursor: i32 = 0;
        let corners = locals.at(0);
        let points = locals.at(64);
        let screen = locals.at(128);
        let rotation = locals.at(144);
        let mut angle: f32 = 0.0f32;
        let mut x: i32 = 0;
        let mut dst: i32 = 0;
        cursor = task;
        self.memset(corners, 0, 64);
        self.put_f32(corners + 0, -24.0f32);
        self.put_f32(corners + 4, -24.0f32);
        self.put_f32(corners + 8, 0.0f32);
        self.put_f32(corners + 12, 1.0f32);
        self.put_f32(corners + 16, 24.0f32);
        self.put_f32(corners + 20, -24.0f32);
        self.put_f32(corners + 24, 0.0f32);
        self.put_f32(corners + 28, 1.0f32);
        self.put_f32(corners + 32, -24.0f32);
        self.put_f32(corners + 36, 24.0f32);
        self.put_f32(corners + 40, 0.0f32);
        self.put_f32(corners + 44, 1.0f32);
        self.put_f32(corners + 48, 24.0f32);
        self.put_f32(corners + 52, 24.0f32);
        self.put_f32(corners + 56, 0.0f32);
        self.put_f32(corners + 60, 1.0f32);
        self.defaultVector(points + 0);
        self.defaultVector(points + 16);
        self.defaultVector(points + 32);
        self.defaultVector(points + 48);
        if (self.u32(data::stageExitFlags) & 1) != 0 {
            self.put_i32(task + field::Task_update, data::finishItemCursor);
            self.put_i32(task + field::Task_alternate, 0);
            return;
        }
        {
            let place = self.i32(cursor + field::ItemCursor_moving);
            self.put_i16(place, ((self.i16(place) as i32) & !1) as i16);
        };
        x = (self.u16(cursor + field::ItemCursor_origin) as i32)
            - ((self
                .i8(self.i32(cursor + field::ItemCursor_inventory) + field::Inventory_cursorSlot)
                as i32)
                * 32);
        if (self.i8(self.i32(cursor + field::ItemCursor_inventory) + field::Inventory_removed)
            as i32)
            == -128
        {
            self.put_i8(
                self.i32(cursor + field::ItemCursor_inventory) + field::Inventory_removed,
                -1,
            );
            self.put_i32(cursor + field::ItemCursor_x, x);
            {
                let place = self.i32(cursor + field::ItemCursor_moving);
                self.put_i16(place, ((self.i16(place) as i32) | 1) as i16);
            };
            self.put_u16(cursor + field::ItemCursor_pulse, 1);
            self.put_f32(cursor + field::ItemCursor_scale, 1.399999976158142f32);
        }
        if self.i32(cursor + field::ItemCursor_x) < x {
            {
                let place = self.i32(cursor + field::ItemCursor_moving);
                self.put_i16(place, ((self.i16(place) as i32) | 1) as i16);
            };
            if (x - self.i32(cursor + field::ItemCursor_x)) > 32 {
                self.snapItemCursor(cursor, x);
            } else {
                {
                    let place = cursor + field::ItemCursor_x;
                    self.put_i32(place, self.i32(place) + 8);
                };
                self.put_u16(cursor + field::ItemCursor_pulse, 0);
                if self.i32(cursor + field::ItemCursor_x) >= x {
                    self.snapItemCursor(cursor, x);
                }
            }
        } else if self.i32(cursor + field::ItemCursor_x) > x {
            {
                let place = self.i32(cursor + field::ItemCursor_moving);
                self.put_i16(place, ((self.i16(place) as i32) | 1) as i16);
            };
            if (self.i32(cursor + field::ItemCursor_x) - x) > 32 {
                self.snapItemCursor(cursor, x);
            } else {
                {
                    let place = cursor + field::ItemCursor_x;
                    self.put_i32(place, self.i32(place) - 8);
                };
                self.put_u16(cursor + field::ItemCursor_pulse, 0);
                if self.i32(cursor + field::ItemCursor_x) <= x {
                    self.snapItemCursor(cursor, x);
                }
            }
        }
        if self.u16(cursor + field::ItemCursor_pulse) != 0 {
            self.scaleCursorPoint(points + 0, corners + 0, cursor);
            self.scaleCursorPoint(points + 16, corners + 16, cursor);
            self.scaleCursorPoint(points + 32, corners + 32, cursor);
            self.scaleCursorPoint(points + 48, corners + 48, cursor);
            {
                let place = cursor + field::ItemCursor_scale;
                self.put_f32(place, self.f32(place) - 0.10000000149011612f32);
            };
            if self.f32(cursor + field::ItemCursor_scale) <= 1.0f32 {
                self.put_u16(cursor + field::ItemCursor_pulse, 0);
            }
        } else {
            dst = points + 0;
            self.storeVector(dst, corners + 0);
            dst = points + 16;
            self.storeVector(dst, corners + 16);
            dst = points + 32;
            self.storeVector(dst, corners + 32);
            dst = points + 48;
            self.storeVector(dst, corners + 48);
            if self.i32(cursor + field::ItemCursor_x) == x {
                if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                    {
                        let place = cursor + field::ItemCursor_angle;
                        self.put_f32(place, self.f32(place) + 9.600000381469727f32);
                    };
                } else {
                    {
                        let place = cursor + field::ItemCursor_angle;
                        self.put_f32(place, self.f32(place) + 8.0f32);
                    };
                }
                if self.f32(cursor + field::ItemCursor_angle) >= 180.0f32 {
                    self.put_f32(cursor + field::ItemCursor_angle, -180.0f32);
                } else if self.f32(cursor + field::ItemCursor_angle) <= -180.0f32 {
                    self.put_f32(cursor + field::ItemCursor_angle, 180.0f32);
                }
            }
        }
        angle = self.wrapAngle(
            (3.1415927410125732f32 * self.f32(cursor + field::ItemCursor_angle)) / 180.0f32,
        );
        self.rotateMatrixZ(rotation, data::identityMatrix, angle);
        self.loadTransform(rotation);
        self.transformInPlace(points + 0);
        self.transformInPlace(points + 16);
        self.transformInPlace(points + 32);
        self.transformInPlace(points + 48);
        self.placeCursorPoint(cursor, 0, points + 0, screen);
        self.placeCursorPoint(cursor, 1, points + 16, screen);
        self.placeCursorPoint(cursor, 2, points + 32, screen);
        self.placeCursorPoint(cursor, 3, points + 48, screen);
        self.put_i16(
            ((cursor + field::ItemCursor_vertices) + 0) + field::SpriteVertex_z,
            self.put_i16(
                ((cursor + field::ItemCursor_vertices) + 16) + field::SpriteVertex_z,
                self.put_i16(
                    ((cursor + field::ItemCursor_vertices) + 32) + field::SpriteVertex_z,
                    self.put_i16(
                        ((cursor + field::ItemCursor_vertices) + 48) + field::SpriteVertex_z,
                        0,
                    ),
                ),
            ),
        );
        self.put_u32(
            ((cursor + field::ItemCursor_vertices) + 0) + field::SpriteVertex_color,
            self.put_u32(
                ((cursor + field::ItemCursor_vertices) + 16) + field::SpriteVertex_color,
                self.put_u32(
                    ((cursor + field::ItemCursor_vertices) + 32) + field::SpriteVertex_color,
                    self.put_u32(
                        ((cursor + field::ItemCursor_vertices) + 48) + field::SpriteVertex_color,
                        0xffffffff,
                    ),
                ),
            ),
        );
        self.put_u16(
            ((cursor + field::ItemCursor_vertices) + 0) + field::SpriteVertex_u,
            192,
        );
        self.put_u16(
            ((cursor + field::ItemCursor_vertices) + 0) + field::SpriteVertex_v,
            108,
        );
        self.put_u16(
            ((cursor + field::ItemCursor_vertices) + 16) + field::SpriteVertex_u,
            240,
        );
        self.put_u16(
            ((cursor + field::ItemCursor_vertices) + 16) + field::SpriteVertex_v,
            108,
        );
        self.put_u16(
            ((cursor + field::ItemCursor_vertices) + 32) + field::SpriteVertex_u,
            192,
        );
        self.put_u16(
            ((cursor + field::ItemCursor_vertices) + 32) + field::SpriteVertex_v,
            156,
        );
        self.put_u16(
            ((cursor + field::ItemCursor_vertices) + 48) + field::SpriteVertex_u,
            240,
        );
        self.put_u16(
            ((cursor + field::ItemCursor_vertices) + 48) + field::SpriteVertex_v,
            156,
        );
        self.drawPausedItemCursor(task);
    }
    pub(crate) fn drawItemIcons(&self, bar: i32) {
        let mut i: i32 = 0;
        let mut index: i32 = 0;
        let mut v: i32 = self.spriteVertices();
        let mut count: i32 =
            self.u8(self.i32(bar + field::ItemBar_inventory) + field::Inventory_count) as i32;
        if count > 7 {
            count = 7;
        }
        if !(self.isHudPlayer(self.i32(bar + field::ItemBar_player)) != 0) {
            return;
        }
        index = self.i8(self.i32(bar + field::ItemBar_inventory) + field::Inventory_firstVisible)
            as i32;
        self.bindTexture(11);
        i = 0;
        'cycle1: while i < count {
            if (self.i8(self.i32(bar + field::ItemBar_inventory) + field::Inventory_selected)
                as i32)
                == index
            {
                if (self.i16(bar + field::ItemBar_removeItem) as i32)
                    == (self.i16(
                        ((self.i32(bar + field::ItemBar_inventory) + field::Inventory_items)
                            + index * 4)
                            + field::ItemStack_id,
                    ) as i32)
                {
                    self.put_u8(
                        ((self.i32(bar + field::ItemBar_inventory) + field::Inventory_items)
                            + index * 4)
                            + field::ItemStack_iconSize,
                        self.u16(bar + field::ItemBar_removeTimer) as u8,
                    );
                    if !(self.i32(bar + field::ItemBar_paused) != 0) {
                        {
                            let place = bar + field::ItemBar_removeTimer;
                            self.put_u16(place, ((self.u16(place) as i32) - 2) as u16);
                        };
                    }
                } else if ((self.u8(((self.i32(bar + field::ItemBar_inventory)
                    + field::Inventory_items)
                    + index * 4)
                    + field::ItemStack_iconSize) as i32)
                    < 24)
                    && !(self.i32(bar + field::ItemBar_paused) != 0)
                {
                    {
                        let place = ((self.i32(bar + field::ItemBar_inventory)
                            + field::Inventory_items)
                            + index * 4)
                            + field::ItemStack_iconSize;
                        self.put_u8(place, ((self.u8(place) as i32) + 2) as u8);
                    };
                }
            } else {
                self.put_u8(
                    ((self.i32(bar + field::ItemBar_inventory) + field::Inventory_items)
                        + index * 4)
                        + field::ItemStack_iconSize,
                    16,
                );
            }
            self.put_i16(
                v + field::SpriteVertex_x,
                (-((12.0f32
                    * (((self.u8(((self.i32(bar + field::ItemBar_inventory)
                        + field::Inventory_items)
                        + index * 4)
                        + field::ItemStack_iconSize) as u32) as f32)
                        / 16.0f32)) as i32)) as i16,
            );
            {
                let place = v + field::SpriteVertex_x;
                self.put_i16(
                    place,
                    ((self.i16(place) as i32)
                        + ((((self.u16(bar + field::ItemBar_x) as i32) - (32 * i)) as i16) as i32))
                        as i16,
                );
            };
            self.put_i16(
                v + field::SpriteVertex_y,
                (-(self.u8(
                    ((self.i32(bar + field::ItemBar_inventory) + field::Inventory_items)
                        + index * 4)
                        + field::ItemStack_iconSize,
                ) as i32)
                    / 2) as i16,
            );
            {
                let place = v + field::SpriteVertex_y;
                self.put_i16(
                    place,
                    ((self.i16(place) as i32) + ((self.u16(bar + field::ItemBar_y) as i16) as i32))
                        as i16,
                );
            };
            self.put_u16(
                v + field::SpriteVertex_u,
                self.i32(
                    (data::itemIcons
                        + ((self.i16(
                            ((self.i32(bar + field::ItemBar_inventory) + field::Inventory_items)
                                + index * 4)
                                + field::ItemStack_id,
                        ) as i32)
                            - 10000)
                            * 16)
                        + field::ItemIcon_left,
                ) as u16,
            );
            self.put_u16(
                v + field::SpriteVertex_v,
                self.i32(
                    (data::itemIcons
                        + ((self.i16(
                            ((self.i32(bar + field::ItemBar_inventory) + field::Inventory_items)
                                + index * 4)
                                + field::ItemStack_id,
                        ) as i32)
                            - 10000)
                            * 16)
                        + field::ItemIcon_top,
                ) as u16,
            );
            self.put_i16(v + field::SpriteVertex_z, 0);
            self.put_u32(v + field::SpriteVertex_color, 0xffffffff);
            {
                let prior_value = v;
                v = prior_value.wrapping_add(16);
            };
            self.put_i16(
                v + field::SpriteVertex_x,
                (12.0f32
                    * (((self.u8(((self.i32(bar + field::ItemBar_inventory)
                        + field::Inventory_items)
                        + index * 4)
                        + field::ItemStack_iconSize) as u32) as f32)
                        / 16.0f32)) as i16,
            );
            {
                let place = v + field::SpriteVertex_x;
                self.put_i16(
                    place,
                    ((self.i16(place) as i32)
                        + ((((self.u16(bar + field::ItemBar_x) as i32) - (32 * i)) as i16) as i32))
                        as i16,
                );
            };
            self.put_i16(
                v + field::SpriteVertex_y,
                self.u8(
                    ((self.i32(bar + field::ItemBar_inventory) + field::Inventory_items)
                        + index * 4)
                        + field::ItemStack_iconSize,
                ) as i16,
            );
            {
                let place = v + field::SpriteVertex_y;
                self.put_i16(
                    place,
                    ((self.i16(place) as i32) + ((self.u16(bar + field::ItemBar_y) as i16) as i32))
                        as i16,
                );
            };
            self.put_u16(
                v + field::SpriteVertex_u,
                self.i32(
                    (data::itemIcons
                        + ((self.i16(
                            ((self.i32(bar + field::ItemBar_inventory) + field::Inventory_items)
                                + index * 4)
                                + field::ItemStack_id,
                        ) as i32)
                            - 10000)
                            * 16)
                        + field::ItemIcon_right,
                ) as u16,
            );
            self.put_u16(
                v + field::SpriteVertex_v,
                self.i32(
                    (data::itemIcons
                        + ((self.i16(
                            ((self.i32(bar + field::ItemBar_inventory) + field::Inventory_items)
                                + index * 4)
                                + field::ItemStack_id,
                        ) as i32)
                            - 10000)
                            * 16)
                        + field::ItemIcon_bottom,
                ) as u16,
            );
            self.put_i16(v + field::SpriteVertex_z, 0);
            self.put_u32(v + field::SpriteVertex_color, 0xffffffff);
            {
                let prior_value = v;
                v = prior_value.wrapping_add(16);
            };
            self.setBlendMode(1);
            self.drawSprites(2);
            if {
                let prior_value = index;
                index = prior_value.wrapping_add(1);
                index
            } >= (self.u8(self.i32(bar + field::ItemBar_inventory) + field::Inventory_count)
                as i32)
            {
                index = 0;
            }
            i = i.wrapping_add(1);
        }
        index = self.i8(self.i32(bar + field::ItemBar_inventory) + field::Inventory_firstVisible)
            as i32;
        i = 0;
        'cycle2: while i < count {
            if !(((self.u16(
                (data::itemRules
                    + ((self.i16(
                        ((self.i32(bar + field::ItemBar_inventory) + field::Inventory_items)
                            + index * 4)
                            + field::ItemStack_id,
                    ) as i32)
                        - 10000)
                        * 4)
                    + field::ItemRule_flags,
            ) as i32)
                & 1)
                != 0)
            {
                self.drawHudNumber(
                    ((self.u16(bar + field::ItemBar_x) as i32) - (32 * i)) - 11,
                    (self.u16(bar + field::ItemBar_y) as i32) + 5,
                    self.u8(
                        ((self.i32(bar + field::ItemBar_inventory) + field::Inventory_items)
                            + index * 4)
                            + field::ItemStack_quantity,
                    ) as i32,
                    0xffffffff,
                    0,
                );
            }
            if {
                let prior_value = index;
                index = prior_value.wrapping_add(1);
                index
            } >= (self.u8(self.i32(bar + field::ItemBar_inventory) + field::Inventory_count)
                as i32)
            {
                index = 0;
            }
            i = i.wrapping_add(1);
        }
    }
}
