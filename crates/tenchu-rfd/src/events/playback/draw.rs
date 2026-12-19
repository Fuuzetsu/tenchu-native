use super::*;
use crate::{
    Pad,
    graphics::{
        packet::TexturedPacket,
        queue::{Blend, Queue},
    },
};

pub(super) fn blackout(q: &mut Queue, packet: &mut [u32; 19]) {
    let bounds = [[0x6c00, 0x7880, 0xfffff0, 0], [0x9400, 0x8780, 0xfffff0, 0]];
    for i in 0..4 {
        packet[i * 4] = bounds[i % 2][0] as u32;
        packet[i * 4 + 1] = bounds[i / 2][1] as u32;
        packet[i * 4 + 2] = 0xfffff0;
    }
    packet[16] = 0xff000000;
    packet[18] = 0;
    q.blend = Blend::Translucent;
    q.rectangle(bounds, packet[16], 0);
}

impl<S: ReadAt> Tick<'_, '_, S> {
    pub(super) fn blackout(&mut self) {
        blackout(&mut self.host.graphics.queue, &mut self.m.blackout);
    }
    pub(super) fn subtitles(&mut self, held: bool) -> Result<()> {
        if self.s.subtitles != 0 && self.m.flags & SHOW_TEXT != 0 {
            self.film
                .captions
                .draw(self.host, self.ram, &self.m, self.s.japanese != 0, held)?;
        }
        Ok(())
    }
    pub(super) fn image(&mut self) -> Result<()> {
        if self.flags & IMAGE == 0 {
            return Ok(());
        }
        let q = &mut self.host.graphics.queue;
        q.blend = Blend::Translucent;
        // The offline build leaves all four image bindings empty.
        q.select(0)?;
        let packet = TexturedPacket::rectangle(
            [0x6c00, 0x7900, 0x9400, 0x8700],
            [0, 0, 640 << 4, 448 << 4],
            0xfffff0,
            0x80808080,
        );
        q.textured(&packet, false);
        Ok(())
    }
    fn draw_choices(&mut self, selected: usize) -> Result<()> {
        let cursor = &mut self.m.cursor;
        let q = &mut self.host.graphics.queue;
        q.select(133)?;
        q.blend = Blend::Additive;
        cursor.flags = 0x40;
        for point in &mut cursor.corners {
            point[2] = 0xffffff;
        }
        for (i, [x, y]) in self.film.positions.into_iter().enumerate() {
            cursor.rgba = if i == selected {
                0x80808080
            } else {
                0x40808080
            };
            let v = (i as i16) << 6;
            cursor.region([0, v << 4, 512 << 4, (v + 63) << 4]);
            cursor.bounds(x + 0x6c0, y + 0x788, 512, 32);
            q.sprite(cursor);
        }
        cursor.rgba = 0x80808080;
        cursor.region([0, 128 << 4, 512 << 4, 191 << 4]);
        cursor.bounds(0x6e8, 0x848, 512, 32);
        q.sprite(cursor);
        let [x, y] = self.film.positions[selected];
        cursor.flags = 0x158;
        cursor.region([0, 0, 32 << 4, 32 << 4]);
        cursor.bounds(x + 0x6a0, y + 0x790, 32, 16);
        for point in &mut cursor.corners {
            point[2] = 0xfffff0;
        }
        q.select(132)?;
        q.blend = Blend::Translucent;
        q.sprite(cursor);
        Ok(())
    }
    pub(super) fn choose(&mut self) -> Result<()> {
        if self.flags & CHOICE == 0 {
            return Ok(());
        }
        let s = self.s;
        let keys = s.keys;
        self.ram.write(s.force, bytes_of(&1i32))?;
        let before = self.ram.read::<u16>(s.choice)?;
        let choice = if keys & u32::from(Pad::UP) != 0 {
            0
        } else if keys & u32::from(Pad::DOWN) != 0 {
            1
        } else {
            before
        };
        if choice != before {
            self.host.audio.stereo(22, Some(17), false, [0x3fff; 2]);
            self.ram.write(s.choice, bytes_of(&choice))?;
        }
        self.draw_choices(choice.into())?;
        if keys & u32::from(Pad::A) != 0 {
            self.host.audio.stereo(39, Some(17), false, [0x3fff; 2]);
            self.flags = (self.flags & !CHOICE) | CHANGE_CUT;
            self.m.next_cut = self.m.choices[usize::from(choice)];
            let at = s.route + s.layout;
            let route = self.ram.read::<u8>(at)?;
            let bit = (1u32 << s.stage) as u8;
            let value = if choice == 0 {
                self.m.last = self.m.end_a;
                route | bit
            } else {
                self.m.last = self.m.end_b;
                route & !bit
            };
            self.ram.write(at, &[value])?;
            self.host.graphics.overlay.fade.start(15, FROM_HALF_BLACK);
            self.ram.write(s.force, &[0; 4])?;
        }
        Ok(())
    }
}
