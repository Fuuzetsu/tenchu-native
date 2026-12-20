//! Items, equipment and static props use a single vertex stream.
//! Textures persist across materials when the next binding is empty.
mod load;
use super::{
    pass::{COUNTERCLOCKWISE, light_constants},
    skin::transpose,
    *,
};
use crate::lighting::bank::Bank;
use crate::{
    graphics::{Device, Graphics},
    host::{Host, op},
    lighting::model::Model as Lights,
};
pub(crate) use load::{Cache, request};
pub(super) use load::{acquire, open, prop as load_prop, release, release_stage};
pub(super) const STRIDE: u32 = size_of::<Model>() as u32;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Material {
    first_triangle: u32,
    triangles: i32,
    first_vertex: u32,
    vertices: i32,
    texture: u32,
    name: [u8; 32],
    color: u32,
    diffuse: [f32; 4],
    ambient: [f32; 4],
    specular: [f32; 4],
    emissive: [f32; 4],
    power: f32,
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Model {
    device: u32,
    shared: i32,
    reserved: u32,
    path: u32,
    reserved1: [u32; 3],
    vertices: u32,
    indices: u32,
    textures: [u32; 16],
    reserved2: u32,
    vertex_count: i32,
    index_count: i32,
    texture_count: i32,
    reserved3: [u32; 2],
    materials: [Material; 16],
    count: i32,
    mode: i32,
    stride: u32,
    format: u32,
    slot: i32,
    owns_buffers: i32,
}

pub(super) fn highlight(ram: &mut Memory<'_>, address: u32, level: f32) -> Result<()> {
    let mut model: Model = ram.read(address)?;
    for material in model.materials.iter_mut().take(model.count as usize) {
        material.diffuse[..3].fill(level);
        material.ambient[..3].fill(level * 0.5);
    }
    ram.write(address, bytes_of(&model))
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(super) struct Scene {
    pub(super) legacy: u32,
    pub(super) actor: u32,
    pub(super) scratch: u32,
    pub(super) mode: u32,
    pub(super) highlight: i32,
    pub(super) level: i32,
    pub(super) items: u32,
    pub(super) equipment: u32,
}

fn item_lights(bank: &Bank, world: &Matrix) -> Lights {
    let [x, y, z, _] = world[3];
    let ([a, b], _) = bank.nearest(Vec3::new(x, 0. - y, z));
    // The item setup only writes two nearest indices and the first
    // color. Clear the unused stack fields before lighting the mesh.
    let mut lights = Lights {
        ambient: [0.6, 0.6, 0.6, 0.8],
        nearest: [i32::from(a), i32::from(b), 0, 0],
        radius_scale: 2.5,
        light_scale: 2.,
        specular: 0.05,
        ..Lights::default()
    };
    lights.colors[0] = [0.4, 0.4, 0.4, 0.8];
    lights
}

impl Material {
    fn draw(
        &self,
        graphics: &mut Graphics,
        ram: &Memory<'_>,
        state: &mut Device,
        textures: &[u32; 16],
        highlight: bool,
    ) -> Result<()> {
        if self.vertices <= 0 || self.triangles <= 0 {
            return Ok(());
        }
        let texture = *textures
            .get(self.texture as usize)
            .ok_or("Invalid RFD legacy texture index")?;
        if texture != 0 {
            state.textures[0] = Device::texture(ram, texture)?;
        }
        let shine = highlight && self.name[..7].eq_ignore_ascii_case(b"weap01\0");
        if shine {
            state.stage[1][16] = 11;
            state.stage[1][12] = 11;
            state.textures[1] = graphics.queue.texture(265);
        }
        let first = self
            .first_triangle
            .checked_mul(3)
            .ok_or("Invalid RFD first triangle")?;
        graphics.indexed(ram, state, 5, first, self.triangles as u32)?;
        if shine {
            state.stage[1][16] = 1;
            state.stage[1][12] = 1;
            state.textures[1] = 0;
        }
        Ok(())
    }
}

impl Model {
    fn setup(
        &self,
        bank: &Bank,
        state: &mut Device,
        scene: &Scene,
        lights: &mut Lights,
    ) -> Option<Matrix> {
        state.render[64] = 1;
        state.render[63] = 0x303;
        state.render[62] = 0x302;
        state.render[59] = 1;
        state.render[147] = COUNTERCLOCKWISE;
        let world = state.transforms[6];
        if matches!(self.mode, 0 | 2) {
            let highlight = self.mode == 2 && scene.highlight != 0;
            state.render[105] = 0;
            state.render[102] = 1;
            state.render[61] = 1;
            state.shader = if highlight { 0x1007 } else { 0x1006 };
            lights.transform(bank, scene.mode, &math::inverse(&world).unwrap_or_default());
            let inverse = light_constants(state, world, lights, true);
            if highlight {
                state.constants[17] = [scene.level as f32 / 256., 0., 0., 0.];
            }
            Some(inverse)
        } else {
            state.render[143] = 1;
            state.render[105] = 1;
            state.render[102] = 0;
            state.shader = 0x1008;
            let [view, projection, ..] = state.transforms;
            let clip = math::multiply(math::multiply(world, view), projection);
            state.constants[..4].copy_from_slice(&transpose(clip));
            state.constants[4] = [0., 0.5, 1., 1.];
            state.constants[17] = lights.colors[0];
            None
        }
    }

    fn draw(
        &self,
        graphics: &mut Graphics,
        ram: &Memory<'_>,
        state: &mut Device,
        highlight: bool,
    ) -> Result<()> {
        if !(0..=16).contains(&self.count) {
            return Err("Invalid RFD legacy material count".into());
        }
        state.stream(0, self.vertices, self.stride);
        state.index_buffer(self.indices, 0);
        for m in &self.materials[..self.count as usize] {
            m.draw(graphics, ram, state, &self.textures, highlight)?;
        }
        state.render[147] = 0;
        Ok(())
    }
}

pub(super) fn doors<S>(
    host: &mut Host<S>,
    ram: &Memory<'_>,
    device: u32,
    mut scene: Scene,
) -> Result<()> {
    if host.graphics.distant_doors.is_empty() {
        return Ok(());
    }
    let graphics = &mut host.graphics;
    let original: Device = ram.read(device)?;
    scene.highlight = 0;
    for i in 0..graphics.distant_doors.len() {
        let crate::doors::DistantPanel { door, address, xz } = graphics.distant_doors[i];
        let mut state = original;
        let (mesh, mut lights) =
            appearance::draw::panel(ram, address, xz, &host.lights, scene.mode, &mut state)?;
        if mesh != 0 {
            let model: Model = ram.read(mesh)?;
            model.setup(&host.lights, &mut state, &scene, &mut lights);
            let first = graphics.frame.commands.len();
            model.draw(graphics, ram, &mut state, false)?;
            graphics
                .frame
                .tag(first, crate::EffectLayer::DistantDoor(door));
        }
    }
    Ok(())
}

pub(crate) fn draw<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [id, device, context, _]: [u32; 4],
) -> Result<u32> {
    let scene: Scene = ram.read(context)?;
    let mut state: Device = ram.read(device)?;
    let stride = size_of::<Model>() as u32;
    let address = match id {
        0..71 => scene.items + id * stride,
        71..=106 => scene.equipment + (id - 71) * stride,
        _ => return Ok(0),
    };
    let lights = item_lights(&host.lights, &state.transforms[6]);
    paint(host, ram, address, &scene, &mut state, lights)?;
    ram.write(device, bytes_of(&state))?;
    Ok(0)
}
pub(super) fn prop<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    device: u32,
    address: u32,
    scene: &Scene,
    weapon: usize,
) -> Result<()> {
    let mut state: Device = ram.read(device)?;
    let lights: Lights = ram.read(scene.legacy)?;
    if let Some(index) = tenchu_assets::darkness::characters::equipment_index(weapon) {
        let first = host.graphics.frame.commands.len();
        let target = scene.equipment + index * STRIDE;
        let mut alternate = state;
        paint(host, ram, target, scene, &mut alternate, lights)?;
        host.graphics.frame.tag(first, crate::EffectLayer::Outfit);
    }
    let first = host.graphics.frame.commands.len();
    paint(host, ram, address, scene, &mut state, lights)?;
    if weapon != 0 {
        host.graphics
            .frame
            .tag(first, crate::EffectLayer::OriginalBody);
    }
    ram.write(device, bytes_of(&state))
}
fn paint<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    address: u32,
    scene: &Scene,
    state: &mut Device,
    mut lights: Lights,
) -> Result<()> {
    let model: Model = ram.read(address)?;
    if let Some(inverse) = model.setup(&host.lights, state, scene, &mut lights) {
        if model.mode != 2 || scene.highlight == 0 {
            ram.write(scene.actor, bytes_of(&lights))?;
        }
        ram.write(scene.scratch, bytes_of(&inverse))?;
    }
    ram.write(scene.legacy, bytes_of(&lights))?;
    let graphics = &mut host.graphics;
    let start = graphics.frame.commands.len();
    model.draw(graphics, ram, state, scene.highlight != 0)?;
    if address == scene.items {
        graphics.frame.tag(start, crate::EffectLayer::GrappleHook);
    }
    Ok(())
}
