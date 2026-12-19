//! Lowest-rank results play a miniature stage. The camera and both doors
//! follow the same actor, even when the player skips the camera track.
use super::*;
use crate::{
    graphics::overlay::FROM_WHITE,
    model::{appearance::Model, submit},
};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct Bindings {
    actor: u32,
    doors: [u32; 2],
    node: u32,
    camera: u32,
    mesh: u32,
    stride: u32,
    files: u32,
    device: u32,
    root: u32,
    path: u32,
    cloth: u32,
    bounds: u32,
    sources: u32,
    motion: u32,
    world: u32,
    environment: u32,
    stage: u32,
    layout: u32,
    sky: u32,
}

#[derive(Default)]
enum Phase {
    #[default]
    Open,
    Actor,
    Stage,
    Doors,
    First,
    Track,
    Final,
    Close,
}
#[derive(Default)]
pub(super) struct Scene {
    pub(super) task: u32,
    pub(super) data: [u32; 5],
    pub(super) ready: u32,
    phase: Phase,
    eyes: u32,
    targets: u32,
    remaining: u32,
}

impl Scene {
    pub(super) fn start(
        host: &mut Host<impl ReadAt>,
        ram: &mut Memory<'_>,
        s: &Input,
        data: [u32; 5],
    ) -> Result<Self> {
        let task = host.tasks.schedule(
            ram,
            &mut host.pool,
            Spec {
                callback: s.monzen,
                alternate: 0,
                group: 2,
                size: s.monzen_size,
                priority: 29990,
                label: *b"monz",
            },
        )?;
        ram.write(s.ready, &[0])?;
        Ok(Self {
            task,
            data,
            ready: s.ready,
            ..Default::default()
        })
    }
    pub(super) fn step(
        &mut self,
        host: &mut Host<impl ReadAt>,
        ram: &mut Memory<'_>,
        b: Bindings,
        menu: &Screen,
    ) -> Result<bool> {
        use self::Phase::*;
        let [camera, motion, ..] = self.data;
        if matches!(self.phase, Close) {
            host.request(ram, op::StopSky, [0; 4])?;
            host.request(ram, op::CloseArea, [b.mesh, 0, 0, 0])?;
            for id in [b.doors[1], b.doors[0], b.actor] {
                host.request(ram, op::DropAppearance, [id, b.cloth, 0, 0])?;
            }
            for address in self.data.into_iter().rev() {
                host.pool.release(address);
            }
            Tasks::destroy(ram, self.task)?;
            return Ok(false);
        }
        if ram.read::<u32>(menu.choice)? != 0 {
            self.phase = Close;
            return Ok(true);
        }
        if matches!(self.phase, Open) {
            host.request(ram, op::ResetLights, [0; 4])?;
            host.request(ram, op::LoadLighting, [34, 0, 0, 0])?;
            host.request(ram, op::StageEnvironment, [b.environment, 250, 0, 0])?;
            self.remaining = ram.read(camera)?;
            self.eyes = camera + 16;
            self.targets = self.eyes + self.remaining * 16;
            ram.write(b.camera + 80, bytes_of(&800f32))?;
            self.phase = Actor;
        }
        let hero = menu.hero as usize;
        if matches!(self.phase, Actor)
            && host.request(
                ram,
                op::BeginAppearance,
                [b.actor, [2, 6, 9][hero], b.sources, 0],
            )? != 0
        {
            host.request(
                ram,
                op::ExternalMotion,
                [b.actor, b.motion, motion, hero as u32 + 2],
            )?;
            bits(
                ram,
                b.actor + std::mem::offset_of!(Model, motion_flags) as u32,
                0,
                1,
            )?;
            submit::lights(ram, b.actor, [1, 2, 3, 0, 0])?;
            ram.write(b.mesh + 12, b"stg_model\\monzenbarai\\\0")?;
            host.request(ram, op::CloseArea, [b.mesh, 0, 0, 0])?;
            self.phase = Stage;
        }
        if matches!(self.phase, Stage) {
            if host.request(ram, op::OpenArea, [b.mesh, b.device, b.path, b.root])? != 0 {
                self.phase = Doors;
            }
            return Ok(true);
        }
        if matches!(self.phase, Doors) {
            host.request(ram, op::InitStageDraw, [b.node, b.mesh, 0, 0])?;
            for (id, file, joint) in [(b.doors[0], 487, 5), (b.doors[1], 488, 7)] {
                let path = ram.read(b.files + file * 4)?;
                host.request(ram, op::InitFileProp, [id, b.device, path, 1])?;
                host.request(ram, op::AttachModel, [id, b.actor, joint, 0])?;
                host.request(ram, op::BaseMotion, [id, b.motion, 0, 0])?;
                submit::lights(ram, id, [1, 2, 3, 0, 0])?;
            }
            host.request(ram, op::StartSky, [b.stage, b.layout, 0, b.sky])?;
            ram.write(self.ready, &[1])?;
            self.phase = First;
            return Ok(true);
        }
        let first = matches!(self.phase, First);
        if matches!(self.phase, First | Track) {
            let (eye, target) = if menu.skip {
                host.graphics.overlay.fade.start(10, FROM_WHITE);
                self.phase = Final;
                (
                    [244.99973f32, 50.794_76, -722.238, 1.],
                    [50.957573f32, -331.05106, -162.213, 1.],
                )
            } else {
                let eye = ram.read::<[f32; 4]>(self.eyes)?;
                let target = ram.read::<[f32; 4]>(self.targets)?;
                self.eyes += 16;
                self.targets += 16;
                self.remaining = self.remaining.wrapping_sub(1);
                self.phase = if self.remaining == 0 { Final } else { Track };
                (eye, target)
            };
            ram.write(b.camera, bytes_of(&eye))?;
            ram.write(b.camera + 64, bytes_of(&target))?;
        }
        if !first {
            for i in 0..8 {
                ram.write(b.mesh + i * b.stride + 8, &[0; 4])?;
            }
            host.request(ram, op::SubmitModelNode, [b.world, b.node, 0, 0])?;
        }
        for id in [b.actor, b.doors[0], b.doors[1]] {
            host.request(ram, op::AdvanceModel, [id, b.motion, 0, 0])?;
            if id != b.actor {
                host.request(ram, op::ModelBounds, [id, b.bounds, 0, 0])?;
            }
            host.request(
                ram,
                op::DrawModel,
                [b.world, id, 2, u32::from(id == b.actor)],
            )?;
        }
        Ok(true)
    }
}
