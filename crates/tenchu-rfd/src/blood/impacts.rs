//! Animation events and damage can independently trigger a cut and a sound.
//! CutRequest keeps the last preset's flags for a subsequent detached joint.
use super::Blood;
use crate::{
    host::{Memory, op},
    model::joint,
    random::Random,
    terrain::normalize,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use tenchu_assets::{Result, darkness::blood::Impacts};

const CUT: u32 = 1;
const BLOW: u32 = 2;
const BURN: u32 = 4;
const GUN: u32 = 8;
const GLOBAL: u32 = 16;
const HEALTH: u32 = 32;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Impact {
    cues: u32,
    joint: u32,
    flags: u32,
    sound: i32,
    direction: [f32; 4],
}

pub(crate) fn allows_cut(model: u16) -> bool {
    !matches!(model, 43 | 44 | 54)
}

pub(crate) fn special(model: u16) -> bool {
    matches!(model, 43 | 54)
}

pub(crate) fn select(data: &Impacts, model: u16, index: u32) -> Result<i32> {
    let group = if special(model) { 6 } else { 0 };
    data.sounds[group]
        .get(index as usize)
        .map(|&s| i32::from(s as i16))
        .ok_or_else(|| format!("Invalid RFD impact sound index {index}"))
}

fn hit_sound(data: &Impacts, model: u16, flags: u32, rng: &mut Random) -> Result<i32> {
    let heavy = if special(model) { 3566 } else { 4 };
    Ok(match (flags >> 16) & 15 {
        5 => 37,
        0 | 10 if flags & 8 == 0 => select(data, model, rng.below(3) as u32)?,
        0 | 3 | 10 => heavy,
        1 | 12 => {
            if flags & 1 != 0 {
                32
            } else {
                31
            }
        }
        2 | 6 => 15,
        7 => 17,
        8 => 3127,
        _ => -1,
    })
}

impl Impact {
    fn new(joint: u32) -> Self {
        Self {
            joint,
            flags: 0,
            cues: 0,
            sound: -1,
            direction: [0., 0., 1., 0.],
        }
    }

    fn directed(&mut self, ram: &Memory<'_>, model: u32, point: u32) -> Result<()> {
        let end = joint(ram, model, self.joint)?;
        let start = Vec3::from_array(ram.read(point)?);
        self.direction = normalize(end - start).extend(0.).to_array();
        self.cues |= CUT;
        Ok(())
    }

    fn frame(
        ram: &Memory<'_>,
        data: &Impacts,
        rng: &mut Random,
        [model, target, code, _]: [u32; 4],
    ) -> Result<Self> {
        let id = ram.read::<u16>(model + 216)?;
        let value = code >> 16;
        let effect = code & 0xffff;
        let mut impact = Self::new(value);
        if matches!(effect, 8 | 9) {
            impact.cues |= GLOBAL;
            impact.flags = 8;
        }
        match effect {
            5 | 8 => {
                impact.joint = u32::from(
                    *data
                        .joints
                        .get(value as usize)
                        .ok_or_else(|| format!("Invalid RFD cut preset {value}"))?,
                );
                impact.cues |= CUT;
                if effect == 5 {
                    impact.flags = 1;
                    if value != 5 && target != 0 {
                        impact.cues |= HEALTH;
                    }
                }
                if allows_cut(id) {
                    impact.sound = 1;
                }
            }
            6 | 9 => {
                if target != 0 {
                    impact.directed(ram, model, target + 32)?;
                }
                impact.sound = select(data, id, rng.below(3) as u32)?;
            }
            _ => {}
        }
        Ok(impact)
    }

    fn hit(
        ram: &Memory<'_>,
        data: &Impacts,
        rng: &mut Random,
        [model, source, context, _]: [u32; 4],
    ) -> Result<Self> {
        let [action, change, joint] = ram.read::<[u32; 3]>(context)?;
        let mut impact = Self::new(joint);
        let id = ram.read::<u16>(model + 216)?;
        let flags = ram.read::<u32>(source + 148)?;
        if flags & 0x800000 == 0 {
            if change & 4 == 0 && action == 23 {
                impact.cues |= CUT;
                impact.joint = 10;
                impact.flags = 1;
                if allows_cut(id) {
                    impact.sound = 1;
                }
            } else {
                impact.directed(ram, model, source + 112)?;
            }
        } else if flags & 0x200000 != 0 {
            impact.cues |= BLOW;
        }
        if flags & 0x400000 != 0 {
            impact.cues |= BURN;
        }
        if impact.sound < 0 {
            if flags & 0xf0000 == 0x80000 {
                impact.cues |= GUN;
            }
            impact.sound = hit_sound(data, id, flags, rng)?;
        }
        Ok(impact)
    }
}

fn attacker(ram: &Memory<'_>, model: u16, source: u32) -> Result<u32> {
    let category = ram.read::<i16>(source + 132)?;
    if ram.read::<u32>(source + 148)? & 0xf0000 != 0
        || !crate::actors::actor_damage_category(category)
        || ram.read::<u32>(source + 0x320)? & 0x100 == 0
    {
        return Ok(u32::MAX);
    }
    Ok(u32::from(allows_cut(model)))
}

impl Blood {
    pub fn impact(
        &mut self,
        ram: &mut Memory<'_>,
        data: &Impacts,
        rng: &mut Random,
        service: u32,
        args: [u32; 4],
    ) -> Result<u32> {
        let [a, b, c, d] = args;
        match service {
            op::ModelSounds => ram.write(a, bytes_of(&data.sounds))?,
            op::CutSound => return Ok(u32::from(allows_cut(a as u16))),
            op::SelectSound => return Ok(select(data, a as u16, b)? as u32),
            op::ChooseSound => return Ok(if special(a as u16) { c } else { b }),
            op::FrameImpact => {
                let impact = Impact::frame(ram, data, rng, args)?;
                if matches!(c & 0xffff, 5 | 8) {
                    self.cut_flags = Some(impact.flags as u16);
                }
                ram.write(d, bytes_of(&impact))?;
            }
            op::HitImpact => ram.write(d, bytes_of(&Impact::hit(ram, data, rng, args)?))?,
            op::ImpactAttacker => return attacker(ram, a as u16, b),
            op::BreakApart => {
                if crate::model::detached::start(ram, a, b, rng)? && c != 0 {
                    return Ok(u32::from(self.cut_flags.unwrap_or(data.cut_flags)) + 1);
                }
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
    fn model_44_suppresses_the_cut_but_keeps_the_common_sound() {
        let data = Impacts::default();
        let mut rng = Random(5);
        assert!(!allows_cut(44));
        for (model, sound) in [(43, 3566), (44, 4), (54, 3566)] {
            assert_eq!(hit_sound(&data, model, 8, &mut rng).unwrap(), sound);
        }
        assert_eq!(rng.0, 5);
        hit_sound(&data, 44, 0, &mut rng).unwrap();
        let mut expected = Random(5);
        expected.next();
        assert_eq!(rng.0, expected.0);
    }
}
