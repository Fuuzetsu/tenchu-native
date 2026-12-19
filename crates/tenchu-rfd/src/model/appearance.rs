//! Appearance changes reuse the running animation and joints. Only a
//! first load constructs a pose and resets the model's local transform.
pub(crate) mod draw;
use super::{
    Matrix, Memory, NO_MOTION, Pose, channels, math,
    motion::{NEW, OLD},
    slots,
};
use super::{cache, cloth, legacy, pool};
use crate::host::Host;
use crate::{host::op, pool::Pool};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{ReadAt, Result};

pub(crate) const STRIDE: u32 = size_of::<Model>() as u32;
const ORIGIN: [f32; 4] = [0., 0., 0., 1.];

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(crate) struct Model {
    key: u32,
    kind: u16,
    mode: u16,
    next: u32,
    previous: u32,
    views: [[u32; 2]; 2],
    resource: u32,
    base: u32,
    joints: u32,
    motion: u32,
    data: u32,
    alternate: u32,
    highlight: u32,
    far: f32,
    separation: super::detached::Cut,
    parent: u32,
    reserved_48: u32,
    flags: u32,
    pub(crate) motion_flags: u32,
    pub(crate) motion_frame: f32,
    pub(crate) last_frame: f32,
    speed: f32,
    pub(crate) frame: i32,
    distance: f32,
    look: [f32; 2],
    pub(crate) position: [f32; 4],
    pub(crate) rotation: [f32; 4],
    pub(crate) origin: [f32; 4],
    pub(crate) light_scale: [f32; 4],
    channels: [u32; 4],
    extra: u32,
    parts: [i32; 4],
    render: u32,
    id: u16,
    attachment: u16,
    joint: u16,
    texture: u16,
    local: [[f32; 4]; 2],
    world: [[f32; 4]; 2],
    pub(crate) transform: Matrix,
    pub(crate) nearest: [u16; 4],
    slow: u16,
    joint_count: u16,
    format: u32,
    scale: f32,
    requested: u32,
    submitted: u32,
    pub(crate) detail: [u8; 2],
    pub(crate) ambient_index: u16,
    instance: u32,
    ambient: [f32; 4],
    shared: u32,
}

impl Model {
    fn reset(&mut self, format: u32, base: u32, lighting: u32) {
        self.key = 0;
        self.kind = if format == NEW { 13 } else { 1 };
        self.next = 0;
        self.previous = u32::MAX;
        self.format = format;
        self.base = base;
        self.resource = base;
        self.frame = 0;
        self.flags = if lighting == 0 { 0 } else { 2 };
        self.id = 0x800;
        self.detail = [0; 2];
        self.far = if format == NEW { 10000. } else { 100. };
        self.render = 0;
        self.requested = 0;
        self.submitted = 0;
        self.extra = 0;
        self.alternate = lighting;
        self.highlight = 0;
    }

    fn init_pose(&mut self, ram: &mut Memory<'_>, pool: &mut Pool, split: bool) -> Result<()> {
        self.motion_flags = NO_MOTION;
        self.motion_frame = 0.;
        self.last_frame = 0.;
        self.speed = 1.;
        self.look = [0.; 2];
        self.slow = 0;
        self.texture = 0;
        self.scale = 1.;
        self.local = [ORIGIN; 2];
        self.position = ORIGIN;
        self.origin = ORIGIN;
        self.rotation = [0.; 4];
        self.transform = math::IDENTITY;
        self.nearest = [0, 0, 1, 0];
        self.ambient_index = 0;
        self.light_scale = [128.; 4];
        self.separation = Default::default();
        self.parent = 0;
        self.joint = 0;
        self.attachment = 0;
        let size = size_of::<Pose>() as u32;
        if self.format == NEW {
            self.ambient = ORIGIN;
            if !split {
                self.views[1] = [0; 2];
            }
            self.joint_count = 31;
            self.joints = pool.buffer(ram, 34 * size)?;
        } else {
            self.views = [[0; 2]; 2];
            self.joint_count = 1;
            self.joints = pool.buffer(ram, size)?;
            let root = Pose {
                parent: u32::MAX,
                position: ORIGIN,
                velocity: ORIGIN,
                current: math::IDENTITY,
                world: math::IDENTITY,
                ..Pose::zeroed()
            };
            ram.write(self.joints, bytes_of(&root))?;
        }
        Ok(())
    }

    fn free_channels(&mut self, pool: &mut Pool) {
        for channel in &mut self.channels {
            if *channel != 0 {
                pool.release(*channel);
                *channel = 0;
            }
        }
    }

    fn release(&mut self, pool: &mut Pool) -> u32 {
        if self.base != 0 {
            self.base = 0;
            self.resource = 0;
            if self.joints != 0 {
                pool.release(self.joints);
                self.joints = 0;
            }
            if self.format == NEW {
                self.views = [[0; 2]; 2];
                self.highlight = 0;
                self.extra = 0;
                self.free_channels(pool);
            } else {
                self.channels = [0; 4];
            }
        }
        match self.format {
            NEW => 1,
            OLD if self.shared == 0 => 2,
            _ => 0,
        }
    }
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Scene {
    models: cache::Scene,
    slots: u32,
    files: u32,
    split: u32,
}

impl Model {
    fn attach<S: ReadAt>(
        &mut self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        scene: Scene,
        id: u32,
        first: bool,
    ) -> Result<bool> {
        let slot = scene.slots + slots::SIZE * id;
        let [original, lighting, bank] = ram.read::<[u32; 3]>(slot)?;
        let parts = slot + 16;
        if first {
            self.reset(NEW, ram.read(parts)?, lighting);
            self.init_pose(ram, &mut host.pool, scene.split != 0)?;
            self.id = id as u16;
            self.resource = original;
            if original == 0 {
                self.instance = 0;
                return Ok(false);
            }
            self.instance = host.models.pool.acquire(ram)?;
            if self.instance == 0 {
                return Err("RFD actor instance pool exhausted".into());
            }
            let source = ram.read::<u32>(original + 0x18d8)?;
            if source >= slots::COUNT {
                return Err("Invalid RFD actor model source".into());
            }
            let mesh = ram.read(scene.files + 16 * source)?;
            let motion = ram.read(scene.files + 16 * id + 4)?;
            if !host.open_character(ram, self.instance, mesh, scene.models, false)?
                || (motion != 0
                    && bank != 0
                    && !host.open_character(ram, self.instance, motion, scene.models, true)?)
            {
                pool::release(ram, self.instance)?;
                return Ok(false);
            }
        } else {
            self.free_channels(&mut host.pool);
            // A swap uses the address of the parts array itself.
            self.reset(NEW, parts, lighting);
            self.local = ram.read(parts + 16)?;
            pool::release_parts(ram, self.instance)?;
            host.models.pool.copy(ram, self.instance, original)?;
        }
        let mut flags = ram.read::<u32>(slot + 12)?;
        if first {
            flags |= channels::detect(ram, self.instance)?;
            ram.write(slot + 12, bytes_of(&flags))?;
        }
        self.motion = ram.read(self.instance + 0x930)?;
        self.id = id as u16;
        self.resource = original;
        self.flags |= 4;
        self.channels = channels::bind(ram, &mut host.pool, id, original, flags)?;
        self.render |= flags & 15;
        if flags & 16 != 0 {
            self.render |= 0x100;
        }
        Ok(true)
    }
}

pub(crate) fn display_item(
    ram: &mut Memory<'_>,
    address: u32,
    [x, y, z, angle]: [f32; 4],
    horizontal: bool,
) -> Result<()> {
    let mut model: Model = ram.read(address)?;
    model.position = [x, y, z, 1.];
    model.origin = model.position;
    model.rotation = if horizontal {
        [angle, 0., 0., 1.]
    } else {
        [0., angle, 0., 1.]
    };
    ram.write(address, bytes_of(&model))?;
    super::submit::lights(ram, address, [1, 2, 3, 4, 0])
}

pub(crate) fn highlight(ram: &mut Memory<'_>, address: u32, selected: bool) -> Result<()> {
    let mut model: Model = ram.read(address)?;
    let level = if selected { 224. } else { 128. };
    model.light_scale = [level, level, level, 128.];
    ram.write(address, bytes_of(&model))?;
    if model.instance != 0 {
        legacy::highlight(ram, model.instance, level / 256.)?;
    }
    Ok(())
}

pub(crate) fn actor<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    service: u32,
    [address, b, c, d]: [u32; 4],
) -> Result<u32> {
    match service {
        op::BeginAppearance | op::ChangeAppearance => {
            let scene: Scene = ram.read(c)?;
            if !slots::ready(ram, scene.slots, b)? {
                return Ok(0);
            }
            let mut model: Model = ram.read(address)?;
            let ready = model.attach(host, ram, scene, b, service == op::BeginAppearance)?;
            ram.write(address, bytes_of(&model))?;
            Ok(u32::from(ready))
        }
        op::InitFileProp => {
            request(ram, &mut host.pool, op::InitProp, [address, 0, 0, 1])?;
            let mesh = legacy::acquire(ram, host.models.pool.props())?;
            legacy::open(host, ram, [mesh, b, c, d])?;
            ram.write(
                address + std::mem::offset_of!(Model, instance) as u32,
                bytes_of(&mesh),
            )?;
            Ok(1)
        }
        op::DropAppearance => {
            let mesh = ram.read(address + std::mem::offset_of!(Model, instance) as u32)?;
            match request(ram, &mut host.pool, service, [address, 0, 0, 0])? {
                1 => {
                    pool::release(ram, mesh)?;
                    cloth::reset(ram, b)?;
                }
                2 => legacy::release(host, ram, mesh)?,
                _ => {}
            }
            Ok(0)
        }
        _ => unreachable!(),
    }
}

pub(crate) fn request(
    ram: &mut Memory<'_>,
    pool: &mut Pool,
    service: u32,
    args: [u32; 4],
) -> Result<u32> {
    let address = args[0];
    let mut model: Model = ram.read(address)?;
    let mut result = 1;
    match service {
        op::InitProp => {
            let [_, instance, shared, highlight] = args;
            model.reset(OLD, u32::MAX, 0);
            model.init_pose(ram, pool, false)?;
            model.highlight = highlight;
            model.instance = instance;
            model.shared = shared;
        }
        op::DropAppearance => result = model.release(pool),
        _ => unreachable!(),
    }
    ram.write(address, bytes_of(&model))?;
    Ok(result)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn actor_load_preserves_both_second_view_slots_only_in_split_screen() -> Result<()> {
        for split in [false, true] {
            let mut ram = Memory(&mut [0; 8192]);
            let mut pool = Pool::default();
            pool.request(&mut ram, op::InitPool, [512, 7680, 64, 0])?;
            let mut model = Model {
                views: [[12, 24], [36, 48]],
                ..Model::zeroed()
            };
            model.reset(NEW, 1, 0);
            model.init_pose(&mut ram, &mut pool, split)?;
            assert_eq!(model.views[0], [12, 24]);
            assert_eq!(model.views[1], if split { [36, 48] } else { [0; 2] });
            let pose = model.joints;
            model.release(&mut pool);
            assert_eq!(model.views, [[0; 2]; 2]);
            assert_eq!(pool.buffer(&mut ram, 34 * size_of::<Pose>() as u32)?, pose);
        }
        Ok(())
    }

    #[test]
    fn shared_prop_releases_its_single_joint_without_closing_the_mesh() -> Result<()> {
        let mut ram = Memory(&mut [0; 2048]);
        let mut pool = Pool::default();
        pool.request(&mut ram, op::InitPool, [1024, 1024, 64, 0])?;
        request(&mut ram, &mut pool, op::InitProp, [64, 512, 1, 0])?;
        let model: Model = ram.read(64)?;
        let root: Pose = ram.read(model.joints)?;
        assert_eq!(root.parent, u32::MAX);
        assert_eq!(root.world[3], root.position);
        assert_eq!(
            request(&mut ram, &mut pool, op::DropAppearance, [64, 0, 0, 0])?,
            0
        );
        let released: Model = ram.read(64)?;
        assert_eq!(released.instance, 512);
        assert_eq!(released.joints, 0);
        request(&mut ram, &mut pool, op::InitProp, [64, 512, 0, 1])?;
        assert_eq!(ram.read::<Model>(64)?.joints, model.joints);
        assert_eq!(
            request(&mut ram, &mut pool, op::DropAppearance, [64, 0, 0, 0])?,
            2
        );
        Ok(())
    }
}
