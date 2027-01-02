//! The PSP rejects active fighters by distance before the scene queue is
//! built. Keep a separate command stream for those poses so a second camera
//! need not alter actor flags, targeting, the retail queue or its 56 KiB limit.
use super::{Frame, Game, Raster, data, field, visibility::camera_eye};
use glam::{Mat4, Vec3};

// The gap between the native locals arena (0x1800000) and EDRAM (0x1a00000).
const EXTRA: i32 = 0x1900000;

impl Game {
    pub(crate) fn culled_actor(&self, model: i32) {
        if self.i8(data::hideModels) == 0
            && self.u32(model + field::ActorModel_state) & 0x3000 == 0
            && self.i32(model + field::ActorModel_skeleton) != 0
            && self.i32(model + field::ActorModel_joints) != 0
        {
            self.display.rejected.borrow_mut().push((model, false));
        }
    }

    pub(crate) fn culled_weapon(&self, weapon: i32) {
        let model = weapon + field::ActorEquipment_model;
        let parent = self.i32(weapon + field::ActorEquipment_parent);
        let mut rejected = self.display.rejected.borrow_mut();
        if self.i8(data::hideEffects) == 0
            && self.u32(model + field::ItemModel_flags) & 0x3000 == 0
            && self.i32(model + field::ItemModel_geometry) > 0
            && rejected.contains(&(parent, false))
        {
            rejected.push((model, true));
        }
    }

    pub(crate) fn record_culled_models(&self) {
        let rejected = self.display.rejected.borrow();
        if rejected.is_empty() {
            return;
        }
        let cursor = self.i32(data::listCursor);
        let texture = self.i32(data::listTexture);
        let count = self.i32(data::mapVertexCount);
        let bones: [i32; 8] = std::array::from_fn(|i| self.i32(data::boneIds + i as i32 * 4));
        self.put_i32(data::listCursor, EXTRA);
        let mut tags = self.display.models.borrow_mut();
        for &(model, item) in rejected.iter() {
            if self.i32(data::listCursor) >= 0x1a00000 - 0xe000 {
                break;
            }
            if tags.iter().any(|&(_, _, ptr, _)| ptr == model) {
                continue;
            }
            // Each list has its own initial texture and state. The viewer
            // can skip any subset without affecting the others.
            self.invalidateListTexture();
            self.geCulling(u32::from(!item));
            if item {
                self.geAlphaTest(6, 0, 255);
            } else {
                self.geAlphaTest(7, 240, 255);
            }
            let start = self.i32(data::listCursor) as usize;
            let flags = model
                + if item {
                    field::ItemModel_flags
                } else {
                    field::ActorModel_state
                };
            let state = self.u32(flags);
            if item {
                self.drawItemGeometry(model, 2, self.i32(model + field::ItemModel_geometry));
            } else {
                self.drawSceneModel(model, 3);
            }
            self.put_u32(flags, state);
            let end = self.i32(data::listCursor) as usize;
            self.emitCommand(0x0b000000);
            if end > start {
                tags.push((start, end, model, item));
            }
        }
        self.put_i32(data::listCursor, cursor);
        self.put_i32(data::listTexture, texture);
        self.put_i32(data::mapVertexCount, count);
        for (i, bone) in bones.into_iter().enumerate() {
            self.put_i32(data::boneIds + i as i32 * 4, bone);
        }
    }
}

impl Raster<'_> {
    pub(super) fn extra_models(&mut self, effects: &mut dyn FnMut(Frame<'_>)) {
        if !self.options.free_camera && self.options.fog && self.options.distance <= 1. {
            return;
        }
        let game = self.game;
        let tags = game.display.models.borrow();
        let camera = self.options.camera.unwrap_or_else(|| game.view().matrix());
        let world = camera * Mat4::from_scale(Vec3::new(1., -1., -1.));
        let eye = camera_eye(camera);
        let far = game.f32(data::mapDrawDistance) * self.options.distance;
        let fog = self.options.fog;
        let free = self.options.free_camera;
        let visible = |model| {
            let center = game.vec3(model + field::ActorModel_rootPosition);
            let d = center.distance_squared(eye) + 35. * 35.;
            if fog && d > far * far {
                return false;
            }
            if !free && d <= 48100. {
                return false;
            }
            let p = world * center.extend(1.);
            // Conservative sphere around the root also covers a drawn weapon.
            let margin = 320. * (1. + camera.row(1).truncate().length());
            p.w + margin > 0. && p.x.abs().max(p.y.abs()) <= p.w + margin
        };
        let mut saved = None;
        for &(start, _, ptr, item) in tags.iter().filter(|t| t.0 >= EXTRA as usize) {
            let body = if item {
                game.i32(ptr - field::ActorEquipment_model + field::ActorEquipment_parent)
            } else {
                ptr
            };
            if !visible(body) {
                continue;
            }
            if saved.is_none() {
                saved = Some((self.reg, self.matrices, self.base));
            }
            // Include the two state commands before the tagged world matrix.
            self.list(start - 8, 1, effects);
        }
        if let Some((reg, matrices, base)) = saved {
            self.reg = reg;
            self.matrices = matrices;
            self.base = base;
            self.part = None;
        }
    }
}
