use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn initTasks(&self) {
        let mut tail: i32 = 0;
        self.put_i8(data::activeTransition, 0);
        self.put_i8(data::requestedTransition, 0);
        self.put_i32(data::taskCount, 0);
        self.put_i32(data::taskHead, 0);
        self.put_i8(data::restrictUpdates, 0);
        self.put_i8(data::suspendUpdates, 0);
        self.put_i8(data::pausedGroup, 0);
        self.put_i8(data::pendingReorders, 0);
        self.put_i8(data::reservedModeA, 0);
        self.put_i8(data::reservedModeB, 0);
        self.put_i32(data::stopQueue, 0);
        self.put_i8(data::stopPass, 0);
        self.put_i32(data::exitQueue, 0);
        self.put_u8(data::exitPass, 0);
        self.put_i32(
            data::taskHead,
            self.allocateTask(data::updateSentinel, -32768, 64, 0, 0, data::headLabel, 0),
        );
        self.put_i32(self.i32(data::taskHead) + field::Task_prev, 0);
        tail = self.allocateTask(data::updateSentinel, 0x7fff, 64, 0, 0, data::tailLabel, 0);
        self.put_i32(self.i32(data::taskHead) + field::Task_next, tail);
        self.put_i32(tail + field::Task_prev, self.i32(data::taskHead));
        self.put_i32(tail + field::Task_next, 0);
    }
    pub(crate) fn runTasks(&self, alternate: i32) {
        let mut task: i32 = 0;
        let mut update: i32 = 0;
        let mut dead: i32 = 0;
        if (self.i8(data::requestedTransition) as i32) == 1 {
            self.stopTasks();
            return;
        }
        if (self.i8(data::requestedTransition) as i32) == 2 {
            self.exitTasks();
            return;
        }
        if self.i8(data::activeTransition) != 0 {
            return;
        }
        task = self.i32(self.i32(data::taskHead) + field::Task_next);
        'cycle1: while self.i8(data::pendingReorders) != 0 {
            if ((self.u16(task + field::Task_state) as i32) & 0x4000) != 0 {
                {
                    let place = task + field::Task_state;
                    self.put_u16(place, ((self.u16(place) as i32) & !0x4000) as u16);
                };
                self.reorderTask(task);
                self.put_i8(
                    data::pendingReorders,
                    self.i8(data::pendingReorders).wrapping_sub(1),
                );
            }
            task = self.i32(task + field::Task_next);
        }
        task = self.i32(data::taskHead);
        'cycle2: while task != 0 {
            if ((self.u16(task + field::Task_state) as i32) & 0x8000) != 0 {
                if ((self.u8(task + field::Task_type) as i32) == 128)
                    && ((self.i8(data::pausedGroup) as i32)
                        != (self.i8(task + field::Task_group) as i32))
                {
                    task = self.i32(task + field::Task_next);
                    continue 'cycle2;
                }
                update = 0;
                if alternate != 0 {
                    if (self.u8(task + field::Task_type) as i32) <= 2 {
                        update = self.i32(task + field::Task_alternate);
                    } else {
                        'cycle3: loop {
                            if (if self.i8(data::pausedGroup) != 0 {
                                1
                            } else {
                                0
                            }) != 0
                            {
                                if (((self.u16(task + field::Task_state) as i32) & 4096) != 0)
                                    || ((self.u8(task + field::Task_type) as i32) == 128)
                                {
                                    update = self.i32(task + field::Task_alternate);
                                }
                            } else if (self.u8(task + field::Task_type) as i32) != 128 {
                                update = self.i32(task + field::Task_alternate);
                            }
                            if !(0 != 0) {
                                break 'cycle3;
                            }
                        }
                    }
                } else if (if self.i8(data::suspendUpdates) != 0 {
                    0
                } else {
                    1
                }) != 0
                {
                    if self.i8(data::restrictUpdates) != 0 {
                        if (self.u8(task + field::Task_type) as i32) >= 4 {
                            'cycle4: loop {
                                if (if self.i8(data::pausedGroup) != 0 {
                                    1
                                } else {
                                    0
                                }) != 0
                                {
                                    if (((self.u16(task + field::Task_state) as i32) & 4096) != 0)
                                        || ((self.u8(task + field::Task_type) as i32) == 128)
                                    {
                                        update = self.i32(task + field::Task_alternate);
                                    }
                                } else if (self.u8(task + field::Task_type) as i32) != 128 {
                                    update = self.i32(task + field::Task_alternate);
                                }
                                if !(0 != 0) {
                                    break 'cycle4;
                                }
                            }
                        } else if (self.u8(task + field::Task_type) as i32) == 3 {
                            if (if self.i8(data::pausedGroup) != 0 {
                                1
                            } else {
                                0
                            }) != 0
                            {
                                if ((self.u16(task + field::Task_state) as i32) & 8192) != 0 {
                                    update = self.i32(task + field::Task_update);
                                }
                            } else {
                                update = self.i32(task + field::Task_update)
                            }
                        } else {
                            update = self.i32(task + field::Task_update)
                        }
                    } else if (self.u8(task + field::Task_type) as i32) <= 2 {
                        update = self.i32(task + field::Task_update);
                    } else {
                        'cycle5: loop {
                            if (if self.i8(data::pausedGroup) != 0 {
                                1
                            } else {
                                0
                            }) != 0
                            {
                                if (((self.u16(task + field::Task_state) as i32) & 8192) != 0)
                                    || ((self.u8(task + field::Task_type) as i32) == 128)
                                {
                                    update = self.i32(task + field::Task_update);
                                }
                            } else if (self.u8(task + field::Task_type) as i32) != 128 {
                                update = self.i32(task + field::Task_update);
                            }
                            if !(0 != 0) {
                                break 'cycle5;
                            }
                        }
                    }
                } else if (self.u8(task + field::Task_type) as i32) >= 2 {
                    if (self.u8(task + field::Task_type) as i32) == 2 {
                        update = self.i32(task + field::Task_alternate);
                    } else {
                        'cycle6: loop {
                            if (if self.i8(data::pausedGroup) != 0 {
                                1
                            } else {
                                0
                            }) != 0
                            {
                                if (((self.u16(task + field::Task_state) as i32) & 4096) != 0)
                                    || ((self.u8(task + field::Task_type) as i32) == 128)
                                {
                                    update = self.i32(task + field::Task_alternate);
                                }
                            } else if (self.u8(task + field::Task_type) as i32) != 128 {
                                update = self.i32(task + field::Task_alternate);
                            }
                            if !(0 != 0) {
                                break 'cycle6;
                            }
                        }
                    }
                } else {
                    update = self.i32(task + field::Task_update)
                }
                if update != 0 {
                    self.dispatch(update, &[task as i32]);
                }
                task = self.i32(task + field::Task_next);
            } else {
                dead = task;
                task = self.i32(task + field::Task_next);
                self.removeTask(dead);
            }
        }
    }
    pub(crate) fn removeTask(&self, task: i32) {
        let prev: i32 = self.i32(task + field::Task_prev);
        let next: i32 = self.i32(task + field::Task_next);
        self.put_i32(prev + field::Task_next, next);
        self.put_i32(next + field::Task_prev, prev);
        self.gameFree(task);
        self.put_i32(data::taskCount, self.i32(data::taskCount).wrapping_sub(1));
    }
    pub(crate) fn endTask(&self, task: i32) {
        {
            let place = task + field::Task_state;
            self.put_u16(place, ((self.u16(place) as i32) & !0x8000) as u16);
        };
    }
    pub(crate) fn allocateTask(
        &self,
        update: i32,
        priority: i16,
        size: i32,
        clear: i32,
        type_: i32,
        name: i32,
        flags: i32,
    ) -> i32 {
        let mut i: i32 = 0;
        let mut bytes: i32 = 0;
        let mut payload: i32 = 0;
        let task: i32 = self.gameAlloc(size, 0);
        self.put_i32(task + field::Task_update, update);
        self.put_i32(task + field::Task_alternate, 0);
        self.put_i32(task + field::Task_onStop, 0);
        self.put_i16(task + field::Task_stopPriority, priority);
        self.put_i8(task + field::Task_stopPass, 0);
        self.put_i32(task + field::Task_onExit, 0);
        self.put_i16(task + field::Task_exitPriority, priority);
        self.put_u8(task + field::Task_exitPass, 0);
        self.put_i16(task + field::Task_priority, priority);
        self.put_u16(task + field::Task_state, 0x8000);
        self.put_u16(task + field::Task_size, size as u16);
        self.put_u8(task + field::Task_type, type_ as u8);
        self.put_i8(task + field::Task_group, 1);
        self.put_i32(task + field::Task_flags, flags);
        if clear != 0 {
            bytes = (size as u32).wrapping_sub(64) as i32;
            payload = task + 64;
            i = 0;
            'cycle1: while i < bytes {
                self.put_u8(
                    {
                        let prior_value = payload;
                        payload = prior_value.wrapping_add(1);
                        prior_value
                    },
                    0,
                );
                i = i.wrapping_add(1);
            }
        }
        self.put_i32(data::taskCount, self.i32(data::taskCount).wrapping_add(1));
        task
    }
    pub(crate) fn createTask(
        &self,
        update: i32,
        priority: i16,
        size: i32,
        clear: i32,
        type_: i32,
        name: i32,
        onStop: i32,
        onExit: i32,
        flags: i32,
    ) -> i32 {
        let mut next: i32 = 0;
        let task: i32 = self.allocateTask(update, priority, size, clear, type_, name, flags);
        let mut prev: i32 = self.i32(data::taskHead);
        'cycle1: loop {
            next = self.i32(prev + field::Task_next);
            if (priority as i32) <= (self.i16(next + field::Task_priority) as i32) {
                self.put_i32(task + field::Task_next, next);
                self.put_i32(task + field::Task_prev, prev);
                self.put_i32(prev + field::Task_next, task);
                self.put_i32(next + field::Task_prev, task);
                self.put_i32(task + field::Task_onStop, onStop);
                self.put_i16(task + field::Task_stopPriority, priority);
                self.put_i8(task + field::Task_stopPass, 0);
                self.put_i32(task + field::Task_onExit, onExit);
                self.put_i16(task + field::Task_exitPriority, priority);
                self.put_u8(task + field::Task_exitPass, 0);
                break 'cycle1;
            }
            prev = next;
        }
        task
    }
    pub(crate) fn reorderTask(&self, task: i32) {
        let mut prev: i32 = self.i32(task + field::Task_prev);
        let mut next: i32 = self.i32(task + field::Task_next);
        if (self.i16(task + field::Task_priority) as i32)
            > (self.i16(task + field::Task_newPriority) as i32)
        {
            if (self.i16(self.i32(task + field::Task_prev) + field::Task_priority) as i32)
                > (self.i16(task + field::Task_newPriority) as i32)
            {
                self.put_i32(prev + field::Task_next, next);
                self.put_i32(next + field::Task_prev, prev);
                prev = self.i32(task + field::Task_prev);
                'cycle1: loop {
                    if (self.i16(prev + field::Task_priority) as i32)
                        <= (self.i16(task + field::Task_newPriority) as i32)
                    {
                        next = self.i32(prev + field::Task_next);
                        self.put_i32(prev + field::Task_next, task);
                        self.put_i32(task + field::Task_prev, prev);
                        self.put_i32(task + field::Task_next, next);
                        self.put_i32(next + field::Task_prev, task);
                        self.put_i16(
                            task + field::Task_priority,
                            self.i16(task + field::Task_newPriority),
                        );
                        return;
                    }
                    prev = self.i32(prev + field::Task_prev);
                }
            } else {
                self.put_i16(
                    task + field::Task_priority,
                    self.i16(task + field::Task_newPriority),
                );
                return;
            }
        } else if (self.i16(self.i32(task + field::Task_next) + field::Task_priority) as i32)
            < (self.i16(task + field::Task_newPriority) as i32)
        {
            self.put_i32(prev + field::Task_next, next);
            self.put_i32(next + field::Task_prev, prev);
            next = self.i32(task + field::Task_next);
            'cycle2: loop {
                if (self.i16(next + field::Task_priority) as i32)
                    >= (self.i16(task + field::Task_newPriority) as i32)
                {
                    prev = self.i32(next + field::Task_prev);
                    self.put_i32(next + field::Task_prev, task);
                    self.put_i32(prev + field::Task_next, task);
                    self.put_i32(task + field::Task_next, next);
                    self.put_i32(task + field::Task_prev, prev);
                    self.put_i16(
                        task + field::Task_priority,
                        self.i16(task + field::Task_newPriority),
                    );
                    return;
                }
                next = self.i32(next + field::Task_next);
            }
        } else {
            self.put_i16(
                task + field::Task_priority,
                self.i16(task + field::Task_newPriority),
            );
            return;
        }
    }
    pub(crate) fn stopTasks(&self) {
        let mut task: i32 = 0;
        let mut stop: i32 = 0;
        let mut visited: i32 = 0;
        let mut index: i32 = 0;
        let count: i32 = self.i32(data::stopCount);
        if !(count != 0) {
            self.gameFree(self.i32(data::stopQueue));
            self.put_i32(data::stopQueue, 0);
            self.put_i8(data::activeTransition, 0);
            self.put_i8(data::requestedTransition, 0);
            return;
        }
        self.put_i8(data::activeTransition, 1);
        'cycle1: while visited < count {
            task = self.i32(self.i32(data::stopQueue) + index * 4);
            if task != 0 {
                stop = self.i32(task + field::Task_onStop);
                if (self.i8(data::stopPass) as i32) == (self.i8(task + field::Task_stopPass) as i32)
                {
                    if self.dispatch(stop, &[task as i32]) != 0 {
                        {
                            let place = task + field::Task_state;
                            self.put_u16(place, ((self.u16(place) as i32) & !0x8000) as u16);
                        };
                        self.put_i32(self.i32(data::stopQueue) + index * 4, 0);
                        self.put_i32(data::stopCount, self.i32(data::stopCount).wrapping_sub(1));
                    } else {
                        self.put_i8(
                            task + field::Task_stopPass,
                            self.i8(task + field::Task_stopPass).wrapping_add(1),
                        );
                    }
                }
                visited = visited.wrapping_add(1);
            }
            index = index.wrapping_add(1);
        }
        self.put_i8(data::stopPass, self.i8(data::stopPass).wrapping_add(1));
    }
    pub(crate) fn startTaskExit(&self) {
        let mut task: i32 = 0;
        let mut temp: i32 = 0;
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut k: i32 = 0;
        if !(self.i8(data::requestedTransition) != 0) {
            self.put_i8(data::requestedTransition, 2);
            self.put_u8(data::exitPass, 0);
            self.put_i32(data::exitCount, 0);
            self.put_i32(
                data::exitQueue,
                self.gameAlloc((self.i32(data::taskCount) as u32).wrapping_mul(4) as i32, 0),
            );
            self.memset(
                self.i32(data::exitQueue),
                0,
                (self.i32(data::taskCount) as u32).wrapping_mul(4),
            );
            task = self.i32(data::taskHead);
            'cycle1: while task != 0 {
                if self.i32(task + field::Task_onExit) != 0 {
                    self.put_i32(
                        self.i32(data::exitQueue) + self.i32(data::exitCount) * 4,
                        task,
                    );
                    self.put_i32(data::exitCount, self.i32(data::exitCount).wrapping_add(1));
                }
                task = self.i32(task + field::Task_next);
            }
            if self.i32(data::exitCount) >= 2 {
                if self.i32(data::exitCount) >= 50 {
                    j = 0;
                    'cycle2: while j < self.i32(data::exitCount) {
                        temp = self.i32(self.i32(data::exitQueue) + j * 4);
                        k = j - 1;
                        'cycle3: while k >= 0 {
                            if (self.i16(
                                self.i32(self.i32(data::exitQueue) + k * 4)
                                    + field::Task_exitPriority,
                            ) as i32)
                                <= (self.i16(temp + field::Task_exitPriority) as i32)
                            {
                                break 'cycle3;
                            }
                            self.put_i32(
                                self.i32(data::exitQueue) + (k + 1) * 4,
                                self.i32(self.i32(data::exitQueue) + k * 4),
                            );
                            k = k.wrapping_sub(1);
                        }
                        self.put_i32(self.i32(data::exitQueue) + (k + 1) * 4, temp);
                        j = j.wrapping_add(1);
                    }
                } else {
                    i = 0;
                    'cycle4: while i < (self.i32(data::exitCount) - 1) {
                        j = 0;
                        'cycle5: while j < ((self.i32(data::exitCount) - i) - 1) {
                            if (self.i16(
                                self.i32(self.i32(data::exitQueue) + j * 4)
                                    + field::Task_exitPriority,
                            ) as i32)
                                > (self.i16(
                                    self.i32(self.i32(data::exitQueue) + (j + 1) * 4)
                                        + field::Task_exitPriority,
                                ) as i32)
                            {
                                temp = self.i32(self.i32(data::exitQueue) + j * 4);
                                self.put_i32(
                                    self.i32(data::exitQueue) + j * 4,
                                    self.i32(self.i32(data::exitQueue) + (j + 1) * 4),
                                );
                                self.put_i32(self.i32(data::exitQueue) + (j + 1) * 4, temp);
                            }
                            j = j.wrapping_add(1);
                        }
                        i = i.wrapping_add(1);
                    }
                }
            }
        }
    }
    pub(crate) fn exitTasks(&self) {
        let mut task: i32 = 0;
        let mut finish: i32 = 0;
        let mut visited: i32 = 0;
        let mut index: i32 = 0;
        let count: i32 = self.i32(data::exitCount);
        if !(count != 0) {
            self.gameFree(self.i32(data::exitQueue));
            self.put_i32(data::exitQueue, 0);
            self.put_i8(data::activeTransition, 0);
            self.put_i8(data::requestedTransition, 0);
            return;
        }
        self.put_i8(data::activeTransition, 2);
        'cycle1: while visited < count {
            task = self.i32(self.i32(data::exitQueue) + index * 4);
            if task != 0 {
                finish = self.i32(task + field::Task_onExit);
                if (self.u8(data::exitPass) as i32) == (self.u8(task + field::Task_exitPass) as i32)
                {
                    if !(self.dispatch(finish, &[task as i32]) != 0) {
                        self.put_u8(
                            task + field::Task_exitPass,
                            self.u8(task + field::Task_exitPass).wrapping_add(1),
                        );
                    } else {
                        self.put_i32(self.i32(data::exitQueue) + index * 4, 0);
                        self.put_i32(data::exitCount, self.i32(data::exitCount).wrapping_sub(1));
                    }
                }
                visited = visited.wrapping_add(1);
            }
            index = index.wrapping_add(1);
        }
        self.put_u8(data::exitPass, self.u8(data::exitPass).wrapping_add(1));
    }
    pub(crate) fn updateSentinel(&self, task: i32) {}
    pub(crate) fn taskTransitionStatus(&self, mode: i32) -> i32 {
        if mode != 0 {
            self.put_i8(mode, self.i8(data::requestedTransition));
        }
        self.i8(data::activeTransition) as i32
    }
}
