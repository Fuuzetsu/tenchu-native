//! Appearance changes reuse the running animation and joints. Only a
//! first load constructs a pose and resets the model's local transform.
pub(crate) mod draw;
use super::{
    Matrix, Memory, NO_MOTION, Pose, channels, math,
    motion::{NEW, OLD},
    slots,
};
use crate::{host::op, pool::Pool};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::Result;

const ORIGIN: [f32; 4] = [0., 0., 0., 1.];

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Model {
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
    reserved: u32,
    parent: u32,
    reserved_48: u32,
    flags: u32,
    motion_flags: u32,
    motion_frame: f32,
    last_frame: f32,
    speed: f32,
    frame: i32,
    distance: f32,
    look: [f32; 2],
    position: [f32; 4],
    rotation: [f32; 4],
    origin: [f32; 4],
    light_scale: [f32; 4],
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
    transform: Matrix,
    nearest: [u16; 4],
    slow: u16,
    joint_count: u16,
    format: u32,
    scale: f32,
    requested: u32,
    submitted: u32,
    detail: [u8; 2],
    ambient_index: u16,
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
        self.reserved = 0;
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
        op::BeginAppearance | op::ChangeAppearance => {
            let [_, id, resources, split] = args;
            if !slots::ready(ram, resources, id)? {
                return Ok(0);
            }
            let slot = resources + slots::SIZE * id;
            let [original, lighting] = ram.read::<[u32; 2]>(slot)?;
            let parts = slot + 16;
            if service == op::BeginAppearance {
                model.reset(NEW, ram.read(parts)?, lighting);
                model.init_pose(ram, pool, split != 0)?;
                model.id = id as u16;
                model.resource = original;
                if original == 0 {
                    model.instance = 0;
                    result = 0;
                }
            } else {
                model.free_channels(pool);
                model.reset(NEW, parts, lighting);
                // The swap uses the address of the parts array itself.
                model.local = ram.read(parts + 16)?;
            }
        }
        op::FinishAppearance => {
            let [_, id, resources, first_load] = args;
            let slot = resources + slots::SIZE * id;
            let original = ram.read(slot)?;
            let mut flags = ram.read::<u32>(slot + 12)?;
            if first_load != 0 {
                flags |= channels::detect(ram, model.instance)?;
                ram.write(slot + 12, bytes_of(&flags))?;
            }
            model.motion = ram.read(model.instance + 0x930)?;
            model.id = id as u16;
            model.resource = original;
            model.flags |= 4;
            model.channels = channels::bind(ram, pool, id, original, flags)?;
            model.render |= flags & 15;
            if flags & 16 != 0 {
                model.render |= 0x100;
            }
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
