use crate::Game;
use std::cell::Cell;

pub(crate) struct Locals<'a> {
    top: &'a Cell<i32>,
    base: i32,
}
impl Drop for Locals<'_> {
    fn drop(&mut self) {
        self.top.set(self.base);
    }
}
impl Locals<'_> {
    pub(crate) fn at(&self, offset: i32) -> i32 {
        self.base + offset
    }
}

macro_rules! access {
    ($read:ident, $write:ident) => {
        #[inline]
        pub(crate) fn $read(&self, offset: i32) -> $read {
            let start = (offset & 0x0fff_ffff) as usize;
            let end = start + size_of::<$read>();
            <$read>::from_le_bytes(self.memory.borrow()[start..end].try_into().unwrap())
        }
        #[inline]
        pub(crate) fn $write(&self, offset: i32, value: $read) -> $read {
            let start = (offset & 0x0fff_ffff) as usize;
            let end = start + size_of::<$read>();
            self.memory.borrow_mut()[start..end].copy_from_slice(&value.to_le_bytes());
            value
        }
    };
}
impl Game {
    access!(u8, put_u8);
    access!(i8, put_i8);
    access!(u16, put_u16);
    access!(i16, put_i16);
    access!(u32, put_u32);
    access!(i32, put_i32);
    access!(f32, put_f32);
    access!(u64, put_u64);

    pub(crate) fn locals(&self, bytes: i32) -> Locals<'_> {
        let base = self.top.get();
        self.top.set(base + bytes);
        Locals {
            top: &self.top,
            base,
        }
    }
    pub(crate) fn memset(&self, p: i32, value: i32, size: u32) -> i32 {
        self.memory.borrow_mut()[(p & 0x0fff_ffff) as usize..][..size as usize].fill(value as u8);
        p
    }
    pub(crate) fn memcpy(&self, dest: i32, src: i32, size: u32) -> i32 {
        self.memory.borrow_mut().copy_within(
            (src & 0x0fff_ffff) as usize..(src & 0x0fff_ffff) as usize + size as usize,
            (dest & 0x0fff_ffff) as usize,
        );
        dest
    }
    pub(crate) fn memcmp(&self, left: i32, right: i32, size: u32) -> i32 {
        let bytes = self.memory.borrow();
        bytes[left as usize..][..size as usize].cmp(&bytes[right as usize..][..size as usize])
            as i32
    }
}
