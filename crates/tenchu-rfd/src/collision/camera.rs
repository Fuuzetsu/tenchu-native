//! Shot, orbit and following camera collision with BOH geometry and THIT.
use super::{
    Stage, Vector,
    bridge::write_radius,
    normalize,
    radius::Push,
    trace::{Search, Trace},
    xyz,
};
use crate::{host::Memory, terrain::Terrain};
use bytemuck::{Pod, Zeroable};
use tenchu_assets::{Result, darkness::collision::StageData};

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(crate) struct Probe {
    pub(crate) eye: Vector,
    pub(crate) target: Vector,
    pub(crate) anchor: Vector,
    pub(crate) offset: Vector,
    pub(crate) position: Vector,
    pub(crate) radius: f32,
    pub(crate) heading: f32,
    pub(crate) rotation: f32,
    pub(crate) clip: f32,
    pub(crate) stage: u32,
    pub(crate) active: u32,
}

impl Probe {
    pub(crate) fn check_line(
        &mut self,
        stage: &mut Stage,
        terrain: &Terrain,
        target: Vector,
        eye: Vector,
    ) -> u32 {
        self.target = target;
        self.eye = eye;
        self.line(stage, terrain).0
    }

    pub(crate) fn level(
        &mut self,
        stage: &mut Stage,
        terrain: &Terrain,
        sample: Vector,
        reach: f32,
    ) -> f32 {
        self.position = sample;
        let origin = xyz(sample);
        let mut level = terrain.height(origin, false).0;
        let query = Trace {
            origin,
            delta: glam::Vec3::Y * (reach * 2.),
            mask: 0xffffff,
            exclude: 0x2050,
            mode: Search::Nearest,
            strict: false,
            radius: self.radius,
            capacity: 0,
        };
        if let Some(hit) = stage.scene.trace(&query, &mut stage.projection_w).line
            && level > hit.point[1]
        {
            level = hit.point[1];
        }
        level
    }

    pub(crate) fn clip(
        &mut self,
        stage: &mut Stage,
        terrain: &Terrain,
        ram: &mut Memory<'_>,
        work: u32,
        radius: Option<f32>,
    ) -> Result<bool> {
        let (hit, push) = if let Some(radius) = radius {
            let (hit, push) = self.radius(stage, terrain, radius);
            (hit, Some(push))
        } else {
            self.follow(stage, terrain)
        };
        if let Some(push) = push
            && let Some(contact) = push.last
        {
            write_radius(ram, work, work, contact, push.contacts)?;
        }
        Ok(hit)
    }
}
impl Probe {
    fn line(&mut self, stage: &mut Stage, terrain: &Terrain) -> (u32, Option<Vector>) {
        self.line_in(&stage.scene, &mut stage.projection_w, terrain)
    }

    fn line_in(
        &mut self,
        scene: &super::Scene,
        projection: &mut f32,
        terrain: &Terrain,
    ) -> (u32, Option<Vector>) {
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
        if let Some(hit) = scene.trace(&query, projection).line {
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
    pub(crate) fn display_eye(
        &self,
        terrain: &Terrain,
        eye: [f32; 3],
        target: [f32; 3],
    ) -> [f32; 3] {
        let mut probe = Probe {
            eye: glam::Vec3::from(eye).extend(1.).to_array(),
            target: glam::Vec3::from(target).extend(1.).to_array(),
            radius: 1.,
            ..Probe::zeroed()
        };
        let mut projection = self.projection_w;
        probe.line_in(&self.scene, &mut projection, terrain);
        xyz(probe.eye).to_array()
    }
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

    pub(crate) fn shot_margin(
        &mut self,
        terrain: &Terrain,
        data: &StageData,
        camera: &Probe,
    ) -> bool {
        let eye = xyz(camera.eye);
        let margin = camera.margin();
        let (level, hit) = self.surface(terrain, data, eye, margin);
        matches!(hit, Some((_, 13..))) && eye.y > level - margin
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
