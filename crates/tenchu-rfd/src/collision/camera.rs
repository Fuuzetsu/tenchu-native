//! Shot, orbit and following camera collision with BOH geometry and THIT.
use super::{
    Stage, Vector,
    bridge::write_radius,
    normalize,
    radius::Push,
    trace::{Search, Trace},
    xyz,
};
use crate::{
    files::Files,
    host::{Memory, op},
    terrain::Terrain,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{ReadAt, Result};

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Probe {
    eye: Vector,
    target: Vector,
    anchor: Vector,
    offset: Vector,
    position: Vector,
    radius: f32,
    heading: f32,
    rotation: f32,
    clip: f32,
    stage: u32,
    active: u32,
}

impl Probe {
    fn line(&mut self, stage: &mut Stage, terrain: &Terrain) -> (u32, Option<Vector>) {
        let start = xyz(self.target);
        let mut position = xyz(self.eye);
        let delta = position - start;
        let query = Trace {
            origin: start,
            delta,
            mask: 0xffffff,
            exclude: 0x2050,
            mode: Search::Nearest,
            strict: false,
            radius: self.radius,
            capacity: 0,
        };
        self.position = self.target;
        let mut response = 0;
        let mut normal = None;
        if let Some(hit) = stage.scene.trace(&query, &mut stage.projection_w).line {
            normal = Some(hit.triangle.face_normal().extend(0.).to_array());
            position = xyz(hit.point);
            response = if hit.triangle.flags() & 4 != 0 { 2 } else { 1 };
        }
        let line = terrain.line(start, position, false);
        if let Some(n) = line.normal {
            let w = if line.result == 2 { self.target[3] } else { 0. };
            normal = Some(n.extend(w).to_array());
        }
        if let Some(point) = line.point {
            position = point;
            response = 1;
        }
        if response != 0 {
            let distance = (position - start).length();
            self.eye = (normalize(delta) * distance + start).extend(1.).to_array();
        }
        (response, normal)
    }

    fn margin(&self) -> f32 {
        match self.stage {
            0 | 7 | 28 => 20.,
            1 => 60.,
            3 => 80.,
            4 if self.active == 0 => 80.,
            _ => 30.,
        }
    }

    fn radius<'a>(&mut self, stage: &'a Stage, terrain: &Terrain, radius: f32) -> (bool, Push<'a>) {
        self.position = self.eye;
        self.rotation = self.heading;
        let push = stage
            .scene
            .push(self.eye, radius, self.radius, 0xffffff, 0x2050);
        let mut hit = false;
        if let Some(contact) = push.last {
            self.position = contact.point;
            if push.contacts != 0 {
                self.eye = contact.point;
                hit = true;
            }
        }
        if let Some(point) = terrain.radius(xyz(self.eye), radius) {
            self.eye = point.extend(1.).to_array();
            hit = true;
        }
        (hit, push)
    }

    fn follow<'a>(&mut self, stage: &'a mut Stage, terrain: &Terrain) -> (bool, Option<Push<'a>>) {
        let player = xyz(self.anchor) + xyz(self.offset);
        let eye = xyz(self.eye);
        let mut distance = (eye - player).length();
        if distance > 10. {
            distance -= 10.;
        }
        let ray = normalize(xyz(self.target) - eye);
        self.target = (ray * distance + eye).extend(0.).to_array();
        let blocked = self.line(stage, terrain).0 != 0;
        self.clip = follow_radius(self.clip, (player - xyz(self.eye)).length());
        if self.clip > 0. {
            let (contact, push) = self.radius(stage, terrain, self.clip);
            (blocked || contact, Some(push))
        } else {
            (blocked, None)
        }
    }
}

fn follow_radius(previous: f32, distance: f32) -> f32 {
    let margin = if distance < 70. {
        0.
    } else if distance < 400. {
        (60. / 330.) * (distance - 70.) + 0.
    } else {
        60.
    };
    if margin > previous {
        (margin - previous) * 0.1 + previous
    } else {
        margin
    }
}

impl Stage {
    pub(crate) fn orbit_eye(
        &mut self,
        terrain: &Terrain,
        target: Vector,
        eye: Vector,
        clip: &mut f32,
    ) -> Vector {
        let mut probe = Probe {
            anchor: target,
            target,
            eye,
            radius: 1.,
            clip: *clip,
            ..Probe::zeroed()
        };
        probe.follow(self, terrain);
        *clip = probe.clip;
        probe.eye
    }

    pub(crate) fn clip_camera(
        &mut self,
        files: &Files<impl ReadAt>,
        terrain: &Terrain,
        ram: &mut Memory<'_>,
        op: u32,
        [address, normal, option, work]: [u32; 4],
    ) -> Result<u32> {
        let mut camera: Probe = ram.read(address)?;
        let (result, push) = match op {
            op::CameraShot if option == 0 => return Ok(0),
            op::CameraShot | op::CameraLine => {
                let (mut response, n) = camera.line(self, terrain);
                if let Some(n) = n {
                    ram.write(normal, bytes_of(&n))?;
                }
                if op == op::CameraShot && response == 0 {
                    let eye = xyz(camera.eye);
                    let margin = camera.margin();
                    let (level, hit) =
                        self.surface(terrain, files.stage(camera.stage)?, eye, margin);
                    if let Some((_, 13..)) = hit
                        && eye.y > level - margin
                    {
                        response = 2;
                    }
                }
                (response, None)
            }
            op::CameraRadius => {
                let (hit, push) = camera.radius(self, terrain, f32::from_bits(option));
                (u32::from(hit), Some(push))
            }
            op::CameraFollow => {
                let (hit, push) = camera.follow(self, terrain);
                (u32::from(hit), push)
            }
            _ => unreachable!(),
        };
        if let Some(push) = push
            && let Some(hit) = push.last
        {
            write_radius(ram, work, work, hit, push.contacts)?;
        }
        ram.write(address, bytes_of(&camera))?;
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn camera_contracts_immediately_and_recovers_in_tenths() {
        let blocked = follow_radius(60., 235.);
        assert_eq!(blocked, 30.);
        assert_eq!(follow_radius(blocked, 400.), 33.);
        assert_eq!(follow_radius(blocked, 70.), 0.);
        assert_eq!(follow_radius(0., 1000.), 6.);
    }
}
