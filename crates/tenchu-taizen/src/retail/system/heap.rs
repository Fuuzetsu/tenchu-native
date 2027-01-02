use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn resetHeapSlots(&self) {
        let mut i: i32 = 0;
        'cycle1: while i < 5 {
            self.put_i32(data::heapSlotIds + i * 4, -1);
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle2: while i < 5 {
            self.put_i32(data::heapSlots + i * 4, 0);
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn initGameHeap(&self, memory: i32, size: i32) {
        self.put_i32(data::heapCapacity, size);
        self.put_i32(data::heapUsed, 0);
        self.put_i32(data::heapStart, memory);
        self.put_i32(data::heapHead, memory);
        self.insertHeapBlock(memory, 0, 0, 128, 128 - 32, 8);
    }
    pub(crate) fn heapTag(&self, arg_memory: i32) -> i32 {
        let locals = self.locals(16);
        let memory = locals.at(0);
        self.put_i32(memory, arg_memory);
        self.i32(memory) - 1 * 4
    }
    pub(crate) fn blockFromPayload(&self, memory: i32, tag: i32) -> i32 {
        if ((self.u16(tag + field::HeapTag_flags) as i32) & 1) != 0 {
            return memory - 128 * 1;
        }
        memory - 32 * 1
    }
    pub(crate) fn gameAlloc(&self, size: i32, mode: i32) -> i32 {
        let mut prev: i32 = 0;
        let mut next: i32 = 0;
        let mut p: i32 = 0;
        let mut total: i32 = 0;
        let mut bytes: i32 = 0;
        let mut flags: u16 = 0;
        let mut block_id = 35;
        'jump: loop {
            match block_id {
                0 => {
                    break;
                }
                1 => {
                    block_id = 0;
                    continue 'jump;
                }
                2 => {
                    return 0;
                    block_id = 1;
                    continue 'jump;
                }
                3 => {
                    return self.insertHeapBlock(p, prev, 0, total, size, flags);
                    block_id = 2;
                    continue 'jump;
                }
                4 => {
                    p = ((p as u32).wrapping_add(63) & ((!63) as u32)) as i32;
                    block_id = 3;
                    continue 'jump;
                }
                5 => block_id = if ((flags as i32) & 32) != 0 { 4 } else { 3 },
                6 => {
                    p = prev;
                    p = p + self.i32(prev + field::HeapBlock_size) * 1;
                    block_id = 5;
                    continue 'jump;
                }
                7 => {
                    block_id = 2;
                    continue 'jump;
                    block_id = 6;
                    continue 'jump;
                }
                8 => {
                    block_id = if (self.i32(data::heapStart) + self.i32(data::heapCapacity) * 1) < p
                    {
                        7
                    } else {
                        6
                    };
                }
                9 => {
                    p = p + self.i32(prev + field::HeapBlock_size) * 1;
                    p = p + total;
                    block_id = 8;
                    continue 'jump;
                }
                10 => {
                    p = ((p as u32).wrapping_add(63) & ((!63) as u32)) as i32;
                    block_id = 9;
                    continue 'jump;
                }
                11 => block_id = if ((flags as i32) & 32) != 0 { 10 } else { 9 },
                12 => {
                    p = prev;
                    block_id = 11;
                    continue 'jump;
                }
                13 => {
                    block_id = if {
                        next = self.i32(prev + field::HeapBlock_next);
                        next
                    } != 0
                    {
                        23
                    } else {
                        12
                    };
                }
                14 => {
                    prev = next;
                    block_id = 13;
                    continue 'jump;
                }
                15 => {
                    return self.insertHeapBlock(p, prev, next, total, size, flags);
                    block_id = 14;
                    continue 'jump;
                }
                16 => {
                    p = ((p as u32).wrapping_add(63) & ((!63) as u32)) as i32;
                    block_id = 15;
                    continue 'jump;
                }
                17 => block_id = if ((flags as i32) & 32) != 0 { 16 } else { 15 },
                18 => {
                    p = prev;
                    p = p + self.i32(prev + field::HeapBlock_size) * 1;
                    block_id = 17;
                    continue 'jump;
                }
                19 => block_id = if p <= next { 18 } else { 14 },
                20 => {
                    p = p + self.i32(prev + field::HeapBlock_size) * 1;
                    p = p + total;
                    block_id = 19;
                    continue 'jump;
                }
                21 => {
                    p = ((p as u32).wrapping_add(63) & ((!63) as u32)) as i32;
                    block_id = 20;
                    continue 'jump;
                }
                22 => block_id = if ((flags as i32) & 32) != 0 { 21 } else { 20 },
                23 => {
                    p = prev;
                    block_id = 22;
                    continue 'jump;
                }
                24 => {
                    prev = self.i32(data::heapHead);
                    block_id = 13;
                    continue 'jump;
                }
                25 => {
                    block_id = 2;
                    continue 'jump;
                    block_id = 24;
                    continue 'jump;
                }
                26 => {
                    block_id = if (self.i32(data::heapCapacity) - self.i32(data::heapUsed)) < total
                    {
                        25
                    } else {
                        24
                    };
                }
                27 => {
                    total = total * 128;
                    block_id = 26;
                    continue 'jump;
                }
                28 => {
                    total = total.wrapping_add(1);
                    block_id = 27;
                    continue 'jump;
                }
                29 => block_id = if (bytes % 128) != 0 { 28 } else { 27 },
                30 => {
                    total = bytes / 128;
                    block_id = 29;
                    continue 'jump;
                }
                31 => {
                    flags = ((flags as i32) | 1) as u16;
                    bytes = bytes + 128;
                    block_id = 30;
                    continue 'jump;
                }
                32 => {
                    flags = ((flags as i32) | (1 | 32)) as u16;
                    bytes = bytes + 128;
                    block_id = 30;
                    continue 'jump;
                }
                33 => block_id = if mode == 2 { 32 } else { 30 },
                34 => block_id = if mode == 1 { 31 } else { 33 },
                35 => {
                    flags = 0;
                    bytes = size + 32;
                    block_id = 34;
                    continue 'jump;
                }
                _ => unreachable!(),
            }
        }
        0
    }
    pub(crate) fn gameRealloc(&self, memory: i32, size: i32, mode: i32) -> i32 {
        let mut block: i32 = 0;
        let mut next: i32 = 0;
        let mut replacement: i32 = 0;
        let mut tag: i32 = 0;
        let mut newTag: i32 = 0;
        let mut p: i32 = 0;
        let mut available: u32 = 0;
        let mut total: i32 = 0;
        let mut bytes: i32 = 0;
        let mut result: i32 = 0;
        if !(size != 0) {
            self.gameFree(memory);
            return 0;
        }
        if !(memory != 0) {
            return self.gameAlloc(size, mode);
        }
        tag = self.heapTag(memory);
        block = self.blockFromPayload(memory, tag);
        if mode
            != (if ((self.u16(tag + field::HeapTag_flags) as i32) & 1) != 0 {
                1
            } else {
                0
            })
        {
            return 0;
        }
        bytes = size + 32;
        if mode == 1 {
            bytes = bytes + 128;
        }
        total = bytes / 128;
        if (bytes % 128) != 0 {
            total = total.wrapping_add(1);
        }
        total = total * 128;
        if ((self.u16(tag + field::HeapTag_flags) as i32) & 1) != 0 {
            available = (self.i32(block + field::HeapBlock_size) - 128) as u32;
        } else {
            available = (self.i32(block + field::HeapBlock_size) - 32) as u32
        }
        if available >= (size as u32) {
            if self.i32(block + field::HeapBlock_size) > total {
                {
                    let place = data::heapUsed;
                    self.put_i32(
                        place,
                        self.i32(place) - (self.i32(block + field::HeapBlock_size) - total),
                    );
                };
                self.put_i32(block + field::HeapBlock_size, total);
            }
            self.put_i32(block + field::HeapBlock_requested, size);
            return memory;
        }
        if !({
            next = self.i32(block + field::HeapBlock_next);
            next
        } != 0)
        {
            if (self.i32(data::heapStart) + self.i32(data::heapCapacity) * 1) >= (block + total) {
                self.put_i32(block + field::HeapBlock_size, total);
                self.put_i32(block + field::HeapBlock_requested, size);
                return memory;
            }
        } else {
            p = block;
            p = p + self.i32(block + field::HeapBlock_size) * 1;
            p = p + total;
            if next >= p {
                self.put_i32(block + field::HeapBlock_size, total);
                self.put_i32(block + field::HeapBlock_requested, size);
                return memory;
            }
        }
        if {
            result = self.gameAlloc(size, mode);
            result
        } != 0
        {
            newTag = result - 1 * 4;
            replacement = self.blockFromPayload(result, newTag);
            self.put_i32(
                replacement + field::HeapBlock_owner,
                self.i32(block + field::HeapBlock_owner),
            );
            {
                let place = newTag + field::HeapTag_flags;
                self.put_u16(
                    place,
                    ((self.u16(place) as i32)
                        | ((((self.u16(tag + field::HeapTag_flags) as i32) & 28) as u16) as i32))
                        as u16,
                );
            };
            self.memcpy(
                result,
                memory,
                self.i32(block + field::HeapBlock_requested) as u32,
            );
            self.gameFree(memory);
            return result;
        }
        0
    }
    pub(crate) fn insertHeapBlock(
        &self,
        block: i32,
        prev: i32,
        next: i32,
        size: i32,
        requested: i32,
        flags: u16,
    ) -> i32 {
        let mut payload: i32 = 0;
        self.put_i32(block + field::HeapBlock_prev, prev);
        self.put_i32(block + field::HeapBlock_next, next);
        self.put_i32(block + field::HeapBlock_size, size);
        self.put_i32(block + field::HeapBlock_requested, requested);
        self.put_i32(block + field::HeapBlock_owner, 0);
        self.put_i16(block + field::HeapBlock_slot, -1);
        self.put_u16(block + field::HeapBlock_flags, flags);
        payload = block;
        if ((flags as i32) & 32) != 0 {
            payload = payload + 128;
        } else if ((flags as i32) & 1) != 0 {
            payload = payload + 128;
        } else {
            payload = payload + 32
        }
        self.put_u16((payload + (-1) * 4) + field::HeapTag_flags, flags);
        if prev != 0 {
            self.put_i32(prev + field::HeapBlock_next, block);
        }
        if next != 0 {
            self.put_i32(next + field::HeapBlock_prev, block);
        }
        {
            let place = data::heapUsed;
            self.put_i32(place, self.i32(place) + size);
        };
        payload
    }
    pub(crate) fn gameFree(&self, mut memory: i32) {
        let mut block: i32 = 0;
        let mut prev: i32 = 0;
        let mut next: i32 = 0;
        let mut tag: i32 = 0;
        memory = ((memory as u32) & 0xfffffff) as i32;
        tag = self.heapTag(memory);
        if ((self.u16(tag + field::HeapTag_flags) as i32) & 8) != 0 {
            return;
        }
        block = self.blockFromPayload(memory, tag);
        prev = self.i32(block + field::HeapBlock_prev);
        next = self.i32(block + field::HeapBlock_next);
        if prev != 0 {
            self.put_i32(prev + field::HeapBlock_next, next);
        }
        if next != 0 {
            self.put_i32(next + field::HeapBlock_prev, prev);
        }
        {
            let place = data::heapUsed;
            self.put_i32(
                place,
                self.i32(place) - self.i32(block + field::HeapBlock_size),
            );
        };
    }
}
