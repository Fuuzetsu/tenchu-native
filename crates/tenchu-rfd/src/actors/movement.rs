//! Resolve animation displacement and wall clipping before testing
//! vertical support. The correction can persist across several ticks.
use super::{
    fall, flags,
    player::cover,
    stealth::{attempt::equipment, unpair},
};
use crate::{
    collision::Stage,
    host::{Memory, op},
    model::Rig,
    terrain::Terrain,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{Result, darkness::collision::StageData};

const MODEL: u32 = 272;
const CENTER: u32 = 600;
const PREVIOUS: u32 = 616;
const MOTION: u32 = 632;
const PHASE: u32 = 762;
const FLAGS: u32 = 796;
const STATE: u32 = 800;
const CARRY: u32 = 940;
const PARTNER: u32 = 1180;
const RETAIN: u32 = 0x10000000;
const BLOCKED: u32 = 0x8000;

mod footing;
mod ground;
mod hook;
mod ledge;
mod pair;
mod revival;
mod walls;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Check {
    index: u32,
    spacing: f32,
    pal: u32,
    idle: u32,
    skills: u32,
    alert: u32,
    bank: [u32; 2],
    bounds: u32,
    work: u32,
}

struct Movement<'a, 'm> {
    ram: &'a mut Memory<'m>,
    stage: &'a mut Stage,
    terrain: &'a mut Terrain,
    data: &'a StageData,
    rig: &'a Rig,
    number: u32,
    actor: u32,
    check: Check,
}

struct Step {
    start: [f32; 4],
    requested: [f32; 3],
    pal: u32,
    spacing: f32,
    work: u32,
    index: u32,
}

fn paired(ram: &mut Memory<'_>, actor: u32) -> Result<bool> {
    let other = ram.read::<u32>(actor + PARTNER)?;
    if other == 0 {
        return Ok(false);
    }
    let changed =
        |a| -> Result<bool> { Ok(ram.read::<i32>(a + 808)? != ram.read::<i32>(a + 1184)?) };
    if changed(actor)?
        || changed(other)?
        || (ram.read::<f32>(other + MODEL + 4)? - ram.read::<f32>(actor + MODEL + 4)?).abs() > 60.
    {
        unpair(ram, actor)?;
        return Ok(false);
    }
    flags(ram, actor + FLAGS, RETAIN, 0)?;
    Ok(true)
}

fn opposite(a: f32, b: f32) -> bool {
    a >= 0. && b < 0. || a <= 0. && b > 0.
}

fn carry(movement: &mut f32, remaining: &mut f32, limit: f32) {
    if *movement < 0. && *remaining > 0. || *movement > 0. && *remaining < 0. {
        *movement = remaining.clamp(-limit, limit);
        *remaining -= *movement;
    } else if (*remaining > 0. && *remaining > *movement)
        || (*remaining < 0. && *remaining < *movement)
    {
        *movement = *remaining;
    }
}

fn correction(requested: f32, movement: &mut f32, remaining: &mut f32, limit: f32) -> bool {
    if requested == *movement {
        *remaining = 0.;
    } else if opposite(requested, *movement) || requested.abs() < movement.abs() {
        if *movement > limit || *movement < -limit {
            let step = movement.clamp(-limit, limit);
            *remaining = *movement - step;
            *movement = step;
            return true;
        }
        *remaining = 0.;
    }
    false
}

impl Step {
    fn new(check: &Check) -> Self {
        Self {
            start: [0.; 4],
            requested: [0.; 3],
            pal: check.pal,
            spacing: check.spacing,
            work: check.work,
            index: check.index,
        }
    }

    fn limit(&self) -> f32 {
        if self.pal != 0 { 6. } else { 5. }
    }

    fn advance(&mut self, ram: &mut Memory<'_>, actor: u32) -> Result<bool> {
        flags(ram, actor + FLAGS, BLOCKED, 0)?;
        let change = ram.read::<u16>(actor + 1408)? & !3;
        ram.write(actor + 1408, bytes_of(&change))?;
        ram.write(actor + 744, &[0; 16])?;
        let mut movement = ram.read::<[f32; 4]>(actor + MOTION)?;
        if equipment(ram, actor)? == 5 && ram.read::<u32>(actor + STATE)? & 32 == 0 {
            movement[0] *= 0.8;
            movement[2] *= 0.8;
        }
        if self.pal != 0 {
            for value in &mut movement[..3] {
                *value *= 1.2;
            }
        }
        for offset in [MODEL, CENTER] {
            let [x, y, z] = ram.read::<[f32; 3]>(actor + offset)?;
            let position = [
                x + movement[0],
                y + movement[1],
                z + movement[2],
                movement[3],
            ];
            ram.write(actor + offset, bytes_of(&position))?;
        }
        self.start = ram.read(actor + PREVIOUS)?;
        let pos = ram.read::<[f32; 3]>(actor + CENTER)?;
        movement[0] = pos[0] - self.start[0];
        movement[2] = pos[2] - self.start[2];
        let travel = movement[0].abs() + movement[1].abs() + movement[2].abs();
        let mask = ram.read::<u32>(actor + FLAGS)?;
        let moving = travel > 0. || mask & RETAIN != 0;
        flags(ram, actor + STATE, 1, u32::from(moving))?;
        self.requested.copy_from_slice(&movement[..3]);
        if mask & RETAIN != 0 {
            let mut retained = ram.read::<[f32; 2]>(actor + CARRY)?;
            carry(&mut movement[0], &mut retained[0], self.limit());
            carry(&mut movement[2], &mut retained[1], self.limit());
            ram.write(actor + CARRY, bytes_of(&retained))?;
            if retained == [0.; 2] {
                flags(ram, actor + FLAGS, RETAIN, 0)?;
            }
        }
        ram.write(actor + MOTION, bytes_of(&movement))?;
        if moving && mask & 64 != 0 {
            fall::offset_point(ram, actor, &mut self.start)?;
        }
        Ok(moving)
    }

    fn correct(&self, ram: &mut Memory<'_>, actor: u32, contacts: u32, air: bool) -> Result<()> {
        let limit = if air {
            if self.pal != 0 { 9.6 } else { 8. }
        } else {
            self.limit()
        };
        let mut move_by = ram.read::<[f32; 3]>(actor + MOTION)?;
        let mut retained = ram.read::<[f32; 2]>(actor + CARRY)?;
        let mut set = if contacts & 3 != 0 { BLOCKED } else { 0 };
        for i in [1, 0, 2] {
            let different = self.requested[i] != move_by[i];
            if i != 1
                && correction(
                    self.requested[i],
                    &mut move_by[i],
                    &mut retained[i / 2],
                    limit,
                )
            {
                set |= RETAIN;
            }
            if different {
                let diff = self.requested[i] - move_by[i];
                for base in [CENTER, MODEL] {
                    let address = actor + base + 4 * i as u32;
                    let value = ram.read::<f32>(address)? - diff;
                    ram.write(address, bytes_of(&value))?;
                }
            }
        }
        ram.write(actor + CARRY, bytes_of(&retained))?;
        ram.write(actor + MOTION, bytes_of(&move_by))?;
        flags(ram, actor + FLAGS, 0, set)
    }
}

impl Movement<'_, '_> {
    fn phase(&mut self, phase: i16) -> Result<()> {
        self.ram.write(self.actor + PHASE, bytes_of(&phase))
    }
    fn play(&mut self, clip: u32, frames: u32) -> Result<()> {
        crate::model::motion::play_action(
            self.ram,
            self.rig,
            self.check.bank,
            self.actor,
            clip,
            frames,
        )
    }

    fn finish_action(&mut self, blend: u8) -> Result<()> {
        let [clip, frames, action] = super::actions::rest_blend(self.ram, self.actor, Some(blend))?;
        self.play(clip, frames)?;
        super::actions::set(self.ram, self.actor, action)
    }

    fn horizontal(&mut self) -> Result<()> {
        let (actor, number) = (self.actor, self.number);
        let (ram, stage, terrain) = (&mut *self.ram, &mut *self.stage, &*self.terrain);
        let mut data = Step::new(&self.check);
        if paired(ram, actor)? {
            pair::resolve(ram, actor, stage, terrain, &data)?;
        } else if data.advance(ram, actor)? {
            let state = ram.read::<u32>(actor + STATE)?;
            let action = ram.read::<i32>(actor + 808)?;
            let contacts = if state & 8 != 0 {
                if ram.read::<u32>(actor + FLAGS)? & 0x2000 == 0 {
                    cover::follow(ram, stage, terrain, actor, data.spacing)?
                } else {
                    0
                }
            } else if state & 0x08000000 != 0 {
                data.footing(ram, stage, terrain, actor, true)?
            } else if action == 12 && crate::arena::is_player(ram.read::<u8>(actor + 915)?) {
                data.footing(ram, stage, terrain, actor, false)?
            } else if action == 26 && ram.read::<u32>(actor + FLAGS)? & 0x80000 != 0 {
                data.slide(ram, stage, actor, number)? | data.terrain_walls(ram, actor, terrain)?
            } else {
                let kind = ram.read::<u32>(actor + 816)?;
                let air =
                    state & 0x204 == 0x200 && !matches!(ram.read::<u16>(kind + 2)?, 3400 | 5100);
                data.walls(ram, actor, stage, terrain, air)?
            };
            data.correct(ram, actor, contacts, contacts & 16 != 0)?;
        }
        Ok(())
    }

    fn advance(&mut self) -> Result<()> {
        self.horizontal()?;
        self.vertical()?;
        for offset in [CENTER, MODEL] {
            self.ram.write(self.actor + offset + 12, bytes_of(&1f32))?;
        }
        Ok(())
    }
}

pub(crate) fn step<S: tenchu_assets::ReadAt>(
    ram: &mut Memory<'_>,
    stage: &mut Stage,
    terrain: &mut Terrain,
    files: &crate::files::Files<S>,
    rng: &mut crate::random::Random,
    op: u32,
    [actor, address, number, argument]: [u32; 4],
) -> Result<u32> {
    let check = ram.read(address)?;
    let mut movement = Movement {
        ram,
        stage,
        terrain,
        data: files.stage(number)?,
        rig: &files.rig,
        number,
        actor,
        check,
    };
    match op {
        op::TerrainMove => movement.advance()?,
        op::TryRevival => {
            return Ok(super::actions::try_revival(movement.ram, movement.actor)?.into());
        }
        op::UseRevival => return movement.use_revival(argument, rng),
        op::ClipActorStep => return movement.clip(argument),
        op::LevelGrapple => movement.level_pitch()?,
        op::PullGrapple => return movement.pull(argument),
        op::UseGrapple => return movement.use_grapple(argument),
        op::HangLedge => return movement.hang(argument),
        op::DropLedge => movement.drop_ledge(argument)?,
        _ => unreachable!(),
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn retained_push_is_consumed_only_when_reversing_direction() {
        let (mut step, mut push) = (0., -12.);
        carry(&mut step, &mut push, 5.);
        assert_eq!((step, push), (-12., -12.));
        step = 2.;
        carry(&mut step, &mut push, 5.);
        assert_eq!((step, push), (-5., -7.));
        step = -3.;
        carry(&mut step, &mut push, 5.);
        assert_eq!((step, push), (-7., -7.));
    }

    #[test]
    fn a_smaller_step_in_the_same_direction_keeps_the_old_remainder() {
        let (mut step, mut push) = (8., -3.);
        assert!(!correction(9., &mut step, &mut push, 5.));
        assert_eq!((step, push), (8., -3.));
        assert!(correction(-9., &mut step, &mut push, 5.));
        assert_eq!((step, push), (5., 3.));
    }
}
