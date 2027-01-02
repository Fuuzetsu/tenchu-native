use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn presetOffsets(&self, eye: i32, focus: i32, height: i32, offset: i32) {
        let mut dest: i32 = 0;
        let mut origin: i32 = 0;
        let out: i32 = focus;
        let base: i32 = height;
        self.addXYZ(out, base, offset + field::CameraOffset_focus);
        dest = eye;
        origin = height;
        self.addXYZ(dest, origin, offset + field::CameraOffset_eye);
    }
    pub(crate) fn camera_update_copyPoint(&self, dst: i32, src: i32) {
        let out: i32 = dst;
        let in_: i32 = src;
        self.storeVector(out, in_);
    }
    pub(crate) fn copyTargetPosition(&self, camera: i32, dst: i32) {
        let base: i32 = self.i32(camera + field::PlayCamera_target) + field::PlayerCamera_position;
        self.storeVector(dst, base);
    }
    pub(crate) fn sumPoints(&self, dst: i32, a: i32, b: i32) {
        let out: i32 = dst;
        let left: i32 = a;
        let right: i32 = b;
        self.addXYZ(out, left, right);
    }
    pub(crate) fn pointDifference(&self, dst: i32, a: i32, b: i32) {
        let out: i32 = dst;
        let left: i32 = a;
        let right: i32 = b;
        self.subtractXYZ(out, left, right);
    }
    pub(crate) fn projectPoint(&self, dst: i32, base: i32, direction: i32, distance: f32) {
        let out: i32 = dst;
        let start: i32 = base;
        let dir: i32 = direction;
        let amount: f32 = distance;
        self.offsetPoint(out, start, dir, amount);
    }
    pub(crate) fn scaleDirection(&self, src: i32, factor: f32) {
        let point: i32 = src;
        let amount: f32 = factor;
        self.scaleVectorXYZ(point, amount);
    }
    pub(crate) fn slopePitch(&self, mut rise: f32, run: f32, limit: f32) -> f32 {
        if rise < -run {
            rise = -run;
        }
        if rise > run {
            rise = run;
        }
        rise * (limit / run)
    }
    pub(crate) fn updatePlayCamera(&self, task: i32) {
        let locals = self.locals(624);
        let mut stance: u16 = 0;
        let mut camera: i32 = 0;
        let mut view: i32 = 0;
        let mut preset: i32 = 0;
        let surface = locals.at(0);
        let hit = locals.at(16);
        let rotation = locals.at(256);
        let probe = locals.at(320);
        let origin = locals.at(336);
        let contact = locals.at(352);
        let center = locals.at(368);
        let focusOffset = locals.at(384);
        let eyeOffset = locals.at(400);
        let focus = locals.at(416);
        let eye = locals.at(432);
        let delta = locals.at(448);
        let normal = locals.at(464);
        let height = locals.at(480);
        let angles = locals.at(496);
        let mut src: i32 = 0;
        let mut dst: i32 = 0;
        let mut offset: i32 = 0;
        let mut pitch: f32 = 0.0f32;
        let mut limit: f32 = 0.0f32;
        let mut length: f32 = 0.0f32;
        let mut distance: f32 = 0.0f32;
        let mut adjustment: f32 = 0.0f32;
        let mut clipped: i32 = 0;
        let mut limits: i32 = 0;
        let mut rate: i32 = 0;
        let mut frames: i8 = 0;
        let arm = locals.at(512);
        let rotated = locals.at(528);
        let orbit = locals.at(544);
        let mut yaw: f32 = 0.0f32;
        let mut base: i32 = 0;
        let mut ground: f32 = 0.0f32;
        let mut rise: f32 = 0.0f32;
        let up = locals.at(608);
        let mut slope: f32 = 0.0f32;
        let mut fraction: f32 = 0.0f32;
        let mut ground2: f32 = 0.0f32;
        let mut index: i32 = 0;
        let mut base2: i32 = 0;
        let mut point: i32 = 0;
        let mut base3: i32 = 0;
        let mut point2: i32 = 0;
        camera = task;
        view = self.i32(camera + field::PlayCamera_view);
        self.defaultVector(probe);
        self.defaultVector(origin);
        self.defaultVector(contact);
        self.defaultVector(center);
        self.defaultVector(focusOffset);
        self.defaultVector(eyeOffset);
        self.defaultVector(focus);
        self.defaultVector(eye);
        self.defaultVector(delta);
        self.defaultVector(normal);
        self.defaultVector(height);
        self.defaultVector(angles);
        if !(self.i32(data::localCamera) != 0) {
            self.releasePlayCamera(task);
            return;
        }
        if (self.u32(data::missionRules) & 4) != 0 {
            if !(self.i32(self.i32(camera + field::PlayCamera_target) + field::PlayerCamera_owner)
                != 0)
            {
                return;
            }
            if (self.u32(data::controlMask) & 64) != 0 {
                return;
            }
        }
        if ((self.u16(data::sceneFlags) as i32) & 1) != 0 {
            if ((self.u16(data::sceneFlags) as i32) & 2) != 0 {
                if {
                    let place = camera + field::PlayCamera_orbitFrame;
                    let prior_value = self.f32(place);
                    let changed = self.put_f32(place, prior_value + 1.0f32);
                    changed
                } >= 1440.0f32
                {
                    self.put_f32(camera + field::PlayCamera_orbitFrame, 0.0f32);
                }
                yaw = self.wrapAngle(
                    self.f32(camera + field::PlayCamera_yaw)
                        + ((6.2831854820251465f32
                            * self.f32(camera + field::PlayCamera_orbitFrame))
                            / 1440.0f32),
                );
                self.camera_update_copyPoint(
                    view + field::ActorView_lookAt,
                    camera + field::PlayCamera_lookAt,
                );
                self.camera_update_copyPoint(
                    view + field::ActorView_eye,
                    camera + field::PlayCamera_eye,
                );
                self.pointDifference(
                    arm,
                    view + field::ActorView_lookAt,
                    view + field::ActorView_eye,
                );
                self.rotateMatrixY(orbit, data::identityMatrix, yaw);
                self.loadTransform(orbit);
                self.transformVector(rotated, arm);
                self.sumPoints(
                    view + field::ActorView_lookAt,
                    view + field::ActorView_eye,
                    rotated,
                );
                self.rotationBetween(
                    self.i32(camera + field::PlayCamera_view) + field::ActorView_rotation,
                    self.i32(camera + field::PlayCamera_view) + field::ActorView_lookAt,
                    self.i32(camera + field::PlayCamera_view) + field::ActorView_eye,
                );
                return;
            }
            self.put_f32(camera + field::PlayCamera_orbitFrame, 0.0f32);
        }
        if (self.cameraClipActive() != 0)
            && (((self.u16(self.i32(camera + field::PlayCamera_target) + field::PlayerCamera_flags)
                as i32)
                & 4)
                != 0)
        {
            {
                let place = camera + field::PlayCamera_reset;
                self.put_u8(place, ((self.u8(place) as i32) | 4) as u8);
            };
            self.rotationBetween(
                self.i32(camera + field::PlayCamera_view) + field::ActorView_rotation,
                self.i32(camera + field::PlayCamera_view) + field::ActorView_lookAt,
                self.i32(camera + field::PlayCamera_view) + field::ActorView_eye,
            );
            return;
        }
        if ((self.u8(camera + field::PlayCamera_reset) as i32) & 2) != 0 {
            {
                let place =
                    self.i32(camera + field::PlayCamera_target) + field::PlayerCamera_stance;
                self.put_u16(place, ((self.u16(place) as i32) | 0x8000) as u16);
            };
        }
        stance = ((self
            .u16(self.i32(camera + field::PlayCamera_target) + field::PlayerCamera_stance)
            as i32)
            & !0xe000) as u16;
        preset = data::cameraModes + (stance as i32) * 16;
        if (self.u16(camera + field::PlayCamera_stance) as i32) != (stance as i32) {
            if self.i32(preset + field::CameraMode_mode)
                != self.i32(
                    (data::cameraModes + (self.u16(camera + field::PlayCamera_stance) as i32) * 16)
                        + field::CameraMode_mode,
                )
            {
                self.put_i16(
                    camera + field::PlayCamera_mode,
                    self.i32(preset + field::CameraMode_mode) as i16,
                );
            }
            self.put_u16(
                camera + field::PlayCamera_previousStance,
                self.u16(camera + field::PlayCamera_stance),
            );
            self.put_u16(camera + field::PlayCamera_stance, stance);
        }
        if (((self.u8(camera + field::PlayCamera_reset) as i32) & 4) != 0)
            && (self.i32(preset + field::CameraMode_mode) == 1000)
        {
            self.put_i16(camera + field::PlayCamera_mode, 1000);
        }
        base = (data::cameraHeights
            + (self.i16(self.i32(camera + field::PlayCamera_target) + field::PlayerCamera_preset)
                as i32)
                * 128)
            + (self.i8(preset + field::CameraMode_height) as i32) * 16;
        self.storeVector(height, base);
        let mut choice1 = self.i16(camera + field::PlayCamera_mode) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_f32(
                        camera + field::PlayCamera_yaw,
                        self.f32(
                            (self.i32(camera + field::PlayCamera_target)
                                + field::PlayerCamera_rotation)
                                + field::Vec4_y,
                        ),
                    );
                    if (stance as i32) == 21 {
                        self.getCameraAngles(
                            delta,
                            camera + field::PlayCamera_eye,
                            camera + field::PlayCamera_lookAt,
                        );
                        self.put_f32(
                            camera + field::PlayCamera_pitch,
                            self.wrapAngle(
                                (3.1415927410125732f32 * (20.0f32 / 180.0f32))
                                    + self.f32(delta + field::Vec4_x),
                            ),
                        );
                    }
                    self.put_i8(
                        camera + field::PlayCamera_turnFrames,
                        self.put_i8(camera + field::PlayCamera_zoomFrames, 0),
                    );
                    self.put_f32(view + field::ActorView_distance, 450.0f32);
                    self.put_i16(
                        camera + field::PlayCamera_mode,
                        self.i16(camera + field::PlayCamera_mode).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    offset = (data::cameraOffsets
                        + (self.i16(
                            self.i32(camera + field::PlayCamera_target)
                                + field::PlayerCamera_preset,
                        ) as i32)
                            * 1184)
                        + (self.i8(preset + field::CameraMode_offset) as i32) * 32;
                    self.presetOffsets(eye, focus, height, offset);
                    pitch = 0.0f32;
                    limit = 3.1415927410125732f32 * (45.0f32 / 180.0f32);
                    let mut choice2 = stance as i32;
                    'cases2: loop {
                        match choice2 {
                            11 | 12 => {
                                limit = 3.1415927410125732f32 * (30.0f32 / 180.0f32);
                                choice2 = 0;
                                continue 'cases2;
                            }
                            0 | 1 | 2 | 3 => {
                                self.getCameraAngles(probe, eye, focus);
                                self.getCameraAngles(
                                    origin,
                                    camera + field::PlayCamera_eye,
                                    camera + field::PlayCamera_lookAt,
                                );
                                self.put_f32(
                                    camera + field::PlayCamera_pitch,
                                    self.f32(origin + field::Vec4_x)
                                        - self.f32(probe + field::Vec4_x),
                                );
                                self.copyTargetPosition(camera, probe);
                                {
                                    let place = probe + field::Vec4_x;
                                    self.put_f32(
                                        place,
                                        self.f32(place)
                                            - (110.0f32
                                                * self.angleSin(
                                                    self.f32(camera + field::PlayCamera_yaw),
                                                )),
                                    );
                                };
                                {
                                    let place = probe + field::Vec4_y;
                                    self.put_f32(place, self.f32(place) - 90.0f32);
                                };
                                {
                                    let place = probe + field::Vec4_z;
                                    self.put_f32(
                                        place,
                                        self.f32(place)
                                            - (110.0f32
                                                * self.angleCos(
                                                    self.f32(camera + field::PlayCamera_yaw),
                                                )),
                                    );
                                };
                                self.copyTargetPosition(camera, origin);
                                {
                                    let place = origin + field::Vec4_y;
                                    self.put_f32(place, self.f32(place) - 90.0f32);
                                };
                                if self.clipCameraRay(origin, probe, contact) != 0 {
                                    length =
                                        self.squareRoot(self.distanceSquaredXZ(contact, origin));
                                    {
                                        let place = contact + field::Vec4_x;
                                        self.put_f32(
                                            place,
                                            self.f32(place)
                                                + (3.0f32
                                                    * self.angleSin(
                                                        self.f32(camera + field::PlayCamera_yaw),
                                                    )),
                                        );
                                    };
                                    {
                                        let place = contact + field::Vec4_z;
                                        self.put_f32(
                                            place,
                                            self.f32(place)
                                                + (3.0f32
                                                    * self.angleCos(
                                                        self.f32(camera + field::PlayCamera_yaw),
                                                    )),
                                        );
                                    };
                                    self.camera_update_copyPoint(probe, contact);
                                } else {
                                    length = 110.0f32
                                }
                                if length > 80.0f32 {
                                    self.put_f32(
                                        probe + field::Vec4_y,
                                        self.f32(
                                            (self.i32(camera + field::PlayCamera_target)
                                                + field::PlayerCamera_position)
                                                + field::Vec4_y,
                                        ) - length,
                                    );
                                    ground = self.terrainHeight(probe, 0, 0x20000, 0);
                                    self.put_f32(
                                        delta + field::Vec4_x,
                                        self.put_f32(delta + field::Vec4_z, 0.0f32),
                                    );
                                    self.put_f32(delta + field::Vec4_y, 2.0f32 * length);
                                    self.put_f32(delta + field::Vec4_w, 1.0f32);
                                    if (self.traceTerrain(probe, delta, hit, 0xfffffff, 8272, 0)
                                        != 0)
                                        && !((self.u32(
                                            (hit + field::TerrainHit_face)
                                                + field::TerrainFace_tags,
                                        ) & 4096)
                                            != 0)
                                    {
                                        distance = self
                                            .f32((hit + field::TerrainHit_point) + field::Vec4_y);
                                        if ground > distance {
                                            ground = distance;
                                        }
                                    }
                                    rise = ground
                                        - self.f32(
                                            (self.i32(camera + field::PlayCamera_target)
                                                + field::PlayerCamera_position)
                                                + field::Vec4_y,
                                        );
                                    if rise > 298.0f32 {
                                        pitch = self.slopePitch(rise, length, limit);
                                    } else if self.i16(hit + field::TerrainHit_count) != 0 {
                                        self.memset(up, 0, 16);
                                        self.put_f32(up + 0, 0.0f32);
                                        self.put_f32(up + 4, -1.0f32);
                                        self.put_f32(up + 8, 0.0f32);
                                        self.put_f32(up + 12, 1.0f32);
                                        slope = self.dotXYZ(
                                            (hit + field::TerrainHit_face)
                                                + field::TerrainFace_normal,
                                            up,
                                        );
                                        if slope
                                            <= self.angleCos(
                                                3.1415927410125732f32 * (22.0f32 / 180.0f32),
                                            )
                                        {
                                            pitch = self.slopePitch(rise, length, limit);
                                        }
                                    }
                                }
                                self.pitchCamera(eye, focus, pitch);
                                break 'cases2;
                            }
                            8 | 19 => {
                                self.put_f32(camera + field::PlayCamera_pitch, 0.0f32);
                                self.put_i8(camera + field::PlayCamera_clipDelay, 1);
                                length = 110.0f32;
                                self.copyTargetPosition(camera, probe);
                                {
                                    let place = probe + field::Vec4_y;
                                    self.put_f32(place, self.f32(place) - 5.0f32);
                                };
                                distance = self.terrainHeight(probe, 0, 0x20000, 0);
                                if ((distance
                                    - self.f32(
                                        (self.i32(camera + field::PlayCamera_target)
                                            + field::PlayerCamera_position)
                                            + field::Vec4_y,
                                    )) as f32)
                                    .abs()
                                    > 198.0f32
                                {
                                    adjustment = (((2.0f32 * length)
                                        - self.f32(
                                            (self.i32(camera + field::PlayCamera_target)
                                                + field::PlayerCamera_position)
                                                + field::Vec4_y,
                                        ))
                                        as f32)
                                        .abs();
                                    if adjustment < -length {
                                        adjustment = -length;
                                    }
                                    if adjustment > length {
                                        adjustment = length;
                                    }
                                    self.pitchCamera(
                                        eye,
                                        focus,
                                        ((3.1415927410125732f32 * (60.0f32 / 180.0f32))
                                            * adjustment)
                                            / length,
                                    );
                                }
                                break 'cases2;
                                choice2 = 4;
                                continue 'cases2;
                            }
                            4 | 21 => {
                                self.pitchCamera(
                                    eye,
                                    focus,
                                    self.f32(camera + field::PlayCamera_pitch),
                                );
                                break 'cases2;
                            }
                            5 | 6 | 7 => {
                                self.put_i8(
                                    camera + field::PlayCamera_clipDelay,
                                    (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                        (60 * 50) / 60
                                    } else {
                                        60
                                    }) as i8,
                                );
                                choice2 = 999;
                                continue 'cases2;
                            }
                            _ => {
                                self.put_f32(camera + field::PlayCamera_pitch, 0.0f32);
                                break 'cases2;
                            }
                        }
                        break;
                    }
                    if (self.u8(preset + field::CameraMode_turn) != 0)
                        && (self.u8((data::cameraModes
                            + (self.u16(camera + field::PlayCamera_previousStance) as i32) * 16)
                            + field::CameraMode_follow)
                            != 0)
                    {
                        self.approachCameraOffsets(
                            camera + field::PlayCamera_eyeOffset,
                            camera + field::PlayCamera_focusOffset,
                            eye,
                            focus,
                            self.f32(preset + field::CameraMode_turnRate),
                            0,
                        );
                    } else {
                        self.camera_update_copyPoint(camera + field::PlayCamera_focusOffset, focus);
                        self.camera_update_copyPoint(camera + field::PlayCamera_eyeOffset, eye);
                    }
                    self.camera_update_copyPoint(
                        focusOffset,
                        camera + field::PlayCamera_focusOffset,
                    );
                    self.camera_update_copyPoint(eyeOffset, camera + field::PlayCamera_eyeOffset);
                    match stance as i32 {
                        0 | 1 | 2 | 3 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 22 => {
                            if !((self.u32(data::controlMask)
                                & ((1 as i32).wrapping_shl(
                                    (self.i16(
                                        self.i32(
                                            self.i32(camera + field::PlayCamera_target)
                                                + field::PlayerCamera_owner,
                                        ) + field::Actor_slot,
                                    ) as i32) as u32,
                                ) as u32))
                                != 0)
                            {
                                distance = self.f32(data::cameraTilt + 16);
                                if (distance + self.f32(camera + field::PlayCamera_pitch)) > limit {
                                    distance = limit - self.f32(camera + field::PlayCamera_pitch);
                                }
                                if (distance + self.f32(camera + field::PlayCamera_pitch)) < -limit
                                {
                                    distance = -limit - self.f32(camera + field::PlayCamera_pitch);
                                }
                                self.getCameraAngles(angles, eyeOffset, focusOffset);
                                self.put_f32(delta + field::Vec4_x, 0.0f32);
                                self.put_f32(delta + field::Vec4_y, 0.0f32);
                                self.put_f32(
                                    delta + field::Vec4_z,
                                    self.squareRoot(
                                        self.distanceSquaredXYZ(eyeOffset, focusOffset),
                                    ),
                                );
                                self.put_f32(delta + field::Vec4_w, 1.0f32);
                                self.rotateMatrixX(
                                    rotation,
                                    data::identityMatrix,
                                    self.wrapAngle(self.f32(angles + field::Vec4_x) + distance),
                                );
                                self.rotateMatrixY(
                                    rotation,
                                    rotation,
                                    self.f32(angles + field::Vec4_y),
                                );
                                self.loadTransform(rotation);
                                self.transformInPlace(delta);
                                self.sumPoints(eyeOffset, focusOffset, delta);
                            }
                        }
                        _ => {}
                    }
                    if ((self.u16(
                        self.i32(camera + field::PlayCamera_target) + field::PlayerCamera_stance,
                    ) as i32)
                        & 0x8000)
                        != 0
                    {
                        self.put_f32(
                            camera + field::PlayCamera_yaw,
                            self.f32(
                                (self.i32(camera + field::PlayCamera_target)
                                    + field::PlayerCamera_rotation)
                                    + field::Vec4_y,
                            ),
                        );
                    } else {
                        adjustment = 0.0f32;
                        let mut choice4 = stance as i32;
                        'cases4: loop {
                            match choice4 {
                                6 | 7 | 1 | 2 => {
                                    distance = self.wrapAngle(
                                        self.f32(
                                            (self.i32(camera + field::PlayCamera_target)
                                                + field::PlayerCamera_rotation)
                                                + field::Vec4_y,
                                        ) - self.f32(camera + field::PlayCamera_yaw),
                                    );
                                    if (distance < 1.5707963705062866f32)
                                        && (distance > -1.5707963705062866f32)
                                    {
                                        adjustment = distance
                                            * (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                                60.0f32 * (0.029999999329447746f32 / 50.0f32)
                                            } else {
                                                0.029999999329447746f32
                                            });
                                    } else if (distance
                                        < (3.1415927410125732f32 * (175.0f32 / 180.0f32)))
                                        && (distance
                                            > (3.1415927410125732f32 * (-175.0f32 / 180.0f32)))
                                    {
                                        adjustment = ((if distance < 0.0f32 {
                                            3.1415927410125732f32 * (-175.0f32 / 180.0f32)
                                        } else {
                                            3.1415927410125732f32 * (175.0f32 / 180.0f32)
                                        }) - distance)
                                            * (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                                60.0f32 * (0.019999999552965164f32 / 50.0f32)
                                            } else {
                                                0.019999999552965164f32
                                            });
                                    }
                                    choice4 = 0;
                                    continue 'cases4;
                                }
                                0 => {
                                    if !((self.u32(data::controlMask)
                                        & ((1 as i32).wrapping_shl(
                                            (self.i16(
                                                self.i32(
                                                    self.i32(camera + field::PlayCamera_target)
                                                        + field::PlayerCamera_owner,
                                                ) + field::Actor_slot,
                                            ) as i32)
                                                as u32,
                                        ) as u32))
                                        != 0)
                                    {
                                        rate = data::cameraTurnRates + 32;
                                        frames = (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                            (self.i32(rate + field::CameraRate_frames) * 50) / 60
                                        } else {
                                            self.i32(rate + field::CameraRate_frames)
                                        }) as i8;
                                        if ({
                                            let place = camera + field::PlayCamera_turnFrames;
                                            let prior_value = self.i8(place);
                                            let changed =
                                                self.put_i8(place, prior_value.wrapping_add(1));
                                            changed
                                        } as i32)
                                            > (frames as i32)
                                        {
                                            self.put_i8(
                                                camera + field::PlayCamera_turnFrames,
                                                frames,
                                            );
                                        }
                                        if frames != 0 {
                                            adjustment = ((self
                                                .i8(camera + field::PlayCamera_turnFrames)
                                                as i32)
                                                as f32)
                                                * -(if (self.u32(data::gameFlags) & 0x8000000) != 0
                                                {
                                                    60.0f32
                                                        * (self.f32(rate + field::CameraRate_step)
                                                            / 50.0f32)
                                                } else {
                                                    self.f32(rate + field::CameraRate_step)
                                                });
                                        }
                                    }
                                    break 'cases4;
                                }
                                3 | 5 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 22 | 23 => {
                                    adjustment = (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                        60.0f32 * (0.20000000298023224f32 / 50.0f32)
                                    } else {
                                        0.20000000298023224f32
                                    }) * self.wrapAngle(
                                        self.f32(
                                            (self.i32(camera + field::PlayCamera_target)
                                                + field::PlayerCamera_rotation)
                                                + field::Vec4_y,
                                        ) - self.f32(camera + field::PlayCamera_yaw),
                                    );
                                    break 'cases4;
                                }
                                _ => {}
                            }
                            break;
                        }
                        self.put_f32(
                            camera + field::PlayCamera_yaw,
                            self.wrapAngle(self.f32(camera + field::PlayCamera_yaw) + adjustment),
                        );
                    }
                    self.positionPlayCamera(
                        eye,
                        focus,
                        eyeOffset,
                        focusOffset,
                        self.i32(camera + field::PlayCamera_target) + field::PlayerCamera_position,
                        self.f32(camera + field::PlayCamera_yaw),
                    );
                    src =
                        self.i32(camera + field::PlayCamera_target) + field::PlayerCamera_position;
                    self.sumPoints(center, src, height);
                    distance = self.squareRoot(self.distanceSquaredXYZ(eye, center));
                    clipped = 0;
                    length = 25.0f32 + distance;
                    self.pointDifference(delta, focus, eye);
                    self.normalizeInPlace(delta);
                    self.projectPoint(focus, eye, delta, length);
                    if self.clipCameraRay(focus, eye, contact) != 0 {
                        self.camera_update_copyPoint(eye, contact);
                        clipped = 1;
                    }
                    length = self.squareRoot(self.distanceSquaredXYZ(focus, eye));
                    if length < 70.0f32 {
                        length = 0.0f32;
                    } else if length > 400.0f32 {
                        length = 60.0f32;
                    } else {
                        length = (60.0f32 / 330.0f32) * (length - 70.0f32)
                    }
                    if self.f32(camera + field::PlayCamera_clearance) < length {
                        length = self.f32(camera + field::PlayCamera_clearance)
                            + ((length - self.f32(camera + field::PlayCamera_clearance))
                                * (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                    60.0f32 * (0.10000000149011612f32 / 50.0f32)
                                } else {
                                    0.10000000149011612f32
                                }));
                    }
                    self.put_f32(camera + field::PlayCamera_clearance, length);
                    if (length > 0.0f32)
                        && (self.pushOutOfTerrain(
                            eye,
                            self.f32(camera + field::PlayCamera_clearance),
                            contact,
                        ) != 0)
                    {
                        self.camera_update_copyPoint(eye, contact);
                        clipped = 1;
                    }
                    if clipped != 0 {
                        match stance as i32 {
                            8 | 21 | 24 | 10 | 13 | 14 | 15 | 16 => {}
                            _ => {
                                self.getCameraAngles(angles, eye, focus);
                                length = self.squareRoot(self.distanceSquaredXYZ(eye, center));
                                if length > distance {
                                    length = distance;
                                }
                                fraction = length / distance;
                                self.pointDifference(delta, eyeOffset, focusOffset);
                                self.normalizeInPlace(delta);
                                self.projectPoint(probe, focusOffset, delta, length);
                                offset = (data::cameraOffsets
                                    + (self.i16(
                                        self.i32(camera + field::PlayCamera_target)
                                            + field::PlayerCamera_preset,
                                    ) as i32)
                                        * 1184)
                                    + 672;
                                self.presetOffsets(eye, focus, height, offset);
                                self.pitchCamera(eye, focus, pitch);
                                self.pointDifference(delta, eye, focus);
                                self.normalizeInPlace(delta);
                                self.projectPoint(eye, focus, delta, length);
                                self.pointDifference(delta, focusOffset, focus);
                                length = self.squareRoot(self.lengthSquaredXYZ(delta));
                                self.normalizeInPlace(delta);
                                self.projectPoint(focusOffset, focus, delta, length * fraction);
                                self.pointDifference(delta, probe, eye);
                                length = self.squareRoot(self.lengthSquaredXYZ(delta));
                                self.normalizeInPlace(delta);
                                self.projectPoint(eyeOffset, eye, delta, length * fraction);
                                self.positionPlayCamera(
                                    eye,
                                    focus,
                                    eyeOffset,
                                    focusOffset,
                                    self.i32(camera + field::PlayCamera_target)
                                        + field::PlayerCamera_position,
                                    self.f32(angles + field::Vec4_y),
                                );
                                length =
                                    25.0f32 + self.squareRoot(self.distanceSquaredXYZ(center, eye));
                                self.pointDifference(delta, focus, eye);
                                self.normalizeInPlace(delta);
                                self.projectPoint(focus, eye, delta, length);
                            }
                        }
                    }
                    ground2 = self.terrainHeight(eye, surface, 0x20000, 0) - 15.0f32;
                    index = self.u8(surface) as i32;
                    if (self.terrainType(index as u8) as i32) >= 13 {
                        ground2 = ground2 - 50.0f32;
                    }
                    if (self.f32(eye + field::Vec4_y) > ground2)
                        && ((self.f32(center + field::Vec4_y) - ground2) < 150.0f32)
                    {
                        self.put_f32(eye + field::Vec4_y, ground2);
                    }
                    self.put_i16(hit + field::TerrainHit_count, 0);
                    self.pointDifference(delta, eye, focus);
                    if (self.traceTerrain(focus, delta, hit, 0xfffffff, 8272, 0) != 0)
                        && (self.i16(hit + field::TerrainHit_count) != 0)
                    {
                        self.getFaceNormal(normal, hit + field::TerrainHit_face);
                        if self.f32(normal + field::Vec4_y) > 0.699999988079071f32 {
                            self.camera_update_copyPoint(contact, hit + field::TerrainHit_point);
                            length = self.squareRoot(self.distanceSquaredXYZ(contact, focus));
                            self.normalizeInPlace(delta);
                            self.projectPoint(contact, focus, delta, length);
                            self.projectPoint(eye, contact, normal, 20.0f32);
                        }
                    }
                    self.camera_update_copyPoint(probe, camera + field::PlayCamera_lookAt);
                    self.camera_update_copyPoint(origin, camera + field::PlayCamera_eye);
                    self.approachCameraOffsets(
                        origin,
                        probe,
                        eye,
                        focus,
                        self.f32(preset + field::CameraMode_followRate),
                        self.u8(camera + field::PlayCamera_reset),
                    );
                    clipped = 0;
                    if self.i8(camera + field::PlayCamera_clipDelay) != 0 {
                        self.put_i8(
                            camera + field::PlayCamera_clipDelay,
                            self.i8(camera + field::PlayCamera_clipDelay)
                                .wrapping_sub(1),
                        );
                        self.put_i8(camera + field::PlayCamera_clipGrace, 4);
                    } else {
                        'cases6: {
                            match {
                                clipped = self.clipCameraRay(probe, origin, contact);
                                clipped
                            } {
                                0 => {
                                    self.put_i8(camera + field::PlayCamera_clipGrace, 4);
                                }
                                1 => {
                                    if (stance as i32) == 2 {
                                        if self.i8(camera + field::PlayCamera_clipGrace) != 0 {
                                            self.put_i8(
                                                camera + field::PlayCamera_clipGrace,
                                                self.i8(camera + field::PlayCamera_clipGrace)
                                                    .wrapping_sub(1),
                                            );
                                            clipped = 0;
                                            break 'cases6;
                                        }
                                    } else {
                                        self.put_i8(camera + field::PlayCamera_clipGrace, 4);
                                    }
                                    self.camera_update_copyPoint(
                                        view + field::ActorView_lookAt,
                                        probe,
                                    );
                                    self.camera_update_copyPoint(
                                        view + field::ActorView_eye,
                                        contact,
                                    );
                                }
                                2 => {
                                    length =
                                        self.squareRoot(self.distanceSquaredXYZ(origin, probe));
                                    self.pointDifference(delta, contact, probe);
                                    distance = self.squareRoot(self.lengthSquaredXYZ(delta));
                                    length = length
                                        - ((length - distance)
                                            * (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                                60.0f32 * (0.03999999910593033f32 / 50.0f32)
                                            } else {
                                                0.03999999910593033f32
                                            }));
                                    self.normalizeInPlace(delta);
                                    self.projectPoint(origin, probe, delta, length);
                                    self.put_i8(camera + field::PlayCamera_clipGrace, 4);
                                }
                                _ => {}
                            }
                        }
                    }
                    self.camera_update_copyPoint(camera + field::PlayCamera_lookAt, probe);
                    self.camera_update_copyPoint(camera + field::PlayCamera_eye, origin);
                    self.put_f32(
                        self.i32(camera + field::PlayCamera_target) + field::PlayerCamera_distance,
                        self.squareRoot(self.distanceSquaredXYZ(
                            camera + field::PlayCamera_lookAt,
                            camera + field::PlayCamera_eye,
                        )),
                    );
                    if clipped != 1 {
                        self.camera_update_copyPoint(view + field::ActorView_lookAt, probe);
                        self.camera_update_copyPoint(view + field::ActorView_eye, origin);
                    }
                    if ((self.u16(
                        self.i32(camera + field::PlayCamera_target) + field::PlayerCamera_stance,
                    ) as i32)
                        & 0x4000)
                        != 0
                    {
                        self.getCameraAngles(
                            angles,
                            camera + field::PlayCamera_eye,
                            camera + field::PlayCamera_lookAt,
                        );
                        adjustment = self.wrapAngle(
                            self.f32(camera + field::PlayCamera_yaw)
                                - self.f32(angles + field::Vec4_y),
                        );
                        pitch = (3.1415927410125732f32 * (10.800000190734863f32 / 180.0f32))
                            - ((0.6000000238418579f32 * self.f32(camera + field::PlayCamera_pitch))
                                as f32)
                                .abs();
                        if pitch < 0.0f32 {
                            pitch = 0.0f32;
                        }
                        self.put_f32(
                            (camera + field::PlayCamera_aim) + field::Vec4_x,
                            if (adjustment > (3.1415927410125732f32 * (-70.0f32 / 180.0f32)))
                                && (adjustment < (3.1415927410125732f32 * (70.0f32 / 180.0f32)))
                            {
                                self.wrapAngle(self.f32(angles + field::Vec4_x) - pitch)
                            } else {
                                0.0f32
                            },
                        );
                    }
                    break 'cases1;
                }
                1000 => {
                    self.put_f32(
                        camera + field::PlayCamera_yaw,
                        self.f32(
                            (self.i32(camera + field::PlayCamera_target)
                                + field::PlayerCamera_rotation)
                                + field::Vec4_y,
                        ),
                    );
                    self.put_f32(camera + field::PlayCamera_aimHeight, 0.0f32);
                    self.put_f32((camera + field::PlayCamera_aim) + field::Vec4_y, 0.0f32);
                    let mut choice7 = stance as i32;
                    'cases7: loop {
                        match choice7 {
                            39 => {
                                if !(((self.u16(
                                    self.i32(camera + field::PlayCamera_target)
                                        + field::PlayerCamera_stance,
                                ) as i32)
                                    & 0x4000)
                                    != 0)
                                {
                                    self.put_f32(
                                        (camera + field::PlayCamera_aim) + field::Vec4_x,
                                        3.1415927410125732f32 * (-16.0f32 / 180.0f32),
                                    );
                                }
                                break 'cases7;
                            }
                            26 => {
                                break 'cases7;
                            }
                            27 | 40 | 41 => {
                                self.getCameraAngles(
                                    angles,
                                    camera + field::PlayCamera_eye,
                                    camera + field::PlayCamera_lookAt,
                                );
                                adjustment = self.wrapAngle(
                                    self.f32(camera + field::PlayCamera_yaw)
                                        - self.f32(angles + field::Vec4_y),
                                );
                                self.put_f32(
                                    (camera + field::PlayCamera_aim) + field::Vec4_x,
                                    if (adjustment
                                        > (3.1415927410125732f32 * (-70.0f32 / 180.0f32)))
                                        && (adjustment
                                            < (3.1415927410125732f32 * (70.0f32 / 180.0f32)))
                                    {
                                        self.f32(angles + field::Vec4_x)
                                    } else {
                                        0.0f32
                                    },
                                );
                                break 'cases7;
                                choice7 = 999;
                                continue 'cases7;
                            }
                            _ => {
                                self.put_f32(
                                    (camera + field::PlayCamera_aim) + field::Vec4_x,
                                    0.0f32,
                                );
                                break 'cases7;
                            }
                        }
                        break;
                    }
                    self.put_i8(
                        camera + field::PlayCamera_aimYawFrames,
                        self.put_i8(
                            camera + field::PlayCamera_aimPitchFrames,
                            self.put_i8(
                                camera + field::PlayCamera_turnFrames,
                                self.put_i8(camera + field::PlayCamera_zoomFrames, 0),
                            ),
                        ),
                    );
                    self.put_f32(view + field::ActorView_distance, 450.0f32);
                    self.put_i16(
                        camera + field::PlayCamera_mode,
                        self.i16(camera + field::PlayCamera_mode).wrapping_add(1),
                    );
                    choice1 = 1001;
                    continue 'cases1;
                }
                1001 => {
                    adjustment = 1.0f32;
                    if !((self.u32(data::controlMask)
                        & ((1 as i32).wrapping_shl(
                            (self.i16(
                                self.i32(
                                    self.i32(camera + field::PlayCamera_target)
                                        + field::PlayerCamera_owner,
                                ) + field::Actor_slot,
                            ) as i32) as u32,
                        ) as u32))
                        != 0)
                    {
                        if (self.u32(
                            self.i32(
                                self.i32(camera + field::PlayCamera_target)
                                    + field::PlayerCamera_owner,
                            ) + field::Actor_abilities,
                        ) & 256)
                            != 0
                        {
                            if self.i32(
                                (self.i32(
                                    self.i32(camera + field::PlayCamera_target)
                                        + field::PlayerCamera_owner,
                                ) + field::Actor_bindings)
                                    + field::PlayerBindings_useDpad,
                            ) != 0
                            {
                                rate = data::aimZoomRates
                                    + (self.i8((self.i32(camera + field::PlayCamera_controller)
                                        + field::Controller_axis)
                                        + 1) as i32)
                                        * 8;
                            } else if (self.u32(
                                self.i32(camera + field::PlayCamera_controller)
                                    + field::Controller_held,
                            ) & 16)
                                != 0
                            {
                                rate = data::aimZoomRates;
                            } else if (self.u32(
                                self.i32(camera + field::PlayCamera_controller)
                                    + field::Controller_held,
                            ) & 64)
                                != 0
                            {
                                rate = data::aimZoomRates + 64;
                            } else {
                                rate = data::aimZoomRates + 32
                            }
                            frames = (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                (self.i32(rate + field::CameraRate_frames) * 50) / 60
                            } else {
                                self.i32(rate + field::CameraRate_frames)
                            }) as i8;
                            if ({
                                let place = camera + field::PlayCamera_zoomFrames;
                                let prior_value = self.i8(place);
                                let changed = self.put_i8(place, prior_value.wrapping_add(1));
                                changed
                            } as i32)
                                > (frames as i32)
                            {
                                self.put_i8(camera + field::PlayCamera_zoomFrames, frames);
                            }
                            {
                                let place = view + field::ActorView_distance;
                                self.put_f32(
                                    place,
                                    self.f32(place)
                                        + (((self.i8(camera + field::PlayCamera_zoomFrames) as i32)
                                            as f32)
                                            * (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                                60.0f32
                                                    * (self.f32(rate + field::CameraRate_step)
                                                        / 50.0f32)
                                            } else {
                                                self.f32(rate + field::CameraRate_step)
                                            })),
                                );
                            };
                            if self.f32(view + field::ActorView_distance) < 450.0f32 {
                                self.put_f32(view + field::ActorView_distance, 450.0f32);
                            } else if self.f32(view + field::ActorView_distance) > 3000.0f32 {
                                self.put_f32(view + field::ActorView_distance, 3000.0f32);
                            }
                            adjustment = adjustment
                                - ((0.800000011920929f32 / 2550.0f32)
                                    * (self.f32(view + field::ActorView_distance) - 450.0f32));
                        }
                        if self.i32(
                            (self.i32(
                                self.i32(camera + field::PlayCamera_target)
                                    + field::PlayerCamera_owner,
                            ) + field::Actor_bindings)
                                + field::PlayerBindings_useDpad,
                        ) != 0
                        {
                            if (self.u32(
                                self.i32(camera + field::PlayCamera_controller)
                                    + field::Controller_held,
                            ) & 128)
                                != 0
                            {
                                rate = data::aimYawRates;
                            } else if (self.u32(
                                self.i32(camera + field::PlayCamera_controller)
                                    + field::Controller_held,
                            ) & 32)
                                != 0
                            {
                                rate = data::aimYawRates + 64;
                            } else {
                                rate = data::aimYawRates + 32
                            }
                        } else {
                            rate = data::aimYawRates
                                + (self.i8((self.i32(camera + field::PlayCamera_controller)
                                    + field::Controller_axis)
                                    + 0) as i32)
                                    * 8
                        }
                        frames = (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            (self.i32(rate + field::CameraRate_frames) * 50) / 60
                        } else {
                            self.i32(rate + field::CameraRate_frames)
                        }) as i8;
                        if ({
                            let place = camera + field::PlayCamera_aimYawFrames;
                            let prior_value = self.i8(place);
                            let changed = self.put_i8(place, prior_value.wrapping_add(1));
                            changed
                        } as i32)
                            > (frames as i32)
                        {
                            self.put_i8(camera + field::PlayCamera_aimYawFrames, frames);
                        }
                        {
                            let place = (camera + field::PlayCamera_aim) + field::Vec4_y;
                            self.put_f32(
                                place,
                                self.f32(place)
                                    + (((self.i8(camera + field::PlayCamera_aimYawFrames) as i32)
                                        as f32)
                                        * (adjustment
                                            * (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                                60.0f32
                                                    * (self.f32(rate + field::CameraRate_step)
                                                        / 50.0f32)
                                            } else {
                                                self.f32(rate + field::CameraRate_step)
                                            }))),
                            );
                        };
                        limits = data::cameraLimits
                            + ((self.i8(preset + field::CameraMode_offset) as i32) - 23) * 16;
                        if self.f32((camera + field::PlayCamera_aim) + field::Vec4_y)
                            < self.f32(limits + field::CameraLimits_left)
                        {
                            self.put_f32(
                                (camera + field::PlayCamera_aim) + field::Vec4_y,
                                self.f32(limits + field::CameraLimits_left),
                            );
                        } else if self.f32((camera + field::PlayCamera_aim) + field::Vec4_y)
                            > self.f32(limits + field::CameraLimits_right)
                        {
                            self.put_f32(
                                (camera + field::PlayCamera_aim) + field::Vec4_y,
                                self.f32(limits + field::CameraLimits_right),
                            );
                        }
                        if self.i32(
                            (self.i32(
                                self.i32(camera + field::PlayCamera_target)
                                    + field::PlayerCamera_owner,
                            ) + field::Actor_bindings)
                                + field::PlayerBindings_useDpad,
                        ) != 0
                        {
                            if (self.u32(
                                self.i32(camera + field::PlayCamera_controller)
                                    + field::Controller_held,
                            ) & 16)
                                != 0
                            {
                                rate = data::aimPitchRates;
                            } else if (self.u32(
                                self.i32(camera + field::PlayCamera_controller)
                                    + field::Controller_held,
                            ) & 64)
                                != 0
                            {
                                rate = data::aimPitchRates + 64;
                            } else {
                                rate = data::aimPitchRates + 32
                            }
                        } else {
                            rate = data::aimPitchRates
                                + (self.i8((self.i32(camera + field::PlayCamera_controller)
                                    + field::Controller_axis)
                                    + 1) as i32)
                                    * 8
                        }
                        frames = (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            (self.i32(rate + field::CameraRate_frames) * 50) / 60
                        } else {
                            self.i32(rate + field::CameraRate_frames)
                        }) as i8;
                        if ({
                            let place = camera + field::PlayCamera_aimPitchFrames;
                            let prior_value = self.i8(place);
                            let changed = self.put_i8(place, prior_value.wrapping_add(1));
                            changed
                        } as i32)
                            > (frames as i32)
                        {
                            self.put_i8(camera + field::PlayCamera_aimPitchFrames, frames);
                        }
                        {
                            let place = (camera + field::PlayCamera_aim) + field::Vec4_x;
                            self.put_f32(
                                place,
                                self.f32(place)
                                    + (((self.i8(camera + field::PlayCamera_aimPitchFrames) as i32)
                                        as f32)
                                        * (adjustment
                                            * (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                                60.0f32
                                                    * (self.f32(rate + field::CameraRate_step)
                                                        / 50.0f32)
                                            } else {
                                                self.f32(rate + field::CameraRate_step)
                                            }))),
                            );
                        };
                        if self.f32((camera + field::PlayCamera_aim) + field::Vec4_x)
                            < self.f32(limits + field::CameraLimits_up)
                        {
                            self.put_f32(
                                (camera + field::PlayCamera_aim) + field::Vec4_x,
                                self.f32(limits + field::CameraLimits_up),
                            );
                        } else if self.f32((camera + field::PlayCamera_aim) + field::Vec4_x)
                            > self.f32(limits + field::CameraLimits_down)
                        {
                            self.put_f32(
                                (camera + field::PlayCamera_aim) + field::Vec4_x,
                                self.f32(limits + field::CameraLimits_down),
                            );
                        }
                    }
                    offset = (data::cameraOffsets
                        + (self.i16(
                            self.i32(camera + field::PlayCamera_target)
                                + field::PlayerCamera_preset,
                        ) as i32)
                            * 1184)
                        + (self.i8(preset + field::CameraMode_offset) as i32) * 32;
                    self.camera_update_copyPoint(focusOffset, offset + field::CameraOffset_focus);
                    self.camera_update_copyPoint(eyeOffset, offset + field::CameraOffset_eye);
                    if ((stance as i32) == 36)
                        && (((self.u16(
                            self.i32(camera + field::PlayCamera_target)
                                + field::PlayerCamera_stance,
                        ) as i32)
                            & 8192)
                            != 0)
                    {
                        self.driftCamera(eyeOffset, focusOffset, camera);
                    }
                    self.sumPoints(camera + field::PlayCamera_focusOffset, height, focusOffset);
                    self.sumPoints(camera + field::PlayCamera_eyeOffset, height, eyeOffset);
                    self.getCameraAngles(angles, eyeOffset, focusOffset);
                    self.put_f32(delta + field::Vec4_x, 0.0f32);
                    self.put_f32(delta + field::Vec4_y, 0.0f32);
                    self.put_f32(
                        delta + field::Vec4_z,
                        self.squareRoot(self.distanceSquaredXYZ(eyeOffset, focusOffset)),
                    );
                    self.put_f32(delta + field::Vec4_w, 1.0f32);
                    self.rotateMatrixX(
                        rotation,
                        data::identityMatrix,
                        self.wrapAngle(
                            self.f32(angles + field::Vec4_x)
                                + self.f32((camera + field::PlayCamera_aim) + field::Vec4_x),
                        ),
                    );
                    self.rotateMatrixY(
                        rotation,
                        rotation,
                        self.wrapAngle(
                            self.f32((camera + field::PlayCamera_aim) + field::Vec4_y)
                                + (self.f32(angles + field::Vec4_y)
                                    + self.f32(camera + field::PlayCamera_yaw)),
                        ),
                    );
                    self.loadTransform(rotation);
                    self.transformInPlace(delta);
                    self.rotateMatrixY(
                        rotation,
                        data::identityMatrix,
                        self.f32(camera + field::PlayCamera_yaw),
                    );
                    self.put_f32(
                        camera + field::PlayCamera_aimHeight,
                        if self.f32((camera + field::PlayCamera_aim) + field::Vec4_x) < 0.0f32 {
                            70.0f32 * self.f32((camera + field::PlayCamera_aim) + field::Vec4_x)
                        } else {
                            0.0f32
                        },
                    );
                    clipped = 1;
                    let mut choice8 = stance as i32;
                    'cases8: loop {
                        match choice8 {
                            36 => {
                                clipped = 0;
                                choice8 = 37;
                                continue 'cases8;
                            }
                            37 | 38 => {
                                self.put_f32(camera + field::PlayCamera_aimHeight, 0.0f32);
                                choice8 = 29;
                                continue 'cases8;
                            }
                            29 | 30 | 31 | 32 | 33 | 34 | 35 => {
                                self.camera_update_copyPoint(
                                    probe,
                                    camera + field::PlayCamera_eyeOffset,
                                );
                                {
                                    let place = probe + field::Vec4_y;
                                    self.put_f32(
                                        place,
                                        self.f32(place)
                                            + self.f32(camera + field::PlayCamera_aimHeight),
                                    );
                                };
                                self.loadTransform(rotation);
                                self.transformVector(eye, probe);
                                base2 = self.i32(camera + field::PlayCamera_target)
                                    + field::PlayerCamera_position;
                                point = eye;
                                self.addXYZ(point, point, base2);
                                self.pointDifference(focus, eye, delta);
                                if clipped != 0 {
                                    src = self.i32(camera + field::PlayCamera_target)
                                        + field::PlayerCamera_position;
                                    self.sumPoints(center, src, height);
                                    self.pointDifference(delta, center, eye);
                                    if self.clipCameraRay(center, eye, contact) != 0 {
                                        self.pointDifference(normal, eye, contact);
                                        self.camera_update_copyPoint(eye, contact);
                                        dst = focus;
                                        self.subtractPosition(dst, normal);
                                    }
                                    self.normalizeInPlace(delta);
                                    self.scaleDirection(delta, 15.0f32);
                                    dst = eye;
                                    self.sumPoints(dst, dst, delta);
                                    dst = focus;
                                    self.sumPoints(dst, dst, delta);
                                }
                                self.approachCameraOffsets(
                                    camera + field::PlayCamera_eye,
                                    camera + field::PlayCamera_lookAt,
                                    eye,
                                    focus,
                                    self.f32(preset + field::CameraMode_followRate),
                                    self.u8(camera + field::PlayCamera_reset),
                                );
                                self.camera_update_copyPoint(
                                    view + field::ActorView_lookAt,
                                    camera + field::PlayCamera_lookAt,
                                );
                                self.camera_update_copyPoint(
                                    view + field::ActorView_eye,
                                    camera + field::PlayCamera_eye,
                                );
                                break 'cases8;
                            }
                            _ => {
                                self.camera_update_copyPoint(
                                    probe,
                                    camera + field::PlayCamera_focusOffset,
                                );
                                {
                                    let place = probe + field::Vec4_y;
                                    self.put_f32(
                                        place,
                                        self.f32(place)
                                            + self.f32(camera + field::PlayCamera_aimHeight),
                                    );
                                };
                                self.loadTransform(rotation);
                                self.transformVector(focus, probe);
                                base3 = self.i32(camera + field::PlayCamera_target)
                                    + field::PlayerCamera_position;
                                point2 = focus;
                                self.addXYZ(point2, point2, base3);
                                self.sumPoints(eye, focus, delta);
                                self.approachCameraOffsets(
                                    camera + field::PlayCamera_eye,
                                    camera + field::PlayCamera_lookAt,
                                    eye,
                                    focus,
                                    self.f32(preset + field::CameraMode_followRate),
                                    self.u8(camera + field::PlayCamera_reset),
                                );
                                src = self.i32(camera + field::PlayCamera_target)
                                    + field::PlayerCamera_position;
                                self.sumPoints(center, src, height);
                                length = self.squareRoot(
                                    self.distanceSquaredXYZ(center, camera + field::PlayCamera_eye),
                                );
                                if length > 20.0f32 {
                                    length = length - 20.0f32;
                                    self.pointDifference(
                                        delta,
                                        camera + field::PlayCamera_lookAt,
                                        camera + field::PlayCamera_eye,
                                    );
                                    self.normalizeInPlace(delta);
                                    self.projectPoint(
                                        normal,
                                        camera + field::PlayCamera_eye,
                                        delta,
                                        length,
                                    );
                                    if self.clipCameraRay(
                                        normal,
                                        camera + field::PlayCamera_eye,
                                        contact,
                                    ) != 0
                                    {
                                        self.camera_update_copyPoint(
                                            camera + field::PlayCamera_eye,
                                            contact,
                                        );
                                    }
                                }
                                self.camera_update_copyPoint(
                                    view + field::ActorView_lookAt,
                                    camera + field::PlayCamera_lookAt,
                                );
                                self.camera_update_copyPoint(
                                    view + field::ActorView_eye,
                                    camera + field::PlayCamera_eye,
                                );
                                break 'cases8;
                            }
                        }
                        break;
                    }
                    self.put_f32(
                        self.i32(camera + field::PlayCamera_target) + field::PlayerCamera_distance,
                        self.squareRoot(self.distanceSquaredXYZ(
                            camera + field::PlayCamera_lookAt,
                            camera + field::PlayCamera_eye,
                        )),
                    );
                    match stance as i32 {
                        30 | 31 | 32 | 33 | 34 | 35 => {
                            self.put_i8(
                                camera + field::PlayCamera_clipDelay,
                                (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                    (20 * 50) / 60
                                } else {
                                    20
                                }) as i8,
                            );
                        }
                        _ => {}
                    }
                    break 'cases1;
                    choice1 = 2000;
                    continue 'cases1;
                }
                2000 => {
                    if (self.u16(camera + field::PlayCamera_previousStance) as i32) != 37 {
                        self.put_i8(
                            camera + field::PlayCamera_driftDelay,
                            (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                (60 * 50) / 60
                            } else {
                                60
                            }) as i8,
                        );
                        self.put_f32(camera + field::PlayCamera_drift, 0.0f32);
                        self.put_i8(camera + field::PlayCamera_driftDirection, 0);
                    }
                    self.put_f32(view + field::ActorView_distance, 450.0f32);
                    self.put_i16(
                        camera + field::PlayCamera_mode,
                        self.i16(camera + field::PlayCamera_mode).wrapping_add(1),
                    );
                    choice1 = 2001;
                    continue 'cases1;
                }
                2001 => {
                    self.put_f32(
                        camera + field::PlayCamera_yaw,
                        self.f32(
                            (self.i32(camera + field::PlayCamera_target)
                                + field::PlayerCamera_rotation)
                                + field::Vec4_y,
                        ),
                    );
                    offset = (data::cameraOffsets
                        + (self.i16(
                            self.i32(camera + field::PlayCamera_target)
                                + field::PlayerCamera_preset,
                        ) as i32)
                            * 1184)
                        + (self.i8(preset + field::CameraMode_offset) as i32) * 32;
                    if self.i8(camera + field::PlayCamera_driftDelay) != 0 {
                        self.put_i8(
                            camera + field::PlayCamera_driftDelay,
                            self.i8(camera + field::PlayCamera_driftDelay)
                                .wrapping_sub(1),
                        );
                        self.presetOffsets(eye, focus, height, offset);
                        self.approachCameraOffsets(
                            camera + field::PlayCamera_eyeOffset,
                            camera + field::PlayCamera_focusOffset,
                            eye,
                            focus,
                            self.f32(preset + field::CameraMode_turnRate),
                            0,
                        );
                        self.camera_update_copyPoint(
                            focusOffset,
                            camera + field::PlayCamera_focusOffset,
                        );
                        self.camera_update_copyPoint(
                            eyeOffset,
                            camera + field::PlayCamera_eyeOffset,
                        );
                    } else {
                        self.presetOffsets(eyeOffset, focusOffset, height, offset);
                        if ((self.f32(
                            (self.i32(camera + field::PlayCamera_target)
                                + field::PlayerCamera_position)
                                + field::Vec4_x,
                        ) != self.f32((camera + field::PlayCamera_anchor) + field::Vec4_x))
                            || (self.f32(
                                (self.i32(camera + field::PlayCamera_target)
                                    + field::PlayerCamera_position)
                                    + field::Vec4_z,
                            ) != self.f32((camera + field::PlayCamera_anchor) + field::Vec4_z)))
                            || (self.f32(
                                (self.i32(camera + field::PlayCamera_target)
                                    + field::PlayerCamera_rotation)
                                    + field::Vec4_y,
                            ) != self.f32(camera + field::PlayCamera_heading))
                        {
                            if self.i8(camera + field::PlayCamera_driftDirection) != 0 {
                                if {
                                    let place = camera + field::PlayCamera_drift;
                                    let changed = self.put_f32(
                                        place,
                                        self.f32(place)
                                            + (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                                60.0f32 * (0.30000001192092896f32 / 50.0f32)
                                            } else {
                                                0.30000001192092896f32
                                            }),
                                    );
                                    changed
                                } > 6.0f32
                                {
                                    {
                                        let place = camera + field::PlayCamera_driftDirection;
                                        self.put_i8(place, ((self.i8(place) as i32) ^ 1) as i8);
                                    };
                                }
                            } else if {
                                let place = camera + field::PlayCamera_drift;
                                let changed = self.put_f32(
                                    place,
                                    self.f32(place)
                                        - (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                                            60.0f32 * (0.30000001192092896f32 / 50.0f32)
                                        } else {
                                            0.30000001192092896f32
                                        }),
                                );
                                changed
                            } < -6.0f32
                            {
                                {
                                    let place = camera + field::PlayCamera_driftDirection;
                                    self.put_i8(place, ((self.i8(place) as i32) ^ 1) as i8);
                                };
                            }
                            {
                                let place = focusOffset + field::Vec4_x;
                                self.put_f32(
                                    place,
                                    self.f32(place) + self.f32(camera + field::PlayCamera_drift),
                                );
                            };
                            {
                                let place = eyeOffset + field::Vec4_x;
                                self.put_f32(
                                    place,
                                    self.f32(place) + self.f32(camera + field::PlayCamera_drift),
                                );
                            };
                            length = self.f32(camera + field::PlayCamera_drift).abs();
                            {
                                let place = focusOffset + field::Vec4_y;
                                self.put_f32(place, self.f32(place) + length);
                            };
                            {
                                let place = eyeOffset + field::Vec4_y;
                                self.put_f32(place, self.f32(place) + length);
                            };
                        }
                        self.camera_update_copyPoint(
                            camera + field::PlayCamera_focusOffset,
                            focusOffset,
                        );
                        self.camera_update_copyPoint(
                            camera + field::PlayCamera_eyeOffset,
                            eyeOffset,
                        );
                        if !((self.u32(data::controlMask)
                            & ((1 as i32).wrapping_shl(
                                (self.i16(
                                    self.i32(
                                        self.i32(camera + field::PlayCamera_target)
                                            + field::PlayerCamera_owner,
                                    ) + field::Actor_slot,
                                ) as i32) as u32,
                            ) as u32))
                            != 0)
                        {
                            self.pitchCamera(
                                focusOffset,
                                eyeOffset,
                                self.f32(data::cameraTilt + 16),
                            );
                        }
                    }
                    self.positionPlayCamera(
                        eye,
                        focus,
                        eyeOffset,
                        focusOffset,
                        self.i32(camera + field::PlayCamera_target) + field::PlayerCamera_position,
                        self.f32(camera + field::PlayCamera_yaw),
                    );
                    self.approachCameraOffsets(
                        camera + field::PlayCamera_eye,
                        camera + field::PlayCamera_lookAt,
                        eye,
                        focus,
                        self.f32(preset + field::CameraMode_followRate),
                        self.u8(camera + field::PlayCamera_reset),
                    );
                    self.camera_update_copyPoint(
                        view + field::ActorView_lookAt,
                        camera + field::PlayCamera_lookAt,
                    );
                    self.camera_update_copyPoint(
                        view + field::ActorView_eye,
                        camera + field::PlayCamera_eye,
                    );
                    break 'cases1;
                }
                3000 => {
                    self.put_f32(camera + field::PlayCamera_drift, 0.0f32);
                    self.put_i8(
                        camera + field::PlayCamera_driftPeriod,
                        self.put_i8(camera + field::PlayCamera_driftTimer, 8),
                    );
                    self.put_i8(
                        camera + field::PlayCamera_driftDecay,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            (72 * 50) / 60
                        } else {
                            72
                        }) as i8,
                    );
                    self.put_f32(view + field::ActorView_distance, 450.0f32);
                    self.put_i16(
                        camera + field::PlayCamera_mode,
                        self.i16(camera + field::PlayCamera_mode).wrapping_add(1),
                    );
                    choice1 = 3001;
                    continue 'cases1;
                }
                3001 => {
                    self.put_f32(
                        camera + field::PlayCamera_yaw,
                        self.f32(
                            (self.i32(camera + field::PlayCamera_target)
                                + field::PlayerCamera_rotation)
                                + field::Vec4_y,
                        ),
                    );
                    offset = (data::cameraOffsets
                        + (self.i16(
                            self.i32(camera + field::PlayCamera_target)
                                + field::PlayerCamera_preset,
                        ) as i32)
                            * 1184)
                        + (self.i8(preset + field::CameraMode_offset) as i32) * 32;
                    self.presetOffsets(eye, focus, height, offset);
                    self.approachCameraOffsets(
                        camera + field::PlayCamera_eyeOffset,
                        camera + field::PlayCamera_focusOffset,
                        eye,
                        focus,
                        self.f32(preset + field::CameraMode_turnRate),
                        0,
                    );
                    self.positionPlayCamera(
                        eye,
                        focus,
                        camera + field::PlayCamera_eyeOffset,
                        camera + field::PlayCamera_focusOffset,
                        self.i32(camera + field::PlayCamera_target) + field::PlayerCamera_position,
                        self.f32(camera + field::PlayCamera_yaw),
                    );
                    self.approachCameraOffsets(
                        camera + field::PlayCamera_eye,
                        camera + field::PlayCamera_lookAt,
                        eye,
                        focus,
                        self.f32(preset + field::CameraMode_followRate),
                        self.u8(camera + field::PlayCamera_reset),
                    );
                    self.camera_update_copyPoint(
                        view + field::ActorView_lookAt,
                        camera + field::PlayCamera_lookAt,
                    );
                    self.camera_update_copyPoint(
                        view + field::ActorView_eye,
                        camera + field::PlayCamera_eye,
                    );
                    break 'cases1;
                }
                3100 => {
                    self.put_f32(
                        camera + field::PlayCamera_yaw,
                        self.f32(
                            (self.i32(camera + field::PlayCamera_target)
                                + field::PlayerCamera_rotation)
                                + field::Vec4_y,
                        ),
                    );
                    offset = (data::cameraOffsets
                        + (self.i16(
                            self.i32(camera + field::PlayCamera_target)
                                + field::PlayerCamera_preset,
                        ) as i32)
                            * 1184)
                        + (self.i8(preset + field::CameraMode_offset) as i32) * 32;
                    self.presetOffsets(eyeOffset, focusOffset, height, offset);
                    if ((self.u16(
                        self.i32(camera + field::PlayCamera_target) + field::PlayerCamera_stance,
                    ) as i32)
                        & 8192)
                        != 0
                    {
                        self.driftCamera(eyeOffset, focusOffset, camera);
                    }
                    self.camera_update_copyPoint(
                        camera + field::PlayCamera_focusOffset,
                        focusOffset,
                    );
                    self.camera_update_copyPoint(camera + field::PlayCamera_eyeOffset, eyeOffset);
                    if !((self.u32(data::controlMask)
                        & ((1 as i32).wrapping_shl(
                            (self.i16(
                                self.i32(
                                    self.i32(camera + field::PlayCamera_target)
                                        + field::PlayerCamera_owner,
                                ) + field::Actor_slot,
                            ) as i32) as u32,
                        ) as u32))
                        != 0)
                    {
                        self.pitchCamera(
                            focusOffset,
                            eyeOffset,
                            self.f32(data::cameraDiveTilt + 16),
                        );
                    }
                    self.positionPlayCamera(
                        eye,
                        focus,
                        eyeOffset,
                        focusOffset,
                        self.i32(camera + field::PlayCamera_target) + field::PlayerCamera_position,
                        self.f32(camera + field::PlayCamera_yaw),
                    );
                    self.approachCameraOffsets(
                        camera + field::PlayCamera_eye,
                        camera + field::PlayCamera_lookAt,
                        eye,
                        focus,
                        self.f32(preset + field::CameraMode_followRate),
                        self.u8(camera + field::PlayCamera_reset),
                    );
                    self.camera_update_copyPoint(
                        view + field::ActorView_lookAt,
                        camera + field::PlayCamera_lookAt,
                    );
                    self.camera_update_copyPoint(
                        view + field::ActorView_eye,
                        camera + field::PlayCamera_eye,
                    );
                    break 'cases1;
                }
                3200 => {
                    self.put_i8(
                        camera + field::PlayCamera_driftDelay,
                        (if (self.u32(data::gameFlags) & 0x8000000) != 0 {
                            (60 * 50) / 60
                        } else {
                            60
                        }) as i8,
                    );
                    self.put_i16(
                        camera + field::PlayCamera_mode,
                        self.i16(camera + field::PlayCamera_mode).wrapping_add(1),
                    );
                    choice1 = 3201;
                    continue 'cases1;
                }
                3201 => {
                    self.put_f32(
                        camera + field::PlayCamera_yaw,
                        self.f32(
                            (self.i32(camera + field::PlayCamera_target)
                                + field::PlayerCamera_rotation)
                                + field::Vec4_y,
                        ),
                    );
                    offset = (data::cameraOffsets
                        + (self.i16(
                            self.i32(camera + field::PlayCamera_target)
                                + field::PlayerCamera_preset,
                        ) as i32)
                            * 1184)
                        + (self.i8(preset + field::CameraMode_offset) as i32) * 32;
                    self.presetOffsets(eye, focus, height, offset);
                    self.approachCameraOffsets(
                        camera + field::PlayCamera_eyeOffset,
                        camera + field::PlayCamera_focusOffset,
                        eye,
                        focus,
                        self.f32(preset + field::CameraMode_turnRate),
                        0,
                    );
                    self.positionPlayCamera(
                        eye,
                        focus,
                        camera + field::PlayCamera_eyeOffset,
                        camera + field::PlayCamera_focusOffset,
                        self.i32(camera + field::PlayCamera_target) + field::PlayerCamera_position,
                        self.f32(camera + field::PlayCamera_yaw),
                    );
                    self.approachCameraOffsets(
                        camera + field::PlayCamera_eye,
                        camera + field::PlayCamera_lookAt,
                        eye,
                        focus,
                        self.f32(preset + field::CameraMode_followRate),
                        self.u8(camera + field::PlayCamera_reset),
                    );
                    self.camera_update_copyPoint(
                        view + field::ActorView_lookAt,
                        camera + field::PlayCamera_lookAt,
                    );
                    self.camera_update_copyPoint(
                        view + field::ActorView_eye,
                        camera + field::PlayCamera_eye,
                    );
                    break 'cases1;
                }
                4000 => {
                    self.put_f32(
                        camera + field::PlayCamera_yaw,
                        self.wrapAngle(3.1415927410125732f32 * (2.0f32 * self.randomFraction())),
                    );
                    self.put_i8(
                        camera + field::PlayCamera_turnFrames,
                        self.put_i8(camera + field::PlayCamera_zoomFrames, 0),
                    );
                    self.put_f32(camera + field::PlayCamera_orbitFrame, 0.0f32);
                    self.put_f32(view + field::ActorView_distance, 450.0f32);
                    self.put_i16(
                        camera + field::PlayCamera_mode,
                        self.i16(camera + field::PlayCamera_mode).wrapping_add(1),
                    );
                    choice1 = 4001;
                    continue 'cases1;
                }
                4001 => {
                    {
                        let place = camera + field::PlayCamera_orbitFrame;
                        let prior_value = self.f32(place);
                        self.put_f32(place, prior_value + 1.0f32);
                    };
                    adjustment = self.wrapAngle(
                        self.f32(camera + field::PlayCamera_yaw)
                            + (0.009999999776482582f32
                                * self.f32(camera + field::PlayCamera_orbitFrame)),
                    );
                    offset = (data::cameraOffsets
                        + (self.i16(
                            self.i32(camera + field::PlayCamera_target)
                                + field::PlayerCamera_preset,
                        ) as i32)
                            * 1184)
                        + (self.i8(preset + field::CameraMode_offset) as i32) * 32;
                    self.presetOffsets(eye, focus, height, offset);
                    self.camera_update_copyPoint(camera + field::PlayCamera_focusOffset, focus);
                    self.camera_update_copyPoint(camera + field::PlayCamera_eyeOffset, eye);
                    self.positionPlayCamera(
                        eye,
                        focus,
                        camera + field::PlayCamera_eyeOffset,
                        camera + field::PlayCamera_focusOffset,
                        self.i32(camera + field::PlayCamera_target) + field::PlayerCamera_position,
                        adjustment,
                    );
                    src =
                        self.i32(camera + field::PlayCamera_target) + field::PlayerCamera_position;
                    self.sumPoints(center, src, height);
                    self.pointDifference(delta, center, eye);
                    if self.clipCameraRay(center, eye, contact) != 0 {
                        self.pointDifference(normal, eye, contact);
                        self.camera_update_copyPoint(eye, contact);
                        dst = focus;
                        self.subtractPosition(dst, normal);
                    }
                    self.normalizeInPlace(delta);
                    self.scaleDirection(delta, 15.0f32);
                    dst = eye;
                    self.sumPoints(dst, dst, delta);
                    dst = focus;
                    self.sumPoints(dst, dst, delta);
                    self.approachCameraOffsets(
                        camera + field::PlayCamera_eye,
                        camera + field::PlayCamera_lookAt,
                        eye,
                        focus,
                        self.f32(preset + field::CameraMode_followRate),
                        self.u8(camera + field::PlayCamera_reset),
                    );
                    self.camera_update_copyPoint(
                        view + field::ActorView_lookAt,
                        camera + field::PlayCamera_lookAt,
                    );
                    self.camera_update_copyPoint(
                        view + field::ActorView_eye,
                        camera + field::PlayCamera_eye,
                    );
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        self.copyTargetPosition(camera, camera + field::PlayCamera_anchor);
        self.put_f32(
            camera + field::PlayCamera_heading,
            self.f32(
                (self.i32(camera + field::PlayCamera_target) + field::PlayerCamera_rotation)
                    + field::Vec4_y,
            ),
        );
        self.put_u8(camera + field::PlayCamera_reset, 0);
        self.rotationBetween(
            self.i32(camera + field::PlayCamera_view) + field::ActorView_rotation,
            self.i32(camera + field::PlayCamera_view) + field::ActorView_lookAt,
            self.i32(camera + field::PlayCamera_view) + field::ActorView_eye,
        );
    }
}
