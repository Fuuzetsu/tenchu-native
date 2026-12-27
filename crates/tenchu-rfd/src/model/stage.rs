//! Stage strips are submitted in file order. One visible transparent
//! section defers the rest of the mesh, including subsequent groups.
#[cfg(feature = "gpu")]
pub(crate) mod backdrop;
pub(crate) mod extra;
#[cfg(feature = "gpu")]
pub(crate) mod foliage;
pub(crate) mod load;
use super::*;
use crate::graphics::{Device, Graphics};
use material::label;

const STRIDE: u32 = 300;
const CAPACITY: u32 = 6 * STRIDE;
const PARTS: u32 = 0x2588;
const TEXTURES: u32 = 0x1f8;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Part {
    first: i32,
    indices: i32,
    start_vertex: i32,
    vertices: i32,
    texture: i32,
    name: [u8; 32],
    cutout: i32,
    low: [f32; 3],
    high: [f32; 3],
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Queue {
    meshes: [u32; 10],
    groups: [u32; 10],
    parts: [u32; 10],
    count: u32,
}

impl Queue {
    fn push(&mut self, mesh: u32, group: u32, part: u32) {
        let i = self.count as usize;
        if i < self.meshes.len() {
            self.meshes[i] = mesh;
            self.groups[i] = group;
            self.parts[i] = part;
            self.count += 1;
        }
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Grass {
    uv: [f32; 2],
    frame: u8,
}

impl Grass {
    fn step(&mut self, height: f32) -> [f32; 2] {
        if self.frame == 10 {
            self.uv[0] += 0.25;
            if self.uv[0] == 0. {
                self.uv[1] += height;
            }
            self.frame = 0;
        }
        self.frame += 1;
        self.uv
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Animation {
    water: [[f32; 2]; 2],
    grass: [Grass; 2],
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
pub(super) struct Scene {
    pub(super) stage: u32,
    pub(super) mode: u32,
    pub(super) flags: u32,
    pub(super) screen: u32,
}

fn outside(clip: &Matrix, stage: u32, low: [f32; 3], high: [f32; 3]) -> bool {
    let far = match stage {
        30 => 5000.,
        6 => 8000.,
        _ => 12000.,
    };
    let mut inside = [false; 6];
    for x in [low[0], high[0]] {
        for y in [low[1], high[1]] {
            for z in [low[2], high[2]] {
                let [a, b, _, w] = math::transform(clip, [x, y, z, 1.]);
                let divisor = if w < 0. { 0. - w } else { w };
                let (u, v) = (a / divisor, b / divisor);
                // Each plane can be satisfied by a different corner.
                inside[0] |= w >= 0.;
                inside[1] |= w <= far;
                inside[2] |= u >= -1.;
                inside[3] |= u <= 1.;
                inside[4] |= v >= -1.;
                inside[5] |= v <= 1.;
            }
        }
    }
    !inside.into_iter().all(|v| v)
}

fn transform(state: &mut Device, uv: [f32; 2]) {
    state.stage[0][21] = 2;
    state.transforms[2] = math::IDENTITY;
    state.transforms[2][2][..2].copy_from_slice(&uv);
}

fn blend(state: &mut Device, additive: bool) {
    state.render[63] = if additive { 1 } else { 0x303 };
    state.render[64] = u32::from(!additive);
}

fn texture(ram: &Memory<'_>, mesh: u32, index: u32) -> Result<u32> {
    if index >= CAPACITY {
        return Err("Invalid RFD stage texture index".into());
    }
    Device::texture(ram, ram.read(mesh + TEXTURES + index * 4)?)
}

impl Part {
    fn texture_name<'a>(&'a self, animated: &'a [u8]) -> Option<&'a [u8]> {
        match label(&self.name) {
            b"0kusa_anim" | b"zsusuki" | b"yajirusi" => (animated != b"NONE").then_some(animated),
            name => Some(name),
        }
    }

    fn draw(&self, graphics: &mut Graphics, ram: &Memory<'_>, state: &Device) -> Result<()> {
        if self.first < 0 || self.indices < 2 {
            return Err("Invalid RFD stage strip".into());
        }
        let start = graphics.frame.commands.len();
        graphics.indexed(ram, state, 6, self.first as u32, (self.indices - 2) as u32)?;
        if self.cutout == 0 && state.render[64] != 0 && state.stage[0][21] == 0 {
            graphics.frame.tag(start, crate::EffectLayer::OpaqueStage);
        }
        Ok(())
    }
}

struct Pass<'a> {
    scene: Scene,
    graphics: &'a mut Graphics,
    state: &'a mut Device,
    queue: &'a mut Queue,
}

impl Pass<'_> {
    fn draw(&mut self, ram: &mut Memory<'_>, mesh: u32, start: Option<(u32, u32)>) -> Result<()> {
        let immediate = start.is_none();
        if immediate && self.scene.flags & 0x04000000 == 0 && ram.read::<u32>(mesh + 8)? != 0 {
            return Ok(());
        }
        let loaded = ram.read::<u32>(mesh + 4)?;
        let mut counts = [0u32; 2];
        let animated = ram.read::<[u8; 32]>(mesh + 0x18c)?;
        let animated = label(&animated);
        let stage = self.scene.stage;
        let state = &mut *self.state;
        if self.scene.screen & 0x20 == 0 {
            state.render[92] = 1;
        }
        state.render[143] = 1;
        state.render[105] = 1;
        state.render[59] = 1;
        state.render[102] = 0;
        state.render[147] = pass::COUNTERCLOCKWISE;
        state.stage[0][16] = 4;
        state.stage[0][12] = 4;
        state.transforms[6] = math::IDENTITY;
        state.shader = 0x142;
        let clip = math::multiply(state.transforms[0], state.transforms[1]);
        let last = ram.read::<u32>(mesh + 0x2520)?;
        if last >= 6 {
            return Err("Invalid RFD stage group".into());
        }
        let (first_group, first_part) = start.unwrap_or_default();
        'groups: for group in first_group..=last {
            let vertices = ram.read::<u32>(mesh + 0x1c8 + group * 4)?;
            state.stream(0, vertices, 24);
            state.index_buffer(ram.read(mesh + 0x1e0 + group * 4)?, 0);
            if loaded == 0 {
                continue;
            }
            let first = if group == first_group { first_part } else { 0 };
            let count = ram.read::<u32>(mesh + 0x25808 + group * 4)?;
            // The final group may extend into unused slots of later groups.
            let base = group * STRIDE;
            if count > CAPACITY - base {
                return Err("Invalid RFD stage part count".into());
            }
            let size = size_of::<Part>();
            let parts = ram.bytes(mesh + PARTS + base * size as u32, count as usize * size)?;
            for (i, bytes) in parts.chunks_exact(size).enumerate().skip(first as usize) {
                let part: Part = bytemuck::pod_read_unaligned(bytes);
                if part.vertices <= 0 || part.indices <= 0 {
                    continue;
                }
                let i = i as u32;
                if part.texture >= 0 {
                    state.textures[0] = texture(ram, mesh, base + part.texture as u32)?;
                } else if start == Some((group, i)) && stage == 3 {
                    // ST03/a00 inherits its previous wall texture at the boundary.
                    let wall = ram.read::<u32>(mesh + PARTS + 209 * size as u32 + 16)?;
                    state.textures[0] = texture(ram, mesh, wall)?;
                }
                if stage != 26
                    && self.scene.mode != 6
                    && outside(
                        &clip,
                        stage,
                        part.low.map(|x| x - 50.),
                        part.high.map(|x| x + 50.),
                    )
                {
                    counts[1] += 1;
                    // Retain static geometry without changing the retail visibility counts,
                    // transparent queue or animated-material clocks.
                    let name = label(&part.name);
                    if !matches!(name, b"yajirusi" | b"0kusa_anim" | b"zsusuki")
                        && !(part.name[0] == b'z' && (1..=4).contains(&stage))
                        && part.name[0] != b'~'
                    {
                        let mut hidden = *state;
                        hidden.render[61] = if part.cutout != 0 { 128 } else { 1 };
                        hidden.render[60] = 1;
                        hidden.render[58] = 0x206;
                        hidden.render[147] = pass::COUNTERCLOCKWISE;
                        hidden.stage[0][21] = 0;
                        blend(&mut hidden, false);
                        let first = self.graphics.frame.commands.len();
                        part.draw(self.graphics, ram, &hidden)?;
                        for command in &mut self.graphics.frame.commands[first..] {
                            if let crate::Command::Draw(draw) = command {
                                draw.culled = true;
                            }
                        }
                    }
                    continue;
                }
                counts[0] += 1;
                state.render[61] = if part.cutout != 0 { 128 } else { 1 };
                state.render[60] = 1;
                state.render[58] = 0x206;
                blend(state, part.name[0] == b'~');
                let name = label(&part.name);
                let lava = matches!(animated, b"ayougan1" | b"st03suimen");
                if immediate
                    && (part.name[0] == b'z' && (1..=4).contains(&stage)
                        || name == b"yajirusi" && !lava
                        || matches!(name, b"0kusa_anim" | b"zsusuki"))
                {
                    self.queue.push(mesh, group, i);
                    break 'groups;
                }
                match name {
                    b"yajirusi" => {
                        let sea = animated == b"st01sea";
                        if !immediate && sea && first_part == 12 {
                            break;
                        }
                        blend(state, !lava && !sea);
                        let pass = usize::from(!immediate);
                        self.graphics.landscape.water[pass][0] -= 0.0032;
                        transform(state, [0., self.graphics.landscape.water[pass][0]]);
                        part.draw(self.graphics, ram, state)?;
                        blend(state, true);
                        self.graphics.landscape.water[pass][1] -= 0.0016;
                        transform(state, [0., self.graphics.landscape.water[pass][1]]);
                    }
                    b"0kusa_anim" | b"zsusuki" => {
                        state.render[147] = 0;
                        state.render[64] = 0;
                        let silver = name == b"zsusuki";
                        let grass = &mut self.graphics.landscape.grass[usize::from(silver)];
                        transform(state, grass.step(if silver { 0.5 } else { 0.25 }));
                    }
                    _ => {
                        state.render[147] = pass::COUNTERCLOCKWISE;
                        state.stage[0][21] = 0;
                    }
                }
                part.draw(self.graphics, ram, state)?;
            }
        }
        state.render[61] = 1;
        state.render[147] = 0;
        state.stage[0][21] = 0;
        blend(state, false);
        state.render[92] = 0;
        if immediate {
            ram.write(mesh + 0x1c0, bytes_of(&counts))?;
            ram.write(mesh + 8, bytes_of(&1u32))?;
        }
        Ok(())
    }
}

impl Queue {
    pub(super) fn render(
        &mut self,
        graphics: &mut Graphics,
        ram: &mut Memory<'_>,
        device: u32,
        mesh: u32,
        scene: Scene,
    ) -> Result<()> {
        let mut state: Device = ram.read(device)?;
        let mut pass = Pass {
            scene,
            graphics,
            state: &mut state,
            queue: self,
        };
        if mesh != 0 {
            pass.draw(ram, mesh, None)?;
        } else {
            for i in 0..pass.queue.count as usize {
                let mesh = pass.queue.meshes[i];
                if mesh != 0 && ram.read::<u32>(mesh + 4)? != 0 {
                    pass.draw(ram, mesh, Some((pass.queue.groups[i], pass.queue.parts[i])))?;
                }
            }
            self.count = 0;
        }
        ram.write(device, bytes_of(&state))
    }
}

#[test]
fn stage_planes_allow_crossing_boxes_and_use_stage_specific_far_limits() {
    let mut clip = math::IDENTITY;
    clip[3][3] = 0.;
    clip[2][3] = 1.;
    let low = [-9000., -9000., 8000.];
    let high = [9000., 9000., 8200.];
    assert!(!outside(&clip, 6, low, high));
    assert!(outside(&clip, 30, low, high));
    assert!(outside(&clip, 6, [-1., -1., 8000.5], high));
    assert!(!outside(&clip, 3, [-1., -1., 8000.5], high));
    assert!(outside(&clip, 3, [0., 0., -2.], [1., 1., -1.]));
}
