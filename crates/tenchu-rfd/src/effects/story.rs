//! Actor-track effects. An absolute position command need not have an
//! actor. Joint commands always use the model from the performing role.
pub(crate) mod ending;
mod orb;
pub(crate) mod portal;
use super::{Frame, cut, damage, enchant, fuse, life, lights, sword};
use crate::{
    blood::{Bleed, Blood, Cut},
    host::{Host, Memory, op},
    model,
    tasks::{Spec, Tasks, callback},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::Vec3;
pub(crate) use orb::circle;
use tenchu_assets::{ReadAt, Result};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct Bindings {
    pub(crate) region: u32,
    pub(crate) buffer: u32,
    pub(crate) hit: u32,
    fade: u32,
    pub(super) view: u32,
    pub(super) active_view: u32,
    pub(crate) render: u32,
    skull: [u32; 2],
    pub(super) fuse: [u32; 2],
    damage: [u32; 2],
    pub(super) released: u32,
    pub(super) gatotu: u32,
    pub(super) oni: u32,
    pub(super) swaps: u32,
    pub(super) clear: u32,
}

pub(crate) struct Scene {
    pub frame: Frame,
    pub cut: i16,
    pub running: bool,
    pub end: bool,
}

pub(crate) fn wind<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    params: crate::wind::Parameters,
) -> Result<u32> {
    let ptr = host.cues.wind;
    let old = ram.read::<u32>(ptr)?;
    if old != 0 {
        Tasks::destroy(ram, old)?;
    }
    let id = host.tasks.schedule(
        ram,
        &mut host.pool,
        Spec {
            callback: callback(op::StepStoryWind),
            alternate: 0,
            priority: 0,
            size: 80,
            group: 17,
            label: *b"wind",
        },
    )?;
    ram.write(id + 32, &[0; 16])?;
    host.air.start(params, &mut host.rng);
    ram.write(ptr, bytes_of(&id))?;
    Ok(id)
}

// The return value requests the delayed stage-five explosion, whose
// position must remain valid after the script advances.
pub(crate) fn trigger<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    actor: u32,
    stage: u32,
    code: u32,
    value: [f32; 4],
) -> Result<bool> {
    let action = code & 0xffff;
    let joint = if actor == 0 { 0 } else { (code >> 16) & 255 };
    let model = actor + 160;
    let cut = ram.read::<i16>(host.sky_data.cut)?;
    let b = host.cues.roles;
    match (stage, action) {
        (0 | 2 | 7, 0) | (3 | 5, 2) | (4, 0) => {
            let direction = if stage == 4 {
                Vec3::Z
            } else {
                Vec3::from_slice(&value)
            };
            let cut = Cut {
                model,
                joint,
                flags: 1,
                direction,
                streams_only: false,
                mode: u32::from(ram.read::<u16>(b.region)?),
            };
            host.blood
                .schedule_cut(ram, &mut host.pool, &mut host.tasks, cut)?;
        }
        (0, 1) => {
            cut::start(host, ram, 0, model, (cut as u32) << 16 | joint)?;
        }
        (3, 0) => {
            life::start(host, ram, [value[0], value[1], value[2]], false, false)?;
        }
        (3, 1) => {
            wind(
                host,
                ram,
                crate::wind::Parameters {
                    horizontal: value[0],
                    vertical: value[1],
                    period: value[2] as i32 as i16,
                },
            )?;
        }
        (4, 1..=3) => {
            let mut p = model::joint_point(ram, model, joint)?;
            let mode = match action {
                1 => 2,
                2 => 1,
                _ => 0x10001,
            };
            if mode & 3 == 1 {
                p[3] = 1.;
            }
            super::spray::at(host, ram, stage, mode, p)?;
            super::ripple::at(host, ram, p, stage, false)?;
        }
        (4, 4..=6) => {
            if Blood::mode(u32::from(ram.read::<u16>(b.region)?)) != 0 {
                let kind = [5, 7, 4][(action - 4) as usize];
                let bleed = Bleed::new(
                    model,
                    11,
                    Vec3::new(-3., -4., -8.5),
                    [-0.2, -0.3, -0.5, 0.],
                    kind,
                    cut,
                );
                host.blood
                    .schedule_bleed(ram, &mut host.pool, &mut host.tasks, bleed)?;
            }
        }
        (4, 7 | 8) | (17, 0 | 1) => orb::start(host, ram, model, cut, matches!(action, 0 | 7))?,
        (4, 9) => {
            let portal = ram.read::<u32>(host.cues.portal)?;
            if portal != 0 {
                ram.write(portal + 216, &[0; 2])?;
            }
        }
        (5, 0) => return Ok(true),
        (5, 1) => orb::mirror(host, ram, model)?,
        (6, 0) => {
            cut::start(host, ram, 2, model, joint)?;
        }
        (6, 1) => {
            host.cut_enchantment = enchant::create(host, ram, model, joint, 0, false)?;
        }
        (6, 2) if host.cut_enchantment != 0 => {
            enchant::fade(ram, host.cut_enchantment, 60)?;
        }
        (6, 3) => {
            enchant::create(host, ram, model, joint, 0, true)?;
        }
        (8, 0) => {
            cut::start(host, ram, 1, model, value[0] as i32 as u32)?;
        }
        (8, 1) => {
            cut::start(host, ram, 3, ram.read(actor + 876)?, 0)?;
        }
        (9, 0..=4) => {
            lights::create(host, ram, model, joint, action, cut)?;
        }
        (9, 5) => {
            lights::wand(host, ram, ram.read(actor + 876)?, cut)?;
        }
        (9, 6) => {
            let amount = u32::from(value[0] as i32 as u16) | (value[1] as i32 as u32) << 16;
            host.request(
                ram,
                op::CutFade,
                [model, amount, cut as u32, callback(op::StepFadeOwner)],
            )?;
        }
        (9, 7) => fuse::attach(host, ram, model, joint, value, cut)?,
        (9, 8 | 11) => {
            lights::create(
                host,
                ram,
                model,
                value[0] as i32 as u32,
                if action == 8 { 5 } else { 6 },
                cut,
            )?;
        }
        (9, 9 | 13) => {
            sword::start(
                host,
                ram,
                ram.read(actor + 876)?,
                model,
                joint,
                cut,
                action == 13,
            )?;
        }
        (9, 10 | 12) => {
            let [update, draw] = b.damage;
            let (scale, kind) = if action == 10 { (5, 2) } else { (3, 3) };
            damage::create(
                host,
                ram,
                model,
                scale,
                100,
                [update, draw, callback(op::StepShockOwner), cut as u32, kind],
            )?;
        }
        _ => {}
    }
    Ok(false)
}

pub(crate) fn step<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    id: u32,
    service: u32,
) -> Result<()> {
    let end = ram.read::<u32>(host.sky_data.signals)? & 1 != 0;
    if service == op::StepStoryWind {
        if end {
            ram.write(host.cues.wind, &[0; 4])?;
            return Tasks::destroy(ram, id);
        }
        host.air.tick(&mut host.rng);
        ram.write(id + 32, bytes_of(&host.air.velocity.to_array()))?;
        return Ok(());
    }
    let cut = ram.read::<i16>(host.sky_data.cut)?;
    let running = ram.read::<u32>(host.layout.mission_flags)? & 1 != 0;
    let frame = host.cues.effects(ram, host.layout.flags)?;
    let scene = Scene {
        cut,
        end,
        running,
        frame,
    };
    let stopped = end || !running;
    let view = match service {
        op::StepTransition | op::DrawTransition => {
            return super::transitions::step(host, ram, id, &scene, service == op::StepTransition);
        }
        op::StepDust | op::DrawDust => {
            return super::dust::step(host, ram, id, &scene, service == op::StepDust);
        }
        op::StepWeather..=op::DrawLightning => return host.weather_task(ram, id, &scene, service),
        op::StepCascade | op::DrawCascade => {
            return host.waterfall_task(ram, id, &scene, service == op::StepCascade);
        }
        op::StepWaterTrail | op::DrawWaterTrail => {
            return host.trail_task(ram, id, &scene, service == op::StepWaterTrail);
        }
        op::StepRiver | op::DrawRiver => {
            return host.river_task(ram, id, &scene, service == op::StepRiver);
        }
        op::StepGust..=op::DrawFinalLens => return ending::step(host, ram, id, &scene, service),
        op::StepCocoon..=op::StepSpherePulse => {
            return super::sphere::cut::step(host, ram, id, &scene, service);
        }
        op::StepEnchant..=op::DrawEnchantBurst => {
            return enchant::step(host, ram, id, &scene, service);
        }
        op::StepStorySprites | op::DrawStorySprites => {
            return cut::step(
                host,
                ram,
                id,
                frame,
                cut,
                service == op::StepStorySprites,
                stopped,
            );
        }
        op::StepMirror | op::DrawMirror => {
            return orb::reflect(host, ram, id, frame, service == op::StepMirror, stopped);
        }
        op::StepPortal..=op::StepPortalRelease => {
            return portal::step(host, ram, id, &scene, service);
        }
        op::StepBlood | op::DrawBlood => {
            host.blood_task(ram, id, &scene, service == op::StepBlood)?
        }
        op::StepStandingSpray..=op::StepFineSpray => {
            super::spray::step(host, ram, id, &scene, service)?
        }
        op::StepRippleEmitter..=op::DrawWideRipple => {
            super::ripple::step(host, ram, id, &scene, service)?
        }
        op::StepColdBreath..=op::DrawFootRings => {
            super::frost::step(host, ram, id, &scene, service)?
        }
        op::StepFly | op::DrawFly => {
            return super::character::fly(ram, &mut host.rng, id, &scene, service == op::StepFly);
        }
        op::StepFootSpark | op::DrawFootSpark => {
            super::contact::step(host, ram, id, &scene, service == op::StepFootSpark)?
        }
        op::StepSmokeBall | op::DrawSmokeBall => {
            super::smoke::step(host, ram, id, &scene, service == op::StepSmokeBall)?
        }
        op::StepBladeDust => return super::dust::blade::step(host, ram, id, scene.end),
        op::StepSplashPool | op::DrawSplashPool => {
            super::splash::step(host, ram, id, &scene, service == op::StepSplashPool)?
        }
        op::StepDrips..=op::DrawCrystals => {
            return super::splash::cave::step(host, ram, id, &scene, service);
        }
        op::ChannelSteam..=op::LavaDoor => {
            return super::lava::step(host, ram, id, &scene, service);
        }
        op::StepFlock..=op::DrawBeams => return super::night::step(host, ram, id, &scene, service),
        op::StepExplosionSequence..=op::DrawBlastGround => {
            super::explosion::step(host, ram, id, &scene, service)?
        }
        op::StepFirework..=op::DrawStrikeSparks => {
            return super::fireworks::step(host, ram, id, &scene, service);
        }
        op::StepSinm..=op::DrawKekkai => super::rites::step(host, ram, id, &scene, service)?,
        op::StepMcTrail..=op::DrawMcGas => super::gun::mc::step(host, ram, id, &scene, service)?,
        op::StepWire..=op::DrawBlow => super::strike::step(host, ram, id, &scene, service)?,
        op::StepIceFragments | op::DrawIceFragments => {
            super::strike::ice::fragments(host, ram, id, &scene, service == op::StepIceFragments)?
        }
        op::StepCharge | op::DrawCharge => {
            return super::charge::step(host, ram, id, &scene, service == op::StepCharge);
        }
        op::StepGatotu..=op::DrawGatotuRelease => {
            super::gatotu::step(host, ram, id, &scene, service)?
        }
        op::StepMuramasa | op::DrawMuramasa => {
            return super::blade::step(host, ram, id, &scene, service == op::StepMuramasa);
        }
        op::StepVanish..=op::DrawDeathAura => {
            return super::vanish::step(host, ram, id, &scene, service);
        }
        op::StepKimTo..=op::DrawTornado => super::storm::step(host, ram, id, &scene, service)?,
        op::StepOniBand..=op::DrawOniAura => super::oni::step(host, ram, id, &scene, service)?,
        op::StepStageNine..=op::DrawStageNineFoot => {
            super::cocoon::step(host, ram, id, &scene, service)?
        }
        op::StepPoem | op::DrawPoem => {
            return super::poem::step(host, ram, id, scene.end, service == op::StepPoem);
        }
        op::StepWaveRibbon | op::DrawWaveRibbon => {
            super::ribbon::step_wave(host, ram, id, &scene, service == op::StepWaveRibbon)?
        }
        op::StepBurningWeapon => {
            return super::fire::control(ram, &mut host.pool, &mut host.tasks, id, end);
        }
        op::StepBurningArrow => {
            return super::arrow::update(ram, &mut host.pool, &mut host.tasks, id, end);
        }
        op::StepFireParticles..=op::DrawFireTrail => {
            let offset = service - op::StepFireParticles;
            let update = offset & 1 == 0;
            let layer = offset / 2;
            return super::fire::layer(host, ram, id, &scene, layer, update);
        }
        op::StepArrowSmoke..=op::DrawArrowFlames => {
            let offset = service - op::StepArrowSmoke;
            let update = offset & 1 == 0;
            let layer = offset / 2;
            return super::arrow::layer(ram, &mut host.rng, id, &scene, layer == 1, update);
        }
        op::StepImpactFlash..=op::DrawImpactFragments => {
            let offset = service - op::StepImpactFlash;
            let update = offset & 1 == 0;
            let layer = offset / 2;
            super::impact::step(host, ram, id, &scene, layer, update)?
        }
        op::StepGunFlash..=op::DrawGunHitFlash => {
            let offset = service - op::StepGunFlash;
            let update = offset & 1 == 0;
            let layer = offset / 2;
            super::gun::layer(host, ram, id, &scene, layer, update)?
        }
        op::StepNakSpark => return super::gun::burst(host, ram, id, end),
        op::StepOrb | op::DrawOrb => {
            return orb::update(host, ram, id, &scene, service == op::StepOrb);
        }
        op::StepCircle | op::DrawCircle => {
            return orb::rim(host, ram, id, &scene, service == op::StepCircle);
        }
        op::StepJewel..=op::DrawWand => lights::step(host, ram, id, service, &scene)?,
        op::StepIza..=op::DrawAyameLight => sword::step(host, ram, id, service, &scene)?,
        op::StepFuseOwner => {
            host.request(ram, op::StepCutFuse, [id, cut as u32, stopped.into(), 0])?;
            false
        }
        op::StepFadeOwner => {
            host.request(
                ram,
                op::StepCutFade,
                [id, cut as u32, running.into(), host.cues.roles.fade],
            )?;
            false
        }
        op::StepShockOwner => {
            host.request(ram, op::StepCutLightning, [id, cut as u32, end.into(), 0])?;
            false
        }
        _ => unreachable!(),
    };
    if view {
        ram.write(host.cues.roles.view, bytes_of(&frame.split))?;
    }
    Ok(())
}
