//! MPEG-2 frame and field motion compensation (H.262 clause 7.6).
use super::{BACKWARD, Bits, FORWARD, Header, Picture, Result};

pub(super) type References<'a> = [Option<&'a Picture>; 2];

#[derive(Clone, Copy, Default)]
struct Vector {
    dx: i32,
    dy: i32,
    select: usize,
}

#[derive(Default)]
pub(super) struct Motion {
    predictors: [[Vector; 2]; 2],
    vectors: [[Vector; 2]; 2],
    directions: u8,
    field: bool,
    dual: bool,
}

impl Motion {
    pub fn skipped(&mut self, kind: u8) {
        if kind == 2 {
            *self = Self::default();
            self.directions = FORWARD;
        } else {
            self.field = false;
            self.vectors = self.predictors;
        }
    }

    pub fn read(
        &mut self,
        bits: &mut Bits<'_>,
        flags: u8,
        mode: usize,
        header: &Header,
    ) -> Result<()> {
        self.directions = flags & (FORWARD | BACKWARD);
        if self.directions == 0 {
            self.skipped(2);
            return Ok(());
        }
        self.field = mode != 2;
        self.dual = mode == 3;
        if mode == 0 || self.dual && header.kind != 2 {
            return Err("Invalid MPEG-2 motion type".into());
        }
        for (direction, mask) in [FORWARD, BACKWARD].into_iter().enumerate() {
            if flags & mask == 0 {
                continue;
            }
            let prediction = &mut self.predictors[direction];
            let [fx, fy] = header.f_code[direction];
            let count = if mode == 1 { 2 } else { 1 };
            for (field, pred) in prediction.iter_mut().enumerate().take(count) {
                let select = if mode == 1 { bits.get(1)? } else { 0 };
                let dx = component(bits, pred.dx, fx)?;
                let dmx = if self.dual { differential(bits)? } else { 0 };
                let dy = component(bits, pred.dy >> usize::from(self.field), fy)?;
                let dmy = if self.dual { differential(bits)? } else { 0 };
                *pred = Vector {
                    dx,
                    dy: dy << usize::from(self.field),
                    // A skipped B macroblock in a frame picture uses frame vectors.
                    select: 0,
                };
                self.vectors[direction][field] = Vector { dx, dy, select };
                if self.dual {
                    self.directions = FORWARD | BACKWARD;
                    self.vectors[0][1] = Vector { dx, dy, select: 1 };
                    for parity in 0..2 {
                        let m = if (parity == 0) == header.top_first {
                            1
                        } else {
                            3
                        };
                        let scaled = |v: i32| (m * v + i32::from(v > 0)) >> 1;
                        self.vectors[1][parity] = Vector {
                            dx: scaled(dx) + dmx,
                            dy: scaled(dy) + dmy + if parity == 0 { -1 } else { 1 },
                            select: 1 - parity,
                        };
                    }
                }
            }
            if count == 1 {
                prediction[1] = prediction[0];
            }
        }
        Ok(())
    }

    pub fn predict(
        &self,
        address: usize,
        output: &mut Picture,
        references: References<'_>,
    ) -> Result<()> {
        let mut average = false;
        for (dir, flag) in [FORWARD, BACKWARD].into_iter().enumerate() {
            if self.directions & flag == 0 {
                continue;
            }
            let picture = references[if self.dual { 0 } else { dir }]
                .ok_or("Absent MPEG-2 reference picture")?;
            let fields = if self.field { 2 } else { 1 };
            for parity in 0..fields {
                let vector = self.vectors[dir][parity];
                for channel in 0..3 {
                    let factor = if channel == 0 { 1 } else { 2 };
                    let size = 16 / factor;
                    let columns = output.width / 16;
                    let block = Rectangle {
                        x: address % columns * size,
                        y: address / columns * size,
                        size,
                        width: output.width / factor,
                        height: output.height / factor,
                        step: fields,
                        parity,
                    };
                    block.fill(
                        &mut output.planes[channel],
                        &picture.planes[channel],
                        Vector {
                            dx: vector.dx / factor as i32,
                            dy: vector.dy / factor as i32,
                            select: vector.select,
                        },
                        average,
                    );
                }
            }
            average = true;
        }
        Ok(())
    }
}

fn differential(bits: &mut Bits<'_>) -> Result<i32> {
    Ok(if !bits.flag()? {
        0
    } else if bits.flag()? {
        -1
    } else {
        1
    })
}

fn component(bits: &mut Bits<'_>, prediction: i32, f_code: usize) -> Result<i32> {
    if !(1..=9).contains(&f_code) {
        return Err("Invalid MPEG-2 motion range".into());
    }
    if bits.flag()? {
        return Ok(prediction);
    }
    let (length, end) = match bits.peek(10) {
        512.. => (1, 2),
        256.. => (2, 3),
        128.. => (3, 4),
        96.. => (5, 7),
        48.. => (6, 10),
        36.. => (8, 19),
        24.. => (9, 28),
        _ => return Err("Invalid MPEG-2 motion code".into()),
    };
    let magnitude = end - bits.get(length)? as i32;
    let negative = bits.flag()?;
    let shift = f_code - 1;
    let residual = if shift == 0 {
        0
    } else {
        bits.get(shift)? as i32
    };
    let delta = ((magnitude - 1) << shift) + residual + 1;
    let limit = 16 << shift;
    let value = prediction + if negative { -delta } else { delta };
    Ok(((value + limit) & (2 * limit - 1)) - limit)
}

struct Rectangle {
    x: usize,
    y: usize,
    size: usize,
    width: usize,
    height: usize,
    step: usize,
    parity: usize,
}

impl Rectangle {
    fn fill(&self, output: &mut [u8], reference: &[u8], vector: Vector, average: bool) {
        let dx = vector.dx >> 1;
        let dy = vector.dy >> 1;
        let frac_x = vector.dx & 1;
        let frac_y = vector.dy & 1;
        let max_x = self.width as i32 - 1;
        let max_y = (self.height / self.step) as i32 - 1;
        let at = |y: i32| (y.clamp(0, max_y) as usize * self.step + vector.select) * self.width;
        for row in (0..self.size).step_by(self.step) {
            let y = ((self.y + row) / self.step) as i32 + dy;
            let top = at(y);
            let bottom = at(y + frac_y);
            let offset = (self.y + row + self.parity) * self.width + self.x;
            for (i, pixel) in output[offset..offset + self.size].iter_mut().enumerate() {
                let x = (self.x + i) as i32 + dx;
                let left = x.clamp(0, max_x) as usize;
                let right = (x + frac_x).clamp(0, max_x) as usize;
                let sum = u16::from(reference[top + left])
                    + u16::from(reference[top + right])
                    + u16::from(reference[bottom + left])
                    + u16::from(reference[bottom + right]);
                let value = (sum + 2) >> 2;
                *pixel = if average {
                    ((u16::from(*pixel) + value + 1) >> 1) as u8
                } else {
                    value as u8
                };
            }
        }
    }
}
