//! The model list applies expressions, ambient interpolation and wind
//! as it visits each view. These changes must precede the mesh passes.
use super::*;
use crate::{
    graphics::Device,
    host::Host,
    lighting::{bank::Bank, model::Model as Lights},
    model::{cloth, flip_y, material, pass, visibility},
};
use glam::Vec3;
use std::mem::offset_of;

pub(in crate::model) const PAUSED: u32 = 0x80000000;
pub(in crate::model) const SPLIT: u32 = 0x04000000;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(in crate::model) struct Scene {
    pub(in crate::model) draw: pass::View,
    pub(in crate::model) resources: u32,
    pub(in crate::model) bounds: u32,
    pub(in crate::model) stage: u32,
    pub(in crate::model) view: u32,
    pub(in crate::model) flags: u32,
    pub(in crate::model) mission: u32,
    pub(in crate::model) fade: i32,
    pub(in crate::model) player: u32,
    pub(in crate::model) white: u32,
    pub(in crate::model) host: u32,
    pub(in crate::model) wind: u32,
    pub(in crate::model) weapon: u32,
    pub(in crate::model) direction: u32,
    pub(in crate::model) capture: [u32; 3],
}

impl Model {
    fn ambient_light(&mut self, bank: &Bank) -> Result<[f32; 4]> {
        let mut scale = self.light_scale;
        for v in &mut scale[..3] {
            *v *= 1. / 128.;
        }
        let base = bank
            .ambient
            .get(self.ambient_index as usize)
            .ok_or("Invalid RFD ambient slot")?;
        for (i, v) in self.ambient.iter_mut().enumerate() {
            *v = *v * 0.8 + (base[i] * scale[i]) * 0.2;
        }
        scale[3] /= 127.;
        Ok(scale)
    }

    fn shading(&mut self, bank: &Bank, mode: u32, legacy: bool) -> Lights {
        let fixed = matches!(mode, 6 | 7 | 11);
        if !fixed {
            let (ids, _) = bank.nearest(Vec3::from_slice(&self.origin));
            self.nearest[..2].copy_from_slice(&ids);
        }
        let mut ambient = self.ambient;
        ambient[3] /= 127.;
        Lights {
            ambient,
            nearest: self.nearest.map(i32::from),
            radius_scale: match (legacy, fixed) {
                (false, _) => 3.,
                (true, true) => 3.5,
                (true, false) => 2.5,
            },
            light_scale: 2.,
            specular: 0.05,
            ..Lights::default()
        }
    }

    fn prop_lights(&mut self, bank: &Bank, mode: u32) -> Result<Lights> {
        let color = self.ambient_light(bank)?;
        let mut lights = self.shading(bank, mode, true);
        lights.colors[0] = color;
        Ok(lights)
    }

    fn detail(&self, view: u32) -> Result<u8> {
        self.detail
            .get(view as usize)
            .map(|v| v & 3)
            .ok_or_else(|| "Invalid RFD model view".into())
    }

    fn prepare<S>(
        &mut self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        scene: &Scene,
        camera: [Matrix; 2],
    ) -> Result<bool> {
        let mesh = self.instance;
        let blend = if self.flags & 0x10000 != 0 {
            1
        } else if self.flags & 0x8000 != 0 {
            2
        } else {
            0
        };
        ram.write(mesh + 0x90, &[blend])?;
        let paused = scene.flags & PAUSED != 0;
        if self.detail(scene.view)? <= 1 && self.flags & 16 == 0 {
            for (i, channel) in self.channels.into_iter().enumerate() {
                if self.render & (1 << i) != 0 && channel != 0 {
                    channels::apply(ram, &host.files.expressions, channel, mesh, paused)?;
                }
            }
        }
        let [[x0, y0, z0, _], [x1, y1, z1, _]] = self.world;
        if scene.host != 0 {
            let outside = visibility::outside(
                camera,
                [x0 - 200., -y1 - 200., z0 - 200.],
                [x1 + 200., -y0 + 200., z1 + 200.],
            );
            ram.write(mesh + 0x92, &[outside as u8])?;
        }
        if host.tools.arena.is_none()
            && scene.stage != 26
            && visibility::outside(camera, [x0, -y1, z0], [x1, -y0 + 20., z1])
        {
            return Ok(false);
        }
        if ram.read::<i8>(mesh + 0x94)? != 0 {
            let wind = host.air.cloth(
                Vec3::from_slice(&self.origin),
                scene.wind != 0,
                scene.weapon != 0,
            );
            cloth::character_wind(
                ram,
                host.death.model_rng(&mut host.rng),
                mesh,
                scene.draw.scratch,
                wind,
                paused,
            )?;
        }
        material::option(ram, mesh, b"Option", u8::from(self.render & 0x1000 != 0))?;
        Ok(true)
    }

    fn passes(
        &mut self,
        bank: &Bank,
        ram: &mut Memory<'_>,
        scene: &Scene,
        camera: [Matrix; 2],
    ) -> Result<pass::Passes> {
        let mesh = self.instance;
        let mut lights = self.shading(bank, scene.draw.mode, false);
        if scene.mission & 1 == 0 {
            lights.light_scale = 5.;
        }
        let lit = !lights.ambient.iter().any(|&x| x < 0.03);
        ram.write(mesh + 0x60, &[lit as u8])?;
        if self.flags & 0x40000 != 0 {
            lights.ambient[3] = (256 - scene.fade) as f32 / 256.;
        }
        ram.write(scene.draw.lights, bytes_of(&lights))?;
        ram.write(mesh + 0x64, &[u8::from(scene.white == 0)])?;
        if self.render & 0x800 != 0 && self.id == 54 {
            ram.write(mesh + 0x65, &[1, 3])?;
        }
        ram.write(mesh + 0x329, &[self.texture as u8])?;

        // The retail query result is discarded. Only active camouflage
        // can suppress this submission, and only outside scripted modes.
        let mut passes = pass::Passes {
            query: scene.player == 0,
            ..pass::Passes::default()
        };
        let hidden = ram.read::<u8>(mesh + 0x93)? != 0;
        if hidden && scene.mission & 1 == 0 && !matches!(scene.draw.mode, 7 | 11) {
            ram.write(mesh + 0x57, &[0])?;
            return Ok(passes);
        }
        let [[x0, _, z0, _], [x1, y, z1, _]] = self.world;
        if scene.draw.demo & 1 == 0
            && self.flags & 0x80 == 0
            && (!visibility::outside(camera, [x0, -y + 20., z0], [x1, -y, z1])
                || scene.white != 0
                || scene.player == 2
                || scene.flags & (PAUSED | SPLIT) != 0)
        {
            passes.shadow = Some(scene.direction);
        }
        if self.flags & 0x20000 == 0 {
            passes.mesh = true;
        } else if !hidden {
            passes.capture = Some(scene.capture);
        }
        Ok(passes)
    }
}

pub(in crate::model) fn axes<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    address: u32,
    device: u32,
    scratch: u32,
) -> Result<()> {
    let model: Model = ram.read(address)?;
    pass::axes(&mut host.graphics, ram, device, model.instance, scratch)
}
pub(in crate::model) fn actor<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    address: u32,
    device: u32,
    mode: u32,
    scene: &Scene,
    player: Option<usize>,
) -> Result<u32> {
    let mut model: Model = ram.read(address)?;
    if model.resource != ram.read::<u32>(scene.resources + u32::from(model.id) * slots::SIZE)? {
        return Ok(0);
    }
    if mode != 0 {
        ram.write(scene.bounds, bytes_of(&model.transform))?;
        model.ambient_light(&host.lights)?;
    }
    let camera = visibility::camera(ram, device)?;
    if model.prepare(host, ram, scene, camera)? {
        model.submit(host, ram, scene, address, device, player)?;
    } else {
        let [[x0, y0, z0, _], [x1, y1, z1, _]] = model.world;
        if !visibility::outside(
            visibility::widescreen(camera),
            [x0, -y1, z0],
            [x1, -y0 + 20., z1],
        ) {
            // Weapons have a separate visibility path. Retain the body too, so a
            // later aspect change can reveal both on the same paused frame.
            let start = host.graphics.frame.commands.len();
            let palette = host.graphics.palette;
            let mut extra = model;
            let mut side = *scene;
            side.flags |= PAUSED;
            let result = ram.preview(|ram| {
                material::option(
                    ram,
                    extra.instance,
                    b"Option",
                    u8::from(extra.render & 0x1000 != 0),
                )?;
                extra.submit(host, ram, &side, address, device, player)
            });
            host.graphics.palette = palette;
            result?;
            for command in &mut host.graphics.frame.commands[start..] {
                if let crate::graphics::Command::Draw(d) = command {
                    d.culled = true;
                }
            }
        }
    }
    ram.write(address, bytes_of(&model))?;
    Ok(0)
}

impl Model {
    fn submit<S>(
        &mut self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        scene: &Scene,
        address: u32,
        device: u32,
        player: Option<usize>,
    ) -> Result<()> {
        let camera = visibility::camera(ram, device)?;
        let passes = self.passes(&host.lights, ram, scene, camera)?;
        let original = if let Some(i) = player
            && self.render & 0x800 == 0
        {
            host.tools.death_poses[i].apply(ram, address, self.instance)?
        } else {
            None
        };
        let patrol = if player.is_none()
            && let Some(challenge) = &host.tools.challenge
        {
            let index = ram.read::<u16>(address + 1060)?;
            if index < 128
                && ram.read::<u32>(host.layout.actors + u32::from(index) * 4)? == address - 160
            {
                challenge.body(usize::from(index)).map(str::to_owned)
            } else {
                None
            }
        } else {
            None
        };
        let outfit = match player {
            Some(i) => host.outfits.get_mut(i),
            None => patrol
                .as_ref()
                .and_then(|id| host.patrol_outfits.get_mut(id)),
        };
        let mesh = if let Some(outfit) = outfit.filter(|outfit| outfit.active()) {
            let wind = host.air.cloth(
                Vec3::from_slice(&self.origin),
                scene.wind != 0,
                scene.weapon != 0,
            );
            outfit.wear(
                ram,
                self.instance,
                scene.draw.scratch,
                wind,
                scene.flags & PAUSED != 0,
            )?
        } else {
            self.instance
        };
        let start = host.graphics.frame.commands.len();
        if mesh != self.instance || original.is_some() {
            let state: Device = ram.read(device)?;
            material::option(ram, mesh, b"Option", u8::from(self.render & 0x1000 != 0))?;
            scene.draw.submit(host, ram, device, mesh, passes)?;
            ram.write(device, bytes_of(&state))?;
            // Surface effects and interpolation still track the same actor.
            for command in &mut host.graphics.frame.commands[start..] {
                if let crate::graphics::Command::Draw(draw) = command {
                    draw.layer = if player.is_some() {
                        crate::EffectLayer::Outfit
                    } else {
                        crate::EffectLayer::PatrolOutfit
                    };
                    if let Some((p, _)) = &mut draw.skin
                        && p.model == mesh as usize
                    {
                        p.model = self.instance as usize;
                    }
                }
            }
        }
        if let Some(original) = original {
            original.restore(ram, self.instance)?;
        }
        let first = host.graphics.frame.commands.len();
        // Keep the retail channel untouched; the renderer can select a neutral
        // eye key once a living player's hurt sequence has finished.
        host.graphics.resting_eyes = player.is_some()
            && scene.draw.mode == 3
            && ram.read::<f32>(address - 88)? > 0.
            && channels::held_hurt_eyes(ram, self.channels[0])?;
        let submitted = scene.draw.submit(host, ram, device, self.instance, passes);
        host.graphics.resting_eyes = false;
        submitted?;
        if first > start {
            host.graphics.frame.tag(
                first,
                if player.is_some() {
                    crate::EffectLayer::OriginalBody
                } else {
                    crate::EffectLayer::OriginalPatrolBody
                },
            );
        }
        Ok(())
    }
}

pub(in crate::model) fn panel(
    ram: &Memory<'_>,
    address: u32,
    xz: Option<[f32; 2]>,
    bank: &Bank,
    mode: u32,
    state: &mut Device,
) -> Result<(u32, Lights)> {
    let mut model: Model = ram.read(address)?;
    let mut transform = crate::model::motion::step::placement(ram, address, false)?;
    if let Some([x, z]) = xz {
        transform[3][0] = x;
        transform[3][2] = z;
    }
    model.origin = transform[3];
    state.transforms[6] = flip_y(transform);
    Ok((model.instance, model.prop_lights(bank, mode)?))
}

pub(crate) fn prop<S>(
    host: &Host<S>,
    ram: &mut Memory<'_>,
    address: u32,
    device: u32,
    [resources, light, camera, view, mode, previous, index]: [u32; 7],
) -> Result<u32> {
    let mut model: Model = ram.read(address)?;
    if model.kind != 2 {
        model.distance = if model.parent != 0 {
            10000.
        } else {
            let eye = Vec3::from_array(ram.read(camera)?);
            if model.motion_flags & NO_MOTION != 0 {
                eye.distance_squared(Vec3::from_slice(&model.position))
            } else {
                eye.distance_squared(Vec3::from_slice(&model.origin))
                    / (ram.read::<f32>(camera + 80)? * 0.00125)
            }
        };
    }
    let id = u32::from(model.id);
    if model.render & 0x100 != 0 {
        let level = model.detail(view)?;
        model.parts[3] = if level <= 1 {
            ram.read(resources + id * slots::SIZE + 32 + 4 * u32::from(level))?
        } else {
            -1
        };
    }
    if (id != previous || id == 0x800) && !matches!(id, 93 | 94) {
        let next = ram.read::<u32>(index)?.wrapping_add(1) & 1;
        ram.write(index, bytes_of(&next))?;
    }
    let world = device + offset_of!(Device, transforms) as u32 + 6 * size_of::<Matrix>() as u32;
    ram.write(world, bytes_of(&flip_y(model.transform)))?;
    if model.instance != 0 {
        let lights = model.prop_lights(&host.lights, mode)?;
        ram.write(light, bytes_of(&lights))?;
    }
    ram.write(address, bytes_of(&model))?;
    Ok(model.instance)
}
