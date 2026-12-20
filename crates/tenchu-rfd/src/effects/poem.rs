//! Five columns peel from right to left. The six edge samples join
//! each moving strip to the last completely exposed column.
use super::rites::schedule;
use crate::{
    graphics::queue::{Blend, Queue},
    host::{Host, Memory, op},
    tasks::Tasks,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::Result;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Poem {
    phase: i32,
    frame: i32,
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
    width: f32,
    height: f32,
    u: f32,
    alpha: f32,
    layers: u32,
    edge: [f32; 6],
    angle: i32,
    stop: i32,
}

pub(crate) fn start<S>(host: &mut Host<S>, ram: &mut Memory<'_>) -> Result<u32> {
    schedule(
        host,
        ram,
        *b"poem",
        [op::StepPoem, op::DrawPoem],
        &Poem::zeroed(),
    )
}

impl Poem {
    fn advance(&mut self) {
        if self.phase == 0 {
            self.left = 575.;
            self.right = 575.;
            self.top = 45.;
            self.bottom = 301.;
            self.alpha = 255.;
            self.width = 51.2;
            self.height = 256.;
            self.u = 1.;
            self.edge.fill(575.);
            self.phase = 1;
        }
        self.frame += 1;
        match self.phase {
            1 if self.frame == 20 => self.phase = 2,
            2..=6 => {
                self.layers |= 1;
                let column = self.phase - 1;
                let start = 575. - self.width * (column - 1) as f32;
                let finish = 575. - self.width * column as f32;
                self.edge.copy_within(0..4, 1);
                self.edge[0] = if self.angle < 90 {
                    let wave = (self.angle as f32 * 0.017453292).sin();
                    self.angle += 5;
                    start - wave * self.width
                } else {
                    finish
                };
                if self.frame == 20 + 24 * column {
                    if column == 5 {
                        self.layers = 2;
                        self.left = 319.;
                    } else {
                        self.layers |= 2;
                        self.left = finish;
                        self.edge.fill(finish);
                        self.angle = 0;
                    }
                    self.u -= 0.2;
                    self.phase += 1;
                }
            }
            7 if self.frame == 200 => self.phase = 8,
            8 => {
                self.alpha -= 2.125;
                if self.alpha < 150. {
                    self.width += 0.35428572;
                    self.height += 1.7714286;
                    self.left = self.right - self.width * 5.;
                    self.bottom = self.top + self.height;
                }
                if self.frame == 320 {
                    self.stop = 1;
                }
            }
            _ => {}
        }
    }

    fn draw(&self, queue: &mut Queue) -> Result<()> {
        if self.layers == 0 {
            return Ok(());
        }
        queue.blend = Blend::Translucent;
        queue.select(252)?;
        let depth = 0xffffff as f32 / 150994944.;
        let color = |a: f32| u32::from(a as u8) << 24 | 0x808080;
        if self.layers & 1 != 0 {
            for i in 0..5 {
                let l = self.edge[i];
                let r = self.edge[i + 1];
                let colors = [i, i + 1].map(|k| color(k as f32 / 5. * 128.));
                queue.screen_gradient(
                    [l, self.top, r, self.bottom],
                    depth,
                    colors,
                    [(l - 319.) / 256., 0., (r - 319.) / 256., 1.],
                );
            }
        }
        if self.layers & 2 != 0 {
            queue.screen_sprite(
                [self.left, self.top, self.right, self.bottom],
                depth,
                color(self.alpha / 2.),
                [self.u, 0., 1., 1.],
            );
        }
        Ok(())
    }
}

pub(super) fn step<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    end: bool,
    advance: bool,
) -> Result<()> {
    let mut poem = ram.read::<Poem>(id + 32)?;
    if advance {
        if end || poem.stop != 0 {
            return Tasks::destroy(ram, id);
        }
        poem.advance();
        ram.write(id + 32, bytes_of(&poem))?;
    }
    poem.draw(&mut host.graphics.queue)
}
