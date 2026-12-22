//! Effect pass and packet dispatch. Commands carry the original Xbox
//! callback addresses as identifiers, including in the unused vertex tails.
use super::*;
use bytemuck::bytes_of;

use crate::effects::tag::*;

const ADD: u32 = 1;
const INVERSE_ALPHA: u32 = 0x303;
const POINT_LIST: u32 = 1;
const LINE_LIST: u32 = 2;
const LINE_STRIP: u32 = 4;
const TRIANGLE_LIST: u32 = 5;
const TRIANGLE_STRIP: u32 = 6;
const TRIANGLE_FAN: u32 = 7;
const QUAD_LIST: u32 = 8;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct Pass {
    pub(crate) device: u32,
    pub(crate) words: u32,
    pub(crate) offsets: u32,
    pub(crate) count: u32,
    pub(crate) capture: u32,
    pub(crate) projection: u32,
    pub(crate) ortho: u32,
}

fn geometry(tag: u32, last: u32) -> Result<(u32, u32)> {
    Ok(match tag {
        POINTS | POINTS_ADD => (POINT_LIST, last),
        LINES_ADD => (LINE_LIST, last),
        DEBUG_TRIANGLE | TRIANGLE | TRIANGLE_ADD => (TRIANGLE_LIST, 1),
        TRAIL => (LINE_STRIP, (last.wrapping_sub(1) as i32).max(0) as u32),
        CAPTURE_FAN | CAPTURE_FAN_ADD | FAN | FAN_ADD => (TRIANGLE_FAN, last.saturating_sub(2)),
        SOLID_STRIP | CAPTURE_STRIP | CAPTURE_STRIP_ADD | STRIP | STRIP_ADD => {
            (TRIANGLE_STRIP, last.saturating_sub(2))
        }
        QUADS | QUADS_ADD | QUADS_SUB | TRANSFORMED_QUADS => (QUAD_LIST, last),
        FACE_ADD | QUAD | QUAD_ADD | QUAD_SUB | OVERLAY_ADD | OVERLAY_SUB | CAPTURE_QUAD
        | ORTHO_TEXTURE | ORTHO_TEXTURE_ADD | ORTHO_COLOR | ORTHO_COLOR_ADD => (TRIANGLE_STRIP, 2),
        _ => return Err(format!("Unknown RFD effect {tag:#x}")),
    })
}

impl Pass {
    fn draw(
        &self,
        ram: &Memory<'_>,
        graphics: &mut Graphics,
        device: &mut Device,
        offset: u32,
    ) -> Result<()> {
        let start = self.words + offset * 4;
        let [length, tag, _, slot] = ram.read::<[u32; 4]>(start)?;
        let last = ram.read(start.wrapping_add(length.wrapping_sub(1).wrapping_mul(4)))?;
        let (primitive, count) = geometry(tag, last)?;
        if count == 0 {
            return Ok(());
        }
        let solid = matches!(
            tag,
            POINTS
                | POINTS_ADD
                | LINES_ADD
                | TRIANGLE
                | TRIANGLE_ADD
                | DEBUG_TRIANGLE
                | SOLID_STRIP
                | FACE_ADD
                | ORTHO_COLOR
                | ORTHO_COLOR_ADD
        );
        let capture = matches!(
            tag,
            CAPTURE_FAN | CAPTURE_FAN_ADD | CAPTURE_STRIP | CAPTURE_STRIP_ADD | CAPTURE_QUAD
        );
        let ortho = matches!(
            tag,
            ORTHO_TEXTURE | ORTHO_TEXTURE_ADD | ORTHO_COLOR | ORTHO_COLOR_ADD
        );
        let overlay = matches!(tag, OVERLAY_ADD | OVERLAY_SUB);
        let subtract = matches!(tag, QUAD_SUB | OVERLAY_SUB | QUADS_SUB);

        if solid {
            device.textures[0] = 0;
            device.stage[0][16] = 3;
            device.stage[0][12] = 3;
        } else if capture {
            device.textures[0] = self.capture;
            device.stage[0][0..2].fill(3);
            device.stage[0][16] = 3;
        } else {
            device.textures[0] = graphics
                .queue
                .lookup(if tag == TRAIL { 231 } else { slot })?;
        }
        if ortho {
            device.transforms[1] = ram.read(self.ortho)?;
        }
        if overlay {
            device.render[143] = 0;
        }
        if subtract {
            device.render[74] = 0x800b;
        }
        if tag == DEBUG_TRIANGLE {
            device.render[64] = 1;
        }
        let format = start + if solid || capture { 12 } else { 16 };
        let [shader, stride] = ram.read::<[u32; 2]>(format)?;
        let mut vertices = format + 72;
        if tag == TRANSFORMED_QUADS {
            device.stage[0][21] = 2;
            device.transforms[2] = ram.read(vertices)?;
            vertices += 64;
        }
        device.render[62] = 0x302;
        device.render[63] = match tag {
            POINTS | TRIANGLE | DEBUG_TRIANGLE | CAPTURE_FAN | CAPTURE_STRIP | CAPTURE_QUAD
            | FAN | STRIP | QUAD | QUADS | ORTHO_TEXTURE | ORTHO_COLOR | TRAIL
            | TRANSFORMED_QUADS => INVERSE_ALPHA,
            _ => ADD,
        };
        device.shader = shader;
        device.transforms[6] = ram.read(format + 8)?;
        if device.render[67] != 0 || device.render[144] != 0 {
            let submission = Submission {
                primitive,
                count,
                streams: [[vertices, stride], [0; 2], [0; 2]],
                ..Submission::zeroed()
            };
            let mut draw = Draw::read(
                ram,
                *device,
                submission,
                &graphics.effects,
                graphics.palette,
            )?;
            if tag == TRAIL {
                draw.layer = EffectLayer::Rope;
            } else if tag == CAPTURE_QUAD && stride == 24 {
                // Screen heat uses a diamond; square captures include the
                // orb's deliberately mirrored reflections.
                let points = ram.read::<[crate::effects::Point; 4]>(vertices)?;
                let size = -points[0].position[0];
                if points.map(|p| p.position)
                    == [
                        [-size, 0., 0.],
                        [0., -size, 0.],
                        [0., size, 0.],
                        [size, 0., 0.],
                    ]
                {
                    draw.layer = EffectLayer::HeatHaze;
                }
            }
            graphics.frame.commands.push(Command::Draw(draw));
        }
        if solid {
            device.stage[0][16] = 5;
            device.stage[0][12] = 4;
        }
        if capture {
            device.stage[0][16] = 5;
            device.stage[0][0..2].fill(1);
            device.textures[0] = 0;
        }
        if ortho {
            device.transforms[1] = ram.read(self.projection)?;
        }
        if subtract {
            device.render[74] = 0x8006;
        }
        if overlay {
            device.render[143] = 1;
        }
        if tag == DEBUG_TRIANGLE {
            device.render[64] = 0;
        }
        if tag == TRANSFORMED_QUADS {
            device.stage[0][21] = 0;
        }
        Ok(())
    }
}

impl Graphics {
    pub(crate) fn draw_effects(&mut self, ram: &mut Memory<'_>, pass: Pass) -> Result<()> {
        let mut device: Device = ram.read(pass.device)?;
        let render = device.render;
        let stage = device.stage[0];
        const RENDER: [(usize, u32); 7] = [
            (66, 0x1d01),
            (143, 1),
            (64, 0),
            (59, 1),
            (105, 1),
            (102, 0),
            (147, 0),
        ];
        const STAGE: [(usize, u32); 8] = [
            (3, 2),
            (4, 2),
            (16, 5),
            (18, 2),
            (19, 0),
            (12, 4),
            (14, 2),
            (15, 0),
        ];
        for (id, value) in RENDER {
            device.render[id] = value;
        }
        for (id, value) in STAGE {
            device.stage[0][id] = value;
        }
        for i in 0..pass.count {
            let offset = ram.read::<u32>(pass.offsets + 4 * i)?;
            pass.draw(ram, self, &mut device, offset)?;
        }
        // Source/destination blend, texture and transforms survive the pass.
        for (id, _) in RENDER {
            device.render[id] = render[id];
        }
        for (id, _) in STAGE {
            device.stage[0][id] = stage[id];
        }
        ram.write(pass.device, bytes_of(&device))
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn short_skill_batch_consumes_the_start_of_the_next_packet() -> Result<()> {
        let mut ram = Memory(&mut [0; 10000]);
        let pass = Pass {
            device: 16,
            offsets: 6200,
            count: 2,
            words: 7000,
            ..Pass::zeroed()
        };
        let mut state = Device::zeroed();
        state.render[64] = 1;
        state.render[67] = 1;
        ram.write(pass.device, bytes_of(&state))?;
        ram.write(pass.offsets, bytes_of(&[0u32, 47]))?;
        for (offset, tag, count) in [(0, QUADS, 2u32), (47, QUADS_ADD, 1)] {
            let start = pass.words + offset * 4;
            ram.write(start, bytes_of(&[47, tag, 0, 6, 0x142, 24]))?;
            ram.write(start + 46 * 4, bytes_of(&count))?;
        }

        let mut graphics = Graphics::default();
        graphics.queue.register(6, 77, [256; 2])?;
        graphics.draw_effects(&mut ram, pass)?;
        let [Command::Draw(first), Command::Draw(second)] = &graphics.frame.commands[..] else {
            panic!("Expected both skill batches");
        };
        assert_eq!(first.indices.len(), 8);
        assert_eq!(first.device.render[64], 0);
        assert_eq!(first.device.render[63], INVERSE_ALPHA);
        let tail = &first.streams[0][96..108];
        assert_eq!(tail, bytes_of(&[2u32, 47, 0x14f20]));
        assert_eq!(second.indices.len(), 4);
        let restored: Device = ram.read(pass.device)?;
        assert_eq!(restored.render[64], 1);
        assert_eq!(restored.render[62..64], [0x302, 1]);
        assert_eq!(restored.textures[0], 77);
        Ok(())
    }
}
