use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn shotDistance(&self, shot: i32) -> f32 {
        256.0f32
            / self.preciseTan(self.wrapAngle(
                3.1415927410125732f32
                    * ((self.f32(shot + field::CameraShot_fov) / 2.0f32) / 180.0f32),
            ))
    }
    pub(crate) fn shotDelta(&self, delta: i32, end: i32, start: i32) {
        let d: i32 = delta;
        let a: i32 = end;
        let b: i32 = start;
        self.subtractXYZ(d, a, b);
    }
    pub(crate) fn shotPosition(&self, position: i32, start: i32, delta: i32, fraction: f32) {
        let out: i32 = position;
        let p: i32 = start;
        let d: i32 = delta;
        self.offsetPoint(out, p, d, fraction);
    }
    pub(crate) fn moveShot(&self, point: i32, delta: i32, fraction: f32) {
        let p: i32 = point;
        let d: i32 = delta;
        self.moveAlongVector(p, d, fraction);
    }
    pub(crate) fn camera_playback_copyPoint(&self, dest: i32, src: i32) {
        let out: i32 = dest;
        self.storeVector(out, src);
    }
    pub(crate) fn playCameraClip(&self, task: i32) {
        let locals = self.locals(144);
        let mut camera: i32 = 0;
        let mut view: i32 = 0;
        let mut cut: i32 = 0;
        let mut shot: i32 = 0;
        let mut pose: i32 = 0;
        let mut index: i16 = 0;
        let mut last: i16 = 0;
        let mut frames: i16 = 0;
        let mut i: i16 = 0;
        let mut totalWeight: i16 = 0;
        let mut choice: i16 = 0;
        let mut distance: f32 = 0.0f32;
        let rotation = locals.at(0);
        let focus = locals.at(64);
        let eye = locals.at(80);
        let test = locals.at(96);
        let clipped = locals.at(112);
        let delta = locals.at(128);
        let mut rate: f32 = 0.0f32;
        let mut angles: i32 = 0;
        let mut out: i32 = 0;
        let mut p: i32 = 0;
        let mut current: i32 = 0;
        let mut d: i32 = 0;
        let mut p2: i32 = 0;
        let mut p3: i32 = 0;
        let mut yaw: f32 = 0.0f32;
        let mut origin: i32 = 0;
        let mut yaw2: f32 = 0.0f32;
        let mut subject: i32 = 0;
        let mut yaw3: f32 = 0.0f32;
        let mut end: i32 = 0;
        let mut end2: i32 = 0;
        let mut step: i32 = 0;
        let mut d2: i32 = 0;
        let mut degrees: f32 = 0.0f32;
        let mut p4: i32 = 0;
        camera = task;
        view = self.i32(camera + field::ClipCamera_view);
        self.defaultVector(focus);
        self.defaultVector(eye);
        self.defaultVector(test);
        self.defaultVector(clipped);
        self.defaultVector(delta);
        if self.i8(camera + field::ClipCamera_stop) != 0 {
            self.put_i32(
                (camera + field::ClipCamera_task) + field::Task_update,
                data::finishCameraClip,
            );
            self.finishCameraClip(task);
            return;
        }
        self.put_i16(
            camera + field::ClipCamera_frame,
            self.i16(camera + field::ClipCamera_frame).wrapping_add(1),
        );
        if self.i16(camera + field::ClipCamera_cutTimer) != 0 {
            if self.i16(camera + field::ClipCamera_motionTimer) != 0 {
                let mut choice1 = self.i8(camera + field::ClipCamera_motion) as i32;
                'cases1: loop {
                    match choice1 {
                        1 => {
                            rate = 1.0f32
                                / ((self.i16(camera + field::ClipCamera_motionTimer) as i32)
                                    as f32);
                            self.shotDelta(
                                delta,
                                camera + field::ClipCamera_endFocus,
                                camera + field::ClipCamera_focus,
                            );
                            self.moveShot(camera + field::ClipCamera_focus, delta, rate);
                            self.shotDelta(
                                delta,
                                camera + field::ClipCamera_endEye,
                                camera + field::ClipCamera_eye,
                            );
                            self.moveShot(camera + field::ClipCamera_eye, delta, rate);
                            break 'cases1;
                            choice1 = 2;
                            continue 'cases1;
                        }
                        2 | 3 => {
                            {
                                let place = camera + field::ClipCamera_fraction;
                                self.put_f32(
                                    place,
                                    self.f32(place) + self.f32(camera + field::ClipCamera_speed),
                                );
                            };
                            {
                                let place = camera + field::ClipCamera_speed;
                                self.put_f32(
                                    place,
                                    self.f32(place)
                                        + self.f32(camera + field::ClipCamera_acceleration),
                                );
                            };
                            self.shotPosition(
                                camera + field::ClipCamera_focus,
                                camera + field::ClipCamera_startFocus,
                                camera + field::ClipCamera_endFocus,
                                self.f32(camera + field::ClipCamera_fraction),
                            );
                            self.shotPosition(
                                camera + field::ClipCamera_eye,
                                camera + field::ClipCamera_startEye,
                                camera + field::ClipCamera_endEye,
                                self.f32(camera + field::ClipCamera_fraction),
                            );
                            break 'cases1;
                        }
                        4 => {
                            self.shotDelta(
                                delta,
                                camera + field::ClipCamera_endFocus,
                                camera + field::ClipCamera_focus,
                            );
                            self.moveShot(
                                camera + field::ClipCamera_focus,
                                delta,
                                self.f32(camera + field::ClipCamera_fraction),
                            );
                            self.shotDelta(
                                delta,
                                camera + field::ClipCamera_endEye,
                                camera + field::ClipCamera_eye,
                            );
                            self.moveShot(
                                camera + field::ClipCamera_eye,
                                delta,
                                self.f32(camera + field::ClipCamera_fraction),
                            );
                            break 'cases1;
                        }
                        5 => {
                            angles = camera + field::ClipCamera_rotation;
                            self.accumulateVector(angles, camera + field::ClipCamera_angularStep);
                            i = 0;
                            'cycle2: while (i as i32) < 3 {
                                self.put_f32(
                                    (camera + field::ClipCamera_rotation) + (i as i32) * 4,
                                    self.wrapAngle(self.f32(
                                        (camera + field::ClipCamera_rotation) + (i as i32) * 4,
                                    )),
                                );
                                i = i.wrapping_add(1);
                            }
                            self.rotateMatrixX(
                                rotation,
                                data::identityMatrix,
                                self.f32((camera + field::ClipCamera_rotation) + field::Vec4_x),
                            );
                            self.rotateMatrixY(
                                rotation,
                                rotation,
                                self.f32((camera + field::ClipCamera_rotation) + field::Vec4_y),
                            );
                            self.loadTransform(rotation);
                            self.put_f32(delta + field::Vec4_x, 0.0f32);
                            self.put_f32(delta + field::Vec4_y, 0.0f32);
                            self.put_f32(
                                delta + field::Vec4_z,
                                self.f32((camera + field::ClipCamera_rotation) + field::Vec4_w),
                            );
                            self.put_f32(delta + field::Vec4_w, 1.0f32);
                            self.transformInPlace(delta);
                            out = camera + field::ClipCamera_eye;
                            p = camera + field::ClipCamera_focus;
                            self.addXYZ(out, p, delta);
                            self.put_f32(
                                view + field::ActorView_shakeAngle,
                                self.f32((camera + field::ClipCamera_rotation) + field::Vec4_z),
                            );
                            break 'cases1;
                        }
                        _ => {}
                    }
                    break;
                }
            }
            self.camera_playback_copyPoint(focus, camera + field::ClipCamera_focus);
            self.camera_playback_copyPoint(eye, camera + field::ClipCamera_eye);
            current = (if (self.i8(camera + field::ClipCamera_anchor) as i32) <= 1 {
                self.i32(camera + field::ClipCamera_actor)
            } else {
                self.i32(camera + field::ClipCamera_victim)
            }) + field::ActorModel_position;
            d = delta;
            self.subtractXYZ(d, current, camera + field::ClipCamera_origin);
            p2 = focus;
            self.addXYZ(p2, p2, delta);
            p3 = eye;
            self.addXYZ(p3, p3, delta);
            self.camera_playback_copyPoint(test, eye);
            {
                let place = camera + field::ClipCamera_obstruction;
                self.put_f32(place, self.f32(place) * 0.800000011920929f32);
            };
            self.shotDelta(delta, focus, eye);
            distance = self.squareRoot(self.lengthSquaredXYZ(delta));
            if distance > 10.0f32 {
                distance = distance - 10.0f32;
            }
            self.normalizeInPlace(delta);
            if self.f32(camera + field::ClipCamera_obstruction) < distance {
                self.moveShot(eye, delta, self.f32(camera + field::ClipCamera_obstruction));
            }
            if self.clipCameraRay(focus, test, clipped) != 0 {
                if !(self.i8(camera + field::ClipCamera_motion) != 0) {
                    self.camera_playback_copyPoint(eye, clipped);
                } else {
                    distance = self.squareRoot(self.distanceSquaredXYZ(test, clipped));
                    if distance < self.squareRoot(self.distanceSquaredXYZ(focus, clipped)) {
                        if self.f32(camera + field::ClipCamera_obstruction) < distance {
                            self.put_f32(camera + field::ClipCamera_obstruction, distance);
                            self.camera_playback_copyPoint(eye, clipped);
                        }
                    } else {
                        shot = self.i32(data::cameraShots);
                        pose = shot + field::CameraShot_start;
                        yaw = self.getClipAnchor(
                            delta,
                            self.i8(shot + field::CameraShot_anchor),
                            self.i32(camera + field::ClipCamera_actor),
                            self.i32(camera + field::ClipCamera_victim),
                        );
                        self.positionPlayCamera(
                            camera + field::ClipCamera_eye,
                            camera + field::ClipCamera_focus,
                            pose + field::CameraPose_eye,
                            pose + field::CameraPose_focus,
                            delta,
                            yaw,
                        );
                        self.put_i8(
                            camera + field::ClipCamera_motion,
                            self.i8(shot + field::CameraShot_motion),
                        );
                        self.put_i8(
                            camera + field::ClipCamera_anchor,
                            self.i8(shot + field::CameraShot_anchor),
                        );
                        self.put_f32(view + field::ActorView_distance, self.shotDistance(shot));
                        self.put_f32(camera + field::ClipCamera_obstruction, 0.0f32);
                        origin =
                            self.i32(camera + field::ClipCamera_actor) + field::ActorModel_position;
                        self.storeVector(camera + field::ClipCamera_origin, origin);
                    }
                }
            }
        } else if self.i16(camera + field::ClipCamera_cutsLeft) != 0 {
            self.put_f32(view + field::ActorView_shakeAngle, 0.0f32);
            cut =
                self.i32(data::cameraCuts) + (self.i16(camera + field::ClipCamera_cut) as i32) * 8;
            last = ((self.i16(cut + field::CameraCut_firstShot) as i32)
                + (self.i16(cut + field::CameraCut_shotCount) as i32)) as i16;
            totalWeight = 0;
            index = self.i16(cut + field::CameraCut_firstShot);
            'cycle3: while (index as i32) < (last as i32) {
                totalWeight = ((totalWeight as i32)
                    + (self.i8((self.i32(data::cameraShots) + (index as i32) * 80)
                        + field::CameraShot_weight) as i32)) as i16;
                index = index.wrapping_add(1);
            }
            choice = (self.rand() % (totalWeight as i32)) as i16;
            index = self.i16(cut + field::CameraCut_firstShot);
            'cycle4: while (index as i32) < (last as i32) {
                choice = ((choice as i32)
                    - (self.i8((self.i32(data::cameraShots) + (index as i32) * 80)
                        + field::CameraShot_weight) as i32)) as i16;
                if (choice as i32) < 0 {
                    break 'cycle4;
                }
                index = index.wrapping_add(1);
            }
            i = 0;
            'cycle5: while (i as i32) < (self.i16(cut + field::CameraCut_shotCount) as i32) {
                shot = self.i32(data::cameraShots) + (index as i32) * 80;
                pose = shot + field::CameraShot_start;
                yaw2 = self.getClipAnchor(
                    delta,
                    self.i8(shot + field::CameraShot_anchor),
                    self.i32(camera + field::ClipCamera_actor),
                    self.i32(camera + field::ClipCamera_victim),
                );
                self.positionPlayCamera(
                    eye,
                    focus,
                    pose + field::CameraPose_eye,
                    pose + field::CameraPose_focus,
                    delta,
                    yaw2,
                );
                subject = if (self.i8(shot + field::CameraShot_anchor) as i32) <= 1 {
                    self.i32(camera + field::ClipCamera_actor)
                } else {
                    self.i32(camera + field::ClipCamera_victim)
                };
                distance = self.squareRoot(
                    self.distanceSquaredXYZ(eye, subject + field::ActorModel_rootPosition),
                );
                if distance > self.squareRoot(self.distanceSquaredXYZ(eye, focus)) {
                    self.shotDelta(delta, focus, eye);
                    self.normalizeInPlace(delta);
                    self.shotPosition(test, eye, delta, distance);
                } else {
                    self.camera_playback_copyPoint(test, focus);
                }
                if self.clipCameraRay(test, eye, clipped) != 0 {
                    index = index.wrapping_add(1);
                    if (index as i32) >= (last as i32) {
                        index = self.i16(cut + field::CameraCut_firstShot);
                    }
                    i = i.wrapping_add(1);
                    continue 'cycle5;
                }
                if !(self.i8(shot + field::CameraShot_motion) != 0)
                    || ((self.i8(shot + field::CameraShot_motion) as i32) == 5)
                {
                    break 'cycle5;
                }
                pose = shot + field::CameraShot_end;
                yaw2 = self.getClipAnchor(
                    delta,
                    self.i8(shot + field::CameraShot_anchor),
                    self.i32(camera + field::ClipCamera_actor),
                    self.i32(camera + field::ClipCamera_victim),
                );
                self.positionPlayCamera(
                    camera + field::ClipCamera_endEye,
                    camera + field::ClipCamera_endFocus,
                    pose + field::CameraPose_eye,
                    pose + field::CameraPose_focus,
                    delta,
                    yaw2,
                );
                subject = if (self.i8(shot + field::CameraShot_anchor) as i32) <= 1 {
                    self.i32(camera + field::ClipCamera_actor)
                } else {
                    self.i32(camera + field::ClipCamera_victim)
                };
                distance = self.squareRoot(self.distanceSquaredXYZ(
                    camera + field::ClipCamera_endEye,
                    subject + field::ActorModel_rootPosition,
                ));
                if distance
                    > self.squareRoot(self.distanceSquaredXYZ(
                        camera + field::ClipCamera_endEye,
                        camera + field::ClipCamera_endFocus,
                    ))
                {
                    self.shotDelta(
                        delta,
                        camera + field::ClipCamera_endFocus,
                        camera + field::ClipCamera_endEye,
                    );
                    self.normalizeInPlace(delta);
                    self.shotPosition(test, camera + field::ClipCamera_endEye, delta, distance);
                } else {
                    self.camera_playback_copyPoint(test, camera + field::ClipCamera_endFocus);
                }
                if !(self.clipCameraRay(test, camera + field::ClipCamera_endEye, clipped) != 0) {
                    break 'cycle5;
                }
                index = index.wrapping_add(1);
                if (index as i32) >= (last as i32) {
                    index = self.i16(cut + field::CameraCut_firstShot);
                }
                i = i.wrapping_add(1);
            }
            if (i as i32) == (self.i16(cut + field::CameraCut_shotCount) as i32) {
                shot = self.i32(data::cameraShots);
                pose = shot + field::CameraShot_start;
                yaw3 = self.getClipAnchor(
                    delta,
                    self.i8(shot + field::CameraShot_anchor),
                    self.i32(camera + field::ClipCamera_actor),
                    self.i32(camera + field::ClipCamera_victim),
                );
                self.positionPlayCamera(
                    eye,
                    focus,
                    pose + field::CameraPose_eye,
                    pose + field::CameraPose_focus,
                    delta,
                    yaw3,
                );
            }
            self.camera_playback_copyPoint(camera + field::ClipCamera_focus, focus);
            self.camera_playback_copyPoint(camera + field::ClipCamera_eye, eye);
            self.put_i8(
                camera + field::ClipCamera_motion,
                self.i8(shot + field::CameraShot_motion),
            );
            self.put_i8(
                camera + field::ClipCamera_anchor,
                self.i8(shot + field::CameraShot_anchor),
            );
            self.put_i16(
                camera + field::ClipCamera_cutTimer,
                self.i16(
                    (self.i32(data::cameraCuts)
                        + (self.i16(camera + field::ClipCamera_cut) as i32) * 8)
                        + field::CameraCut_duration,
                ),
            );
            frames = self.i16(shot + field::CameraShot_duration);
            self.put_i16(
                camera + field::ClipCamera_motionTimer,
                (if frames != 0 {
                    frames as i32
                } else {
                    self.i16(camera + field::ClipCamera_cutTimer) as i32
                }) as i16,
            );
            self.put_f32(view + field::ActorView_distance, self.shotDistance(shot));
            if (self.i16(camera + field::ClipCamera_motionTimer) as i32) > 1 {
                frames = ((self.i16(camera + field::ClipCamera_motionTimer) as i32) - 1) as i16;
            }
            let mut choice6 = self.i8(camera + field::ClipCamera_motion) as i32;
            'cases6: loop {
                match choice6 {
                    2 => {
                        self.camera_playback_copyPoint(
                            camera + field::ClipCamera_startFocus,
                            focus,
                        );
                        self.camera_playback_copyPoint(camera + field::ClipCamera_startEye, eye);
                        end = camera + field::ClipCamera_endFocus;
                        self.subtractPosition(end, focus);
                        end = camera + field::ClipCamera_endEye;
                        self.subtractPosition(end, eye);
                        self.put_f32(camera + field::ClipCamera_fraction, 0.0f32);
                        self.put_f32(
                            camera + field::ClipCamera_speed,
                            1.0f32 / (((frames as i32) * (frames as i32)) as f32),
                        );
                        self.put_f32(
                            camera + field::ClipCamera_acceleration,
                            2.0f32 * self.f32(camera + field::ClipCamera_speed),
                        );
                        break 'cases6;
                        choice6 = 3;
                        continue 'cases6;
                    }
                    3 => {
                        self.camera_playback_copyPoint(
                            camera + field::ClipCamera_startFocus,
                            focus,
                        );
                        self.camera_playback_copyPoint(camera + field::ClipCamera_startEye, eye);
                        end2 = camera + field::ClipCamera_endFocus;
                        self.subtractPosition(end2, focus);
                        end2 = camera + field::ClipCamera_endEye;
                        self.subtractPosition(end2, eye);
                        self.put_f32(camera + field::ClipCamera_fraction, 0.0f32);
                        self.put_f32(
                            camera + field::ClipCamera_speed,
                            -1.0f32 / (((frames as i32) * (frames as i32)) as f32),
                        );
                        self.put_f32(
                            camera + field::ClipCamera_acceleration,
                            2.0f32 * self.f32(camera + field::ClipCamera_speed),
                        );
                        {
                            let place = camera + field::ClipCamera_speed;
                            self.put_f32(
                                place,
                                self.f32(place)
                                    - (self.f32(camera + field::ClipCamera_acceleration)
                                        * ((frames as i32) as f32)),
                            );
                        };
                        break 'cases6;
                        choice6 = 4;
                        continue 'cases6;
                    }
                    4 => {
                        self.put_f32(
                            camera + field::ClipCamera_fraction,
                            self.f32(shot + field::CameraShot_followRate),
                        );
                        break 'cases6;
                    }
                    5 => {
                        self.getCameraAngles(camera + field::ClipCamera_rotation, focus, eye);
                        self.put_f32(
                            (camera + field::ClipCamera_rotation) + field::Vec4_z,
                            0.0f32,
                        );
                        self.put_f32(
                            (camera + field::ClipCamera_rotation) + field::Vec4_w,
                            -self.squareRoot(self.distanceSquaredXYZ(focus, eye)),
                        );
                        step = shot + field::CameraShot_orbit;
                        d2 = delta;
                        self.scaleXYZ(d2, 1.0f32 / ((frames as i32) as f32), step);
                        i = 0;
                        'cycle7: while (i as i32) < 3 {
                            degrees = self.f32(delta + (i as i32) * 4);
                            self.put_f32(
                                (camera + field::ClipCamera_angularStep) + (i as i32) * 4,
                                3.1415927410125732f32 * (degrees / 180.0f32),
                            );
                            i = i.wrapping_add(1);
                        }
                        self.put_f32(
                            (camera + field::ClipCamera_angularStep) + field::Vec4_w,
                            -self.f32(step + field::Vec4_w) / ((frames as i32) as f32),
                        );
                        break 'cases6;
                    }
                    _ => {}
                }
                break;
            }
            p4 = (if (self.i8(camera + field::ClipCamera_anchor) as i32) <= 1 {
                self.i32(camera + field::ClipCamera_actor)
            } else {
                self.i32(camera + field::ClipCamera_victim)
            }) + field::ActorModel_position;
            self.storeVector(camera + field::ClipCamera_origin, p4);
            self.put_f32(camera + field::ClipCamera_obstruction, 0.0f32);
            self.put_i16(
                camera + field::ClipCamera_cut,
                self.i16(camera + field::ClipCamera_cut).wrapping_add(1),
            );
            self.put_i16(
                camera + field::ClipCamera_cutsLeft,
                self.i16(camera + field::ClipCamera_cutsLeft)
                    .wrapping_sub(1),
            );
        } else {
            self.put_i32(
                (camera + field::ClipCamera_task) + field::Task_update,
                data::waitCameraClip,
            );
            return;
        }
        self.put_i16(
            camera + field::ClipCamera_cutTimer,
            self.i16(camera + field::ClipCamera_cutTimer)
                .wrapping_sub(1),
        );
        if (self.i16(camera + field::ClipCamera_motionTimer) as i32) > 0 {
            self.put_i16(
                camera + field::ClipCamera_motionTimer,
                self.i16(camera + field::ClipCamera_motionTimer)
                    .wrapping_sub(1),
            );
        }
        self.camera_playback_copyPoint(view + field::ActorView_lookAt, focus);
        self.storeVector(view + field::ActorView_eye, eye);
    }
}
