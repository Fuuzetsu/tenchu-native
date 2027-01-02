use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn cameraClipActive(&self) -> i32 {
        let mut active: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < 2 {
            active = active | self.i32(data::clipCameras + i * 4);
            i = i.wrapping_add(1);
        }
        active
    }
    pub(crate) fn startCameraClip(
        &self,
        clip: i16,
        actor: i32,
        victim: i32,
        view: u8,
        slot: i32,
    ) -> i32 {
        let mut camera: i32 = 0;
        if {
            camera = self.i32(data::clipCameras + slot * 4);
            camera
        } != 0
        {
            self.put_i32(
                (camera + field::ClipCamera_task) + field::Task_update,
                data::playCameraClip,
            );
        } else {
            camera = self.put_i32(
                data::clipCameras + slot * 4,
                self.createTask(
                    data::playCameraClip,
                    0x2af8,
                    288,
                    0,
                    2,
                    data::clipCameraName,
                    data::releaseCameraClip,
                    data::releaseCameraClip,
                    0,
                ),
            );
            self.put_i32(
                camera + field::ClipCamera_previousView,
                data::actorViews + (view as i32) * 496,
            );
            self.put_i8(camera + field::ClipCamera_viewIndex, view as i8);
            self.put_i32(
                camera + field::ClipCamera_view,
                data::actorViews + (slot + 3) * 496,
            );
        }
        self.put_i16(camera + field::ClipCamera_clip, clip);
        self.put_i32(camera + field::ClipCamera_actor, actor);
        self.put_i32(
            camera + field::ClipCamera_victim,
            if victim == 0 { actor } else { victim },
        );
        self.put_i8(camera + field::ClipCamera_slot, slot as i8);
        self.zeroVector(camera + field::ClipCamera_focus);
        self.zeroVector(camera + field::ClipCamera_eye);
        self.zeroVector(camera + field::ClipCamera_startFocus);
        self.zeroVector(camera + field::ClipCamera_startEye);
        self.zeroVector(camera + field::ClipCamera_endFocus);
        self.zeroVector(camera + field::ClipCamera_endEye);
        self.zeroVector(camera + field::ClipCamera_origin);
        self.zeroVector(camera + field::ClipCamera_rotation);
        self.zeroVector(camera + field::ClipCamera_angularStep);
        self.put_i16(camera + field::ClipCamera_frame, -1);
        self.put_i16(camera + field::ClipCamera_cutTimer, 0);
        self.put_i16(camera + field::ClipCamera_motionTimer, 0);
        self.put_i8(camera + field::ClipCamera_motion, 0);
        self.put_i16(
            camera + field::ClipCamera_cut,
            self.i16(
                (self.i32(data::cameraClips) + (clip as i32) * 4) + field::CameraClip_firstCut,
            ),
        );
        self.put_i16(
            camera + field::ClipCamera_cutsLeft,
            self.i16(
                (self.i32(data::cameraClips) + (clip as i32) * 4) + field::CameraClip_cutCount,
            ),
        );
        self.put_f32(camera + field::ClipCamera_obstruction, 0.0f32);
        self.put_i8(camera + field::ClipCamera_locked, 0);
        self.put_i8(camera + field::ClipCamera_anchor, 0);
        self.put_i8(camera + field::ClipCamera_stop, 0);
        if self.i32(camera + field::ClipCamera_previousView) == self.i32(data::mapView) {
            self.requestMapView(self.i32(camera + field::ClipCamera_view));
        }
        camera + field::ClipCamera_task
    }
    pub(crate) fn stopCameraClip(&self, slot: i32) -> i32 {
        if !(self.i32(data::clipCameras + slot * 4) != 0) {
            return 0;
        }
        if self.i8(self.i32(data::clipCameras + slot * 4) + field::ClipCamera_locked) != 0 {
            return 0;
        }
        self.put_i8(
            self.i32(data::clipCameras + slot * 4) + field::ClipCamera_stop,
            1,
        );
        1
    }
    pub(crate) fn waitCameraClip(&self, task: i32) {
        let camera: i32 = task;
        if self.i8(camera + field::ClipCamera_stop) != 0 {
            self.put_i32(
                (camera + field::ClipCamera_task) + field::Task_update,
                data::finishCameraClip,
            );
            self.finishCameraClip(task);
        }
    }
    pub(crate) fn finishCameraClip(&self, task: i32) {
        let camera: i32 = task;
        if ((self.i8(camera + field::ClipCamera_viewIndex) as i32) <= 1)
            && ((self.i8(camera + field::ClipCamera_viewIndex) as i32) <= 2)
        {
            self.resetPlayerView(
                0,
                (self.i8(camera + field::ClipCamera_viewIndex) as i32) - 1,
            );
        }
        self.releaseCameraClip(task);
    }
    pub(crate) fn releaseCameraClip(&self, task: i32) -> i32 {
        let camera: i32 = task;
        if ((self.i32(data::mapView) != data::actorViews)
            && (self.i32(data::mapView) != (data::actorViews + 2480)))
            && (self.i32(data::localPlayerSlot)
                == (self.i8(camera + field::ClipCamera_slot) as i32))
        {
            self.requestMapView(self.i32(camera + field::ClipCamera_previousView));
        }
        self.endTask(task);
        self.put_i32(
            data::clipCameras + (self.i8(camera + field::ClipCamera_slot) as i32) * 4,
            0,
        );
        1
    }
    pub(crate) fn getClipAnchor(&self, out: i32, anchor: i8, actor: i32, victim: i32) -> f32 {
        let mut yaw: f32 = 0.0f32;
        match anchor as i32 {
            0 => {
                self.storeVector(out, actor + field::ActorModel_position);
                yaw = self.f32((actor + field::ActorModel_rotation) + field::Vec4_y);
            }
            1 => {
                self.storeVector(out, actor + field::ActorModel_rootPosition);
                yaw = self.f32((actor + field::ActorModel_rootRotation) + field::Vec4_y);
            }
            2 => {
                self.storeVector(out, victim + field::ActorModel_position);
                yaw = self.f32((victim + field::ActorModel_rotation) + field::Vec4_y);
            }
            3 => {
                self.storeVector(out, victim + field::ActorModel_rootPosition);
                yaw = self.f32((victim + field::ActorModel_rootRotation) + field::Vec4_y);
            }
            _ => {}
        }
        yaw
    }
}
