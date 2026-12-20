//! The initial sweep includes the gap from the owner's model to the hand.
//! Subsequent sweeps move from the previous item position. Floor contact
//! takes precedence over a simultaneous wall or ceiling hit.
mod bait;
mod bomb;
pub(crate) mod device;
mod dropped;
pub(crate) mod hook;
mod launch;
pub(crate) mod pinwheel;
pub(crate) mod place;
mod potion;
mod projectile;
mod scatter;
pub(crate) mod spread;
mod transform;

use super::{
    aim, fuse, lifetime, manager,
    motion::{self, Motion},
    settle,
    world::*,
};
use crate::{
    actors::{Actors, flags},
    bodies::{self, Contacts},
    collision::Stage,
    host::{Memory, op},
    math::wrap,
    random::Random,
    terrain::{Terrain, normalize},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
use std::f32::consts::FRAC_PI_2;
use tenchu_assets::Result;

const IN_FLIGHT: u32 = 0x100;
const REBOUND: u32 = 696;
include!(concat!(env!("OUT_DIR"), "/flight.rs"));

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Frame {
    manager: u32,
    players: u32,
    split: u32,
    pal: u32,
    index: u32,
    spacing: f32,
    definitions: u32,
    empty: u32,
    spin: u32,
    throw_bait: u32,
    land_bait: u32,
    bounce_bait: u32,
    bounce_drop: u32,
    return_hook: u32,
    settle: u32,
    grenade: u32,
    pinwheel: u32,
    smoke: u32,
    countdown: u32,
    drop_item: u32,
    throw_item: u32,
    extras: u32,
    stats: u32,
    throw_grenade: u32,
    land_grenade: u32,
    bounce_item: u32,
    bounce_smoke: u32,
    land_smoke: u32,
    land_flash: u32,
    land_potion: u32,
    redraw_spin: u32,
    redraw_dart: u32,
    hit_dart: u32,
    views: u32,
    default_layout: u32,
    hit_spread: u32,
    redraw_spread: u32,
    outgoing: u32,
    returning: u32,
    follow: u32,
    draw_item: u32,
    shots: [[u32; 2]; 3],
    whistle: u32,
    display: u32,
    land_wheel: u32,
    bounce_wheel: u32,
}

struct Flight<'a, 'm> {
    ram: &'a mut Memory<'m>,
    actors: &'a mut Actors,
    bodies: &'a Contacts,
    rng: &'a mut Random,
    motion: Motion<'a>,
    frame: Frame,
    axes: crate::math::Matrix,
    item: u32,
    effects: u32,
}

pub(crate) fn update(
    ram: &mut Memory<'_>,
    actors: &mut Actors,
    bodies: &Contacts,
    rng: &mut Random,
    (stage, terrain, axes): (&mut Stage, &Terrain, crate::math::Matrix),
    op: u32,
    [item, context, played, step]: [u32; 4],
) -> Result<u32> {
    let frame: Frame = ram.read(context)?;
    let mut flight = Flight {
        ram,
        actors,
        bodies,
        rng,
        motion: Motion {
            stage,
            terrain,
            spacing: frame.spacing,
            index: frame.index,
        },
        frame,
        axes,
        item,
        effects: 0,
    };
    if (op::FlashProjectile..=op::LandMagazine).contains(&op) {
        flight.impact(op, step, played != 0)?;
    } else {
        flight.update(op, played != 0)?;
    }
    Ok(flight.effects)
}

impl Flight<'_, '_> {
    fn read<T: Pod>(&self, offset: u32) -> Result<T> {
        self.ram.read(self.item + offset)
    }
    fn write<T: Pod>(&mut self, offset: u32, v: T) -> Result<()> {
        self.ram.write(self.item + offset, bytes_of(&v))
    }
    fn flags(&mut self, clear: u32, set: u32) -> Result<()> {
        flags(self.ram, self.item + FLAGS, clear, set)
    }
    fn schedule(&mut self, callback: u32) -> Result<()> {
        schedule(self.ram, self.item, callback)
    }
    fn pal(&self) -> bool {
        self.frame.pal != 0
    }

    fn activate(&mut self, register: bool) -> Result<()> {
        lifetime::activate(self.ram, self.item)?;
        if register {
            self.register()?;
        }
        Ok(())
    }

    fn source(&self) -> Result<u32> {
        fuse::source(
            self.ram,
            self.bodies,
            self.item,
            self.frame.players,
            self.frame.split != 0,
        )
    }

    fn stagger(&mut self, kind: i8, shape: i8) -> Result<()> {
        bodies::stagger(
            self.ram,
            self.item,
            self.frame.manager + manager::CONTACT_INDEX,
            kind,
            shape,
        )?;
        Ok(())
    }

    fn copy_head(&mut self) -> Result<()> {
        self.write(HEAD + 12, 1f32)?;
        self.write(POSITION, self.read::<[f32; 4]>(HEAD)?)
    }

    fn register(&mut self) -> Result<()> {
        if lifetime::register(self.ram, self.actors, self.item, true)? {
            self.effects |= REGISTER;
        }
        Ok(())
    }

    fn notice(&mut self) -> Result<()> {
        if lifetime::notice(self.ram, self.item, true)? {
            self.effects |= NOTICE;
        }
        Ok(())
    }

    fn start(&mut self, direction: Vec3, speed: f32, dy: f32) -> Result<()> {
        self.write(VELOCITY, direction.extend(0.).to_array())?;
        self.write(SPEED, speed)?;
        self.write(STEP + 4, dy)?;
        self.write(STEP + 12, 0f32)?;
        self.write(PHASE, 1i16)
    }

    fn horizontal(&mut self, release: bool) -> Result<()> {
        let speed = self.read::<f32>(SPEED)?;
        let [x, _, z] = self.read::<[f32; 3]>(VELOCITY)?;
        let (mut dx, mut dz) = (x * speed, z * speed);
        if release && self.read::<u32>(FLAGS)? & IN_FLIGHT == 0 {
            let owner = self.read::<u32>(OWNER)?;
            let [ox, _, oz] = self.ram.read::<[f32; 3]>(owner + 160 + 112)?;
            let [px, _, pz] = self.read::<[f32; 3]>(POSITION)?;
            dx = dx + px - ox;
            dz = dz + pz - oz;
            self.write(POSITION, ox)?;
            self.write(POSITION + 8, oz)?;
            self.flags(0, IN_FLIGHT)?;
        }
        self.write(STEP, dx)?;
        self.write(STEP + 8, dz)
    }

    fn sweep(&mut self) -> Result<u32> {
        self.move_by(Vec3::from_array(self.read(STEP)?), 10.)
    }

    fn move_by(&mut self, step: Vec3, offset: f32) -> Result<u32> {
        let hit = self.motion.advance(
            self.ram,
            self.item,
            step,
            offset,
            self.item + HEAD,
            self.item + SURFACE_NORMAL,
        )?;
        self.write(POSITION, self.read::<[f32; 4]>(HEAD)?)?;
        Ok(hit)
    }

    fn gravity(&mut self) -> Result<()> {
        self.drag(self.pal())
    }

    fn drag(&mut self, adjust: bool) -> Result<()> {
        self.write(STEP + 4, self.read::<f32>(STEP + 4)? + 0.5)?;
        let speed = self.read::<f32>(SPEED)? - if adjust { 0.072 } else { 0.06 };
        self.write(SPEED, if speed <= 0. { 0. } else { speed })
    }

    fn advance(&mut self) -> Result<u32> {
        let hit = self.sweep()?;
        if hit == 0 {
            self.gravity()?;
        }
        Ok(hit)
    }

    fn contact(&mut self, ground: bool) -> Result<()> {
        let slot = if ground { 3 } else { 2 };
        let callback = action_slot(self.ram, self.item, self.frame.definitions, slot)?;
        self.schedule(callback)
    }

    fn throw(&mut self) -> Result<()> {
        let owner = self.read::<u32>(OWNER)?;
        let yaw = self.ram.read::<f32>(owner + 52)?;
        let angle = wrap(yaw + 0.08726647);
        self.write(
            ROTATION + 4,
            if self.read::<i16>(CATEGORY)? == 10051 {
                wrap(yaw + FRAC_PI_2)
            } else {
                yaw
            },
        )?;
        let (speed, dy) = if self.read::<i8>(MODE)? == 9 {
            (0., 1.)
        } else {
            (if self.pal() { 14.4 } else { 12. }, -2.)
        };
        self.start(aim::heading(angle), speed, dy)?;
        self.write(REBOUND, -4f32)
    }

    fn check_support(&mut self, throw: u32) -> Result<()> {
        if settle::support(self.ram, &mut self.motion, self.item, self.frame.manager)?
            == settle::Support::Lost
        {
            self.schedule(throw)?;
            self.write(MODE, 9i8)?;
            self.flags(ACTIVE, 0)?;
        }
        Ok(())
    }

    fn update(&mut self, op: u32, played: bool) -> Result<()> {
        let phase = self.read::<i16>(PHASE)?;
        match op {
            op::PlaceExplosive | op::PlacePowder | op::PlaceTrap | op::PlaceRice => {
                return self.place(op, phase, played);
            }
            op::LandRice => return self.land_rice(phase),
            op::ArmMine => return self.mine(phase, played),
            op::ArmPowder => return self.powder(phase),
            op::BlastGrenade => return self.explode_grenade(phase, played),
            op::LaunchPinwheel | op::LandPinwheel | op::BouncePinwheel => {
                return self.wheel(op, phase);
            }
            op::BlastPinwheel => return self.explode_pinwheel(phase, played),
            op::ThrowSmoke
            | op::BounceSmoke
            | op::LandSmoke
            | op::ThrowFlash
            | op::LandFlash
            | op::ThrowGrenade
            | op::LandGrenade => return self.bomb(op, phase, played),
            op::TossPotion => return self.toss_potion(phase),
            op::LandPotion => return self.land_potion(phase),
            op::ScatterCaltrop..=op::LandWhistle => return self.small_item(op, phase),
            op::OpenTrap => return self.trap(phase, played),
            op::BreakEgg => return self.egg(phase, played),
            op::ThrowShuriken => return self.launch(projectile::Shot::Shuriken, phase),
            op::ThrowNeedle => return self.launch(projectile::Shot::Needle, phase),
            op::TossMagazine => return self.launch(projectile::Shot::Magazine, phase),
            op::FireBlowpipe => return self.launch(projectile::Shot::Dart, phase),
            op::FireBambooGun => return self.bamboo(phase, played),
            op::ThrowSpread => return self.spread(phase),
            op::HitSpread => return self.hit_spread(phase, played),
            op::LaunchHook | op::ThrowSpike | op::ReturnHook | op::StopHook => {
                return self.reel(op, phase, played);
            }
            op::MoveBait => return self.move_bait(),
            op::ResolveItem => return self.resolve(),
            op::DropFlight => return self.dropped(phase),
            op::DropBounce => return self.bounce(phase, false),
            op::LandBait => return self.bounce(phase, true),
            op::ThrowBait | op::TossBait | op::BounceBait => return self.bait(op, phase),
            op::ThrowItem if phase == 0 => self.throw()?,
            op::BounceItem | op::BounceGrenade if phase == 0 => self.reflect()?,
            _ => {}
        }
        self.horizontal(op == op::ThrowItem)?;
        if op == op::BounceGrenade {
            self.resolve()?;
        } else {
            self.arc(true)?;
        }
        self.effects |= DRAW | PROJECT;
        Ok(())
    }

    fn rebound(&mut self, limit: i16, speed: f32, initial: f32, retention: f32) -> Result<bool> {
        let old = self.read::<i16>(TIMER)?;
        self.write(TIMER, old.wrapping_add(1))?;
        if old == 0 {
            self.write(REBOUND, initial)?;
        }
        if old.wrapping_add(1) >= limit {
            return Ok(false);
        }
        let bounce = self.read::<f32>(REBOUND)?;
        self.write(SPEED, speed)?;
        self.write(STEP + 4, bounce)?;
        self.write(REBOUND, bounce * retention)?;
        self.write(STEP + 12, 0f32)?;
        self.write(PHASE, 1i16)?;
        Ok(true)
    }

    fn reflect(&mut self) -> Result<()> {
        self.flags(IGNORE_OWNER, 0)?;
        aim::turn(self.ram, self.item, self.item + VELOCITY)?;
        self.write(PHASE, 1i16)
    }

    fn arc(&mut self, adjust: bool) -> Result<()> {
        let hit = self.sweep()?;
        if hit & motion::FLOOR != 0 {
            self.contact(true)?;
        } else if hit != 0 {
            if hit & motion::CEILING != 0 {
                self.write(STEP + 4, 0f32)?;
            }
            self.contact(false)?;
        } else {
            self.drag(adjust && self.pal())?;
        }
        Ok(())
    }
}
