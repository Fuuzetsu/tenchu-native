//! Replay the map's existing display lists with a longer view. The original
//! 4 KiB frame list and the texture-sorted object chain are also used by
//! checkpoints and multiplayer. Keep both untouched.
use super::{Game, Options, Raster, Vertex, data, field, rgba};
use crate::practice::View;
use glam::{Mat4, Vec2, Vec4};
use std::collections::VecDeque;

#[derive(Default)]
pub(super) struct Map {
    pub distance: f32,
    pub chunks: Vec<Pass>,
    pub props: VecDeque<(usize, usize)>,
}

pub(super) struct Pass {
    pub setup: usize,
    pub original: usize,
    pub lists: Vec<usize>,
}

impl Game {
    pub fn display_view(&self, mut view: View, fog: bool, distance: f32) -> View {
        if !fog {
            // Cover the full diagonal of the map, including elevated viewpoints.
            view.far = view.far.max(32768.);
        } else if distance > 1. {
            view.far = view.far.max(self.f32(data::mapDrawDistance) * distance);
        }
        view
    }
}

pub(super) fn camera_eye(camera: Mat4) -> glam::Vec3 {
    let p = camera.inverse().z_axis;
    glam::Vec3::new(p.x, -p.y, -p.z) / p.w
}

// Project all four frustum rays onto the ground. A vertical plane containing
// the eye and one ray can exclude a whole chunk regardless of building height.
// A steep view can cover every direction. In that case no plane qualifies.
fn ground_planes(camera: Mat4) -> impl Fn(Vec2) -> bool {
    let inv = camera.inverse();
    let horizontal = |p: Vec4| Vec2::new(p.x, -p.z) / p.w;
    let eye = horizontal(inv.z_axis);
    let rays = [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)]
        .map(|(x, y)| (horizontal(inv * Vec4::new(x, y, 0., 1.)) - eye).normalize_or_zero());
    let planes = rays.map(|ray| {
        let plane = ray.perp();
        if rays.iter().all(|v| v.dot(plane) >= -1e-5) {
            plane
        } else if rays.iter().all(|v| v.dot(plane) <= 1e-5) {
            -plane
        } else {
            Vec2::ZERO
        }
    });
    move |point| planes.iter().all(|n| n.dot(point - eye) >= -846.)
}

impl Map {
    pub fn new(g: &Game, options: &mut Options) -> Self {
        let mut result = Self::default();
        if (options.fog && options.distance <= 1. && !options.free_camera)
            || !g.playing()
            || g.i32(data::mapData) == 0
        {
            return result;
        }
        let view = g.view();
        let lens = g.display_view(view, options.fog, options.distance);
        if lens.far > view.far && options.camera.is_none() {
            options.camera = Some(lens.matrix());
        }
        let distance = if options.fog {
            g.f32(data::mapDrawDistance) * options.distance
        } else {
            f32::INFINITY
        };

        result.distance = distance;
        let buffer = 1 - g.i32(data::drawBuffer);
        let map = g.i32(data::mapData);
        let eye = if options.free_camera
            && let Some(camera) = options.camera
        {
            camera_eye(camera)
        } else {
            g.vec3(g.i32(data::mapView) + field::ActorView_eye)
        };
        let address = |p| (g.u32(p) & 0x0fff_ffff) as usize;
        // Use the same layer tests as map_visible.c, including built missions.
        let saved =
            g.map_sphere
                .replace(glam::Vec4::new(eye.x, eye.z, 0., (distance + 846.).powi(2)));
        let in_view = ground_planes(options.camera.unwrap_or_else(|| lens.matrix()));
        let chunks = map + field::MapData_chunks;
        let mut pass =
            |setup, table, capacity, first, count, visible, test: fn(&Game, i32) -> i32| {
                let lists = (0..g.i32(count).min(capacity))
                    .filter_map(|i| {
                        let list = address(table + (buffer * capacity + i) * 4);
                        (list != 0
                            && test(g, first + i * 48) != 0
                            && (table == data::extraLists
                                || in_view(g.vec4(first + i * 48).truncate().truncate()))
                            && g.u32(list as i32) != 0x0b000000)
                            .then_some(list)
                    })
                    .collect();
                result.chunks.push(Pass {
                    setup: address(setup + buffer * 4),
                    original: g.i32(visible) as usize,
                    lists,
                });
            };
        pass(
            data::mapStartLists,
            data::chunkLists,
            256,
            chunks,
            data::mapChunkCount,
            data::visibleChunks,
            Game::chunkOnLayer,
        );
        pass(
            data::extraMapLists,
            data::extraLists,
            100,
            map + field::MapData_extraChunks,
            data::extraChunkCount,
            data::visibleExtras,
            Game::extraOnLayer,
        );
        pass(
            data::mapDetailLists,
            data::detailLists,
            128,
            chunks + 48 * g.i32(data::firstDetailChunk),
            data::detailChunkCount,
            data::visibleDetails,
            Game::detailOnLayer,
        );
        g.map_sphere
            .set(g.map_sphere.get().with_w((distance + 282.).powi(2)));
        let mut tail = address(data::objectListStart + 4 * buffer);
        for i in 0..256 {
            let mut obj = g.i32(data::objectsByTexture + buffer * 1024 + i * 4);
            for _ in 0..416 {
                if obj == 0 {
                    break;
                }
                let index = i32::from(g.u16(obj + field::MapObject_index));
                let list = address(data::objectTransformLists + buffer * 1664 + index * 4);
                if list != 0 && g.u16(obj + field::MapObject_type) != 0 && g.objectOnLayer(obj) != 0
                {
                    result.props.push_back((tail, list));
                    tail = address(obj + field::MapObject_tail + 4 * buffer);
                }
                obj = g.i32(obj + field::MapObject_nextTexture + 4 * buffer);
            }
        }
        result.props.push_back((tail, 0));
        g.map_sphere.set(saved);
        result
    }
}

// drawWater emits two scrolling quads per tile into a fixed-size vertex
// arena. Append only the omitted tiles while its texture and blend state
// are still bound. Neither the game arena nor the water task grows.
impl Raster<'_> {
    pub(super) fn distant_water(&mut self) {
        let g = self.game;
        let state = g.i32(data::water);
        if state == 0 || g.i32(data::waterEnabled) == 0 {
            return;
        }
        let eye = g.vec3(g.i32(data::mapView) + field::ActorView_eye);
        let near = (141. + g.f32(data::mapDrawDistance)).powi(2);
        let far = (141. + self.map.distance).powi(2);
        let offset = |field| f32::from_bits(g.u32(state + field) & !255);
        let layers = [
            (
                -60.,
                Vec2::new(
                    offset(field::WaterTask_slowU),
                    offset(field::WaterTask_slowV),
                ),
            ),
            (
                -59.,
                Vec2::new(
                    offset(field::WaterTask_fastU),
                    offset(field::WaterTask_fastV),
                ),
            ),
        ];
        let fmt = std::mem::replace(&mut self.reg[0x12], 414);
        self.part = None;
        self.surface = true;
        self.blood = false;
        let (clip, _) = self.prepare_primitive(414);
        let size = Vec2::new(self.tex.width as f32, self.tex.height as f32);
        for i in 0..2048 {
            let tile = state + field::WaterTask_tiles + i * 8;
            if g.i16(tile + field::WaterTile_slot) == -1 {
                continue;
            }
            let x = 200. * f32::from(g.u8(tile + field::WaterTile_x)) - 100.;
            let z = 200. * f32::from(g.u8(tile + field::WaterTile_z)) - 100.;
            let distance = (x - eye.x).powi(2) + (z - eye.z).powi(2);
            if distance < near || distance >= far {
                continue;
            }
            for (y, shift) in layers {
                let [a, b, c, d] = [Vec2::ZERO, Vec2::X, Vec2::Y, Vec2::ONE].map(|uv| {
                    let position = clip * Vec4::new(x + 200. * uv.x, y, -z - 200. * uv.y, 1.);
                    Vertex {
                        position,
                        uv: (uv + shift) * size,
                        color: rgba(0xc0ffffff),
                        fog: self.fog(position.w),
                        ..Default::default()
                    }
                });
                self.triangle([a, b, c], false);
                self.triangle([c, b, d], false);
            }
        }
        self.reg[0x12] = fmt;
        self.surface = false;
    }
}
