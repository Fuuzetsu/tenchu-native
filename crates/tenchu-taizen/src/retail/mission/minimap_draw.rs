use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn drawMiniMap(&self, screen: i32) {
        let locals = self.locals(48);
        let markerIds = locals.at(0);
        let yaw = locals.at(16);
        let position = locals.at(32);
        let mut layers: i32 = 0;
        let mut depth: i32 = 0;
        let mut width: i32 = 0;
        let mut layer: i32 = 0;
        let mut i: i32 = 0;
        let mut x: i32 = 0;
        let mut px: i16 = 0;
        let mut py: i16 = 0;
        let mut vertex: i32 = 0;
        let mut item: i32 = 0;
        let mut player: i32 = 0;
        let mut color: u32 = 0;
        self.memset(markerIds, 0, 4);
        self.put_i16(markerIds + 0, 91);
        self.put_i16(markerIds + 2, -1);
        if ((((self.u16(data::sceneFlags) as i32) & 1) != 0)
            || ((self.u32(data::stageExitFlags) & 0x772f4) == 4))
            || ((self.u32(data::stageExitFlags) & 8) != 0)
        {
            return;
        }
        if !(self.i32(data::markerMode) != 0) {
            if (!(self.i32(screen + field::MiniMap_editorMode) != 0)
                && !(self.i32(screen + field::MiniMap_enabled) != 0))
                || ((self.i32(screen + field::MiniMap_editorMode) != 0)
                    && (self.i32(self.i32(screen + field::MiniMap_editorMode)) != 1))
            {
                return;
            }
            if !(self.i32(data::primaryPlayer) != 0)
                && !(self.i32(screen + field::MiniMap_editorMode) != 0)
            {
                return;
            }
        }
        if self.i32(screen + field::MiniMap_toggled) != 0 {
            self.playSound(44, 4095, 4095);
        }
        layers = self.u8(self.i32(data::mapData) + field::MapData_layers) as i32;
        depth = self.u8(data::stageMap + field::MapData_depth) as i32;
        width = self.u8(data::stageMap + field::MapData_width) as i32;
        if self.i32(screen + field::MiniMap_editorMode) != 0 {
            layer = self.i32(self.i32(screen + field::MiniMap_editorLayer));
        } else {
            if self.f32(
                ((self.i32(data::primaryPlayer) + 80) + field::Actor_collisionCenter)
                    + field::Vec4_y,
            ) > 20.0f32
            {
                layer = 0;
            } else if self.f32(
                ((self.i32(data::primaryPlayer) + 80) + field::Actor_collisionCenter)
                    + field::Vec4_y,
            ) > -580.0f32
            {
                layer = 1;
            } else if self.f32(
                ((self.i32(data::primaryPlayer) + 80) + field::Actor_collisionCenter)
                    + field::Vec4_y,
            ) > -980.0f32
            {
                layer = 2;
            } else {
                layer = 3
            }
            if layer >= layers {
                layer = layers - 1;
            }
        }
        if self.i32(screen + field::MiniMap_editorMode) != 0 {
            vertex = self.screenVertices();
            px = 8;
            i = 0;
            'cycle1: while i < depth {
                py = 6;
                x = 0;
                'cycle2: while x < width {
                    py = ((py as i32) + 2) as i16;
                    self.setScreenVertex(
                        {
                            let prior_value = vertex;
                            vertex = prior_value.wrapping_add(12);
                            prior_value
                        },
                        px,
                        py,
                        0,
                        self.u32(
                            (screen + field::MiniMap_colors) + self.tileIndex(layer, i, x) * 4,
                        ),
                    );
                    self.setScreenVertex(
                        {
                            let prior_value = vertex;
                            vertex = prior_value.wrapping_add(12);
                            prior_value
                        },
                        ((px as i32) + 2) as i16,
                        ((py as i32) + 2) as i16,
                        0,
                        self.u32(
                            (screen + field::MiniMap_colors) + self.tileIndex(layer, i, x) * 4,
                        ),
                    );
                    x = x.wrapping_add(1);
                }
                px = ((px as i32) + 2) as i16;
                i = i.wrapping_add(1);
            }
            self.drawScreenRects((depth * width) * 2);
        } else {
            vertex = self.screenVertices();
            px = (240 - ((self.u8(data::stageMap + field::MapData_depth) as i32) * 2)) as i16;
            i = 0;
            'cycle3: while i < depth {
                py = (136 - ((self.u8(data::stageMap + field::MapData_width) as i32) * 2)) as i16;
                x = 0;
                'cycle4: while x < width {
                    py = ((py as i32) + 4) as i16;
                    self.setScreenVertex(
                        {
                            let prior_value = vertex;
                            vertex = prior_value.wrapping_add(12);
                            prior_value
                        },
                        px,
                        py,
                        0,
                        self.u32(
                            (screen + field::MiniMap_colors) + self.tileIndex(layer, i, x) * 4,
                        ),
                    );
                    self.setScreenVertex(
                        {
                            let prior_value = vertex;
                            vertex = prior_value.wrapping_add(12);
                            prior_value
                        },
                        ((px as i32) + 4) as i16,
                        ((py as i32) + 4) as i16,
                        0,
                        self.u32(
                            (screen + field::MiniMap_colors) + self.tileIndex(layer, i, x) * 4,
                        ),
                    );
                    x = x.wrapping_add(1);
                }
                px = ((px as i32) + 4) as i16;
                i = i.wrapping_add(1);
            }
            self.drawScreenRects((depth * width) * 2);
        }
        if self.i32(screen + field::MiniMap_editorMode) != 0 {
            return;
        }
        self.setFontSize(4, 4);
        self.bindTexture(11);
        self.sceGuDisable(5);
        self.setBlendMode(1);
        if !(self.i32(data::markerMode) != 0) && ((self.i16(data::difficulty) as i32) <= 0) {
            item = self.i32(self.i32(data::itemPool) + field::ItemPool_tail);
            'cycle5: while item != 0 {
                if layer
                    >= self.miniMapLayer(self.f32(
                        (((item + field::HeldObject_hit) + 80) + field::Hitbox_position)
                            + field::Vec4_y,
                    ))
                {
                    if ((self.i16((item + field::HeldObject_hit) + field::Hitbox_id) as i32)
                        == 0x2718)
                        && ((self.u32(item + field::HeldObject_flags) & 4) != 0)
                    {
                        item = self.i32(
                            ((item + field::HeldObject_hit) + field::Hitbox_task)
                                + field::Task_prev,
                        );
                        continue 'cycle5;
                    }
                    if (self.i16((item + field::HeldObject_hit) + field::Hitbox_id) as i32)
                        == 0x2774
                    {
                        self.drawMiniMapMarker(
                            1,
                            self.miniMapMarkerColor(
                                0x80ffff24,
                                ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                            ),
                            self.f32(
                                (((item + field::HeldObject_hit) + 80) + field::Hitbox_position)
                                    + field::Vec4_x,
                            ),
                            self.f32(
                                (((item + field::HeldObject_hit) + 80) + field::Hitbox_position)
                                    + field::Vec4_z,
                            ),
                            0.0f32,
                        );
                    } else {
                        item = self.i32(
                            ((item + field::HeldObject_hit) + field::Hitbox_task)
                                + field::Task_prev,
                        );
                        continue 'cycle5;
                    }
                }
                item = self
                    .i32(((item + field::HeldObject_hit) + field::Hitbox_task) + field::Task_prev);
            }
        }
        if !(self.i32(data::markerMode) != 0) {
            item = self.i32(self.i32(data::itemPool) + field::ItemPool_tail);
            'cycle6: while item != 0 {
                if layer
                    >= self.miniMapLayer(self.f32(
                        (((item + field::HeldObject_hit) + 80) + field::Hitbox_position)
                            + field::Vec4_y,
                    ))
                {
                    if ((self.i16((item + field::HeldObject_hit) + field::Hitbox_id) as i32)
                        == 0x2718)
                        && ((self.u32(item + field::HeldObject_flags) & 4) != 0)
                    {
                        color = ((0x80000000
                            | (self.f32(
                                ((item + field::HeldObject_model) + field::ItemModel_color)
                                    + field::Vec4_z,
                            ) as u32)
                                .wrapping_shl(16))
                            | (self.f32(
                                ((item + field::HeldObject_model) + field::ItemModel_color)
                                    + field::Vec4_y,
                            ) as u32)
                                .wrapping_shl(8))
                            | (self.f32(
                                ((item + field::HeldObject_model) + field::ItemModel_color)
                                    + field::Vec4_x,
                            ) as u32);
                        self.drawMiniMapMarker(
                            2,
                            self.miniMapMarkerColor(
                                color,
                                ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                            ),
                            self.f32(
                                (((item + field::HeldObject_hit) + 80) + field::Hitbox_position)
                                    + field::Vec4_x,
                            ),
                            self.f32(
                                (((item + field::HeldObject_hit) + 80) + field::Hitbox_position)
                                    + field::Vec4_z,
                            ),
                            0.0f32,
                        );
                    } else {
                        item = self.i32(
                            ((item + field::HeldObject_hit) + field::Hitbox_task)
                                + field::Task_prev,
                        );
                        continue 'cycle6;
                    }
                }
                item = self
                    .i32(((item + field::HeldObject_hit) + field::Hitbox_task) + field::Task_prev);
            }
        }
        if ((self.i32(data::markerMode) == 1)
            && ((self.u16(self.i32(data::primaryPlayer) + field::Actor_detectionState) as i32)
                != 4))
            && ((self.u16(self.i32(data::primaryPlayer) + field::Actor_detectionState) as i32)
                != 16)
        {
            i = 0;
            'cycle7: while i < (self.i16(data::roster + field::ActorRoster_count) as i32) {
                if !(self.i32((data::roster + field::ActorRoster_actors) + i * 4) != 0) {
                    i = i.wrapping_add(1);
                    continue 'cycle7;
                }
                if ((((((((self.i16(
                    self.i32((data::roster + field::ActorRoster_actors) + i * 4) + field::Actor_id,
                ) as i32)
                    >= 1000)
                    && ((self.i16(
                        self.i32((data::roster + field::ActorRoster_actors) + i * 4)
                            + field::Actor_id,
                    ) as i32)
                        < 5301))
                    || ((self.i16(
                        self.i32((data::roster + field::ActorRoster_actors) + i * 4)
                            + field::Actor_id,
                    ) as i32)
                        == 100))
                    && !((self.u64(
                        self.i32((data::roster + field::ActorRoster_actors) + i * 4)
                            + field::Actor_actionFlags,
                    ) & 32)
                        != 0))
                    && (layer
                        == self.miniMapLayer(self.f32(
                            ((self.i32((data::roster + field::ActorRoster_actors) + i * 4) + 80)
                                + field::Actor_collisionCenter)
                                + field::Vec4_y,
                        ))))
                    && ((self.u32(
                        self.i32((data::roster + field::ActorRoster_actors) + i * 4)
                            + field::Actor_flags,
                    ) & 0x40000)
                        != 0))
                    && ((self.u64(
                        self.i32((data::roster + field::ActorRoster_actors) + i * 4)
                            + field::Actor_actionFlags,
                    ) & 1)
                        != 0))
                    && (self.f32(
                        ((self.i32((data::roster + field::ActorRoster_actors) + i * 4)
                            + field::Actor_awareness)
                            + self.i32(data::localPlayerSlot) * 16)
                            + field::PlayerAwareness_distance,
                    ) < 1400.0f32)
                {
                    self.drawMiniMapMarker(
                        1,
                        self.miniMapMarkerColor(
                            0x8024ffff,
                            (self.i32((data::roster + field::ActorRoster_actors) + i * 4) + 80)
                                + field::Actor_collisionCenter,
                        ),
                        self.f32(
                            ((self.i32((data::roster + field::ActorRoster_actors) + i * 4) + 80)
                                + field::Actor_collisionCenter)
                                + field::Vec4_x,
                        ),
                        self.f32(
                            ((self.i32((data::roster + field::ActorRoster_actors) + i * 4) + 80)
                                + field::Actor_collisionCenter)
                                + field::Vec4_z,
                        ),
                        self.f32(
                            (self.i32((data::roster + field::ActorRoster_actors) + i * 4)
                                + field::Actor_collisionRotation)
                                + field::Vec4_y,
                        ),
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        if (((self.i32(data::markerMode) == 1)
            && ((self.u16(self.i32(data::primaryPlayer) + field::Actor_detectionState) as i32)
                != 4))
            && ((self.u16(self.i32(data::primaryPlayer) + field::Actor_detectionState) as i32)
                != 16))
            || ((self.i16(data::difficulty) as i32) < 2)
        {
            if (self.getMissionMarker(5, position, yaw) != 0)
                && (layer >= self.miniMapLayer(self.f32(position + field::Vec4_y)))
            {
                self.drawMiniMapMarker(
                    1,
                    self.miniMapMarkerColor(0x802424ff, position),
                    self.f32(position + field::Vec4_x),
                    self.f32(position + field::Vec4_z),
                    self.f32(yaw),
                );
            }
        }
        if !(self.i32(data::markerMode) != 0) && ((self.i16(data::difficulty) as i32) < 2) {
            if (self.getMissionMarker(1, position, yaw) != 0)
                && (layer >= self.miniMapLayer(self.f32(position + field::Vec4_y)))
            {
                self.drawMiniMapMarker(
                    1,
                    self.miniMapMarkerColor(0x80ff24ff, position),
                    self.f32(position + field::Vec4_x),
                    self.f32(position + field::Vec4_z),
                    self.f32(yaw),
                );
            }
            if (self.getMissionMarker(2, position, yaw) != 0)
                && (layer >= self.miniMapLayer(self.f32(position + field::Vec4_y)))
            {
                self.drawMiniMapMarker(
                    1,
                    self.miniMapMarkerColor(0x80ff24ff, position),
                    self.f32(position + field::Vec4_x),
                    self.f32(position + field::Vec4_z),
                    self.f32(yaw),
                );
            }
            if (self.getMissionMarker(3, position, yaw) != 0)
                && (layer >= self.miniMapLayer(self.f32(position + field::Vec4_y)))
            {
                self.drawMiniMapMarker(
                    1,
                    self.miniMapMarkerColor(0x80ff24ff, position),
                    self.f32(position + field::Vec4_x),
                    self.f32(position + field::Vec4_z),
                    self.f32(yaw),
                );
            }
            if (self.getMissionMarker(4, position, yaw) != 0)
                && (layer >= self.miniMapLayer(self.f32(position + field::Vec4_y)))
            {
                self.drawMiniMapMarker(
                    1,
                    self.miniMapMarkerColor(0x80ff24ff, position),
                    self.f32(position + field::Vec4_x),
                    self.f32(position + field::Vec4_z),
                    self.f32(yaw),
                );
            }
        }
        if !(self.i32(data::markerMode) != 0) && ((self.i16(data::difficulty) as i32) < 2) {
            item = self.i32(self.i32(data::itemPool) + field::ItemPool_tail);
            'cycle8: while item != 0 {
                if layer
                    >= self.miniMapLayer(self.f32(
                        (((item + field::HeldObject_hit) + 80) + field::Hitbox_position)
                            + field::Vec4_y,
                    ))
                {
                    if ((self.i16((item + field::HeldObject_hit) + field::Hitbox_id) as i32)
                        == 0x2777)
                        || ((self.i16((item + field::HeldObject_hit) + field::Hitbox_id) as i32)
                            == 0x2782)
                    {
                        self.drawMiniMapMarker(
                            1,
                            self.miniMapMarkerColor(
                                0x802491ff,
                                ((item + field::HeldObject_hit) + 80) + field::Hitbox_position,
                            ),
                            self.f32(
                                (((item + field::HeldObject_hit) + 80) + field::Hitbox_position)
                                    + field::Vec4_x,
                            ),
                            self.f32(
                                (((item + field::HeldObject_hit) + 80) + field::Hitbox_position)
                                    + field::Vec4_z,
                            ),
                            0.0f32,
                        );
                    } else {
                        item = self.i32(
                            ((item + field::HeldObject_hit) + field::Hitbox_task)
                                + field::Task_prev,
                        );
                        continue 'cycle8;
                    }
                }
                item = self
                    .i32(((item + field::HeldObject_hit) + field::Hitbox_task) + field::Task_prev);
            }
        }
        i = 0;
        'cycle9: while (i as u32) < self.u32(data::playerCount) {
            player = self.i32(data::players + i * 4);
            if !(player != 0) {
                i = i.wrapping_add(1);
                continue 'cycle9;
            }
            if ((self.i8(data::currentStage + field::MissionStage_gameMode) as i32) == 1)
                && (self.i32(data::localPlayerSlot) != i)
            {
                if ((((((((self.i32(data::markerMode) == 1)
                    && !((self.u64(player + field::Actor_actionFlags) & 32) != 0))
                    && !((self.u64(player + field::Actor_actionFlags) & 128) != 0))
                    && !((((self
                        .u16(self.i32(player + field::Actor_profile) + field::ActorProfile_id)
                        as i32)
                        == 1)
                        || ((self
                            .u16(self.i32(player + field::Actor_profile) + field::ActorProfile_id)
                            as i32)
                            == 5))
                        && (self.i32(player + field::Actor_action) == 56)))
                    && ((self.u16(self.i32(data::primaryPlayer) + field::Actor_detectionState)
                        as i32)
                        != 4))
                    && ((self.u16(self.i32(data::primaryPlayer) + field::Actor_detectionState)
                        as i32)
                        != 16))
                    && ((self.u64(player + field::Actor_actionFlags) & 1) != 0))
                    && (self.i32(data::players + self.i32(data::localPlayerSlot) * 4) != 0))
                    && (self.distanceSquaredXYZ(
                        (player + 80) + field::Actor_collisionCenter,
                        (self.i32(data::players + self.i32(data::localPlayerSlot) * 4) + 80)
                            + field::Actor_collisionCenter,
                    ) < ((1400 * 1400) as f32))
                {
                    self.drawMiniMapMarker(
                        1,
                        self.miniMapMarkerColor(
                            0x8024ffff,
                            (player + 80) + field::Actor_collisionCenter,
                        ),
                        self.f32(((player + 80) + field::Actor_collisionCenter) + field::Vec4_x),
                        self.f32(((player + 80) + field::Actor_collisionCenter) + field::Vec4_z),
                        self.f32((player + field::Actor_collisionRotation) + field::Vec4_y),
                    );
                }
            } else if i == 0 {
                self.drawMiniMapMarker(
                    0,
                    self.miniMapMarkerColor(
                        0x8024ffff,
                        (player + 80) + field::Actor_collisionCenter,
                    ),
                    self.f32(((player + 80) + field::Actor_collisionCenter) + field::Vec4_x),
                    self.f32(((player + 80) + field::Actor_collisionCenter) + field::Vec4_z),
                    self.f32((player + field::Actor_collisionRotation) + field::Vec4_y),
                );
            } else {
                self.drawMiniMapMarker(
                    0,
                    self.miniMapMarkerColor(
                        0x8024ff24,
                        (player + 80) + field::Actor_collisionCenter,
                    ),
                    self.f32(((player + 80) + field::Actor_collisionCenter) + field::Vec4_x),
                    self.f32(((player + 80) + field::Actor_collisionCenter) + field::Vec4_z),
                    self.f32((player + field::Actor_collisionRotation) + field::Vec4_y),
                );
            }
            i = i.wrapping_add(1);
        }
        self.resetFont();
    }
}
