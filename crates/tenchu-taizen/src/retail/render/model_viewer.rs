use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn startModelViewer(&self, parent: i32) {
        let viewer: i32 = self.createTask(
            data::updateModelViewer,
            1000,
            9008,
            1,
            2,
            data::viewerName,
            0,
            0,
            0,
        );
        self.put_i32(viewer + field::ModelViewer_step, 0);
        self.put_i32(viewer + field::ModelViewer_parent, parent);
        self.put_i32(viewer + field::ModelViewer_reserved44, 0);
    }
    pub(crate) fn advanceViewerTrack(&self, viewer: i32) -> i32 {
        let mut size: i32 = 0;
        let mut previewHit: i32 = 0;
        let mut event: i32 =
            self.i32((viewer + field::ModelViewer_track) + field::MotionTrack_next);
        if !(self.i32((viewer + field::ModelViewer_track) + field::MotionTrack_masks) != 0) {
            return 0;
        }
        if self.i32((viewer + field::ModelViewer_body) + field::ActorModel_frame) < 0 {
            return 0;
        }
        if (self.i16(event + field::MotionEvent_frame) as i32) == -1 {
            if (self.u32((viewer + field::ModelViewer_body) + field::ActorModel_flags) & 4) != 0 {
                self.put_i32(
                    (viewer + field::ModelViewer_track) + field::MotionTrack_next,
                    self.i32((viewer + field::ModelViewer_track) + field::MotionTrack_masks) + 32,
                );
            } else {
                return 0;
            }
        }
        'cycle1: while ((self.i16(event + field::MotionEvent_frame) as i32)
            <= self.i32((viewer + field::ModelViewer_body) + field::ActorModel_frame))
            && ((self.i16(event + field::MotionEvent_frame) as i32)
                >= (self.i32((viewer + field::ModelViewer_body) + field::ActorModel_frame) - 1))
        {
            'cases2: {
                match self.u16(event + field::MotionEvent_type) as i32 {
                    0 => {
                        size = 12;
                        if (self.i32(event + field::MotionEvent_maskIndex) != -1)
                            && !((self.u32(viewer + field::ModelViewer_model)
                                & self.u32(
                                    self.i32(
                                        (viewer + field::ModelViewer_track)
                                            + field::MotionTrack_masks,
                                    ) + self.i32(event + field::MotionEvent_maskIndex) * 4,
                                ))
                                != 0)
                        {
                            break 'cases2;
                        }
                    }
                    1 => {
                        size = 36;
                        if (self.i32(event + field::MotionEvent_maskIndex) == -1)
                            || ((self.u32(viewer + field::ModelViewer_model)
                                & self.u32(
                                    self.i32(
                                        (viewer + field::ModelViewer_track)
                                            + field::MotionTrack_masks,
                                    ) + self.i32(event + field::MotionEvent_maskIndex) * 4,
                                ))
                                != 0)
                        {
                            previewHit = event;
                        }
                    }
                    2 => {
                        size = 12;
                        if (self.i32(event + field::MotionEvent_maskIndex) != -1)
                            && !((self.u32(viewer + field::ModelViewer_model)
                                & self.u32(
                                    self.i32(
                                        (viewer + field::ModelViewer_track)
                                            + field::MotionTrack_masks,
                                    ) + self.i32(event + field::MotionEvent_maskIndex) * 4,
                                ))
                                != 0)
                        {
                            break 'cases2;
                        }
                    }
                    3 => {
                        size = 8;
                        if (self.i16((event + 4) + field::MotionEvent_enabled) as i32) == 1 {
                            if !(self.i16((event + 4) + field::MotionEvent_side) != 0) {
                                {
                                    let place = viewer + field::ModelViewer_rightFlags;
                                    self.put_u32(place, self.u32(place) | 1);
                                };
                            } else {
                                {
                                    let place = viewer + field::ModelViewer_leftFlags;
                                    self.put_u32(place, self.u32(place) | 1);
                                };
                            }
                        } else if !(self.i16((event + 4) + field::MotionEvent_side) != 0) {
                            {
                                let place = viewer + field::ModelViewer_rightFlags;
                                self.put_u32(place, self.u32(place) & ((!1) as u32));
                            };
                        } else {
                            {
                                let place = viewer + field::ModelViewer_leftFlags;
                                self.put_u32(place, self.u32(place) & ((!1) as u32));
                            };
                        }
                    }
                    4 => size = 8,
                    5 => size = 8,
                    6 => size = 8,
                    7 => size = 8,
                    8 => size = 8,
                    9 => {
                        size = 8;
                        {
                            let place =
                                (viewer + field::ModelViewer_body) + field::ActorModel_parts;
                            self.put_u32(
                                place,
                                self.u32(place)
                                    | (self.i32((event + field::MotionEvent_args) + 0) as u32),
                            );
                        };
                    }
                    10 => {
                        size = 8;
                        {
                            let place =
                                (viewer + field::ModelViewer_body) + field::ActorModel_parts;
                            self.put_u32(
                                place,
                                self.u32(place) & !self.u32(event + field::MotionEvent_parts),
                            );
                        };
                    }
                    11 => size = 8,
                    12 => size = 8,
                    13 => size = 16,
                    42 => size = 20,
                    14 => size = 8,
                    15 => size = 8,
                    16 => size = 8,
                    17 => size = 8,
                    18 => size = 12,
                    19 => size = 12,
                    47 => size = 12,
                    20 => size = 16,
                    21 => size = 8,
                    22 => size = 12,
                    23 => size = 8,
                    24 => size = 8,
                    25 => size = 8,
                    26 => size = 12,
                    27 => size = 8,
                    28 => size = 8,
                    29 => size = 8,
                    30 => size = 8,
                    31 => size = 8,
                    32 => size = 8,
                    51 => size = 8,
                    33 => size = 8,
                    34 => size = 8,
                    35 => size = 8,
                    36 => size = 8,
                    37 => size = 8,
                    38 => size = 8,
                    39 => size = 8,
                    40 => size = 8,
                    41 => size = 8,
                    43 => size = 8,
                    44 => size = 8,
                    45 => size = 8,
                    46 => size = 8,
                    48 => size = 8,
                    49 => size = 8,
                    50 => size = 12,
                    52 => size = 12,
                    _ => {
                        return 0;
                    }
                }
            }
            self.put_i32(
                (viewer + field::ModelViewer_track) + field::MotionTrack_next,
                self.i32((viewer + field::ModelViewer_track) + field::MotionTrack_next) + size,
            );
            event = self.i32((viewer + field::ModelViewer_track) + field::MotionTrack_next);
        }
        1
    }
    pub(crate) fn viewerCamera(&self, y: f32) {
        self.put_f32(
            (self.i32(data::mapView) + field::ActorView_eye) + field::Vec4_x,
            0.0f32,
        );
        self.put_f32(
            (self.i32(data::mapView) + field::ActorView_eye) + field::Vec4_y,
            y,
        );
        self.put_f32(
            (self.i32(data::mapView) + field::ActorView_eye) + field::Vec4_z,
            -600.0f32,
        );
        self.put_f32(
            (self.i32(data::mapView) + field::ActorView_eye) + field::Vec4_w,
            1.0f32,
        );
        self.put_f32(
            (self.i32(data::mapView) + field::ActorView_lookAt) + field::Vec4_x,
            0.0f32,
        );
        self.put_f32(
            (self.i32(data::mapView) + field::ActorView_lookAt) + field::Vec4_y,
            y,
        );
        self.put_f32(
            (self.i32(data::mapView) + field::ActorView_lookAt) + field::Vec4_z,
            0.0f32,
        );
        self.put_f32(
            (self.i32(data::mapView) + field::ActorView_lookAt) + field::Vec4_w,
            1.0f32,
        );
    }
    pub(crate) fn clearViewerOffsets(&self, viewer: i32) {
        self.put_f32(
            (viewer + field::ModelViewer_eyeOffset) + field::Vec4_x,
            0.0f32,
        );
        self.put_f32(
            (viewer + field::ModelViewer_eyeOffset) + field::Vec4_y,
            0.0f32,
        );
        self.put_f32(
            (viewer + field::ModelViewer_eyeOffset) + field::Vec4_z,
            0.0f32,
        );
        self.put_f32(
            (viewer + field::ModelViewer_eyeOffset) + field::Vec4_w,
            1.0f32,
        );
        self.put_f32(
            (viewer + field::ModelViewer_focusOffset) + field::Vec4_x,
            0.0f32,
        );
        self.put_f32(
            (viewer + field::ModelViewer_focusOffset) + field::Vec4_y,
            0.0f32,
        );
        self.put_f32(
            (viewer + field::ModelViewer_focusOffset) + field::Vec4_z,
            0.0f32,
        );
        self.put_f32(
            (viewer + field::ModelViewer_focusOffset) + field::Vec4_w,
            1.0f32,
        );
    }
    pub(crate) fn offsetViewerCamera(&self, viewer: i32) {
        let mut focus: i32 = 0;
        let eye: i32 = self.i32(data::mapView) + field::ActorView_eye;
        self.addXYZ(eye, eye, viewer + field::ModelViewer_eyeOffset);
        focus = self.i32(data::mapView) + field::ActorView_lookAt;
        self.addXYZ(focus, focus, viewer + field::ModelViewer_focusOffset);
    }
    pub(crate) fn viewerDelta(&self, delta: i32) {
        let focus: i32 = self.i32(data::mapView) + field::ActorView_lookAt;
        let eye: i32 = self.i32(data::mapView) + field::ActorView_eye;
        self.subtractXYZ(delta, eye, focus);
    }
    pub(crate) fn restoreViewerFocus(&self) {
        let focus: i32 = self.i32(data::mapView) + field::ActorView_lookAt;
        let eye: i32 = self.i32(data::mapView) + field::ActorView_eye;
        self.addXYZ(eye, eye, focus);
    }
    pub(crate) fn changeViewerClip(&self, viewer: i32, archive: i32) {
        self.selectViewerTrack(
            viewer + field::ModelViewer_track,
            self.u32(viewer + field::ModelViewer_model) as i16,
            (self.i32(viewer + field::ModelViewer_clip) + 2) as i16,
        );
        self.put_i32(
            (viewer + field::ModelViewer_body) + field::ActorModel_clipStarted,
            0,
        );
        self.selectArchiveClip(
            viewer + field::ModelViewer_body,
            archive,
            (self.i32(viewer + field::ModelViewer_clip) + 2) as u32,
        );
        self.flagActiveParts(viewer + field::ModelViewer_body);
        self.put_i8(viewer + field::ModelViewer_playing, 0);
    }
    pub(crate) fn restartViewerClip(&self, viewer: i32, archive: i32) {
        if (self.u32((viewer + field::ModelViewer_body) + field::ActorModel_flags) & 4) != 0 {
            self.selectArchiveClip(
                viewer + field::ModelViewer_body,
                archive,
                (self.i32(viewer + field::ModelViewer_clip) + 2) as u32,
            );
            self.flagActiveParts(viewer + field::ModelViewer_body);
        }
    }
    pub(crate) fn updateModelViewer(&self, task: i32) {
        let locals = self.locals(320);
        let mut width: i32 = 0;
        let mut depth: i32 = 0;
        let mut count: i32 = 0;
        let mut spacing: i32 = 0;
        let mut archive: i32 = 0;
        let mut pressed: u32 = 0;
        let mut viewer: i32 = 0;
        let mut held: u32 = 0;
        let mut repeat: u32 = 0;
        let min = locals.at(0);
        let max = locals.at(16);
        let center = locals.at(32);
        let light = locals.at(48);
        let delta = locals.at(64);
        let turn = locals.at(80);
        let delta2 = locals.at(144);
        let turn2 = locals.at(160);
        let delta3 = locals.at(224);
        let turn3 = locals.at(240);
        let p = locals.at(304);
        let mut i: i32 = 0;
        let mut color: u32 = 0;
        let mut vertices: i32 = 0;
        viewer = task;
        pressed = self.u32(data::buttonsPressed);
        held = self.u32(data::buttonsHeld);
        repeat = self.u32(data::buttonPulse);
        self.memset(min, 0, 16);
        self.put_f32(min + 0, -100.0f32);
        self.put_f32(min + 4, 0.0f32);
        self.put_f32(min + 8, -100.0f32);
        self.put_f32(min + 12, 1.0f32);
        self.memset(max, 0, 16);
        self.put_f32(max + 0, 100.0f32);
        self.put_f32(max + 4, 0.0f32);
        self.put_f32(max + 8, 100.0f32);
        self.put_f32(max + 12, 1.0f32);
        self.memset(center, 0, 16);
        self.put_f32(center + 0, 0.0f32);
        let mut choice1 = self.i32(viewer + field::ModelViewer_step);
        'cases1: loop {
            match choice1 {
                0 => {
                    self.sceGuStart(0, data::frameCommands, 4096);
                    self.sceGuClearColor(0xffff4040);
                    self.sceGuClear(1);
                    self.sceGuFinish();
                    self.put_i32(viewer + field::ModelViewer_step, 10);
                    break 'cases1;
                }
                1 => {
                    self.put_i32(
                        viewer + field::ModelViewer_archiveSize,
                        self.readDiscHeader(0, data::viewerTablePath) as i32,
                    );
                    self.put_i32(
                        viewer + field::ModelViewer_archive,
                        self.gameAlloc(
                            (self.i32(viewer + field::ModelViewer_archiveSize) + 15) & !15,
                            0,
                        ),
                    );
                    self.put_i8(viewer + field::ModelViewer_ready, 0);
                    self.requestRead(
                        data::viewerTablePath,
                        self.i32(viewer + field::ModelViewer_archive),
                        0,
                        self.i32(viewer + field::ModelViewer_archiveSize),
                        viewer + field::ModelViewer_ready,
                    );
                    self.put_i32(viewer + field::ModelViewer_step, 2);
                    break 'cases1;
                }
                2 => {
                    if self.i8(viewer + field::ModelViewer_ready) != 0 {
                        self.put_i32(viewer + field::ModelViewer_step, 3);
                    }
                    break 'cases1;
                }
                10 => {
                    {
                        let place = data::gameFlags;
                        self.put_u32(place, self.u32(place) & ((!(0x1000000 | 0x800000)) as u32));
                    };
                    self.requestFade(5, 0x20000000);
                    self.put_i32(viewer + field::ModelViewer_step, 11);
                    break 'cases1;
                }
                11 => {
                    if self.fadeFinished() != 0 {
                        self.put_i32(viewer + field::ModelViewer_step, 12);
                    }
                    break 'cases1;
                }
                12 => {
                    if self.loadItemPack(69) != 0 {
                        self.put_i32(viewer + field::ModelViewer_step, 13);
                    }
                    break 'cases1;
                }
                13 => {
                    if self.modelAvailable(69) != 0 {
                        'cycle2: loop {
                            if self.itemModelAvailable(
                                69,
                                self.u32(viewer + field::ModelViewer_rightWeapon) as i32,
                            ) != 0
                            {
                                break 'cycle2;
                            }
                            self.put_u32(
                                viewer + field::ModelViewer_rightWeapon,
                                self.u32(viewer + field::ModelViewer_rightWeapon)
                                    .wrapping_add(1),
                            );
                        }
                        self.initItemModel(
                            viewer + field::ModelViewer_right,
                            69,
                            self.u32(viewer + field::ModelViewer_rightWeapon) as i32,
                        );
                        self.initItemModel(
                            viewer + field::ModelViewer_left,
                            69,
                            self.u32(viewer + field::ModelViewer_rightWeapon) as i32,
                        );
                        self.put_i32(viewer + field::ModelViewer_step, 14);
                        self.put_u32(
                            viewer + field::ModelViewer_rightWeapon,
                            self.put_u32(viewer + field::ModelViewer_leftWeapon, 1),
                        );
                    }
                    break 'cases1;
                }
                14 => {
                    if (repeat & 256) != 0 {
                        self.put_i32(
                            viewer + field::ModelViewer_modelIndex,
                            self.i32(viewer + field::ModelViewer_modelIndex)
                                .wrapping_sub(1),
                        );
                    }
                    if (repeat & 512) != 0 {
                        self.put_i32(
                            viewer + field::ModelViewer_modelIndex,
                            self.i32(viewer + field::ModelViewer_modelIndex)
                                .wrapping_add(1),
                        );
                    }
                    if (repeat & 256) != 0 {
                        self.put_i32(
                            viewer + field::ModelViewer_motionIndex,
                            self.i32(viewer + field::ModelViewer_motionIndex)
                                .wrapping_sub(1),
                        );
                    }
                    if (repeat & 512) != 0 {
                        self.put_i32(
                            viewer + field::ModelViewer_motionIndex,
                            self.i32(viewer + field::ModelViewer_motionIndex)
                                .wrapping_add(1),
                        );
                    }
                    if self.i32(viewer + field::ModelViewer_modelIndex) < 0 {
                        self.put_i32(
                            viewer + field::ModelViewer_modelIndex,
                            (54 as u32).wrapping_sub(2) as i32,
                        );
                    }
                    if (self.i32(viewer + field::ModelViewer_modelIndex) as u32)
                        > (54 as u32).wrapping_sub(2)
                    {
                        self.put_i32(viewer + field::ModelViewer_modelIndex, 0);
                    }
                    if self.i32(viewer + field::ModelViewer_motionIndex) < 0 {
                        self.put_i32(
                            viewer + field::ModelViewer_motionIndex,
                            (54 as u32).wrapping_sub(2) as i32,
                        );
                    }
                    if (self.i32(viewer + field::ModelViewer_motionIndex) as u32)
                        > (54 as u32).wrapping_sub(2)
                    {
                        self.put_i32(viewer + field::ModelViewer_motionIndex, 0);
                    }
                    self.put_i32(
                        viewer + field::ModelViewer_motionSize,
                        self.i32(
                            ((data::modelFiles
                                + (self.u8(data::viewerModels
                                    + self.i32(viewer + field::ModelViewer_motionIndex) * 1)
                                    as i32)
                                    * 24)
                                + field::ModelFiles_motion)
                                + field::ArchiveRange_size,
                        ),
                    );
                    if (self.i32(viewer + field::ModelViewer_motionSize) != 0)
                        && ((pressed & 8192) != 0)
                    {
                        self.put_i32(viewer + field::ModelViewer_step, 15);
                        self.put_u32(
                            viewer + field::ModelViewer_model,
                            self.u8(data::viewerModels
                                + self.i32(viewer + field::ModelViewer_modelIndex) * 1)
                                as u32,
                        );
                        self.put_u32(
                            viewer + field::ModelViewer_motion,
                            self.u8(data::viewerModels
                                + self.i32(viewer + field::ModelViewer_motionIndex) * 1)
                                as u32,
                        );
                    }
                    break 'cases1;
                }
                15 => {
                    if self.requestModelResource(self.u32(viewer + field::ModelViewer_model) as i32)
                        != 0
                    {
                        self.put_i32(viewer + field::ModelViewer_step, 16);
                    }
                    break 'cases1;
                }
                16 => {
                    if self.loadActorModel(
                        viewer + field::ModelViewer_body,
                        self.u32(viewer + field::ModelViewer_model) as i32,
                        0,
                    ) != 0
                    {
                        self.put_i32(viewer + field::ModelViewer_step, 17);
                    }
                    break 'cases1;
                }
                17 => {
                    self.put_i32(
                        viewer + field::ModelViewer_motionSize,
                        (self.i32(viewer + field::ModelViewer_motionSize) + 2047) & !2047,
                    );
                    self.put_i32(
                        viewer + field::ModelViewer_motionData,
                        self.gameAlloc(self.i32(viewer + field::ModelViewer_motionSize), 0),
                    );
                    self.put_i8(viewer + field::ModelViewer_ready, 0);
                    self.put_i32(viewer + field::ModelViewer_step, 18);
                    break 'cases1;
                }
                18 => {
                    if self.requestRead(
                        data::viewerArchivePath,
                        self.i32(viewer + field::ModelViewer_motionData),
                        self.i32(
                            ((data::modelFiles
                                + (self.u32(viewer + field::ModelViewer_motion) as i32) * 24)
                                + field::ModelFiles_motion)
                                + field::ArchiveRange_offset,
                        ),
                        self.i32(
                            ((data::modelFiles
                                + (self.u32(viewer + field::ModelViewer_motion) as i32) * 24)
                                + field::ModelFiles_motion)
                                + field::ArchiveRange_size,
                        ),
                        viewer + field::ModelViewer_ready,
                    ) > 0
                    {
                        self.put_i32(viewer + field::ModelViewer_step, 19);
                    }
                    break 'cases1;
                }
                19 => {
                    if !(self.i8(viewer + field::ModelViewer_ready) != 0) {
                        break 'cases1;
                    }
                    archive = self.i32(viewer + field::ModelViewer_motionData);
                    self.relocateModelArchive(archive);
                    self.put_i32(
                        viewer + field::ModelViewer_clipCount,
                        self.i32(archive + field::ModelArchive_count),
                    );
                    self.put_i32(viewer + field::ModelViewer_clip, 0);
                    self.selectArchiveClip(
                        viewer + field::ModelViewer_body,
                        archive,
                        self.i32(viewer + field::ModelViewer_clip) as u32,
                    );
                    self.sampleCurrentClip(viewer + field::ModelViewer_body);
                    {
                        let place = (viewer + field::ModelViewer_body) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 1);
                    };
                    {
                        let place = (viewer + field::ModelViewer_body) + field::ActorModel_flags;
                        self.put_u32(place, self.u32(place) | 4);
                    };
                    self.put_i32(viewer + field::ModelViewer_step, 20);
                    choice1 = 20;
                    continue 'cases1;
                }
                20 => {
                    self.put_u16(
                        (viewer + field::ModelViewer_body) + field::ActorModel_detail,
                        128,
                    );
                    self.zeroVector(
                        (viewer + field::ModelViewer_body) + field::ActorModel_rotation,
                    );
                    self.defaultVector(
                        (viewer + field::ModelViewer_body) + field::ActorModel_position,
                    );
                    self.memset(light, 0, 12);
                    self.put_f32(light + 0, 10.0f32);
                    self.put_f32(light + 4, 10.0f32);
                    self.put_f32(light + 8, 0.0f32);
                    self.sceGuLight(0, 0, 2, light);
                    self.sceGuLightColor(0, 2, 0xffffffff);
                    self.sceGuEnable(11);
                    self.sceGuEnable(10);
                    self.sceGuAmbient(0xff404040);
                    self.viewerCamera(-80.0f32);
                    self.put_f32(
                        self.i32(data::mapView) + field::ActorView_reserved6C,
                        800.0f32,
                    );
                    self.put_f32(
                        self.i32(data::mapView) + field::ActorView_reserved7C,
                        0.0f32,
                    );
                    self.put_f32(
                        self.i32(data::mapView) + field::ActorView_distance,
                        800.0f32,
                    );
                    self.clearViewerOffsets(viewer);
                    self.put_f32(viewer + field::ModelViewer_pitch, 0.0f32);
                    self.put_f32(viewer + field::ModelViewer_yaw, 0.0f32);
                    self.geFogRange(1600.0f32, 2400.0f32, 0xff202020);
                    self.geFogRange(1400.0f32, 1600.0f32, 0xff202020);
                    self.put_f32(data::mapDrawDistance, 1600.0f32);
                    if self.i32(
                        (data::viewerWeapons
                            + self.i32(viewer + field::ModelViewer_modelIndex) * 8)
                            + field::Local_right,
                    ) != 0
                    {
                        {
                            let place = viewer + field::ModelViewer_rightFlags;
                            self.put_u32(place, self.u32(place) & ((!2) as u32));
                        };
                        {
                            let place = viewer + field::ModelViewer_rightFlags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                    } else {
                        {
                            let place = viewer + field::ModelViewer_rightFlags;
                            self.put_u32(place, self.u32(place) | 2);
                        };
                        {
                            let place = viewer + field::ModelViewer_rightFlags;
                            self.put_u32(place, self.u32(place) & ((!1) as u32));
                        };
                    }
                    if self.i32(
                        (data::viewerWeapons
                            + self.i32(viewer + field::ModelViewer_modelIndex) * 8)
                            + field::Local_left,
                    ) != 0
                    {
                        {
                            let place = viewer + field::ModelViewer_leftFlags;
                            self.put_u32(place, self.u32(place) & ((!2) as u32));
                        };
                        {
                            let place = viewer + field::ModelViewer_leftFlags;
                            self.put_u32(place, self.u32(place) | 1);
                        };
                    } else {
                        {
                            let place = viewer + field::ModelViewer_leftFlags;
                            self.put_u32(place, self.u32(place) | 2);
                        };
                        {
                            let place = viewer + field::ModelViewer_leftFlags;
                            self.put_u32(place, self.u32(place) & ((!1) as u32));
                        };
                    }
                    self.put_i16((viewer + field::ModelViewer_reserved22F8) + 0, 0);
                    self.put_i16((viewer + field::ModelViewer_reserved22F8) + 2, 0);
                    self.put_i16((viewer + field::ModelViewer_reserved22F8) + 4, 0);
                    self.put_i32(viewer + field::ModelViewer_reserved22F4, 0);
                    self.put_i32(viewer + field::ModelViewer_clip, 0);
                    self.put_i8(viewer + field::ModelViewer_playing, 0);
                    self.put_i32(viewer + field::ModelViewer_previousClip, 0);
                    self.put_i32(viewer + field::ModelViewer_step, 21);
                    break 'cases1;
                    choice1 = 21;
                    continue 'cases1;
                }
                21 => {
                    archive = self.i32(viewer + field::ModelViewer_motionData);
                    self.relocateModelArchive(archive);
                    if (held & 8) != 0 {
                        if (pressed & 256) != 0 {
                            self.put_i32(viewer + field::ModelViewer_step, 22);
                            break 'cases1;
                        }
                        if (pressed & 512) != 0 {
                            self.put_i32(viewer + field::ModelViewer_step, 23);
                            break 'cases1;
                        }
                    } else {
                        if ((self.u32(data::buttonsPressed) & 256) != 0)
                            && ((self.u32(data::buttonsPressed) & 0x8000) != 0)
                        {
                            {
                                let place =
                                    (viewer + field::ModelViewer_body) + field::ActorModel_parts;
                                self.put_u32(place, self.u32(place) ^ 255);
                            };
                        }
                        if (held & 0x4000) != 0 {
                            {
                                let place = (viewer + field::ModelViewer_eyeOffset) + field::Vec4_y;
                                self.put_f32(
                                    place,
                                    self.f32(place)
                                        - (((self
                                            .i8((data::stickPosition + field::StickPosition_axis)
                                                + 1)
                                            as i32)
                                            - 4) as f32),
                                );
                            };
                            {
                                let place =
                                    (viewer + field::ModelViewer_focusOffset) + field::Vec4_y;
                                self.put_f32(
                                    place,
                                    self.f32(place)
                                        - (((self
                                            .i8((data::stickPosition + field::StickPosition_axis)
                                                + 1)
                                            as i32)
                                            - 4) as f32),
                                );
                            };
                            {
                                let place = (viewer + field::ModelViewer_eyeOffset) + field::Vec4_x;
                                self.put_f32(
                                    place,
                                    self.f32(place)
                                        + (((self
                                            .i8((data::stickPosition + field::StickPosition_axis)
                                                + 0)
                                            as i32)
                                            - 4) as f32),
                                );
                            };
                            {
                                let place =
                                    (viewer + field::ModelViewer_focusOffset) + field::Vec4_x;
                                self.put_f32(
                                    place,
                                    self.f32(place)
                                        + (((self
                                            .i8((data::stickPosition + field::StickPosition_axis)
                                                + 0)
                                            as i32)
                                            - 4) as f32),
                                );
                            };
                        } else {
                            {
                                let place = viewer + field::ModelViewer_pitch;
                                self.put_f32(
                                    place,
                                    self.f32(place)
                                        - (0.01745329238474369f32
                                            * (((self.i8((data::stickPosition
                                                + field::StickPosition_axis)
                                                + 1)
                                                as i32)
                                                - 4)
                                                as f32)),
                                );
                            };
                            if self.f32(viewer + field::ModelViewer_pitch)
                                < (-3.1415927410125732f32 / 4.0f32)
                            {
                                self.put_f32(
                                    viewer + field::ModelViewer_pitch,
                                    -3.1415927410125732f32 / 4.0f32,
                                );
                            }
                            if self.f32(viewer + field::ModelViewer_pitch)
                                > (3.1415927410125732f32 / 4.0f32)
                            {
                                self.put_f32(
                                    viewer + field::ModelViewer_pitch,
                                    3.1415927410125732f32 / 4.0f32,
                                );
                            }
                            {
                                let place = viewer + field::ModelViewer_yaw;
                                self.put_f32(
                                    place,
                                    self.f32(place)
                                        + (0.01745329238474369f32
                                            * (((self.i8((data::stickPosition
                                                + field::StickPosition_axis)
                                                + 0)
                                                as i32)
                                                - 4)
                                                as f32)),
                                );
                            };
                            if self.f32(viewer + field::ModelViewer_yaw) < 0.0f32 {
                                {
                                    let place = viewer + field::ModelViewer_yaw;
                                    self.put_f32(place, self.f32(place) + 6.2831854820251465f32);
                                };
                            }
                            if self.f32(viewer + field::ModelViewer_yaw) > 6.2831854820251465f32 {
                                {
                                    let place = viewer + field::ModelViewer_yaw;
                                    self.put_f32(place, self.f32(place) - 6.2831854820251465f32);
                                };
                            }
                        }
                        if (held & 16) != 0 {
                            {
                                let place = (viewer + field::ModelViewer_eyeOffset) + field::Vec4_z;
                                self.put_f32(place, self.f32(place) - 10.0f32);
                            };
                        }
                        if (held & 64) != 0 {
                            {
                                let place = (viewer + field::ModelViewer_eyeOffset) + field::Vec4_z;
                                self.put_f32(place, self.f32(place) + 10.0f32);
                            };
                        }
                        if self.f32((viewer + field::ModelViewer_eyeOffset) + field::Vec4_z)
                            < -1000.0f32
                        {
                            self.put_f32(
                                (viewer + field::ModelViewer_eyeOffset) + field::Vec4_z,
                                -1000.0f32,
                            );
                        } else if self.f32((viewer + field::ModelViewer_eyeOffset) + field::Vec4_z)
                            > 200.0f32
                        {
                            self.put_f32(
                                (viewer + field::ModelViewer_eyeOffset) + field::Vec4_z,
                                200.0f32,
                            );
                        } else if (held & 4096) != 0 {
                            if (self.u32(data::buttonsPressed) & 256) != 0 {
                                self.put_u32(
                                    viewer + field::ModelViewer_leftWeapon,
                                    self.u32(viewer + field::ModelViewer_leftWeapon)
                                        .wrapping_add(1),
                                );
                                if (self.u32(viewer + field::ModelViewer_leftWeapon) as i32) >= 41 {
                                    self.put_u32(viewer + field::ModelViewer_leftWeapon, 0);
                                }
                            }
                            if (self.u32(data::buttonsPressed) & 512) != 0 {
                                self.put_u32(
                                    viewer + field::ModelViewer_rightWeapon,
                                    self.u32(viewer + field::ModelViewer_rightWeapon)
                                        .wrapping_add(1),
                                );
                                if (self.u32(viewer + field::ModelViewer_rightWeapon) as i32) >= 41
                                {
                                    self.put_u32(viewer + field::ModelViewer_rightWeapon, 0);
                                }
                            }
                        } else {
                            if (pressed & 256) != 0 {
                                if (held & 0x4000) != 0 {
                                    {
                                        let place = viewer + field::ModelViewer_clip;
                                        self.put_i32(place, self.i32(place) - 10);
                                    };
                                } else {
                                    self.put_i32(
                                        viewer + field::ModelViewer_clip,
                                        self.i32(viewer + field::ModelViewer_clip).wrapping_sub(1),
                                    );
                                }
                                if self.i32(viewer + field::ModelViewer_clip) < 0 {
                                    {
                                        let place = viewer + field::ModelViewer_clip;
                                        self.put_i32(
                                            place,
                                            self.i32(place)
                                                + self.i32(viewer + field::ModelViewer_clipCount),
                                        );
                                    };
                                }
                                self.changeViewerClip(viewer, archive);
                            }
                            if (pressed & 512) != 0 {
                                if (held & 0x4000) != 0 {
                                    {
                                        let place = viewer + field::ModelViewer_clip;
                                        self.put_i32(place, self.i32(place) + 10);
                                    };
                                } else {
                                    self.put_i32(
                                        viewer + field::ModelViewer_clip,
                                        self.i32(viewer + field::ModelViewer_clip).wrapping_add(1),
                                    );
                                }
                                if self.i32(viewer + field::ModelViewer_clip)
                                    > (self.i32(viewer + field::ModelViewer_clipCount) - 1)
                                {
                                    {
                                        let place = viewer + field::ModelViewer_clip;
                                        self.put_i32(
                                            place,
                                            self.i32(place)
                                                - self.i32(viewer + field::ModelViewer_clipCount),
                                        );
                                    };
                                }
                                self.changeViewerClip(viewer, archive);
                            }
                        }
                        if (pressed & 8192) != 0 {
                            self.restartViewerClip(viewer, archive);
                            {
                                let place = viewer + field::ModelViewer_playing;
                                self.put_i8(place, ((self.i8(place) as i32) ^ 1) as i8);
                            };
                        }
                        if (repeat & 0x8000) != 0 {
                            self.restartViewerClip(viewer, archive);
                            self.put_i8(viewer + field::ModelViewer_playing, 0);
                            self.put_i8(viewer + field::ModelViewer_singleStep, 1);
                        } else {
                            self.put_i8(viewer + field::ModelViewer_singleStep, 0);
                        }
                        self.viewerCamera(-80.0f32);
                        self.offsetViewerCamera(viewer);
                        self.memset(delta, 0, 16);
                        self.put_f32(delta + 0, 0.0f32);
                        self.put_f32(delta + 4, 0.0f32);
                        self.put_f32(delta + 8, 0.0f32);
                        self.put_f32(delta + 12, 1.0f32);
                        self.viewerDelta(delta);
                        self.rotateMatrixX(
                            turn,
                            data::identityMatrix,
                            if self.f32(viewer + field::ModelViewer_pitch) < 0.0f32 {
                                6.2831854820251465f32 + self.f32(viewer + field::ModelViewer_pitch)
                            } else {
                                self.f32(viewer + field::ModelViewer_pitch)
                            },
                        );
                        self.loadBoundsTransform(turn);
                        self.transformCorner(self.i32(data::mapView) + field::ActorView_eye, delta);
                        self.restoreViewerFocus();
                        self.memset(delta2, 0, 16);
                        self.put_f32(delta2 + 0, 0.0f32);
                        self.put_f32(delta2 + 4, 0.0f32);
                        self.put_f32(delta2 + 8, 0.0f32);
                        self.put_f32(delta2 + 12, 1.0f32);
                        self.viewerDelta(delta2);
                        self.rotateMatrixY(
                            turn2,
                            data::identityMatrix,
                            self.f32(viewer + field::ModelViewer_yaw),
                        );
                        self.loadBoundsTransform(turn2);
                        self.transformCorner(
                            self.i32(data::mapView) + field::ActorView_eye,
                            delta2,
                        );
                        self.restoreViewerFocus();
                        if ((self.u32(data::buttonsPressed) & 0x4000) != 0)
                            && ((self.u32(data::buttonsPressed) & 0x8000) != 0)
                        {
                            self.memset(delta3, 0, 16);
                            self.put_f32(delta3 + 0, 0.0f32);
                            self.put_f32(delta3 + 4, 0.0f32);
                            self.put_f32(delta3 + 8, 0.0f32);
                            self.put_f32(delta3 + 12, 1.0f32);
                            self.clearViewerOffsets(viewer);
                            self.viewerCamera(0.0f32);
                            self.offsetViewerCamera(viewer);
                            self.put_f32(viewer + field::ModelViewer_pitch, 0.0f32);
                            self.put_f32(viewer + field::ModelViewer_yaw, 0.0f32);
                            self.viewerDelta(delta3);
                            self.rotateMatrixX(
                                turn3,
                                data::identityMatrix,
                                self.f32(viewer + field::ModelViewer_pitch),
                            );
                            self.rotateMatrixY(
                                turn3,
                                turn3,
                                self.f32(viewer + field::ModelViewer_yaw),
                            );
                            self.loadBoundsTransform(turn3);
                            self.transformCorner(
                                self.i32(data::mapView) + field::ActorView_eye,
                                delta3,
                            );
                            self.restoreViewerFocus();
                        }
                        self.sprintf(
                            data::viewerText,
                            data::viewerMotionFormat,
                            &[
                                (self.i32(viewer + field::ModelViewer_clip) + 2) as i32,
                                (self.i32(viewer + field::ModelViewer_clipCount) + 1) as i32,
                            ],
                        );
                        self.sprintf(
                            data::viewerText,
                            data::viewerFrameFormat,
                            &[
                                self.i32(
                                    (viewer + field::ModelViewer_body) + field::ActorModel_frame,
                                ),
                                (self.f32(
                                    (viewer + field::ModelViewer_body)
                                        + field::ActorModel_motionLength,
                                ) as i32),
                            ],
                        );
                        self.sprintf(
                            data::viewerText,
                            data::viewerSpeedFormat,
                            &[self
                                .f32(
                                    viewer
                                        + field::ModelViewer_body
                                        + field::ActorModel_motionSpeed,
                                )
                                .to_bits() as i32],
                        );
                        self.sprintf(
                            data::viewerText,
                            data::viewerWeaponFormat,
                            &[
                                self.u32(viewer + field::ModelViewer_leftWeapon) as i32,
                                self.u32(viewer + field::ModelViewer_rightWeapon) as i32,
                            ],
                        );
                    }
                    self.advanceViewerTrack(viewer);
                    if (self.itemModelAvailable(
                        69,
                        self.u32(viewer + field::ModelViewer_rightWeapon) as i32,
                    ) != 0)
                        && ((self.u32(viewer + field::ModelViewer_rightFlags) & 1) != 0)
                    {
                        self.put_i32(
                            (viewer + field::ModelViewer_right) + field::ItemModel_parent,
                            viewer + field::ModelViewer_body,
                        );
                        self.put_u16(
                            (viewer + field::ModelViewer_right) + field::ItemModel_joint,
                            5,
                        );
                        self.selectItemModel(
                            viewer + field::ModelViewer_right,
                            self.u32(viewer + field::ModelViewer_rightWeapon) as i32,
                        );
                        self.updateItemModel(viewer + field::ModelViewer_right, 2);
                    }
                    if (self.itemModelAvailable(
                        69,
                        self.u32(viewer + field::ModelViewer_leftWeapon) as i32,
                    ) != 0)
                        && ((self.u32(viewer + field::ModelViewer_leftFlags) & 1) != 0)
                    {
                        self.put_i32(
                            (viewer + field::ModelViewer_left) + field::ItemModel_parent,
                            viewer + field::ModelViewer_body,
                        );
                        self.put_u16(
                            (viewer + field::ModelViewer_left) + field::ItemModel_joint,
                            7,
                        );
                        self.selectItemModel(
                            viewer + field::ModelViewer_left,
                            self.u32(viewer + field::ModelViewer_leftWeapon) as i32,
                        );
                        self.updateItemModel(viewer + field::ModelViewer_left, 2);
                    }
                    if self.i32(viewer + field::ModelViewer_previousClip)
                        != self.i32(viewer + field::ModelViewer_clip)
                    {
                        if (self.u32(viewer + field::ModelViewer_rightFlags) & 2) != 0 {
                            {
                                let place = viewer + field::ModelViewer_rightFlags;
                                self.put_u32(place, self.u32(place) & ((!1) as u32));
                            };
                        }
                        if (self.u32(viewer + field::ModelViewer_leftFlags) & 2) != 0 {
                            {
                                let place = viewer + field::ModelViewer_leftFlags;
                                self.put_u32(place, self.u32(place) & ((!1) as u32));
                            };
                        }
                    }
                    if (self.i8(viewer + field::ModelViewer_playing) != 0)
                        || (self.i8(viewer + field::ModelViewer_singleStep) != 0)
                    {
                        self.put_i32(
                            (viewer + field::ModelViewer_body) + field::ActorModel_clipStarted,
                            0,
                        );
                        self.sampleCurrentClip(viewer + field::ModelViewer_body);
                        if (self.u32((viewer + field::ModelViewer_body) + field::ActorModel_flags)
                            & 4)
                            != 0
                        {
                            self.put_i8(viewer + field::ModelViewer_playing, 0);
                        }
                    }
                    self.updateActorModel(viewer + field::ModelViewer_body, 2);
                    count = 0;
                    spacing = 50;
                    width = 20;
                    depth = 20;
                    self.setDepthMode(1, 0);
                    self.setBlendMode(0);
                    vertices = self.colorVertices();
                    i = 0;
                    'cycle3: while i < width {
                        self.put_f32(p + field::Vec4_x, (spacing * (i - (width / 2))) as f32);
                        self.put_f32(p + field::Vec4_y, 0.0f32);
                        self.put_f32(p + field::Vec4_z, (spacing * (-depth / 2)) as f32);
                        count = count.wrapping_add(1);
                        color = 0xffffffff;
                        self.putLineVertex(
                            {
                                let prior_value = vertices;
                                vertices = prior_value.wrapping_add(16);
                                prior_value
                            },
                            self.f32(p + field::Vec4_x),
                            self.f32(p + field::Vec4_y),
                            self.f32(p + field::Vec4_z),
                            color,
                        );
                        self.put_f32(p + field::Vec4_x, (spacing * (i - (width / 2))) as f32);
                        self.put_f32(p + field::Vec4_y, 0.0f32);
                        self.put_f32(p + field::Vec4_z, (spacing * (depth / 2)) as f32);
                        count = count.wrapping_add(1);
                        color = 0xffffffff;
                        self.putLineVertex(
                            {
                                let prior_value = vertices;
                                vertices = prior_value.wrapping_add(16);
                                prior_value
                            },
                            self.f32(p + field::Vec4_x),
                            self.f32(p + field::Vec4_y),
                            self.f32(p + field::Vec4_z),
                            color,
                        );
                        i = i.wrapping_add(1);
                    }
                    i = 0;
                    'cycle4: while i < depth {
                        self.put_f32(p + field::Vec4_x, (spacing * (-width / 2)) as f32);
                        self.put_f32(p + field::Vec4_y, 0.0f32);
                        self.put_f32(p + field::Vec4_z, (spacing * (i - (depth / 2))) as f32);
                        count = count.wrapping_add(1);
                        color = 0xffffffff;
                        self.putLineVertex(
                            {
                                let prior_value = vertices;
                                vertices = prior_value.wrapping_add(16);
                                prior_value
                            },
                            self.f32(p + field::Vec4_x),
                            self.f32(p + field::Vec4_y),
                            self.f32(p + field::Vec4_z),
                            color,
                        );
                        self.put_f32(p + field::Vec4_x, (spacing * (width / 2)) as f32);
                        self.put_f32(p + field::Vec4_y, 0.0f32);
                        self.put_f32(p + field::Vec4_z, (spacing * (i - (depth / 2))) as f32);
                        count = count.wrapping_add(1);
                        color = 0xffffffff;
                        self.putLineVertex(
                            {
                                let prior_value = vertices;
                                vertices = prior_value.wrapping_add(16);
                                prior_value
                            },
                            self.f32(p + field::Vec4_x),
                            self.f32(p + field::Vec4_y),
                            self.f32(p + field::Vec4_z),
                            color,
                        );
                        i = i.wrapping_add(1);
                    }
                    self.put_f32(p + field::Vec4_x, 0.0f32);
                    self.put_f32(p + field::Vec4_y, -30.0f32);
                    self.put_f32(p + field::Vec4_z, 0.0f32);
                    count = count.wrapping_add(1);
                    color = 0xff0000ff;
                    self.putLineVertex(
                        {
                            let prior_value = vertices;
                            vertices = prior_value.wrapping_add(16);
                            prior_value
                        },
                        self.f32(p + field::Vec4_x),
                        self.f32(p + field::Vec4_y),
                        self.f32(p + field::Vec4_z),
                        color,
                    );
                    self.put_f32(p + field::Vec4_x, 0.0f32);
                    self.put_f32(p + field::Vec4_y, 30.0f32);
                    self.put_f32(p + field::Vec4_z, 0.0f32);
                    count = count.wrapping_add(1);
                    color = 0xff0000ff;
                    self.putLineVertex(
                        {
                            let prior_value = vertices;
                            vertices = prior_value.wrapping_add(16);
                            prior_value
                        },
                        self.f32(p + field::Vec4_x),
                        self.f32(p + field::Vec4_y),
                        self.f32(p + field::Vec4_z),
                        color,
                    );
                    self.sceGuSetMatrix(2, data::identityMatrix);
                    self.drawColorLines(count);
                    self.put_i32(
                        viewer + field::ModelViewer_previousClip,
                        self.i32(viewer + field::ModelViewer_clip),
                    );
                    break 'cases1;
                }
                22 => {
                    self.releaseActorModel(viewer + field::ModelViewer_body);
                    self.releaseModelResource(self.u32(viewer + field::ModelViewer_model) as i32);
                    self.gameFree(self.i32(viewer + field::ModelViewer_motionData));
                    self.put_i32(viewer + field::ModelViewer_step, 14);
                    break 'cases1;
                }
                23 => {
                    self.sceGuStart(0, data::frameCommands, 4096);
                    self.sceGuClearColor(0);
                    self.sceGuClear(1);
                    self.sceGuFinish();
                    self.put_i32(self.i32(viewer + field::ModelViewer_parent), 2);
                    self.releaseActorModel(viewer + field::ModelViewer_body);
                    self.releaseModelResources();
                    self.gameFree(self.i32(viewer + field::ModelViewer_motionData));
                    self.endTask(viewer + field::ModelViewer_task);
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn selectViewerTrack(&self, track: i32, model: i16, clip: i16) {
        self.selectMotionTrack(track, model, clip);
    }
}
