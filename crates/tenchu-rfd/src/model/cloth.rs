//! Attachment motion. Each spring is visited at most once, in mesh order.
mod build;
mod light;
mod position;
pub(crate) mod stage;
use super::*;
pub(crate) use position::enable;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Vertex {
    position: [f32; 3],
    color: u32,
    uv: [f32; 2],
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Point {
    velocity: [f32; 3],
    normal: [f32; 3],
    rest: [f32; 6],
    adjacent: [u16; 6],
    pinned: i8,
    visited: i8,
    reserved: u16,
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Cloth {
    mesh: [Vertex; 128],
    points: [Point; 128],
    indices: [u16; 768],
    count: i32,
    index_count: i32,
    damping: f32,
    gravity: f32,
    palette: i32,
    reserved: u32,
    floor: f32,
    reserved2: u32,
    grid: i8,
    pins: i8,
    columns: i8,
    rows: i8,
    width: f32,
    height: f32,
    device: u32,
    movement: [f32; 3],
    anchor: [f32; 3],
    reserved3: [u32; 2],
    transform: Matrix,
    soft: i8,
    views: i8,
    right_view: i8,
    reserved4: i8,
    owner: u32,
    texture: u32,
    texture_name: [u8; 32],
    reserved5: u32,
}

impl Cloth {
    fn len(&self) -> Result<usize> {
        if !(0..=128).contains(&self.count) || self.count > 0 && self.grid != 0 && self.columns <= 0
        {
            return Err("Invalid RFD cloth dimensions".into());
        }
        Ok(self.count as usize)
    }

    fn position(&self, i: usize) -> Vec3 {
        Vec3::from(self.mesh[i].position)
    }

    fn tension(&mut self, n: usize) -> Result<()> {
        self.pins = 0;
        for i in 0..n {
            if self.points[i].pinned != 0 {
                self.pins = self.pins.wrapping_add(1);
            }
            if self.points[i].visited != 0 {
                break;
            }
            for (slot, index) in self.points[i].adjacent.into_iter().enumerate() {
                if index == u16::MAX {
                    continue;
                }
                let j = index as usize;
                if j >= self.mesh.len() {
                    return Err("Invalid RFD cloth link".into());
                }
                if self.points[j].visited != 0 {
                    continue;
                }
                let delta = self.position(j) - self.position(i);
                let distance = delta.length();
                let rest = self.points[i].rest[slot];
                if distance <= rest {
                    continue;
                }
                let force = delta * distance.recip() * (distance - rest) * 0.5;
                if self.points[j].pinned == 0 {
                    let velocity = Vec3::from(self.points[j].velocity);
                    self.points[j].velocity = (velocity - force).into();
                }
                if self.points[i].pinned == 0 {
                    let velocity = Vec3::from(self.points[i].velocity);
                    self.points[i].velocity = (velocity + force).into();
                }
            }
            self.points[i].visited = 1;
        }
        Ok(())
    }

    fn grid_position(&self, i: usize) -> Vec3 {
        let columns = self.columns as usize;
        Vec3::new(
            (i % columns) as f32 * self.width,
            (i / columns) as f32 * self.height,
            0.,
        )
    }

    fn constrain(&mut self, n: usize) {
        let columns = self.columns as usize;
        self.pins = self.points[..n].iter().filter(|p| p.pinned != 0).count() as i8;
        for i in 0..n {
            if self.points[i].pinned == 0 {
                continue;
            }
            for j in 0..n {
                if self.points[j].pinned != 0 || self.soft == 0 && i % columns != j % columns {
                    continue;
                }
                let delta = self.position(j) - self.position(i);
                let distance = delta.length();
                let rest = (self.grid_position(j) - self.grid_position(i)).length();
                if distance <= rest {
                    continue;
                }
                let correction = delta * distance.recip() * (distance - rest);
                if self.soft != 0 {
                    let velocity = Vec3::from(self.points[j].velocity);
                    self.points[j].velocity =
                        (velocity - correction * (0.5 / f32::from(self.pins))).into();
                } else {
                    self.mesh[j].position = (self.position(j) - correction).into();
                }
            }
        }
    }

    fn normals(&mut self, n: usize, previous: Vec3) -> Result<()> {
        let columns = i32::from(self.columns);
        for i in 0..n {
            let center = self.position(i);
            let mut sum = Vec3::ZERO;
            let mut face = |a: i32, b: i32| {
                let first = self.position(a as usize) - center;
                let second = if b < 0 {
                    previous
                } else {
                    self.position(b as usize)
                } - center;
                sum += second.cross(first);
            };
            if self.grid == 0 {
                let links = self.points[i].adjacent;
                for (k, a) in links.into_iter().enumerate() {
                    let b = links[(k + 1) % 6];
                    if a == u16::MAX || b == u16::MAX {
                        continue;
                    }
                    if a >= 128 || b >= 128 {
                        return Err("Invalid RFD cloth face".into());
                    }
                    face(a.into(), b.into());
                }
            } else {
                let k = i as i32;
                let top = k - columns > 0;
                let right = (k + 1) % columns != 0;
                let bottom = k + columns < self.count;
                // Signed remainder permits the preceding vertex at k == 0.
                let left = (k - 1) % columns != columns - 1;
                if top && right {
                    face(k - columns, k + 1);
                }
                if bottom && right {
                    face(k + 1, k + columns);
                }
                if bottom && left {
                    face(k + columns, k - 1);
                }
                if top && left {
                    face(k - 1, k - columns);
                }
            }
            let length = sum.length();
            self.points[i].normal = if length == 0. {
                [0.; 3]
            } else {
                (sum * length.recip()).into()
            };
        }
        Ok(())
    }

    fn step(&mut self, previous: Vec3) -> Result<()> {
        let n = self.len()?;
        let movement = Vec3::from(self.movement);
        for point in &mut self.points[..n] {
            if point.pinned == 0 {
                point.velocity[1] -= self.gravity;
                point.velocity = ((Vec3::from(point.velocity) - movement) * self.damping).into();
            }
        }
        self.tension(n)?;
        for i in 0..n {
            self.points[i].visited = 0;
            if self.points[i].pinned != 0 {
                continue;
            }
            let mut position = self.position(i) + Vec3::from(self.points[i].velocity);
            if position.y < self.floor + 1. {
                position.y = self.floor + 1.;
            }
            self.mesh[i].position = position.into();
        }
        if self.grid != 0 {
            self.constrain(n);
        }
        self.movement = (movement * 0.).into();
        self.normals(n, previous)
    }
}

pub(crate) fn request(
    ram: &mut Memory<'_>,
    rng: &mut crate::random::Random,
    service: u32,
    [address, b, c, d]: [u32; 4],
) -> Result<u32> {
    use crate::host::op;
    match service {
        op::ClothAttachments => {
            position::attachments(ram, rng, address, b)?;
            return Ok(0);
        }
        op::ClothEnable => {
            position::enable(ram, rng, address, b, c)?;
            return Ok(0);
        }
        op::ClothReset => {
            for slot in [address, address + size_of::<Cloth>() as u32] {
                ram.write(
                    slot + std::mem::offset_of!(Cloth, owner) as u32,
                    bytes_of(&0u32),
                )?;
            }
            return Ok(0);
        }
        _ => {}
    }
    let mut part = ram.read::<Cloth>(address)?;
    let mut size = 0;
    match service {
        op::ClothStep => part.step(Vec3::from_array(ram.read(b)?))?,
        op::ClothGrid => part.grid(b as usize, c as usize, ram.read(d)?)?,
        op::ClothInit => part.init(b)?,
        op::ClothLoad => size = part.load(ram, b)?,
        op::ClothFloor => part.floor = f32::from_bits(b),
        op::ClothPins => part.move_pins(&ram.read(b)?)?,
        op::ClothWorld => part.move_world(&ram.read(b)?),
        op::ClothCorners => part.corners(ram.read(b)?, ram.read(c)?)?,
        op::ClothLight => {
            let [color0, pos0, color1, pos1]: [u32; 4] = ram.read(c)?;
            part.shade(
                Vec3::from_array(ram.read(b)?),
                [
                    (ram.read(color0)?, ram.read(pos0)?),
                    (ram.read(color1)?, ram.read(pos1)?),
                ],
            )?;
        }
        op::ClothFlip => part.flip()?,
        _ => unreachable!(),
    }
    ram.write(address, bytes_of(&part))?;
    Ok(size)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_grid_corner_includes_the_face_before_the_mesh() -> Result<()> {
        let mut cloth = Cloth::zeroed();
        cloth.grid = 1;
        cloth.columns = 2;
        cloth.rows = 2;
        cloth.count = 4;
        cloth.mesh[1].position = Vec3::X.into();
        cloth.mesh[2].position = Vec3::Y.into();
        cloth.mesh[3].position = (Vec3::X + Vec3::Y).into();
        cloth.normals(4, Vec3::Z)?;
        assert_eq!(
            Vec3::from(cloth.points[0].normal),
            (-Vec3::Z - Vec3::X).normalize()
        );
        cloth.normals(4, Vec3::ZERO)?;
        assert_eq!(Vec3::from(cloth.points[0].normal), -Vec3::Z);
        Ok(())
    }

    #[test]
    fn loose_link_has_no_compression_and_floor_keeps_vertical_speed() -> Result<()> {
        let mut cloth = Cloth::zeroed();
        cloth.count = 2;
        cloth.damping = 1.;
        cloth.gravity = 9.;
        cloth.points[0].pinned = 1;
        cloth.points[0].adjacent = [1; 6];
        cloth.points[1].adjacent = [0; 6];
        cloth.points[0].rest = [20.; 6];
        cloth.mesh[1].position = [4., 2., 0.];
        cloth.step(Vec3::ZERO)?;
        assert_eq!(cloth.mesh[1].position, [4., 1., 0.]);
        assert_eq!(cloth.points[1].velocity, [0., -9., 0.]);
        Ok(())
    }

    #[test]
    fn grid_preserves_link_ties_and_accumulates_the_initial_pin_count() -> Result<()> {
        let mut part = Cloth::zeroed();
        part.grid(3, 3, [4., 4.])?;
        part.init(1)?;
        // Left, up, right and down occur in this order in the four cells.
        assert_eq!(part.points[4].adjacent, [3, 1, 5, 7, 2, 6]);
        assert_eq!(part.pins, 2);
        part.init(1)?;
        assert_eq!(part.pins, 4);
        Ok(())
    }

    #[test]
    fn pin_shift_and_world_velocity_use_separate_cutoffs() -> Result<()> {
        let mut part = Cloth::zeroed();
        part.grid(2, 2, [3., 4.])?;
        part.init(1)?;
        let mut pose = math::IDENTITY;
        pose[3][0] = 100.;
        part.move_pins(&pose)?;
        assert_eq!(part.mesh[2].position, [0., -4., 0.]);
        assert_eq!(part.movement, [100., 0., 0.]);
        part.move_world(&pose);
        assert_eq!(part.movement, [0.; 3]);
        pose[3][0] = 130.;
        part.move_world(&pose);
        assert_eq!(part.movement, [30., 0., 0.]);
        pose[3][0] = 201.;
        part.move_pins(&pose)?;
        assert_eq!(part.mesh[2].position, [-101., -4., 0.]);
        part.move_world(&pose);
        assert_eq!(part.movement, [0.; 3]);
        Ok(())
    }
}
