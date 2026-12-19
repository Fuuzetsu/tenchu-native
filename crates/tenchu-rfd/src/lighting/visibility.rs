//! The stage scans these boxes nearest first when choosing visible rooms and lights.
use crate::terrain::normalize;
use glam::Vec3;

#[derive(Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
struct Bounds {
    min: Vec3,
    max: Vec3,
}

impl Bounds {
    fn contains(self, point: Vec3) -> bool {
        point.cmpgt(self.min).all() && point.cmplt(self.max).all()
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Views {
    boxes: [[Bounds; 2]; 6],
    count: usize,
}

impl Views {
    fn build(&mut self, cameras: &[[[f32; 4]; 2]], distance: f32, count: usize) {
        self.count = count;
        let step = distance / (count as f32 * 2.);
        for (player, camera) in cameras.iter().enumerate() {
            let [eye, target] = camera.map(|v| Vec3::from_slice(&v));
            let direction = normalize(target - eye);
            for (i, bounds) in self.boxes[..count].iter_mut().enumerate() {
                let radius = (i + 1) as f32 * step;
                let center = direction * radius + eye;
                bounds[player] = Bounds {
                    min: center - radius,
                    max: center + radius,
                };
            }
        }
    }

    pub(crate) fn index(&self, player: i32, point: Vec3) -> u32 {
        // A negative selector includes the last secondary view even in solo play.
        self.boxes[..self.count]
            .iter()
            .position(|bounds| match player {
                0 | 1 => bounds[player as usize].contains(point),
                _ => bounds.iter().any(|b| b.contains(point)),
            })
            .map_or(0, |i| i as u32 + 1)
    }
}

impl Views {
    pub(crate) fn request(
        &mut self,
        patches: &tenchu_assets::darkness::lighting::Patches,
        terrain: &crate::terrain::Terrain,
        ram: &mut crate::host::Memory<'_>,
        op: u32,
        [a, b, c, d]: [u32; 4],
    ) -> tenchu_assets::Result<u32> {
        use crate::host::op;
        match op {
            op::RaisedAreas => ram.write(a, bytemuck::bytes_of(&patches.raised))?,
            op::ClearViews => self.count = 0,
            op::BuildViews => {
                if d as usize > self.boxes.len() {
                    return Err("Invalid RFD view box count".into());
                }
                let cameras = ram.read::<[[[f32; 4]; 2]; 2]>(a)?;
                self.build(
                    &cameras[..1 + usize::from(b != 0)],
                    f32::from_bits(c),
                    d as usize,
                );
            }
            op::ViewIndex => return Ok(self.index(a as i32, Vec3::from(ram.read::<[f32; 3]>(b)?))),
            op::AlternateLight => {
                let point = ram.read::<[f32; 3]>(b)?;
                return Ok(super::patch::alternate(
                    patches,
                    a as usize,
                    Vec3::from(point),
                    c as i32,
                    d,
                    |map| terrain.area(point, map),
                ));
            }
            _ => unreachable!(),
        }
        Ok(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn faces_are_open_and_the_closest_view_wins() {
        let mut views = Views::default();
        let camera = |x| [[x, 0., 0., 1.], [x, 0., 1., 1.]];
        views.build(&[camera(0.), camera(400.)], 5000., 5);
        let p = Vec3::new(500., 0., 150.);
        assert_eq!(views.index(0, p), 2);
        assert_eq!(views.index(-1, p), 1);
        views.build(&[camera(0.)], 5000., 5);
        assert_eq!(views.index(-1, p), 1);
        assert_eq!(views.index(-1, Vec3::ZERO), 0);
    }
}
