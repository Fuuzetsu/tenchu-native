//! A blade or magazine starts falling during the rise. A needle or dart
//! starts falling only once the angle has passed half a revolution.
use super::{
    projectile::{
        Shot::{self, *},
        TRAIL_INDEX,
    },
    *,
};
use crate::{effects::flare::angles, model::joint_point};
use std::f32::consts::{FRAC_PI_4, FRAC_PI_6, PI, TAU};

const ARC_FRAMES: u32 = 696;
const ARC_ANGLE: u32 = 700;
const VERTICAL_DRIFT: u32 = 704;
const TRAVEL_SCALE: u32 = 708;
const INITIAL_YAW: u32 = 712;

impl Flight<'_, '_> {
    fn aim_shot(&mut self, dart: bool) -> Result<[f32; 4]> {
        let owner = self.read::<u32>(OWNER)?;
        let player = self.ram.read::<u8>(owner + 915)?;
        let position = self.read::<[f32; 4]>(POSITION)?;
        let origin = Vec3::from_slice(&position);
        let enemy = if !crate::arena::is_player(player) {
            self.ram.read::<u32>(owner + 1268)?
        } else {
            0
        };
        let (direction, w) = if aim::locked(self.ram, player, self.frame.views)? {
            let target = aim::sight(
                self.ram,
                self.motion.stage,
                self.motion.terrain,
                self.item,
                1000.,
                self.frame.spacing,
            )?;
            let dir = normalize(Vec3::from_slice(&target) - origin);
            if !dart {
                return self.launch_velocity(dir, target, false);
            }
            (dir, 0.)
        } else if enemy != 0 {
            let point = joint_point(self.ram, enemy + 160, 20)?;
            (Vec3::from_slice(&point) - origin, point[3] - position[3])
        } else {
            let yaw = self.ram.read::<f32>(owner + 160 + 132)?;
            let dir = if dart {
                aim::heading(yaw)
            } else {
                Vec3::new(-yaw.sin() * 8., 1., -yaw.cos() * 8.)
            };
            (dir, 0.)
        };
        // The blowpipe uses the scaled vector itself for the arc height,
        // even for an enemy whose joint offset is still unnormalized.
        if dart {
            self.launch_velocity(direction, (direction * 1000.).extend(w).to_array(), true)
        } else {
            let dir = normalize(direction);
            self.launch_velocity(
                dir,
                (origin + dir * 1000.).extend(position[3]).to_array(),
                false,
            )
        }
    }

    fn launch_velocity(
        &mut self,
        direction: Vec3,
        target: [f32; 4],
        dart: bool,
    ) -> Result<[f32; 4]> {
        let owner = self.read::<u32>(OWNER)?;
        let direction = normalize(direction);
        let speed = if self.pal() && !dart { 28.8 } else { 24. };
        let speed = aim::power(self.ram, owner)? * speed;
        self.write(SURFACE_NORMAL, direction.extend(0.).to_array())?;
        self.write(STEP, (direction * speed).extend(0.).to_array())?;
        Ok(target)
    }

    fn begin_shot(&mut self, kind: Shot) -> Result<()> {
        let owner = self.read::<u32>(OWNER)?;
        match kind {
            Magazine => {
                self.write(136, [2u8, 0])?;
                self.write(64, [30f32, 30.])?;
                self.write(76, 0f32)?;
                self.flags(0, IGNORE_OWNER)?;
            }
            Dart => {
                self.flags(0, IGNORE_OWNER)?;
                self.damage_body(0x70100)?;
                self.write(76, 1f32)?;
                self.write(64, 15f32)?;
            }
            Needle | Shuriken => {
                self.damage_body(0x30000)?;
                let extra =
                    kind == Shuriken && owner != 0 && self.ram.read::<i16>(owner + CATEGORY)? == 3;
                self.write(76, if extra { 12f32 } else { 10. })?;
                self.write(64, [20f32, if kind == Shuriken { 10. } else { 30. }])?;
            }
        }
        self.register()?;
        let target = self.aim_shot(kind == Dart)?;
        let redraw = if kind == Dart {
            let rotation = self.ram.read::<[f32; 4]>(owner + 160 + 128)?;
            self.write(ROTATION, rotation)?;
            self.write(INITIAL_YAW, rotation[1])?;
            self.frame.redraw_dart
        } else {
            self.frame.redraw_spin
        };
        let frames = (target[1] - self.read::<f32>(HEAD + 4)?) / self.read::<f32>(STEP + 4)?;
        self.write(ARC_FRAMES, if frames > 75. { 75. } else { frames })?;
        manager::trail(self.ram, self.frame.manager, self.item, TRAIL_INDEX)?;
        self.write(4, redraw)?;
        self.write(PHASE, 1i16)?;
        self.write(ARC_ANGLE, [0f32, -0.8, 1.])?;
        self.flags(0, IGNORE_OWNER)
    }

    fn arc_lift(&mut self, kind: Shot, phase: i16) -> Result<f32> {
        let mut lift = 0.;
        if phase == 1 {
            let angle = self.read::<f32>(ARC_ANGLE)? + TAU / self.read::<f32>(ARC_FRAMES)?;
            if angle < PI {
                let angle = wrap(angle);
                self.write(ARC_ANGLE, angle)?;
                lift += 0.4 * angle.sin();
                if matches!(kind, Needle | Dart) {
                    return Ok(lift);
                }
            } else {
                self.write(ARC_ANGLE, angle)?;
                self.write(PHASE, 2i16)?;
            }
        } else if phase != 2 {
            return Ok(lift);
        }
        let gravity = match (kind, self.pal()) {
            (Shuriken, true) => 0.072,
            (Shuriken, false) => 0.06,
            (Magazine, true) => 0.2 * 1.2,
            (Magazine, false) => 0.2,
            (_, true) => 0.1 * 1.2,
            (_, false) => 0.1,
        };
        let drift = self.read::<f32>(VERTICAL_DRIFT)? + gravity;
        let drag = if self.pal() { 0.00006 } else { 0.00005 };
        let mut scale =
            self.read::<f32>(TRAVEL_SCALE)? - if kind == Magazine { 2. * drag } else { drag };
        if scale < 0. {
            scale = 0.;
        }
        self.write(VERTICAL_DRIFT, [drift, scale])?;
        let mut step = Vec3::from_array(self.read(STEP)?);
        if kind != Dart {
            step *= scale;
        }
        self.write(STEP, (step * scale).to_array())?;
        Ok(lift + drift)
    }

    fn release_step(&mut self, mut step: [f32; 4]) -> Result<[f32; 4]> {
        let owner = self.read::<u32>(OWNER)?;
        let [x, _, z] = self.ram.read::<[f32; 3]>(owner + 160 + 112)?;
        step[0] = self.read::<f32>(POSITION)? + step[0] - x;
        step[2] = self.read::<f32>(POSITION + 8)? + step[2] - z;
        // The release path only writes xyz. Use a direction for the
        // otherwise uninitialized fourth component copied by a free dart.
        step[3] = 0.;
        self.write(POSITION, x)?;
        self.write(POSITION + 8, z)?;
        self.flags(0, IN_FLIGHT)?;
        Ok(step)
    }

    pub(super) fn trace_shot(&mut self, step: [f32; 4], hit_action: u32) -> Result<()> {
        let hit = aim::trace_step(
            self.ram,
            self.motion.stage,
            self.motion.terrain,
            self.item,
            self.item + HEAD,
            step,
            self.frame.index,
        )?;
        self.write(POSITION, self.read::<[f32; 4]>(HEAD)?)?;
        if hit != 0 {
            self.schedule(hit_action)?;
        }
        Ok(())
    }

    pub(super) fn launch(&mut self, kind: Shot, mut phase: i16) -> Result<()> {
        if phase == 0 {
            self.begin_shot(kind)?;
            phase = 1;
        }
        let lift = self.arc_lift(kind, phase)?;
        let mut step = self.read::<[f32; 4]>(STEP)?;
        if self.read::<u32>(FLAGS)? & IN_FLIGHT != 0 {
            step[1] += lift;
            let terminal = if self.pal() { 35. } else { 45. };
            if step[1] > terminal {
                step[1] = terminal;
            }
        } else {
            step = self.release_step(step)?;
        }
        if kind == Dart {
            self.trace_shot(step, self.frame.hit_dart)?;
            self.effects |= DRAW_DART;
            return Ok(());
        }
        if kind != Magazine || !self.magazine_contact()? {
            self.move_shot(kind, Vec3::from_slice(&step))?;
        }
        if kind == Needle {
            let a = angles(Vec3::from_slice(&step));
            self.write(ROTATION, [a.x, a.y, 0., 0.])?;
            self.effects |= DRAW_NEEDLE;
        } else {
            self.shot_rotation()?;
            if kind == Magazine || crate::save::default_layout(self.frame.region) {
                self.write(ROTATION + 8, -FRAC_PI_4)?;
                self.write(52, wrap(self.read::<f32>(52)? + FRAC_PI_6))?;
            }
            self.effects |= DRAW_SPIN;
        }
        self.effects |= PROJECT;
        Ok(())
    }

    pub(super) fn bamboo(&mut self, phase: i16, flashed: bool) -> Result<()> {
        match phase {
            0 => {
                self.flags(0, IGNORE_OWNER)?;
                self.damage_body(0x80002)?;
                self.write(76, 120f32)?;
                self.write(64, [80f32, 100.])?;
                self.register()?;
                let target = self.aim_shot(true)?;
                self.write(VELOCITY, target)?;
                self.write(SPEED, if self.pal() { 72f32 } else { 60. })?;
                self.write(ARC_FRAMES, 0f32)?;
                self.write(4, self.frame.empty)?;
                self.write(PHASE, 1i16)?;
                self.effects |= GUN_FIRE;
                return Ok(());
            }
            1 => {
                let speed = self.read::<f32>(SPEED)?;
                let delta = Vec3::from_array(self.read(SURFACE_NORMAL)?) * speed;
                if flashed {
                    let step = self.release_step(delta.extend(0.).to_array())?;
                    self.write(STEP, step)?;
                    self.write(TIME, 0i16)?;
                } else {
                    self.write(
                        STEP,
                        delta.extend(self.read(SURFACE_NORMAL + 12)?).to_array(),
                    )?;
                    let distance = self.read::<f32>(ARC_FRAMES)? + speed;
                    self.write(ARC_FRAMES, distance)?;
                    if distance > 500. {
                        self.write(PHASE, 2i16)?;
                    }
                }
            }
            2 => return retire(self.ram, self.item),
            _ => {}
        }
        // The gun discards contact normals and keeps the firing direction.
        let step = Vec3::from_array(self.read(STEP)?);
        self.motion
            .sweep(self.ram, self.item, step, 100., self.item + HEAD)?;
        self.write(POSITION, self.read::<[f32; 4]>(HEAD)?)
    }
}
