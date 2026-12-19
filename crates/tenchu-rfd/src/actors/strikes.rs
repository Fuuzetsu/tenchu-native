//! Attack windows, movement and model masks from stage/actor_attack.
use super::Actors;
use crate::{
    host::{Memory, op},
    math, model,
};
use bytemuck::bytes_of;
use bytemuck::{Pod, Zeroable};
use tenchu_assets::Result;

const ACTIVE: u32 = 0x1000;
const GUARD: u32 = 0x10000;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct Damage {
    pub(super) mask: u32,
    pub(super) power: f32,
    pub(super) flags: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct Strike {
    pub(super) hit: Damage,
    pub(super) impact: i16,
    pub(super) final_phase: i16,
    pub(super) codes: u32,
    pub(super) gauge: [u16; 2],
}

impl Strike {
    fn scale(&mut self, player: u8, enraged: bool, status: u8) {
        let mut multiplier = 1.;
        if self.final_phase != 0 {
            multiplier *= 5.;
        }
        if player < 2 {
            if self.codes & (0x100000 << player) != 0 {
                multiplier *= 5.;
            }
            if self.codes & 0x2000000 != 0 {
                multiplier += 1000.;
            }
            multiplier += f32::from(self.gauge[usize::from(player)]) * 0.02;
        }
        if enraged {
            multiplier *= 1.25;
            self.hit.flags |= 0x400000;
        }
        if status & 2 != 0 {
            multiplier *= 2.4;
            self.impact = self.impact.wrapping_mul(3);
        }
        if status & 4 != 0 {
            multiplier *= 1.5;
        }
        if status & 0x40 != 0 {
            multiplier *= 1.25;
        }
        self.hit.power *= multiplier;
        self.impact = self.impact.wrapping_shl(3);
    }
}

pub(crate) fn flags(ram: &mut Memory<'_>, address: u32, clear: u32, set: u32) -> Result<()> {
    let value = ram.read::<u32>(address)?;
    ram.write(address, bytes_of(&((value & !clear) | set)))
}

// Stopping the swing clears the active bit alone. A zero damage mask
// also clears the pending-update bit, leaving the previous mask field.
fn mask(ram: &mut Memory<'_>, model: u32, value: u32, damage: bool) -> Result<()> {
    if value == 0 {
        flags(
            ram,
            model + 212,
            if damage { 0x1400000 } else { 0x400000 },
            0,
        )
    } else {
        flags(ram, model + 212, 0xf0000, 0x1400000 | (value & 0xf0000))
    }
}

impl Damage {
    fn apply(self, ram: &mut Memory<'_>, model: u32, actor: u32) -> Result<()> {
        mask(ram, model, self.mask, true)?;
        if self.mask != 0 {
            ram.write(actor + 76, bytes_of(&self.power))?;
            ram.write(actor + 148, bytes_of(&self.flags))?;
        }
        Ok(())
    }
}

pub(crate) fn visibility(
    ram: &mut Memory<'_>,
    model: u32,
    visible: bool,
    alternate: bool,
) -> Result<()> {
    flags(
        ram,
        model + 212,
        0x300000,
        u32::from(!visible) << 20 | u32::from(alternate) << 21,
    )
}

pub(super) fn guard(ram: &mut Memory<'_>, actor: u32, active: bool) -> Result<()> {
    if active {
        flags(ram, actor + 796, 0, GUARD)?;
        let kind = ram.read::<u32>(actor + 816)?;
        let duration = ram.read::<i16>(kind + 100)?;
        ram.write(actor + 1200, bytes_of(&[duration.wrapping_shl(3), 0]))
    } else {
        flags(ram, actor + 796, GUARD, 0)
    }
}

pub(super) fn end(ram: &mut Memory<'_>, actor: u32) -> Result<()> {
    mask(ram, actor + 160, 0, false)?;
    flags(ram, actor + 796, ACTIVE, 0)?;
    flags(ram, actor + 148, 0x100000, 0)?;
    ram.write(actor + 137, &[0])?;
    effect(ram, actor + 160, false, false)
}

pub(super) fn effect(
    ram: &mut Memory<'_>,
    model: u32,
    enable: bool,
    alternate: bool,
) -> Result<()> {
    let bit = 25 + u32::from(!enable) + 2 * u32::from(alternate);
    flags(ram, model + 212, 0, 1 << bit)
}

pub(super) fn anchors(ram: &mut Memory<'_>, actor: u32) -> Result<()> {
    let model = actor + 160;
    let [a, b] = if ram.read::<i16>(actor + 132)? == 5100 {
        [model::joint_point(ram, model, 1)?, ram.read(model + 112)?]
    } else {
        [ram.read(actor + 600)?; 2]
    };
    ram.write(actor + 648, bytes_of(&[a, b]))?;
    flags(ram, actor + 796, 0, 0x10)
}

pub(super) fn movement(
    ram: &mut Memory<'_>,
    actor: u32,
    heading: f32,
    distance: f32,
) -> Result<()> {
    displace(ram, actor + 632, heading, distance)
}

pub(super) fn offset(ram: &mut Memory<'_>, actor: u32, delta: [f32; 4]) -> Result<()> {
    let mut movement = ram.read::<[f32; 4]>(actor + 632)?;
    for i in 0..3 {
        movement[i] += delta[i];
    }
    movement[3] = delta[3];
    ram.write(actor + 632, bytes_of(&movement))
}

pub(super) fn displace(
    ram: &mut Memory<'_>,
    point: u32,
    heading: f32,
    distance: f32,
) -> Result<()> {
    let mut movement = ram.read::<[f32; 4]>(point)?;
    shift(&mut movement, heading, distance);
    ram.write(point, bytes_of(&movement))
}

pub(super) fn shift(movement: &mut [f32; 4], heading: f32, distance: f32) {
    movement[0] -= heading.sin() * distance;
    movement[2] -= heading.cos() * distance;
}

impl Actors {
    pub(super) fn begin(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        mut strike: Strike,
    ) -> Result<()> {
        let player = ram.read::<u8>(actor + 915)?;
        strike.scale(
            player,
            ram.read::<i16>(actor + 1370)? > 0,
            ram.read(actor + 914)?,
        );
        strike.hit.apply(ram, actor + 160, actor)?;
        flags(ram, actor + 800, 0, 0x100)?;
        flags(ram, actor + 796, 0, ACTIVE)?;
        let collision = ram.read::<u16>(actor + 134)? | 4;
        ram.write(actor + 134, bytes_of(&collision))?;
        ram.write(actor + 90, bytes_of(&strike.impact))?;
        let serial = self.serial();
        if let Some(swings) = &mut self.swings
            && let Some(swing) = swings.get_mut(usize::from(player))
        {
            swing.start(actor, serial);
        }
        ram.write(actor + 152, bytes_of(&serial))
    }

    pub(super) fn strike(
        &mut self,
        ram: &mut Memory<'_>,
        service: u32,
        [actor, b, c, d]: [u32; 4],
    ) -> Result<u32> {
        match service {
            op::TurnHeading => {
                return Ok(math::wrap(f32::from_bits(actor) + f32::from_bits(b)).to_bits());
            }
            op::TurnActor => {
                let heading = actor + 160 + 132;
                let turn = math::wrap(ram.read::<f32>(heading)? + f32::from_bits(b));
                ram.write(heading, bytes_of(&turn))?;
            }
            op::ActorMove => {
                let heading = f32::from_bits(b);
                let mut distance = f32::from_bits(c);
                if ram.read::<u32>(actor + 800)? & 0x200 != 0 {
                    distance *= f32::from_bits(d);
                }
                movement(ram, actor, heading, distance)?;
            }
            op::ActorOffset => offset(ram, actor, ram.read(b)?)?,
            op::JointAnchors => anchors(ram, actor)?,
            op::BeginAttack => self.begin(ram, actor, ram.read(b)?)?,
            op::EndAttack => end(ram, actor)?,
            op::Guard => guard(ram, actor, b != 0)?,
            op::AttachmentVisibility => visibility(ram, actor, b != 0, c != 0)?,
            op::ModelEffect => effect(ram, actor, b != 0, c != 0)?,
            op::AttackMask => mask(ram, actor, b, false)?,
            op::AttackDamage => ram.read::<Damage>(c)?.apply(ram, actor, b)?,
            _ => unreachable!(),
        }
        Ok(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn player_boosts_precede_status_and_impact_wraps_on_reuse() {
        let mut strike = Strike {
            hit: Damage {
                mask: 1,
                power: 1.,
                flags: 9,
            },
            impact: 4097,
            final_phase: 1,
            codes: 0x2200000,
            gauge: [0, 50],
        };
        let mut npc = strike;
        strike.scale(1, true, 0x44);
        assert_eq!(strike.hit.power, 2404.6875);
        assert_eq!(strike.hit.flags, 0x400009);
        assert_eq!(strike.impact, -32760);
        npc.scale(255, false, 2);
        assert_eq!(npc.hit.power, 12.);
        assert_eq!(npc.impact, -32744);
        npc.scale(255, false, 2);
        assert_eq!(npc.impact, 576);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn stopping_a_swing_keeps_the_pending_mask_until_a_zero_damage_request() -> Result<()> {
        let mut bytes = [0; 2048];
        let mut ram = Memory(&mut bytes);
        let mut actors = Actors {
            serial: 49998,
            ..Actors::default()
        };
        let actor = 100;
        let render = actor + 160 + 212;
        ram.write(render, bytes_of(&0x3f0020u32))?;
        let strike = Strike {
            hit: Damage {
                mask: 0x53000,
                power: 9.,
                flags: 0x100080,
            },
            impact: 15,
            ..Strike::zeroed()
        };
        actors.begin(&mut ram, actor, strike)?;
        assert_eq!(ram.read::<u32>(render)?, 0x1750020);
        assert_eq!(ram.read::<u16>(actor + 152)?, 49999);
        end(&mut ram, actor)?;
        assert_eq!(ram.read::<u32>(render)?, 0x5350020);
        assert_eq!(ram.read::<u32>(actor + 148)?, 0x80);
        actors.begin(&mut ram, actor, Strike::zeroed())?;
        assert_eq!(ram.read::<u32>(render)?, 0x4350020);
        assert_eq!(ram.read::<u16>(actor + 152)?, 0);
        assert_eq!(ram.read::<f32>(actor + 76)?, 9.);
        assert_eq!(ram.read::<u32>(actor + 796)?, ACTIVE);
        Ok(())
    }
}
