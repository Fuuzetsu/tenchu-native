use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn traceGrappleHeight(&self, actor: i32, distance: i32) -> i32 {
        let locals = self.locals(272);
        let hit = locals.at(0);
        let delta = locals.at(240);
        let position = locals.at(256);
        let mut p: i32 = 0;
        self.defaultVector(delta);
        self.defaultVector(position);
        p = position;
        self.storeVector(p, actor + field::Actor_position);
        self.put_f32(delta + field::Vec4_x, 0.0f32);
        self.put_f32(delta + field::Vec4_y, self.f32(distance));
        self.put_f32(delta + field::Vec4_z, 0.0f32);
        self.put_f32(delta + field::Vec4_w, 0.0f32);
        if self.traceTerrain(position, delta, hit, 0x20000, 0, 0) != 0 {
            self.put_f32(
                distance,
                self.f32(position + field::Vec4_y)
                    - self.f32((hit + field::TerrainHit_point) + field::Vec4_y),
            );
            return 1;
        }
        0
    }
    pub(crate) fn checkHookLedge(&self, actor: i32, target: i32, high: i32) -> i32 {
        let locals = self.locals(32);
        let delta = locals.at(0);
        let position = locals.at(16);
        self.defaultVector(delta);
        self.defaultVector(position);
        self.jointPosition(position, actor + field::Actor_model, 11);
        if self.distanceSquaredXYZ(position, target) > ((120 * 120) as f32) {
            return 0;
        }
        self.storeVector(position, target);
        {
            let place = position + field::Vec4_x;
            self.put_f32(
                place,
                self.f32(place)
                    - (20.0f32
                        * self.angleSin(self.f32((actor + field::Actor_rotation) + field::Vec4_y))),
            );
        };
        {
            let place = position + field::Vec4_z;
            self.put_f32(
                place,
                self.f32(place)
                    - (20.0f32
                        * self.angleCos(self.f32((actor + field::Actor_rotation) + field::Vec4_y))),
            );
        };
        {
            let place = position + field::Vec4_y;
            self.put_f32(
                place,
                self.f32(place) - (if high != 0 { 150.0f32 } else { 100.0f32 }),
            );
        };
        self.put_f32(
            delta + field::Vec4_x,
            (if high != 0 { 40.0f32 } else { 30.0f32 })
                * -self.angleSin(self.f32((actor + field::Actor_rotation) + field::Vec4_y)),
        );
        self.put_f32(
            delta + field::Vec4_z,
            (if high != 0 { 40.0f32 } else { 30.0f32 })
                * -self.angleCos(self.f32((actor + field::Actor_rotation) + field::Vec4_y)),
        );
        self.put_f32(
            delta + field::Vec4_y,
            if high != 0 { 200.0f32 } else { 150.0f32 },
        );
        if !(self.checkLedge(actor, delta, position) != 0) {
            return 0;
        }
        1
    }
    pub(crate) fn checkGrappleLedge(&self, actor: i32) -> i32 {
        let locals = self.locals(32);
        let delta = locals.at(0);
        let position = locals.at(16);
        self.defaultVector(delta);
        self.defaultVector(position);
        self.jointPosition(position, actor + field::Actor_model, 9);
        {
            let place = position + field::Vec4_y;
            self.put_f32(place, self.f32(place) - 100.0f32);
        };
        self.put_f32(
            delta + field::Vec4_x,
            100.0f32 * -self.angleSin(self.f32((actor + field::Actor_rotation) + field::Vec4_y)),
        );
        self.put_f32(
            delta + field::Vec4_z,
            100.0f32 * -self.angleCos(self.f32((actor + field::Actor_rotation) + field::Vec4_y)),
        );
        self.put_f32(delta + field::Vec4_y, 100.0f32);
        (self.checkLedge(actor, delta, position) != 0) as i32
    }
}
