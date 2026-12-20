use super::*;
use crate::math::{IDENTITY, multiply, rotation_x, rotation_y, rotation_z, transform};
use std::f32::consts::TAU;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Line {
    task: [u32; 8],
    origin: Vector,
    corners: [Vector; 4],
    velocity: [Vector; 4],
    angles: Vector,
    alpha: u8,
    pad: u8,
    life: i16,
    phase: i16,
    reserved: i16,
}

fn rotate(point: Vector, [x, y, z, _]: Vector, center: Option<Vector>) -> Vector {
    let mut m = IDENTITY;
    m[3] = point;
    m = multiply(m, rotation_x(x));
    m = multiply(m, rotation_y(y));
    if z.to_bits() != 0 {
        m = multiply(m, rotation_z(z));
    }
    if let Some(origin) = center {
        let mut shift = IDENTITY;
        shift[3][..3].copy_from_slice(&origin[..3]);
        m = multiply(m, shift);
    }
    transform(&m, point)
}

impl Line {
    fn advance(&mut self) {
        if self.life >= 40 {
            return;
        }
        for (v, p) in self.velocity.iter_mut().zip(&mut self.corners) {
            if self.life < 27 {
                for x in &mut v[..3] {
                    *x *= 0.8;
                }
            }
            v[3] = 0.;
            for (x, d) in p.iter_mut().zip(v) {
                *x += *d;
            }
        }
        self.alpha = self
            .alpha
            .saturating_sub(if self.alpha > 12 { 4 } else { 1 });
    }
    fn draw(&self, view: &mut View, left: f32) {
        if self.life < 40 {
            let uv =
                Vertex::square(0., [left, 31., left + 31., 0.]).map(|v| [v.u / 256., v.v / 256.]);
            view.centered_quad(
                self.corners.map(|[x, y, z, _]| Vec3::new(x, -y, z)),
                uv,
                u32::from(self.alpha) << 24 | 0xffffff,
                Material::Add(6),
            );
        }
    }
}

pub(super) fn step<S>(host: &mut Host<S>, ram: &mut Memory<'_>, blast: &Blast<'_>) -> Result<bool> {
    let mut lines = ram.read::<[Line; 20]>(blast.id)?;
    let late = blast.layer == Late;
    let mut select = false;
    if lines[0].phase == 0 {
        if !blast.update {
            return Ok(false);
        }
        let start = if late { 85 } else { 45 };
        let origin = lines[0].origin;
        let tables = &host.files.ordnance;
        for line in &mut lines {
            line.life = host.rng.below(10) as i16 + start;
            line.alpha = 96;
            line.angles = super::super::scatter(&mut host.rng, TAU);
            line.angles[3] = 1.;
            line.corners = tables.corners.map(|v| rotate(v, line.angles, Some(origin)));
            line.velocity = tables.velocity.map(|v| rotate(v, line.angles, None));
        }
        lines[0].life = start;
        lines[19].life = start + 10;
        lines[0].phase = 1;
    } else {
        if blast.update {
            for line in &mut lines {
                line.advance();
            }
        }
        select = blast.draw(ram, |view| {
            for line in &lines {
                line.draw(view, if late { 128. } else { 192. });
            }
        })?;
    }
    if blast.update {
        for line in &mut lines {
            if line.life > 0 {
                line.life -= 1;
            }
        }
        ram.write(blast.id, bytes_of(&lines))?;
        if lines[19].life == 0 {
            Tasks::destroy(ram, blast.id)?;
        }
    }
    Ok(select)
}
