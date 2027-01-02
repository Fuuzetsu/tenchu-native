use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn resetStageMap(&self) {
        let mut entry: i32 = 0;
        let mut tile: i32 = 0;
        let mut height: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < self.i32(data::placementCount) {
            entry = (self.i32(data::mapData) + field::MapData_placements) + i * 432;
            if self.u8(entry + field::Placement_active) != 0 {
                tile = (self.i32(data::mapData) + field::MapData_tiles)
                    + ((self.u8(entry + field::Placement_x) as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul(self.u8(entry + field::Placement_layer) as u32)
                            as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * (self.u8(entry + field::Placement_z) as i32))
                                    as u32,
                            ),
                    ) as i32)
                        * 44;
                height =
                    self.i32(data::tileHeights) + (self.u8(tile + field::MapTile_model) as i32) * 8;
                self.put_f32(
                    (entry + field::Placement_position) + field::Vec4_x,
                    ((self.u8(entry + field::Placement_x) as u32) as f32) * 200.0f32,
                );
                self.put_f32(
                    (entry + field::Placement_position) + field::Vec4_z,
                    -(((self.u8(entry + field::Placement_z) as u32) as f32) * -200.0f32),
                );
                self.put_f32(
                    (entry + field::Placement_position) + field::Vec4_y,
                    (-((self.i16(
                        (data::stageMap + field::MapData_layerHeights)
                            + (self.u8(entry + field::Placement_layer) as i32) * 2,
                    ) as i32)
                        + (self.i16(height + field::TileHeight_height) as i32)))
                        as f32,
                );
            }
            i = i.wrapping_add(1);
        }
        self.memset(data::patrolSteps, 0, 0x1d970 / 2);
        self.put_i32(data::patrolRouteCount, 0);
    }
    pub(crate) fn startMapEffects(&self) {
        let locals = self.locals(96);
        let mut object: i32 = 0;
        let mut info: i32 = 0;
        let mut tile: i32 = 0;
        let mut height: i32 = 0;
        let mut i: i32 = 0;
        let position = locals.at(0);
        let offset = locals.at(16);
        let rotation = locals.at(32);
        self.memset(position, 0, 16);
        self.put_f32(position + 0, 0.0f32);
        i = 0;
        'cycle1: while i < 256 {
            object = (self.i32(data::mapData) + field::MapData_objects) + i * 112;
            info =
                self.i32(data::objectInfo) + (self.u16(object + field::MapObject_type) as i32) * 48;
            self.put_f32(
                offset + field::Vec4_x,
                self.f32((info + 8) + field::MapObjectInfo_effectX),
            );
            self.put_f32(
                offset + field::Vec4_y,
                self.f32((info + 8) + field::MapObjectInfo_effectY),
            );
            self.put_f32(
                offset + field::Vec4_z,
                self.f32((info + 8) + field::MapObjectInfo_effectZ),
            );
            self.put_f32(offset + field::Vec4_w, 0.0f32);
            self.rotateMatrixY(
                rotation,
                data::identityMatrix,
                (3.1415927410125732f32
                    * (((self.i8(object + field::MapObject_rotation) as i32) * -90) as f32))
                    / 180.0f32,
            );
            self.loadTransform(rotation);
            self.transformVector(offset, offset);
            tile = (self.i32(data::mapData) + field::MapData_tiles)
                + ((self.u8(object + field::MapObject_x) as u32).wrapping_add(
                    (self
                        .u32(self.i32(data::mapData) + field::MapData_layerSize)
                        .wrapping_mul(self.u8(object + field::MapObject_layer) as u32)
                        as u32)
                        .wrapping_add(
                            ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                * (self.u8(object + field::MapObject_z) as i32))
                                as u32,
                        ),
                ) as i32)
                    * 44;
            height =
                self.i32(data::tileHeights) + (self.u8(tile + field::MapTile_model) as i32) * 8;
            self.put_f32(
                position + field::Vec4_x,
                (200.0f32 * ((self.u8(object + field::MapObject_x) as u32) as f32))
                    + self.f32(offset + field::Vec4_x),
            );
            self.put_f32(
                position + field::Vec4_y,
                ((-((self.i16(
                    (data::stageMap + field::MapData_layerHeights)
                        + (self.u8(object + field::MapObject_layer) as i32) * 2,
                ) as i32)
                    + (self.i16(height + field::TileHeight_height) as i32)))
                    as f32)
                    - self.f32(offset + field::Vec4_y),
            );
            self.put_f32(
                position + field::Vec4_z,
                (200.0f32 * ((self.u8(object + field::MapObject_z) as u32) as f32))
                    + self.f32(offset + field::Vec4_z),
            );
            if (self.u32(info + field::MapObjectInfo_flags) & 2) != 0 {
                self.createEffect(6, position, 0, 0, 0);
            }
            if (self.u32(info + field::MapObjectInfo_flags) & 1) != 0 {
                self.createEffect(5, position, 0, 0, 0);
            }
            if (self.u32(info + field::MapObjectInfo_flags) & 4) != 0 {
                self.createEffect(4, position, 0, 0, 0);
            }
            if (self.u32(info + field::MapObjectInfo_flags) & 8) != 0 {
                self.createEffect(7, position, 0, 0, 0);
            }
            if (self.u32(info + field::MapObjectInfo_flags) & 256) != 0 {
                self.createEffect(8, position, 0, 0, 0);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn findPlacement(&self, layer: i32, z: i32, x: i32) -> i32 {
        let mut placement: i32 = 0;
        let slot: i16 = self.tileIndex(layer, z, x) as i16;
        let mut i: i32 = 0;
        'cycle1: while i < self.i32(data::placementCount) {
            placement = (self.i32(data::mapData) + field::MapData_placements) + i * 432;
            if (self.u8(placement + field::Placement_active) != 0)
                && ((slot as i32) == (self.i16(placement + field::Placement_slot) as i32))
            {
                return i;
            }
            i = i.wrapping_add(1);
        }
        -1
    }
    pub(crate) fn routeEndsAway(&self, index: i32) -> i32 {
        let locals = self.locals(48);
        let mut placement: i32 = 0;
        let mut layer: i32 = 0;
        let mut z: i32 = 0;
        let mut x: i32 = 0;
        let endLayer = locals.at(0);
        let endZ = locals.at(16);
        let endX = locals.at(32);
        placement = (self.i32(data::mapData) + field::MapData_placements) + index * 432;
        layer = self.u8(placement + field::Placement_layer) as i32;
        z = self.u8(placement + field::Placement_z) as i32;
        x = self.u8(placement + field::Placement_x) as i32;
        self.getRoutePosition(
            index,
            (self.i8(placement + field::Placement_routeLength) as i32) - 1,
            endLayer,
            endZ,
            endX,
        );
        if ((layer == self.i32(endLayer)) && (z == self.i32(endZ))) && (x == self.i32(endX)) {
            return 0;
        }
        1
    }
    pub(crate) fn buildPatrolRoute(&self, placement: i32) -> i32 {
        let mut x: i16 = 0;
        let mut z: i16 = 0;
        let mut direction: i16 = 0;
        let mut i: i8 = 0;
        let mut count: i8 = 0;
        let mut lastMove: i32 = 0;
        let mut back: i32 = 0;
        let mut previous: i32 = 0;
        let mut j: i8 = 0;
        let route: i32 = data::patrolRoutes + self.i32(data::patrolRouteCount) * 8;
        let mut step: i32 = data::patrolSteps + self.i32(data::patrolRouteCount) * 4040;
        let mut cmd: i32 = placement + field::Placement_route;
        let length: i8 = self.i8(placement + field::Placement_routeLength);
        let index: i32 = self.findPlacement(
            self.u8(placement + field::Placement_layer) as i32,
            self.u8(placement + field::Placement_z) as i32,
            self.u8(placement + field::Placement_x) as i32,
        );
        let mut omitLast: i32 = 0;
        self.memset(step, 0, 4040);
        self.put_i32((route + field::PatrolRoute_steps) + 0, step);
        self.put_i32((route + field::PatrolRoute_steps) + 4, 0);
        if ((self.i32(
            data::specialCharacters + (self.u8(placement + field::Placement_index) as i32) * 4,
        ) == 37)
            || (self.i32(
                data::specialCharacters + (self.u8(placement + field::Placement_index) as i32) * 4,
            ) == 50))
            || (self.i32(
                data::specialCharacters + (self.u8(placement + field::Placement_index) as i32) * 4,
            ) == 51)
        {
            self.put_u16(step + field::PatrolStep_command, 29);
            {
                let prior_value = step;
                step = prior_value.wrapping_add(20);
            };
            if self.i32(
                data::specialCharacters + (self.u8(placement + field::Placement_index) as i32) * 4,
            ) == 37
            {
                omitLast = 1;
                lastMove = 0;
                i = ((self.i8(placement + field::Placement_routeLength) as i32) - 1) as i8;
                'cycle1: while (i as i32) >= 0 {
                    if (self.i8(((placement + field::Placement_route) + (i as i32) * 4)
                        + field::RouteCommand_action) as i32)
                        == 1
                    {
                        lastMove = (placement + field::Placement_route) + (i as i32) * 4;
                        break 'cycle1;
                    }
                    i = i.wrapping_sub(1);
                }
            }
        }
        x = self.f32((placement + field::Placement_position) + field::Vec4_x) as i16;
        z = self.f32((placement + field::Placement_position) + field::Vec4_z) as i16;
        direction = self.i8(placement + field::Placement_direction) as i16;
        {
            i = 0;
            count = 0;
        };
        'cycle2: while (i as i32) < (length as i32) {
            'cases3: {
                match self.i8(cmd + field::RouteCommand_action) as i32 {
                    0 => {}
                    1 => {
                        if (omitLast != 0) && (lastMove == cmd) {
                            break 'cases3;
                        }
                        if (self.i8(cmd + field::RouteCommand_direction) as i32) == 0 {
                            z = ((z as f32) - 200.0f32) as i16;
                        } else if (self.i8(cmd + field::RouteCommand_direction) as i32) == 1 {
                            x = ((x as f32) - 200.0f32) as i16;
                        } else if (self.i8(cmd + field::RouteCommand_direction) as i32) == 2 {
                            z = ((z as f32) + 200.0f32) as i16;
                        } else if (self.i8(cmd + field::RouteCommand_direction) as i32) == 3 {
                            x = ((x as f32) + 200.0f32) as i16;
                        }
                        direction = self.i8(cmd + field::RouteCommand_direction) as i16;
                        if (((!(omitLast != 0) || (lastMove != (cmd + 4)))
                            && (((i as i32) + 1) != (length as i32)))
                            && ((self.i8(cmd + field::RouteCommand_action) as i32)
                                == (self.i8((cmd + 4) + field::RouteCommand_action) as i32)))
                            && ((direction as i32)
                                == (self.i8((cmd + 4) + field::RouteCommand_direction) as i32))
                        {
                            break 'cases3;
                        }
                        self.put_u16(step + field::PatrolStep_command, 5);
                        self.put_i16(step + field::PatrolStep_x, ((x as i32) / 10) as i16);
                        self.put_i16(step + field::PatrolStep_z, ((z as i32) / 10) as i16);
                        self.put_u32(step + field::PatrolStep_flags, 1);
                        self.put_i16(step + field::PatrolStep_duration, 0);
                        {
                            let prior_value = step;
                            step = prior_value.wrapping_add(20);
                        };
                        count = count.wrapping_add(1);
                    }
                    2 => {
                        self.put_u16(step + field::PatrolStep_command, 8);
                        self.put_u16(
                            step + field::PatrolStep_argument,
                            ((if ((direction as i32) + 2) < 0 {
                                ((direction as i32) + 2) + 4
                            } else if ((direction as i32) + 2) > 3 {
                                ((direction as i32) + 2) - 4
                            } else {
                                (direction as i32) + 2
                            }) * 90) as u16,
                        );
                        if (self.i8(cmd + field::RouteCommand_direction) as i32) == 1 {
                            self.put_i16(step + field::PatrolStep_option, 1);
                        } else if (self.i8(cmd + field::RouteCommand_direction) as i32) == 2 {
                            self.put_i16(step + field::PatrolStep_option, 2);
                        } else {
                            self.put_i16(step + field::PatrolStep_option, 0);
                        }
                        self.put_i16(step + field::PatrolStep_duration, 60);
                        self.put_u32(step + field::PatrolStep_flags, 0);
                        {
                            let prior_value = step;
                            step = prior_value.wrapping_add(20);
                        };
                        count = count.wrapping_add(1);
                        direction = (if ((direction as i32) + 2) < 0 {
                            ((direction as i32) + 2) + 4
                        } else if ((direction as i32) + 2) > 3 {
                            ((direction as i32) + 2) - 4
                        } else {
                            (direction as i32) + 2
                        }) as i16;
                    }
                    7 => {
                        if (self.i8(cmd + field::RouteCommand_direction) as i32) == 1 {
                            self.put_u16(step + field::PatrolStep_command, 4);
                            self.put_u16(step + field::PatrolStep_argument, 90);
                            direction = (if ((direction as i32) - 1) < 0 {
                                ((direction as i32) - 1) + 4
                            } else if ((direction as i32) - 1) > 3 {
                                ((direction as i32) - 1) - 4
                            } else {
                                (direction as i32) - 1
                            }) as i16;
                        } else if (self.i8(cmd + field::RouteCommand_direction) as i32) == 2 {
                            self.put_u16(step + field::PatrolStep_command, 3);
                            self.put_u16(step + field::PatrolStep_argument, 90);
                            direction = (if ((direction as i32) + 1) < 0 {
                                ((direction as i32) + 1) + 4
                            } else if ((direction as i32) + 1) > 3 {
                                ((direction as i32) + 1) - 4
                            } else {
                                (direction as i32) + 1
                            }) as i16;
                        }
                        self.put_i16(step + field::PatrolStep_counter, 1);
                        self.put_i16(step + field::PatrolStep_duration, 60);
                        self.put_u32(step + field::PatrolStep_flags, 0);
                        {
                            let prior_value = step;
                            step = prior_value.wrapping_add(20);
                        };
                        count = count.wrapping_add(1);
                    }
                    3 => {
                        if (((self.i32(
                            data::specialCharacters
                                + (self.u8(placement + field::Placement_index) as i32) * 4,
                        ) == 85)
                            || (self.i32(
                                data::specialCharacters
                                    + (self.u8(placement + field::Placement_index) as i32) * 4,
                            ) == 135))
                            || (self.i32(
                                data::specialCharacters
                                    + (self.u8(placement + field::Placement_index) as i32) * 4,
                            ) == 84))
                            || (self.i32(
                                data::specialCharacters
                                    + (self.u8(placement + field::Placement_index) as i32) * 4,
                            ) == 134)
                        {
                            self.put_u16(step + field::PatrolStep_command, 1);
                            self.put_i16(
                                step + field::PatrolStep_duration,
                                ((self.i8(cmd + field::RouteCommand_direction) as i32) * 30) as i16,
                            );
                        } else {
                            self.put_u16(step + field::PatrolStep_command, 2);
                        }
                        {
                            let prior_value = step;
                            step = prior_value.wrapping_add(20);
                        };
                        count = count.wrapping_add(1);
                    }
                    4 => {
                        self.put_u16(step + field::PatrolStep_command, 1);
                        self.put_i16(
                            step + field::PatrolStep_duration,
                            ((self.i8(cmd + field::RouteCommand_direction) as i32) * 60) as i16,
                        );
                        {
                            let prior_value = step;
                            step = prior_value.wrapping_add(20);
                        };
                        count = count.wrapping_add(1);
                    }
                    5 => {
                        if (((self.i32(
                            data::specialCharacters
                                + (self.u8(placement + field::Placement_index) as i32) * 4,
                        ) == 85)
                            || (self.i32(
                                data::specialCharacters
                                    + (self.u8(placement + field::Placement_index) as i32) * 4,
                            ) == 135))
                            || (self.i32(
                                data::specialCharacters
                                    + (self.u8(placement + field::Placement_index) as i32) * 4,
                            ) == 84))
                            || (self.i32(
                                data::specialCharacters
                                    + (self.u8(placement + field::Placement_index) as i32) * 4,
                            ) == 134)
                        {
                            self.put_u16(step + field::PatrolStep_command, 1);
                            self.put_i16(
                                step + field::PatrolStep_duration,
                                ((self.i8(cmd + field::RouteCommand_direction) as i32) * 30) as i16,
                            );
                        } else {
                            self.put_u16(step + field::PatrolStep_command, 6);
                        }
                        {
                            let prior_value = step;
                            step = prior_value.wrapping_add(20);
                        };
                        count = count.wrapping_add(1);
                    }
                    6 => {
                        if (self.i32(
                            data::specialCharacters
                                + (self.u8(placement + field::Placement_index) as i32) * 4,
                        ) == 85)
                            || (self.i32(
                                data::specialCharacters
                                    + (self.u8(placement + field::Placement_index) as i32) * 4,
                            ) == 135)
                        {
                            self.put_u16(step + field::PatrolStep_command, 1);
                            self.put_i16(
                                step + field::PatrolStep_duration,
                                ((self.i8(cmd + field::RouteCommand_direction) as i32) * 30) as i16,
                            );
                        } else {
                            self.put_u16(step + field::PatrolStep_command, 7);
                            self.put_i16(step + field::PatrolStep_duration, 0);
                        }
                        {
                            let prior_value = step;
                            step = prior_value.wrapping_add(20);
                        };
                        count = count.wrapping_add(1);
                    }
                    _ => {}
                }
            }
            {
                i = i.wrapping_add(1);
                {
                    let prior_value = cmd;
                    cmd = prior_value.wrapping_add(4);
                }
            };
        }
        if ((self.i32(
            data::specialCharacters + (self.u8(placement + field::Placement_index) as i32) * 4,
        ) == 37)
            || (self.i32(
                data::specialCharacters + (self.u8(placement + field::Placement_index) as i32) * 4,
            ) == 50))
            || (self.i32(
                data::specialCharacters + (self.u8(placement + field::Placement_index) as i32) * 4,
            ) == 51)
        {
            self.put_u16(step + field::PatrolStep_command, 31);
        } else {
            if (self.routeEndsAway(index) != 0) && ((count as i32) > 0) {
                back = step - 1 * 20;
                self.put_u16(step + field::PatrolStep_command, 8);
                self.put_u16(
                    step + field::PatrolStep_argument,
                    ((if ((direction as i32) + 2) < 0 {
                        ((direction as i32) + 2) + 4
                    } else if ((direction as i32) + 2) > 3 {
                        ((direction as i32) + 2) - 4
                    } else {
                        (direction as i32) + 2
                    }) * 90) as u16,
                );
                self.put_i16(step + field::PatrolStep_option, 0);
                self.put_u32(step + field::PatrolStep_flags, 0);
                {
                    let prior_value = step;
                    step = prior_value.wrapping_add(20);
                };
                if (self.u16(back + field::PatrolStep_command) as i32) == 5 {
                    x = self.i16(back + field::PatrolStep_x);
                    z = self.i16(back + field::PatrolStep_z);
                    i = 0;
                    'cycle4: while (i as i32) < (length as i32) {
                        if (self.i8(((placement + field::Placement_route) + (i as i32) * 4)
                            + field::RouteCommand_action) as i32)
                            == 1
                        {
                            break 'cycle4;
                        }
                        i = i.wrapping_add(1);
                    }
                    direction = self.i8(((placement + field::Placement_route) + (i as i32) * 4)
                        + field::RouteCommand_direction) as i16;
                } else {
                    x = self.f32((placement + field::Placement_position) + field::Vec4_x) as i16;
                    z = self.f32((placement + field::Placement_position) + field::Vec4_z) as i16;
                    direction = self.i8(placement + field::Placement_direction) as i16;
                }
                i = 0;
                'cycle5: while (i as i32) < (count as i32) {
                    self.memcpy(step, back, 20);
                    if (self.i16(step + field::PatrolStep_counter) as i32) == 1 {
                        if (self.u16(step + field::PatrolStep_command) as i32) == 4 {
                            self.put_u16(step + field::PatrolStep_command, 3);
                        } else {
                            self.put_u16(step + field::PatrolStep_command, 4);
                        }
                    }
                    if (self.u16(back + field::PatrolStep_command) as i32) == 5 {
                        previous = back;
                        {
                            let prior_value = previous;
                            previous = prior_value.wrapping_sub(20);
                        };
                        j = ((i as i32) + 1) as i8;
                        'cycle6: while (j as i32) < (count as i32) {
                            if (self.u16(previous + field::PatrolStep_command) as i32) == 5 {
                                self.put_i16(
                                    step + field::PatrolStep_x,
                                    self.i16(previous + field::PatrolStep_x),
                                );
                                self.put_i16(
                                    step + field::PatrolStep_z,
                                    self.i16(previous + field::PatrolStep_z),
                                );
                                break 'cycle6;
                            }
                            {
                                j = j.wrapping_add(1);
                                {
                                    let prior_value = previous;
                                    previous = prior_value.wrapping_sub(20);
                                }
                            };
                        }
                        if (j as i32) >= (count as i32) {
                            self.put_i16(
                                step + field::PatrolStep_x,
                                (self.f32((placement + field::Placement_position) + field::Vec4_x)
                                    / 10.0f32) as i16,
                            );
                            self.put_i16(
                                step + field::PatrolStep_z,
                                (self.f32((placement + field::Placement_position) + field::Vec4_z)
                                    / 10.0f32) as i16,
                            );
                        }
                        x = self.i16(back + field::PatrolStep_x);
                        z = self.i16(back + field::PatrolStep_z);
                    }
                    {
                        {
                            i = i.wrapping_add(1);
                            {
                                let prior_value = step;
                                step = prior_value.wrapping_add(20);
                            }
                        };
                        {
                            let prior_value = back;
                            back = prior_value.wrapping_sub(20);
                        }
                    };
                }
                if (((x as i32) as f32)
                    != self.f32((placement + field::Placement_position) + field::Vec4_x))
                    && (((z as i32) as f32)
                        != self.f32((placement + field::Placement_position) + field::Vec4_z))
                {
                    self.put_u16(step + field::PatrolStep_command, 5);
                    self.put_i16(
                        step + field::PatrolStep_x,
                        (self.f32((placement + field::Placement_position) + field::Vec4_x)
                            / 10.0f32) as i16,
                    );
                    self.put_i16(
                        step + field::PatrolStep_z,
                        (self.f32((placement + field::Placement_position) + field::Vec4_z)
                            / 10.0f32) as i16,
                    );
                    self.put_u32(step + field::PatrolStep_flags, 1);
                    self.put_i16(step + field::PatrolStep_duration, 0);
                    {
                        let prior_value = step;
                        step = prior_value.wrapping_add(20);
                    };
                    self.put_u16(step + field::PatrolStep_command, 8);
                    self.put_u16(
                        step + field::PatrolStep_argument,
                        ((direction as i32) * 90) as u16,
                    );
                    self.put_i16(step + field::PatrolStep_option, 0);
                    self.put_u32(step + field::PatrolStep_flags, 0);
                    self.put_i16(step + field::PatrolStep_duration, 60);
                    {
                        let prior_value = step;
                        step = prior_value.wrapping_add(20);
                    };
                }
            }
            if (length as i32) == 0 {
                if (self.i32(
                    data::specialCharacters
                        + (self.u8(placement + field::Placement_index) as i32) * 4,
                ) == 56)
                    || (self.i32(
                        data::specialCharacters
                            + (self.u8(placement + field::Placement_index) as i32) * 4,
                    ) == 57)
                {
                    self.put_u16(step + field::PatrolStep_command, 15);
                    {
                        let prior_value = step;
                        step = prior_value.wrapping_add(20);
                    };
                } else {
                    self.put_u16(step + field::PatrolStep_command, 10);
                    self.put_i16(step + field::PatrolStep_duration, 90);
                    {
                        let prior_value = step;
                        step = prior_value.wrapping_add(20);
                    };
                }
            }
            self.put_u16(step + field::PatrolStep_command, 38);
            self.put_u32(step + field::PatrolStep_flags, 2);
            self.put_u16(step + field::PatrolStep_argument, 0);
        }
        self.put_i32(
            data::patrolRouteCount,
            self.i32(data::patrolRouteCount).wrapping_add(1),
        );
        route
    }
}
