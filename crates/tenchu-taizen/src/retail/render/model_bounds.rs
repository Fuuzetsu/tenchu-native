use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn translateCorner(&self, dst: i32, position: i32, corner: i32) {
        let out: i32 = dst;
        let translation: i32 = position;
        self.addXYZ(out, translation, corner);
    }
    pub(crate) fn updateSceneBounds(&self, model: i32) {
        if (self.u32(model + field::ActorModel_flags) & 0x80000000) != 0 {
            self.loadBoundsTransform(model + field::ActorModel_transform);
            self.transformCorner(
                (model + field::ActorModel_worldBounds) + 0,
                (model + field::ActorModel_localBounds) + 0,
            );
            self.transformCorner(
                (model + field::ActorModel_worldBounds) + 16,
                (model + field::ActorModel_localBounds) + 16,
            );
        } else {
            self.translateCorner(
                (model + field::ActorModel_worldBounds) + 0,
                model + field::ActorModel_position,
                (model + field::ActorModel_localBounds) + 0,
            );
            self.translateCorner(
                (model + field::ActorModel_worldBounds) + 16,
                model + field::ActorModel_position,
                (model + field::ActorModel_localBounds) + 16,
            );
        }
    }
}
