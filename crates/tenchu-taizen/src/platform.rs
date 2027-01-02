#![allow(non_snake_case)]
use crate::Game;

impl Game {
    pub(crate) fn string(&self, p: i32) -> String {
        let memory = self.memory.borrow();
        let tail = &memory[p as usize..];
        let len = tail.iter().take(512).take_while(|&&b| b != 0).count();
        String::from_utf8_lossy(&tail[..len]).into_owned()
    }
    pub(crate) fn strcmp(&self, left: i32, right: i32) -> i32 {
        self.string(left).cmp(&self.string(right)) as i32
    }
    pub(crate) fn requestRead(
        &self,
        file: i32,
        target: i32,
        offset: i32,
        size: i32,
        ready: i32,
    ) -> i32 {
        if self.drive.replace(true) {
            return -1;
        }
        let name = self.string(file);
        let read = self.assets.read(
            self.language,
            &name,
            offset as u64,
            &mut self.memory.borrow_mut()[(target & 0x0fffffff) as usize..][..size as usize],
        );
        if let Err(err) = read {
            self.error.replace(Some(err));
            return -1;
        }
        self.put_i8(ready, 1);
        1
    }
    pub(crate) fn readDiscHeader(&self, _index: i32, file: i32) -> u32 {
        self.assets
            .file_size(self.language, &self.string(file))
            .unwrap_or(0)
    }
    pub(crate) fn sceCtrlReadBufferPositive(&self, p: i32, _count: i32) -> i32 {
        let input = self.input.get();
        self.put_u32(p, self.frame());
        self.put_u32(p + 4, u32::from(input.buttons));
        self.put_u8(p + 8, input.x);
        self.put_u8(p + 9, input.y);
        1
    }
    pub(crate) fn sceCtrlSetSamplingMode(&self, _mode: i32) -> i32 {
        1
    }
    pub(crate) fn sceKernelGetSystemTimeLow(&self) -> u32 {
        self.sceKernelGetSystemTimeWide() as u32
    }
    pub(crate) fn sceKernelGetSystemTimeWide(&self) -> i64 {
        i64::from(self.frame()) * 1_000_000 / 30
    }
    pub(crate) fn sceKernelSetAlarm(&self, _interval: u32, _callback: i32, _arg: i32) -> i32 {
        1
    }
    pub(crate) fn sceKernelDcacheWritebackAll(&self) {}
    pub(crate) fn srand(&self, seed: u32) {
        self.rng.set(seed.into());
    }
    pub(crate) fn rand(&self) -> i32 {
        // ULJS-00018, rand at 0xfb20 uses both halves of the product.
        let x = self
            .rng
            .get()
            .wrapping_mul(0x5851_f42d_4c95_7f2d)
            .wrapping_add(1);
        self.rng.set(x);
        ((x >> 32) & 0x7fff_ffff) as i32
    }
    pub(crate) fn startMusic(&self, path: i32, mode: i32) {
        if path != 0 {
            self.looping.set(mode == 0);
            self.music.replace(Some(self.string(path)));
        }
    }
    pub(crate) fn stopMusic(&self, _fade: i32) -> i32 {
        self.music.take();
        0
    }
    pub(crate) fn musicIdle(&self) -> i32 {
        i32::from(self.music.borrow().is_none())
    }
    pub(crate) fn setMusicVolume(&self, level: u8) {
        self.volume.set(level);
    }
}

impl Game {
    // These messages are diagnostics in the PSP network and sound drivers.
    pub(crate) fn printf(&self, _fmt: i32, _args: &[i32]) -> i32 {
        0
    }

    pub(crate) fn sprintf(&self, p: i32, fmt: i32, args: &[i32]) -> i32 {
        use crate::data;
        let text = match fmt {
            data::viewerMotionFormat => format!("MotionNo   :{:02} / {:02}", args[0], args[1]),
            data::viewerFrameFormat => format!("frame      :{:03} / {:03}", args[0], args[1]),
            data::viewerSpeedFormat => format!("speed {:.2}", f32::from_bits(args[0] as u32)),
            data::viewerWeaponFormat => format!("L:WEP{:02} R:WEP{:02}", args[0], args[1]),
            _ => return -1,
        };
        for (i, b) in text.bytes().chain([0]).enumerate() {
            self.put_u8(p + i as i32, b);
        }
        text.len() as i32
    }
}
