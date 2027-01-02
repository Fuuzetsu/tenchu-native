use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn createPlayCamera(&self, actor: i32) -> i32 {
        let camera: i32 = self.createTask(
            data::initPlayCamera,
            0x2ee0,
            224,
            0,
            17,
            data::playCameraName,
            data::releasePlayCamera,
            data::releasePlayCamera,
            0,
        );
        if camera != 0 {
            self.put_i8(
                camera + field::PlayCamera_viewIndex,
                ((self.i16(actor + field::Actor_slot) as i32) + 1) as i8,
            );
            self.put_i32(
                camera + field::PlayCamera_controller,
                self.i32(actor + field::Actor_controller),
            );
            self.put_i32(
                data::playCameras + (self.i16(actor + field::Actor_slot) as i32) * 4,
                camera,
            );
            self.put_i32(
                camera + field::PlayCamera_target,
                self.i32(data::killCameras + (self.i16(actor + field::Actor_slot) as i32) * 4),
            );
            if self.isLocalPlayer(actor) != 0 {
                self.put_i32(
                    data::localViewIndex,
                    self.i8(camera + field::PlayCamera_viewIndex) as i32,
                );
                self.put_i32(
                    data::mapView,
                    data::actorViews + (self.i8(camera + field::PlayCamera_viewIndex) as i32) * 496,
                );
                self.put_i32(data::localPlayCamera, camera);
                self.put_u8(camera + field::PlayCamera_local, 1);
            } else {
                self.put_u8(camera + field::PlayCamera_local, 0);
            }
            return camera + field::PlayCamera_task;
        }
        0
    }
    pub(crate) fn initPlayCamera(&self, task: i32) {
        let locals = self.locals(16);
        let mut camera: i32 = 0;
        let height = locals.at(0);
        let mut preset: i32 = 0;
        let mut position: i32 = 0;
        let mut base: i32 = 0;
        let mut offset: i32 = 0;
        let mut dest: i32 = 0;
        let mut offset2: i32 = 0;
        let mut dest2: i32 = 0;
        let mut dest3: i32 = 0;
        camera = task;
        self.defaultVector(height);
        self.put_i32(
            camera + field::PlayCamera_view,
            data::actorViews + (self.i8(camera + field::PlayCamera_viewIndex) as i32) * 496,
        );
        self.put_f32(
            self.i32(camera + field::PlayCamera_view) + field::ActorView_distance,
            450.0f32,
        );
        self.put_u16(
            camera + field::PlayCamera_stance,
            self.put_u16(camera + field::PlayCamera_previousStance, 0),
        );
        preset = data::cameraModes;
        self.put_i16(
            camera + field::PlayCamera_mode,
            self.i32(preset + field::CameraMode_mode) as i16,
        );
        self.put_u8(camera + field::PlayCamera_reset, 0);
        position = self.i32(camera + field::PlayCamera_target) + field::PlayerCamera_position;
        self.storeVector(camera + field::PlayCamera_anchor, position);
        self.put_f32(
            camera + field::PlayCamera_heading,
            self.f32(
                (self.i32(camera + field::PlayCamera_target) + field::PlayerCamera_rotation)
                    + field::Vec4_y,
            ),
        );
        self.put_f32(camera + field::PlayCamera_pitch, 0.0f32);
        self.put_f32(
            camera + field::PlayCamera_yaw,
            self.f32(camera + field::PlayCamera_heading),
        );
        base = (data::cameraHeights
            + (self.i16(self.i32(camera + field::PlayCamera_target) + field::PlayerCamera_preset)
                as i32)
                * 128)
            + (self.i8(preset + field::CameraMode_height) as i32) * 16;
        self.storeVector(height, base);
        offset = ((data::cameraOffsets
            + (self.i16(self.i32(camera + field::PlayCamera_target) + field::PlayerCamera_preset)
                as i32)
                * 1184)
            + (self.i8(preset + field::CameraMode_offset) as i32) * 32)
            + field::CameraOffset_focus;
        dest = camera + field::PlayCamera_focusOffset;
        self.addXYZ(dest, height, offset);
        offset2 = ((data::cameraOffsets
            + (self.i16(self.i32(camera + field::PlayCamera_target) + field::PlayerCamera_preset)
                as i32)
                * 1184)
            + (self.i8(preset + field::CameraMode_offset) as i32) * 32)
            + field::CameraOffset_eye;
        dest2 = camera + field::PlayCamera_eyeOffset;
        self.addXYZ(dest2, height, offset2);
        self.positionPlayCamera(
            camera + field::PlayCamera_eye,
            camera + field::PlayCamera_lookAt,
            camera + field::PlayCamera_eyeOffset,
            camera + field::PlayCamera_focusOffset,
            camera + field::PlayCamera_anchor,
            self.f32(camera + field::PlayCamera_yaw),
        );
        dest3 = self.i32(camera + field::PlayCamera_view) + field::ActorView_lookAt;
        self.storeVector(dest3, camera + field::PlayCamera_lookAt);
        dest3 = self.i32(camera + field::PlayCamera_view) + field::ActorView_eye;
        self.storeVector(dest3, camera + field::PlayCamera_eye);
        self.put_i8(
            camera + field::PlayCamera_clipDelay,
            self.put_i8(camera + field::PlayCamera_clipGrace, 0),
        );
        self.put_f32(camera + field::PlayCamera_clearance, 60.0f32);
        self.put_f32(camera + field::PlayCamera_orbitFrame, 0.0f32);
        self.zeroVector(camera + field::PlayCamera_aim);
        self.put_f32(camera + field::PlayCamera_aimHeight, 0.0f32);
        self.put_i32(
            (camera + field::PlayCamera_task) + field::Task_update,
            data::updatePlayCamera,
        );
    }
    pub(crate) fn releasePlayCamera(&self, task: i32) -> i32 {
        let camera: i32 = task;
        self.endTask(task);
        self.put_i32(
            data::playCameras
                + (self.i16(
                    self.i32(
                        self.i32(camera + field::PlayCamera_target) + field::PlayerCamera_owner,
                    ) + field::Actor_slot,
                ) as i32)
                    * 4,
            0,
        );
        if self.isLocalPlayer(
            self.i32(self.i32(camera + field::PlayCamera_target) + field::PlayerCamera_owner),
        ) != 0
        {
            self.put_i32(data::localPlayCamera, 0);
        }
        1
    }
    pub(crate) fn resetPlayerView(&self, immediate: i32, slot: i32) {
        if !(self.i32(data::playCameras + slot * 4) != 0) {
            return;
        }
        {
            let place = self.i32(data::playCameras + slot * 4) + field::PlayCamera_reset;
            self.put_u8(place, ((self.u8(place) as i32) | 1) as u8);
        };
        if immediate != 0 {
            {
                let place = self.i32(data::playCameras + slot * 4) + field::PlayCamera_reset;
                self.put_u8(place, ((self.u8(place) as i32) | 2) as u8);
            };
        }
    }
    pub(crate) fn positionPlayCamera(
        &self,
        eye: i32,
        focus: i32,
        eyeOffset: i32,
        focusOffset: i32,
        center: i32,
        yaw: f32,
    ) {
        let locals = self.locals(64);
        let rotation = locals.at(0);
        self.rotateMatrixY(rotation, data::identityMatrix, yaw);
        self.loadBoundsTransform(rotation);
        self.transformCorner(eye, eyeOffset);
        self.addXYZ(eye, eye, center);
        self.transformCorner(focus, focusOffset);
        self.addXYZ(focus, focus, center);
    }
}
