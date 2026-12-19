//! Ground attacks use the collision heading. Air attacks use the model's
//! heading and temporarily move the body to the proposed landing point.
use super::{FLAGS, HEADING};
use crate::{collision::Stage, host::Memory, math::wrap, terrain::Terrain};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_3, PI};
use tenchu_assets::Result;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(super) struct Conditions {
    stage: u32,
    split: u32,
    first: u32,
    alert: u32,
    index: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub(super) enum Style {
    None,
    Rear,
    Left,
    Right,
    Front,
    Above,
    Step,
}

fn point(ram: &Memory<'_>, address: u32) -> Result<Vec3> {
    Ok(Vec3::from_array(ram.read(address)?))
}

fn approach(delta: Vec3, heading: f32) -> f32 {
    wrap((0. - delta.x).atan2(0. - delta.z) - heading).abs()
}

pub(super) fn behind(ram: &Memory<'_>, actor: u32, target: u32, range: u16) -> Result<bool> {
    let delta = point(ram, actor + 32)? - point(ram, target + 32)?;
    let heading = ram.read::<f32>(target + 52)?;
    Ok(delta.y.abs() < 10.
        && delta.length() <= 175. * f32::from(range) / 100.
        && approach(delta, ram.read::<f32>(actor + 52)? + PI) < FRAC_PI_2
        && side(wrap(delta.x.atan2(delta.z) - heading)) == Style::Rear)
}

fn side(angle: f32) -> Style {
    if angle.abs() < FRAC_PI_3 {
        Style::Rear
    } else if angle.abs() > 2. * FRAC_PI_3 {
        Style::Front
    } else if angle < 0. {
        Style::Left
    } else {
        Style::Right
    }
}

pub(in crate::actors) fn model_class(
    ram: &Memory<'_>,
    target: u32,
    stage: u32,
    split: bool,
    first: u32,
) -> Result<u32> {
    Ok(match ram.read::<u16>(target + 160 + 216)? {
        29 | 32 | 36 | 37 | 39 | 40 | 42 | 45 | 46 | 52..=54 | 59 | 61 | 62 | 104 | 105 => 1,
        2 | 6 => u32::from(split),
        41 | 43 | 44 | 47..=50 | 55..=58 => 2,
        69 | 70 => 3,
        35 => u32::from(stage != 2 || ram.read::<u8>(ram.read::<u32>(first + 816)?)? != 0),
        _ => 0,
    })
}

impl Conditions {
    fn class(&self, ram: &Memory<'_>, target: u32) -> Result<u32> {
        model_class(ram, target, self.stage, self.split != 0, self.first)
    }

    pub(super) fn classify(
        &self,
        ram: &mut Memory<'_>,
        stage: &mut Stage,
        terrain: &Terrain,
        target: u32,
        actor: u32,
    ) -> Result<Style> {
        if ram.read::<u16>(target + 1224)? == 16
            || ram.read::<u32>(target + 800)? & 0x604 != 0
            || self.class(ram, target)? != 1
            || ram.read::<u32>(target + 1228)? & 0x8000 != 0
            || self.alert >= 8
        {
            return Ok(Style::None);
        }
        if ram.read::<u32>(actor + 800)? & 0x200 != 0 {
            let saved = ram.read::<[f32; 4]>(actor + 32)?;
            let result = self.aerial(ram, stage, terrain, target, actor);
            ram.write(actor + 32, bytes_of(&saved))?;
            return result;
        }
        let delta = point(ram, actor + 32)? - point(ram, target + 32)?;
        let height = delta.y.abs();
        if height < 60.
            && delta.length() <= 175.
            && approach(delta, ram.read::<f32>(actor + 52)? + PI) < FRAC_PI_2
        {
            if height < 10. {
                if !stage.actor_sight(ram, actor, target, 0, self.index)? {
                    let heading = ram.read::<f32>(target + 52)? + PI;
                    return Ok(side(wrap(delta.x.atan2(delta.z) - heading)));
                }
            } else if !stage.actor_sight(ram, actor, target, 4, self.index)? {
                return Ok(Style::Step);
            }
        }
        Ok(Style::None)
    }

    fn aerial(
        &self,
        ram: &mut Memory<'_>,
        stage: &mut Stage,
        terrain: &Terrain,
        target: u32,
        actor: u32,
    ) -> Result<Style> {
        let base = point(ram, target + 600)?;
        let mut delta = point(ram, actor + 600)? - base;
        if !(-250.0..60.0).contains(&delta.y) {
            return Ok(Style::None);
        }
        delta.y = 0.;
        if delta.length() > 175. {
            return Ok(Style::None);
        }
        let mut heading = ram.read::<f32>(actor + HEADING)?;
        if ram.read::<u32>(actor + FLAGS)? & 0x400000 == 0 {
            heading = wrap(heading + PI);
        }
        if !(0.0..FRAC_PI_3).contains(&approach(delta, heading)) {
            return Ok(Style::None);
        }

        let radius = ram.read::<f32>(actor + 64)?;
        let distance = ram.read::<f32>(target + 64)? + radius + 5.;
        let direction = wrap(delta.x.atan2(delta.z));
        let mut landing = Vec3::new(
            base.x + direction.sin() * distance,
            base.y - 10.,
            base.z + direction.cos() * distance,
        );
        let level = if stage
            .platform(ram, self.index, landing, 15., radius)?
            .is_some()
        {
            true
        } else {
            landing.y += 15.;
            (terrain.height(landing, false).0 - base.y).abs() < 10.
        };
        ram.write(actor + 32, bytes_of(&landing.extend(1.).to_array()))?;
        let (style, mode) = if level {
            let kind = ram.read::<u32>(actor + 816)?;
            let tall = matches!(ram.read::<u8>(kind + 1)?, 5 | 6 | 8 | 9);
            (Style::Above, if tall { 3 } else { 2 })
        } else {
            (Style::Step, 4)
        };
        if stage.actor_sight(ram, actor, target, mode, self.index)? {
            return Ok(Style::None);
        }
        Ok(style)
    }
}

pub(crate) fn class(ram: &Memory<'_>, target: u32, world: u32) -> Result<u32> {
    ram.read::<Conditions>(world)?.class(ram, target)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn side_attacks_include_both_boundary_angles() {
        for angle in [FRAC_PI_3, 2. * FRAC_PI_3] {
            assert_eq!(side(angle), Style::Right);
            assert_eq!(side(-angle), Style::Left);
        }
        assert_eq!(side(FRAC_PI_3.next_down()), Style::Rear);
        assert_eq!(side((2. * FRAC_PI_3).next_up()), Style::Front);
    }

    #[test]
    fn aerial_check_uses_stage_position_and_preserves_the_collision_body() -> Result<()> {
        let mut ram = Memory(&mut [0; 6300]);
        let actor = 32;
        let target = 2080;
        let mut stage = Stage::default();
        let terrain = Terrain::default();
        let conditions = Conditions {
            index: 6150,
            ..Conditions::zeroed()
        };
        ram.write(actor + 200, bytes_of(&4600_u32))?;
        ram.write(target + 200, bytes_of(&5200_u32))?;
        ram.write(target + 376, bytes_of(&29_u16))?;
        let body = [1f32, 60., 0., 4.];
        ram.write(actor + 32, bytes_of(&body))?;
        ram.write(actor + 52, bytes_of(&PI))?;
        ram.write(actor + 800, bytes_of(&0x200_u32))?;
        for (height, style) in [
            (-250f32, Style::Above),
            (-250.01, Style::None),
            (60., Style::None),
        ] {
            ram.write(actor + 600, bytes_of(&[0., height, 175., 1.]))?;
            assert_eq!(
                conditions.classify(&mut ram, &mut stage, &terrain, target, actor)?,
                style
            );
            assert_eq!(ram.read::<[f32; 4]>(actor + 32)?, body);
        }
        ram.write(actor + 800, &[0; 4])?;
        ram.write(actor + 52, &[0; 4])?;
        for (y, z, style) in [
            (0f32, 175f32, Style::Front),
            (10., 100., Style::Step),
            (10., 175., Style::None),
            (60., 100., Style::None),
        ] {
            ram.write(actor + 32, bytes_of(&[0., y, z, 1.]))?;
            assert_eq!(
                conditions.classify(&mut ram, &mut stage, &terrain, target, actor)?,
                style
            );
        }
        Ok(())
    }
}

#[test]
fn guard_must_face_the_players_back_on_even_ground() -> Result<()> {
    let mut ram = Memory(&mut [0; 256]);
    let (guard, player) = (64, 160);
    let mut check = |position: [f32; 3], facing: f32, range| -> Result<bool> {
        ram.write(guard + 32, bytes_of(&position))?;
        ram.write(guard + 52, bytes_of(&facing))?;
        behind(&ram, guard, player, range)
    };
    assert!(check([0., 0., 175.], 0., 100)?);
    assert!(!check([0., 0., 176.], 0., 100)?);
    assert!(check([0., 0., 176.], 0., 125)?);
    assert!(!check([0., 10., 100.], 0., 125)?);
    assert!(!check([0., 0., 100.], PI, 100)?);
    assert!(!check([0., 0., -100.], PI, 100)?);
    Ok(())
}
