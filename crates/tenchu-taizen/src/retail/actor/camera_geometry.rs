use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn getCameraAngles(&self, angles: i32, focus: i32, eye: i32) {
        let locals = self.locals(80);
        let delta = locals.at(0);
        let rotation = locals.at(16);
        self.defaultVector(delta);
        self.subtractXYZ(delta, focus, eye);
        self.put_f32(delta + field::Vec4_w, 1.0f32);
        self.put_f32(
            angles + field::Vec4_y,
            self.bearing(
                self.f32(delta + field::Vec4_x),
                self.f32(delta + field::Vec4_z),
            ),
        );
        self.rotateMatrixY(
            rotation,
            data::identityMatrix,
            -self.f32(angles + field::Vec4_y),
        );
        self.loadBoundsTransform(rotation);
        self.transformCornerInPlace(delta);
        self.put_f32(
            angles + field::Vec4_x,
            self.bearing(
                -self.f32(delta + field::Vec4_y),
                self.f32(delta + field::Vec4_z),
            ),
        );
    }
    pub(crate) fn clipCameraRay(&self, origin: i32, end: i32, out: i32) -> i32 {
        let locals = self.locals(256);
        let hit = locals.at(0);
        let direction = locals.at(240);
        let mut result: i32 = 0;
        let mut distance: f32 = 0.0f32;
        self.clearBytes(direction, 16);
        result = 0;
        self.put_i16(hit + field::TerrainHit_count, 0);
        self.storeVector(out, end);
        self.subtractXYZ(direction, end, origin);
        if (self.traceTerrain(origin, direction, hit, 0xfffffff, 8272, 0) != 0)
            && (self.i16(hit + field::TerrainHit_count) != 0)
        {
            self.storeVector(out, hit + field::TerrainHit_point);
            result = if (self.u32((hit + field::TerrainHit_face) + field::TerrainFace_tags)
                & 0x1000000)
                != 0
            {
                2
            } else {
                1
            };
        }
        if result != 0 {
            distance = self.squareRoot(self.distanceSquaredXYZ(out, origin));
            self.normalizeInPlace(direction);
            self.offsetPoint(out, origin, direction, distance);
        }
        result
    }
    pub(crate) fn approachCameraOffsets(
        &self,
        eye: i32,
        focus: i32,
        newEye: i32,
        newFocus: i32,
        mut rate: f32,
        immediate: u8,
    ) {
        let locals = self.locals(16);
        let delta = locals.at(0);
        self.defaultVector(delta);
        if immediate != 0 {
            self.storeVector(focus, newFocus);
            self.storeVector(eye, newEye);
        } else {
            if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                rate = 60.0f32 * (rate / 50.0f32);
            }
            self.subtractXYZ(delta, newEye, eye);
            self.moveAlongVector(eye, delta, rate);
            self.subtractXYZ(delta, newFocus, focus);
            self.moveAlongVector(focus, delta, rate);
        }
    }
    pub(crate) fn pitchCamera(&self, eye: i32, focus: i32, pitch: f32) {
        let locals = self.locals(80);
        let offset = locals.at(0);
        let rotation = locals.at(16);
        self.defaultVector(offset);
        self.subtractXYZ(offset, eye, focus);
        self.rotateMatrixX(rotation, data::identityMatrix, pitch);
        self.loadBoundsTransform(rotation);
        self.transformCorner(eye, offset);
        self.addXYZ(eye, eye, focus);
    }
    pub(crate) fn driftCamera(&self, eye: i32, focus: i32, camera: i32) {
        let mut direction: i8 = 0;
        {
            let place = camera + field::PlayCamera_drift;
            self.put_f32(
                place,
                self.f32(place)
                    + (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                        0.07199999690055847f32
                    } else {
                        0.05999999865889549f32
                    }),
            );
        };
        if (self.i8(camera + field::PlayCamera_driftDecay) as i32) == 0 {
            self.put_i8(
                camera + field::PlayCamera_driftDecay,
                (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                    60
                } else {
                    72
                }) as i8,
            );
            if ({
                let place = camera + field::PlayCamera_driftPeriod;
                let prior_value = self.i8(place);
                let changed = self.put_i8(place, prior_value.wrapping_sub(1));
                changed
            } as i32)
                <= 2
            {
                self.put_i8(camera + field::PlayCamera_driftPeriod, 3);
            }
        } else {
            self.put_i8(
                camera + field::PlayCamera_driftDecay,
                self.i8(camera + field::PlayCamera_driftDecay)
                    .wrapping_sub(1),
            );
        }
        if (self.i8(camera + field::PlayCamera_driftTimer) as i32) == 0 {
            self.put_i8(
                camera + field::PlayCamera_driftTimer,
                self.i8(camera + field::PlayCamera_driftPeriod),
            );
            direction = (self.rand() % 4) as i8;
            if (self.i8(camera + field::PlayCamera_driftDirection) as i32) == (direction as i32) {
                direction = direction.wrapping_add(1);
                direction = ((direction as i32) & 3) as i8;
            }
            self.put_i8(camera + field::PlayCamera_driftDirection, direction);
        } else {
            self.put_i8(
                camera + field::PlayCamera_driftTimer,
                self.i8(camera + field::PlayCamera_driftTimer)
                    .wrapping_sub(1),
            );
        }
        match self.i8(camera + field::PlayCamera_driftDirection) as i32 {
            0 => {
                {
                    let place = eye + field::Vec4_x;
                    self.put_f32(
                        place,
                        self.f32(place) - self.f32(camera + field::PlayCamera_drift),
                    );
                };
                {
                    let place = focus + field::Vec4_x;
                    self.put_f32(
                        place,
                        self.f32(place) - self.f32(camera + field::PlayCamera_drift),
                    );
                };
            }
            1 => {
                {
                    let place = eye + field::Vec4_x;
                    self.put_f32(
                        place,
                        self.f32(place) + self.f32(camera + field::PlayCamera_drift),
                    );
                };
                {
                    let place = focus + field::Vec4_x;
                    self.put_f32(
                        place,
                        self.f32(place) + self.f32(camera + field::PlayCamera_drift),
                    );
                };
            }
            2 => {
                {
                    let place = eye + field::Vec4_z;
                    self.put_f32(
                        place,
                        self.f32(place) - self.f32(camera + field::PlayCamera_drift),
                    );
                };
                {
                    let place = focus + field::Vec4_z;
                    self.put_f32(
                        place,
                        self.f32(place) - self.f32(camera + field::PlayCamera_drift),
                    );
                };
            }
            3 => {
                {
                    let place = eye + field::Vec4_z;
                    self.put_f32(
                        place,
                        self.f32(place) + self.f32(camera + field::PlayCamera_drift),
                    );
                };
                {
                    let place = focus + field::Vec4_z;
                    self.put_f32(
                        place,
                        self.f32(place) + self.f32(camera + field::PlayCamera_drift),
                    );
                };
            }
            _ => {}
        }
    }
}
