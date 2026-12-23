//! Objective counters and split-screen clocks. Only formatted numbers
//! overwrite the shared text buffer, including their trailing zero.
use super::Objective;
use crate::host::Memory;
use crate::{
    graphics::{
        packet::Sprite,
        queue::{Blend, Queue},
        text::{Style, Text},
    },
    host::Host,
};
use bytemuck::Zeroable;
use tenchu_assets::Result;
use tenchu_assets::darkness::hud::Font;

struct Display<'a, 'b> {
    text: &'a mut Text,
    queue: &'a mut Queue,
    font: &'a Font,
    japanese: bool,
    ram: &'a mut Memory<'b>,
    buffer: u32,
}

impl Display<'_, '_> {
    fn draw(&mut self, x: i32, y: i32, value: &str, color: u32) -> Result<()> {
        let style = Style {
            x,
            y,
            size: 0,
            color,
        };
        let draw = if color == 0 {
            Text::narrow
        } else {
            Text::colored
        };
        draw(
            self.text,
            self.queue,
            self.font,
            value.as_bytes(),
            style,
            false,
            self.japanese,
        )
    }

    fn number(&mut self, x: i32, y: i32, value: &str, color: u32) -> Result<()> {
        self.ram.write(self.buffer, value.as_bytes())?;
        self.ram.write(self.buffer + value.len() as u32, &[0])?;
        self.draw(x, y, value, color)
    }

    fn items(&mut self, x: i32, y: i32, count: i32) -> Result<()> {
        self.queue.select(3)?;
        self.queue.blend = Blend::Translucent;
        let mut sprite = Sprite {
            rgba: 0x80808080,
            flags: 0x118,
            texture: 3,
            ..Sprite::zeroed()
        };
        sprite.bounds(x - 8 + 1728, y + 17 + 1936, 32, 16);
        for point in &mut sprite.corners {
            point[2] = 0xfffffe;
            point[3] = 1f32.to_bits() as i32;
        }
        sprite.region([128 << 4, 129 << 4, 159 << 4, 161 << 4]);
        self.queue.sprite(&sprite);
        self.number(x + 32, y + 18, &count.to_string(), 0)?;
        self.number(x + 68, y + 18, "6", 0)?;
        self.draw(x + 50, y + 18, "/", 0)
    }

    fn status(&mut self, stage: u32, event: Objective, fps: i32, connected: bool) -> Result<()> {
        if stage == 22 {
            let (x, y) = if connected { (500, 15) } else { (276, 144) };
            self.number(x, y, &format!("{:3}", event.second), 0)?;
            self.number(x + 72, y, "240", 0)?;
            return self.draw(x + 54, y, "/", 0);
        }
        let frames = event.time;
        if matches!(stage, 20 | 23) && frames <= 0 {
            return Ok(());
        }
        let stopwatch = stage == 20;
        let (x, y) = if stage == 7 {
            (500, 15)
        } else if !connected {
            (276, 120)
        } else if stopwatch {
            (472, 15)
        } else {
            (500, 15)
        };
        let minutes = frames / 60 / fps;
        let seconds = frames / fps % 60;
        let warn = match stage {
            7 => minutes < 1,
            10 | 20 => minutes < 1 && seconds < 30,
            _ => minutes >= 10,
        };
        let color = if warn { 0x80000080 } else { 0x80808080 };
        self.text.page = 0;
        self.number(x, y, &format!("{minutes:2}"), color)?;
        self.number(x + 54, y, &format!("{seconds:02}"), color)?;
        if stopwatch {
            let centis = frames.wrapping_mul(100) / fps % 100;
            self.number(x + 108, y, &format!("{centis:02}"), color)?;
        }
        self.draw(x + 36, y, ":", color)?;
        match stage {
            20 => self.draw(x + 90, y, ".", color),
            23 => self.items(x, y, i32::from(event.first) + i32::from(event.second)),
            _ => Ok(()),
        }
    }
}

impl<S> Host<S> {
    pub(crate) fn objective_display(
        &mut self,
        ram: &mut Memory<'_>,
        event: u32,
        stage: u32,
        config: u32,
    ) -> Result<u32> {
        let event = ram.read(event + 60)?;
        let config = ram.read(config)?;
        self.draw_objective(ram, event, stage, config)?;
        Ok(0)
    }

    pub(super) fn draw_objective(
        &mut self,
        ram: &mut Memory<'_>,
        event: Objective,
        stage: u32,
        [pal, connected, japanese, buffer]: [u32; 4],
    ) -> Result<()> {
        let layer = self.graphics.queue.layer;
        if stage != 7 && connected == 0 {
            self.graphics.queue.layer = crate::EffectLayer::SplitStatus;
        }
        let result = Display {
            text: &mut self.graphics.text,
            queue: &mut self.graphics.queue,
            font: &self.files.hud.font,
            japanese: japanese != 0,
            ram,
            buffer,
        }
        .status(stage, event, if pal != 0 { 50 } else { 60 }, connected != 0);
        self.graphics.queue.layer = layer;
        result
    }
}
