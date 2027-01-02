use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn doorCount(&self) -> i32 {
        self.i32(data::activeDoorCount)
    }
    pub(crate) fn availableDoorSlots(&self) -> i32 {
        32 - self.i32(data::activeDoorCount)
    }
    pub(crate) fn initDoors(&self) {
        let mut doors: i32 = 0;
        let mut x: i32 = 0;
        let mut layer: i32 = 0;
        let mut z: i32 = 0;
        let mut i: i32 = 0;
        let mut tile: i32 = 0;
        let mut info: i32 = 0;
        if self.i32(data::doorTask) != 0 {
            return;
        }
        doors = self.put_i32(
            data::doorTask,
            self.createTask(
                data::updateDoors,
                7000,
                0x2a50,
                1,
                17,
                data::doorName,
                data::cleanupDoors,
                data::cleanupDoors,
                0,
            ),
        );
        self.put_i32(data::activeDoorCount, 0);
        self.put_i32(doors + field::DoorTask_reserved44, 0);
        i = 0;
        'cycle1: while i < 32 {
            self.put_i16(
                ((doors + field::DoorTask_doors) + i * 336) + field::Door_tile,
                -1,
            );
            i = i.wrapping_add(1);
        }
        layer = 0;
        'cycle2: while layer < (self.u8(self.i32(data::mapData) + field::MapData_layers) as i32) {
            z = 0;
            'cycle3: while z < (self.u8(self.i32(data::mapData) + field::MapData_depth) as i32) {
                x = 0;
                'cycle4: while x < (self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                {
                    tile = (self.i32(data::mapData) + field::MapData_tiles)
                        + self.tileIndex(layer, z, x) * 44;
                    info = self.i32(data::tileInfo)
                        + (self.u8(tile + field::MapTile_type) as i32) * 16;
                    if (self.u32(info + field::TileInfo_flags) & 16) != 0 {
                        self.addDoor(
                            layer as u32,
                            z as u32,
                            x as u32,
                            self.i8(tile + field::MapTile_rotation) as u8,
                            self.i8(info + field::TileInfo_doorType) as i32,
                        );
                    }
                    x = x.wrapping_add(1);
                }
                z = z.wrapping_add(1);
            }
            layer = layer.wrapping_add(1);
        }
    }
    pub(crate) fn cleanupDoors(&self, task: i32) -> i32 {
        self.destroyDoors();
        1
    }
    pub(crate) fn destroyDoors(&self) {
        let mut i: i32 = 0;
        let mut door: i32 = 0;
        let doors: i32 = self.i32(data::doorTask);
        if !(self.i32(data::doorTask) != 0) {
            return;
        }
        i = 0;
        'cycle1: while i < 32 {
            if i > (32 - 1) {
                break 'cycle1;
            }
            door = (doors + field::DoorTask_doors) + i * 336;
            if (self.i16(door + field::Door_tile) as i32) != -1 {
                self.removeTileObjects(
                    self.u8(door + field::Door_layer) as i32,
                    self.u8(door + field::Door_z) as i32,
                    self.u8(door + field::Door_x) as i32,
                );
            }
            i = i.wrapping_add(1);
        }
        if self.i32(data::doorTask) != 0 {
            self.endTask(self.i32(data::doorTask) + field::DoorTask_task);
        }
        self.put_i32(data::doorTask, 0);
        self.put_i32(data::activeDoorCount, 0);
    }
    pub(crate) fn updateDoors(&self, task: i32) {
        let mut door: i32 = 0;
        let mut i: i32 = 0;
        let mut processed: i32 = 0;
        let mut tile: i32 = 0;
        let doors: i32 = task;
        {
            i = 0;
            processed = 0;
        };
        'cycle1: while processed < self.i32(data::activeDoorCount) {
            door = (doors + field::DoorTask_doors) + i * 336;
            if (self.i16(door + field::Door_tile) as i32) == -1 {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if i > (32 - 1) {
                break 'cycle1;
            }
            match self.i32(door + field::Door_step) {
                0 => {
                    self.put_i16(door + field::Door_flags, 1);
                    self.put_i32(
                        door + field::Door_step,
                        self.i32(door + field::Door_step).wrapping_add(1),
                    );
                }
                1 => {
                    if ((self.i16(door + field::Door_flags) as i32) & (128 | 256)) != 0 {
                        self.checkDoorClosing(door);
                    } else if ((self.i16(door + field::Door_flags) as i32) & 8) != 0 {
                        self.checkDoorDistance(door, 1200.0f32);
                    } else if (self.i16(door + field::Door_flags) as i32) == 1 {
                        self.checkDoorBounds(door);
                    }
                }
                _ => {}
            }
            tile = (self.i32(data::mapData) + field::MapData_tiles)
                + (self.i16(door + field::Door_tile) as i32) * 44;
            if (self.i8(door + field::Door_rotation) as i32)
                != (self.i8(tile + field::MapTile_rotation) as i32)
            {
                self.put_i8(
                    door + field::Door_rotation,
                    self.i8(tile + field::MapTile_rotation),
                );
                self.put_u8(door + field::Door_changed, 1);
            }
            self.put_i16(door + field::Door_flags, 0);
            self.updateDoorPanel(door, (door + field::Door_panels) + 0);
            self.updateDoorPanel(door, (door + field::Door_panels) + 144);
            if self.u8(door + field::Door_changed) != 0 {
                self.rotateTileObject(
                    self.u8(door + field::Door_layer) as i32,
                    self.u8(door + field::Door_z) as i32,
                    self.u8(door + field::Door_x) as i32,
                    0,
                );
                self.put_u8(door + field::Door_changed, 0);
            }
            processed = processed.wrapping_add(1);
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn setPanelMotion(&self, panel: i32, targets: i32) {
        let mut speed: i32 = 0;
        let target: i32 = targets + self.i32(panel + field::DoorPanel_direction) * 16;
        self.storeVector(panel + field::DoorPanel_target, target);
        speed = data::slideSpeeds + self.i32(panel + field::DoorPanel_direction) * 16;
        self.storeVector(panel + field::DoorPanel_velocity, speed);
    }
    pub(crate) fn updateDoorPanel(&self, door: i32, panel: i32) {
        let mut translation: i32 = 0;
        let mut velocity: i32 = 0;
        let mut position: i32 = 0;
        let mut angle: f32 = 0.0f32;
        let mut matrix: i32 = 0;
        let mut moved: i32 = 0;
        if ((self.i16(panel + field::DoorPanel_flags) as i32) & 1) != 0 {
        } else if ((self.i16(panel + field::DoorPanel_flags) as i32) & 2) != 0 {
            self.setPanelMotion(panel, data::openOffsets);
            if self.i32(panel + field::DoorPanel_mesh) != 0 {
                self.enableMesh(self.i32(panel + field::DoorPanel_mesh), 0);
            }
            self.playSound(1011, 4095, 4095);
            self.put_i16(panel + field::DoorPanel_flags, 4);
        } else if ((self.i16(panel + field::DoorPanel_flags) as i32) & 4) != 0 {
            moved = 1;
            self.accumulateVector(
                panel + field::DoorPanel_offset,
                panel + field::DoorPanel_velocity,
            );
            if self.i32(panel + field::DoorPanel_direction) == 0 {
                if self.f32((panel + field::DoorPanel_offset) + field::Vec4_x)
                    >= self.f32((panel + field::DoorPanel_target) + field::Vec4_x)
                {
                    self.put_f32(
                        (panel + field::DoorPanel_offset) + field::Vec4_x,
                        self.f32((panel + field::DoorPanel_target) + field::Vec4_x),
                    );
                    self.put_i16(panel + field::DoorPanel_flags, 8);
                    self.playSound(1012, 4095, 4095);
                }
            } else if self.f32((panel + field::DoorPanel_offset) + field::Vec4_x)
                <= self.f32((panel + field::DoorPanel_target) + field::Vec4_x)
            {
                self.put_f32(
                    (panel + field::DoorPanel_offset) + field::Vec4_x,
                    self.f32((panel + field::DoorPanel_target) + field::Vec4_x),
                );
                self.put_i16(panel + field::DoorPanel_flags, 8);
                self.playSound(1012, 4095, 4095);
            }
        } else if ((self.i16(panel + field::DoorPanel_flags) as i32) & 8) != 0 {
        } else if ((self.i16(panel + field::DoorPanel_flags) as i32) & 16) != 0 {
            self.setPanelMotion(panel, data::closedOffsets);
            velocity = panel + field::DoorPanel_velocity;
            self.scaleVectorXYZ(velocity, -1.0f32);
            if self.i32(panel + field::DoorPanel_mesh) != 0 {
                self.enableMesh(self.i32(panel + field::DoorPanel_mesh), 1);
            }
            self.put_i16(panel + field::DoorPanel_flags, 32);
        } else if ((self.i16(panel + field::DoorPanel_flags) as i32) & 32) != 0 {
            moved = 1;
            self.accumulateVector(
                panel + field::DoorPanel_offset,
                panel + field::DoorPanel_velocity,
            );
            if self.i32(panel + field::DoorPanel_direction) == 0 {
                if self.f32((panel + field::DoorPanel_offset) + field::Vec4_x)
                    <= self.f32((panel + field::DoorPanel_target) + field::Vec4_x)
                {
                    self.put_f32(
                        (panel + field::DoorPanel_offset) + field::Vec4_x,
                        self.f32((panel + field::DoorPanel_target) + field::Vec4_x),
                    );
                    self.put_i16(panel + field::DoorPanel_flags, 1);
                }
            } else if self.f32((panel + field::DoorPanel_offset) + field::Vec4_x)
                >= self.f32((panel + field::DoorPanel_target) + field::Vec4_x)
            {
                self.put_f32(
                    (panel + field::DoorPanel_offset) + field::Vec4_x,
                    self.f32((panel + field::DoorPanel_target) + field::Vec4_x),
                );
                self.put_i16(panel + field::DoorPanel_flags, 1);
            }
        } else if ((self.i16(panel + field::DoorPanel_flags) as i32) & 64) != 0 {
            self.setPanelMotion(panel, data::peekOffsets);
            self.put_i16(panel + field::DoorPanel_flags, 128);
        } else if ((self.i16(panel + field::DoorPanel_flags) as i32) & 128) != 0 {
            moved = 1;
            self.accumulateVector(
                panel + field::DoorPanel_offset,
                panel + field::DoorPanel_velocity,
            );
            if self.i32(panel + field::DoorPanel_direction) == 0 {
                if self.f32((panel + field::DoorPanel_offset) + field::Vec4_x)
                    >= self.f32((panel + field::DoorPanel_target) + field::Vec4_x)
                {
                    self.put_f32(
                        (panel + field::DoorPanel_offset) + field::Vec4_x,
                        self.f32((panel + field::DoorPanel_target) + field::Vec4_x),
                    );
                    self.put_i16(panel + field::DoorPanel_flags, 256);
                }
            } else if self.f32((panel + field::DoorPanel_offset) + field::Vec4_x)
                <= self.f32((panel + field::DoorPanel_target) + field::Vec4_x)
            {
                self.put_f32(
                    (panel + field::DoorPanel_offset) + field::Vec4_x,
                    self.f32((panel + field::DoorPanel_target) + field::Vec4_x),
                );
                self.put_i16(panel + field::DoorPanel_flags, 256);
            }
        } else if ((self.i16(panel + field::DoorPanel_flags) as i32) & 256) != 0 {
        } else if ((self.i16(panel + field::DoorPanel_flags) as i32) & 512) != 0 {
            if (self.i32(panel + field::DoorPanel_other) != 0)
                && ((self.i16(self.i32(panel + field::DoorPanel_other) + field::DoorPanel_flags)
                    as i32)
                    == 1)
            {
                self.put_i16(panel + field::DoorPanel_flags, 1);
                self.put_i32(panel + field::DoorPanel_other, 0);
            }
        }
        self.defaultMatrix(panel + field::DoorPanel_matrix);
        translation = ((panel + field::DoorPanel_matrix) + field::Matrix_column) + 48;
        self.addXYZ(translation, translation, panel + field::DoorPanel_base);
        position = ((panel + field::DoorPanel_matrix) + field::Matrix_column) + 48;
        self.addXYZ(position, position, panel + field::DoorPanel_offset);
        angle =
            0.01745329238474369f32 * (((self.i8(door + field::Door_rotation) as i32) * 90) as f32);
        matrix = panel + field::DoorPanel_matrix;
        self.rotateMatrixY(matrix, panel + field::DoorPanel_matrix, angle);
        {
            let place = door + field::Door_flags;
            self.put_i16(
                place,
                ((self.i16(place) as i32) | (self.i16(panel + field::DoorPanel_flags) as i32))
                    as i16,
            );
        };
        {
            let place = door + field::Door_changed;
            self.put_u8(
                place,
                ((self.u8(place) as i32) | ((moved as u8) as i32)) as u8,
            );
        };
    }
    pub(crate) fn initPanel(&self, panel: i32, index: i32, rotation: u8) {
        let mut translation: i32 = 0;
        let mut matrix: i32 = 0;
        let mut source: i32 = 0;
        let base: i32 = panel + field::DoorPanel_base;
        self.storeVector(base, data::doorPanelBases + index * 16);
        self.defaultVector(panel + field::DoorPanel_offset);
        self.defaultVector(panel + field::DoorPanel_target);
        self.defaultVector(panel + field::DoorPanel_velocity);
        self.put_u8(panel + field::DoorPanel_index, index as u8);
        self.put_u8(panel + field::DoorPanel_reserved81, 0);
        self.put_i16(panel + field::DoorPanel_flags, 1);
        self.put_i32(panel + field::DoorPanel_other, 0);
        self.put_i32(panel + field::DoorPanel_mesh, 0);
        self.defaultMatrix(panel + field::DoorPanel_matrix);
        translation = ((panel + field::DoorPanel_matrix) + field::Matrix_column) + 48;
        self.addXYZ(translation, translation, panel + field::DoorPanel_base);
        matrix = panel + field::DoorPanel_matrix;
        source = panel + field::DoorPanel_matrix;
        self.rotateMatrixY(
            matrix,
            source,
            0.01745329238474369f32 * (((rotation as i32) * 90) as f32),
        );
    }
    pub(crate) fn addDoor(&self, layer: u32, z: u32, x: u32, rotation: u8, type_: i32) -> i32 {
        let mut door: i32 = 0;
        let mut panel: i32 = 0;
        let mut slot: i32 = 0;
        let doors: i32 = self.i32(data::doorTask);
        if self.i32(data::doorTask) == 0 {
            return 0;
        }
        if self.i32(data::activeDoorCount) >= 32 {
            return 0;
        }
        slot = self.freeDoorSlot(layer as i32, z as i32, x as i32);
        if slot == -1 {
            return 0;
        }
        if self.placeTileObject(layer as i32, z as i32, x as i32, type_ as u32, 0, 0) != 2 {
            return 0;
        }
        door = (doors + field::DoorTask_doors) + slot * 336;
        self.put_i32(door + field::Door_step, 0);
        self.put_i16(
            door + field::Door_tile,
            self.tileIndex(layer as i32, z as i32, x as i32) as i16,
        );
        self.put_u8(door + field::Door_layer, layer as u8);
        self.put_u8(door + field::Door_z, z as u8);
        self.put_u8(door + field::Door_x, x as u8);
        self.put_i8(door + field::Door_rotation, rotation as i8);
        self.put_i16(door + field::Door_flags, 1);
        self.put_u8(door + field::Door_changed, 0);
        self.put_f32(
            (door + field::Door_min) + field::Vec4_x,
            (200.0f32 * (x as f32)) - 100.0f32,
        );
        self.put_f32(
            (door + field::Door_min) + field::Vec4_z,
            (-1.0f32 * (-200.0f32 * (z as f32))) - 100.0f32,
        );
        self.put_f32((door + field::Door_min) + field::Vec4_w, 0.0f32);
        self.put_f32(
            (door + field::Door_max) + field::Vec4_x,
            (200.0f32 * (x as f32)) + 100.0f32,
        );
        self.put_f32(
            (door + field::Door_max) + field::Vec4_z,
            (-1.0f32 * (-200.0f32 * (z as f32))) + 100.0f32,
        );
        self.put_f32((door + field::Door_max) + field::Vec4_w, 0.0f32);
        if layer == 1 {
            self.put_f32((door + field::Door_max) + field::Vec4_y, -80.0f32);
            self.put_f32((door + field::Door_min) + field::Vec4_y, -120.0f32);
        } else {
            self.put_f32((door + field::Door_max) + field::Vec4_y, -580.0f32);
            self.put_f32((door + field::Door_min) + field::Vec4_y, -620.0f32);
        }
        panel = (door + field::Door_panels) + 0;
        self.initPanel(panel, 0, rotation);
        self.setTileObjectMatrix(
            layer as i32,
            z as i32,
            x as i32,
            self.u8(panel + field::DoorPanel_index) as u32,
            panel + field::DoorPanel_matrix,
        );
        panel = (door + field::Door_panels) + 144;
        self.initPanel(panel, 1, rotation);
        self.setTileObjectMatrix(
            layer as i32,
            z as i32,
            x as i32,
            self.u8(panel + field::DoorPanel_index) as u32,
            panel + field::DoorPanel_matrix,
        );
        self.rotateTileObject(
            self.u8(door + field::Door_layer) as i32,
            self.u8(door + field::Door_z) as i32,
            self.u8(door + field::Door_x) as i32,
            0,
        );
        self.put_i32(
            data::activeDoorCount,
            self.i32(data::activeDoorCount).wrapping_add(1),
        );
        1
    }
    pub(crate) fn removeDoor(&self, layer: i32, z: i32, x: i32) -> i32 {
        let mut i: i32 = 0;
        let mut processed: i32 = 0;
        let mut door: i32 = 0;
        let doors: i32 = self.i32(data::doorTask);
        let tile: i32 = self.tileIndex(layer, z, x);
        {
            i = 0;
            processed = 0;
        };
        'cycle1: while processed < self.i32(data::activeDoorCount) {
            door = (doors + field::DoorTask_doors) + i * 336;
            if i > (32 - 1) {
                break 'cycle1;
            }
            if (self.i16(door + field::Door_tile) as i32) == tile {
                self.put_i16(door + field::Door_tile, -1);
                self.removeTileObjects(layer, z, x);
                self.put_i32(
                    data::activeDoorCount,
                    self.i32(data::activeDoorCount).wrapping_sub(1),
                );
                return 1;
            }
            i = i.wrapping_add(1);
        }
        0
    }
    pub(crate) fn canAddDoor(&self) -> i32 {
        if !(self.i32(data::doorTask) != 0) {
            return 1;
        }
        (self.i32(data::activeDoorCount) < 32) as i32
    }
    pub(crate) fn freeDoorSlot(&self, layer: i32, z: i32, x: i32) -> i32 {
        let mut i: i32 = 0;
        let mut slot: i32 = 0;
        let doors: i32 = self.i32(data::doorTask);
        let tile: i32 = self.tileIndex(layer, z, x);
        if !(self.i32(data::doorTask) != 0) {
            return -1;
        }
        slot = -1;
        i = 0;
        'cycle1: while i < 32 {
            if (self.i16(((doors + field::DoorTask_doors) + i * 336) + field::Door_tile) as i32)
                == tile
            {
                return -1;
            }
            if (slot == -1)
                && ((self.i16(((doors + field::DoorTask_doors) + i * 336) + field::Door_tile)
                    as i32)
                    == -1)
            {
                slot = i;
            }
            i = i.wrapping_add(1);
        }
        slot
    }
    pub(crate) fn linkDoorMeshes(&self) {
        let mut door: i32 = 0;
        let mut i: i32 = 0;
        let mut x: i32 = 0;
        let mut layer: i32 = 0;
        let mut z: i32 = 0;
        let mut tile: i32 = 0;
        let mut info: i32 = 0;
        let doors: i32 = self.i32(data::doorTask);
        if (self.u8(self.i32(data::mapData) + field::MapData_staticMap) as i32) == 0 {
            i = 0;
            'cycle1: while self.i32(data::activeDoorCount) > 0 {
                if i > (32 - 1) {
                    break 'cycle1;
                }
                door = (doors + field::DoorTask_doors) + i * 336;
                if (self.i16(door + field::Door_tile) as i32) != -1 {
                    self.put_i16(door + field::Door_tile, -1);
                    self.removeTileObjects(
                        self.u8(door + field::Door_layer) as i32,
                        self.u8(door + field::Door_z) as i32,
                        self.u8(door + field::Door_x) as i32,
                    );
                    self.put_i32(
                        data::activeDoorCount,
                        self.i32(data::activeDoorCount).wrapping_sub(1),
                    );
                }
                i = i.wrapping_add(1);
            }
            layer = 0;
            'cycle2: while layer < (self.u8(self.i32(data::mapData) + field::MapData_layers) as i32)
            {
                z = 0;
                'cycle3: while z < (self.u8(self.i32(data::mapData) + field::MapData_depth) as i32)
                {
                    x = 0;
                    'cycle4: while x
                        < (self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                    {
                        tile = (self.i32(data::mapData) + field::MapData_tiles)
                            + self.tileIndex(layer, z, x) * 44;
                        info = self.i32(data::tileInfo)
                            + (self.u8(tile + field::MapTile_type) as i32) * 16;
                        if (self.u32(info + field::TileInfo_flags) & 16) != 0 {
                            self.addDoor(
                                layer as u32,
                                z as u32,
                                x as u32,
                                self.i8(tile + field::MapTile_rotation) as u8,
                                self.i8(info + field::TileInfo_doorType) as i32,
                            );
                        }
                        x = x.wrapping_add(1);
                    }
                    z = z.wrapping_add(1);
                }
                layer = layer.wrapping_add(1);
            }
        }
        i = 0;
        'cycle5: while i < self.i32(data::activeDoorCount) {
            door = (doors + field::DoorTask_doors) + i * 336;
            self.put_i32(
                ((door + field::Door_panels) + 0) + field::DoorPanel_mesh,
                self.findObjectMesh(
                    (self.u8(door + field::Door_x) as i32)
                        + ((self.u8(door + field::Door_z) as i32)
                            * (self.u8(data::stageMap + field::MapData_width) as i32)),
                    (i * 2) as u32,
                ),
            );
            self.put_i32(
                ((door + field::Door_panels) + 144) + field::DoorPanel_mesh,
                self.findObjectMesh(
                    (self.u8(door + field::Door_x) as i32)
                        + ((self.u8(door + field::Door_z) as i32)
                            * (self.u8(data::stageMap + field::MapData_width) as i32)),
                    ((i * 2) + 1) as u32,
                ),
            );
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn resetDoors(&self) {
        let mut door: i32 = 0;
        let mut i: i32 = 0;
        let mut processed: i32 = 0;
        let doors: i32 = self.i32(data::doorTask);
        {
            i = 0;
            processed = 0;
        };
        'cycle1: while processed < self.i32(data::activeDoorCount) {
            door = (doors + field::DoorTask_doors) + i * 336;
            if (self.i16(door + field::Door_tile) as i32) == -1 {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if i > (32 - 1) {
                break 'cycle1;
            }
            self.put_u8(door + field::Door_changed, 1);
            self.put_i16(door + field::Door_flags, 1);
            self.put_f32(
                (((door + field::Door_panels) + 0) + field::DoorPanel_offset) + field::Vec4_x,
                0.0f32,
            );
            self.put_i16(
                ((door + field::Door_panels) + 0) + field::DoorPanel_flags,
                1,
            );
            self.put_f32(
                (((door + field::Door_panels) + 144) + field::DoorPanel_offset) + field::Vec4_x,
                0.0f32,
            );
            self.put_i16(
                ((door + field::Door_panels) + 144) + field::DoorPanel_flags,
                1,
            );
            processed = processed.wrapping_add(1);
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn insideDoor(&self, door: i32, player: i32) -> i32 {
        if (((((self.f32(((player + 80) + field::Actor_collisionCenter) + field::Vec4_x)
            >= self.f32((door + field::Door_min) + field::Vec4_x))
            && (self.f32(((player + 80) + field::Actor_collisionCenter) + field::Vec4_x)
                <= self.f32((door + field::Door_max) + field::Vec4_x)))
            && (self.f32(((player + 80) + field::Actor_collisionCenter) + field::Vec4_z)
                >= self.f32((door + field::Door_min) + field::Vec4_z)))
            && (self.f32(((player + 80) + field::Actor_collisionCenter) + field::Vec4_z)
                <= self.f32((door + field::Door_max) + field::Vec4_z)))
            && (self.f32(((player + 80) + field::Actor_collisionCenter) + field::Vec4_y)
                >= self.f32((door + field::Door_min) + field::Vec4_y)))
            && (self.f32(((player + 80) + field::Actor_collisionCenter) + field::Vec4_y)
                <= self.f32((door + field::Door_max) + field::Vec4_y))
        {
            return 1;
        }
        0
    }
    pub(crate) fn doorSide(&self, door: i32, slot: u32) -> i32 {
        let locals = self.locals(80);
        let local = locals.at(0);
        let rotation = locals.at(16);
        let mut angle: f32 = 0.0f32;
        let mut matrix: i32 = 0;
        let player: i32 = self.i32(data::players + (slot as i32) * 4);
        let pos: i32 = local;
        self.storeVector(pos, (player + 80) + field::Actor_collisionCenter);
        {
            let place = local + field::Vec4_x;
            self.put_f32(
                place,
                self.f32(place) - (200.0f32 * ((self.u8(door + field::Door_x) as u32) as f32)),
            );
        };
        {
            let place = local + field::Vec4_z;
            self.put_f32(
                place,
                self.f32(place) + (-200.0f32 * ((self.u8(door + field::Door_z) as u32) as f32)),
            );
        };
        angle =
            0.01745329238474369f32 * (((self.i8(door + field::Door_rotation) as i32) * -90) as f32);
        matrix = rotation;
        self.rotateMatrixY(matrix, data::identityMatrix, angle);
        self.transposeMatrix(rotation, rotation);
        self.loadTransform(rotation);
        self.transformVector(local, local);
        !(self.f32(local + field::Vec4_x) <= 0.0f32) as i32
    }
    pub(crate) fn movePanel(&self, panel: i32, side: i32, flags: i16) {
        self.put_i32(panel + field::DoorPanel_direction, side);
        self.put_i16(panel + field::DoorPanel_flags, flags);
        self.put_u8(panel + field::DoorPanel_reserved81, 2);
    }
    pub(crate) fn moveDoor(&self, door: i32, side: i32, flags: i16) {
        if side == 0 {
            self.movePanel((door + field::Door_panels) + 0, side, flags);
        } else {
            self.movePanel((door + field::Door_panels) + 144, side, flags);
        }
    }
    pub(crate) fn checkDoorBounds(&self, door: i32) -> i32 {
        let mut count: i32 = 0;
        let mut i: u32 = 0;
        let mut side: i32 = 0;
        let mut player: i32 = 0;
        let mut slot: u32 = 0;
        if self.i32(data::primaryPlayer) == 0 {
            return 0;
        }
        count = 0;
        i = 0;
        'cycle1: while i < self.u32(data::playerCount) {
            player = self.i32(data::players + (i as i32) * 4);
            if player == 0 {
                return 0;
            }
            count = count + self.insideDoor(door, player);
            slot = i;
            i = i.wrapping_add(1);
        }
        if count != 0 {
            side = self.doorSide(door, slot);
            if self.playerBlocksDoor() != 0 {
                self.moveDoor(door, side, 64);
                return 1;
            }
            self.moveDoor(door, side, 2);
            return 1;
        }
        0
    }
    pub(crate) fn checkDoorDistance(&self, door: i32, mut radius: f32) -> i32 {
        let locals = self.locals(16);
        let center = locals.at(0);
        let mut count: i32 = 0;
        let mut i: u32 = 0;
        let mut side: i32 = 0;
        let mut player: i32 = 0;
        let mut slot: u32 = 0;
        if self.i32(data::primaryPlayer) == 0 {
            return 0;
        }
        radius = radius * radius;
        self.put_f32(
            center + field::Vec4_x,
            200.0f32 * ((self.u8(door + field::Door_x) as u32) as f32),
        );
        self.put_f32(
            center + field::Vec4_z,
            -1.0f32 * (-200.0f32 * ((self.u8(door + field::Door_z) as u32) as f32)),
        );
        self.put_f32(center + field::Vec4_w, 0.0f32);
        self.put_f32(center + field::Vec4_y, 0.0f32);
        count = 0;
        i = 0;
        'cycle1: while i < self.u32(data::playerCount) {
            player = self.i32(data::players + (i as i32) * 4);
            if player == 0 {
                return 0;
            }
            if self.distanceSquaredXZ(center, (player + 80) + field::Actor_collisionCenter)
                <= radius
            {
                count = count.wrapping_add(1);
                slot = i;
            }
            i = i.wrapping_add(1);
        }
        if count == 0 {
            side = self.doorSide(door, slot);
            self.moveDoor(door, side, 16);
            return 1;
        }
        0
    }
    pub(crate) fn checkDoorClosing(&self, door: i32) -> i32 {
        let mut count: i32 = 0;
        let mut i: u32 = 0;
        let mut side: i32 = 0;
        let mut player: i32 = 0;
        let local: i32 = self.i32(data::players + self.i32(data::localPlayerSlot) * 4);
        let mut slot: u32 = 0;
        if local == 0 {
            return 0;
        }
        if !(self.playerBlocksDoor() != 0) {
            if !(self.checkDoorDistance(door, 141.0f32) != 0) {
                count = 0;
                i = 0;
                'cycle1: while i < self.u32(data::playerCount) {
                    player = self.i32(data::players + (i as i32) * 4);
                    if player == 0 {
                        return 0;
                    }
                    count = count + self.insideDoor(door, player);
                    slot = i;
                    i = i.wrapping_add(1);
                }
                if count != 0 {
                    side = self.doorSide(door, slot);
                    if side == 0 {
                        if ((self.i16(((door + field::Door_panels) + 0) + field::DoorPanel_flags)
                            as i32)
                            == 256)
                            || ((self
                                .i16(((door + field::Door_panels) + 0) + field::DoorPanel_flags)
                                as i32)
                                == 128)
                        {
                            self.movePanel((door + field::Door_panels) + 0, side, 2);
                        } else {
                            self.movePanel((door + field::Door_panels) + 144, side, 16);
                        }
                    } else if ((self
                        .i16(((door + field::Door_panels) + 144) + field::DoorPanel_flags)
                        as i32)
                        == 256)
                        || ((self.i16(((door + field::Door_panels) + 144) + field::DoorPanel_flags)
                            as i32)
                            == 128)
                    {
                        self.movePanel((door + field::Door_panels) + 144, side, 2);
                    } else {
                        self.movePanel((door + field::Door_panels) + 0, side, 16);
                    }
                }
            }
            return 1;
        }
        0
    }
    pub(crate) fn playerBlocksDoor(&self) -> i32 {
        let mut player: i32 = 0;
        let mut count: i32 = 0;
        let mut i: u32 = 0;
        if !(self.i32(data::primaryPlayer) != 0) {
            return 0;
        }
        count = 0;
        i = 0;
        'cycle1: while i < self.u32(data::playerCount) {
            player = self.i32(data::players + (i as i32) * 4);
            if !(player != 0) {
                return 0;
            }
            if (((self.u64(player + field::Actor_actionFlags) & 10) != 0)
                || (self.i32(player + field::Actor_action) == 28))
                || (self.i32(player + field::Actor_action) == 8)
            {
                count = count.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        (count != 0) as i32
    }
    pub(crate) fn panelTransform(
        &self,
        world: i32,
        offset: i32,
        base: i32,
        local: i32,
        index: i32,
        angle: i32,
    ) {
        let mut result: i32 = 0;
        let mut source: i32 = 0;
        let mut translation: i32 = 0;
        let mut pos: i32 = 0;
        self.defaultMatrix(world);
        self.defaultMatrix(offset);
        translation = offset;
        pos = data::doorPanelBases + index * 16;
        self.translateMatrix(translation, pos);
        self.multiplyMatrices(world, base, local);
        result = world;
        self.multiplyMatrices(result, world, offset);
        result = world;
        source = world;
        self.rotateMatrixY(result, source, 0.01745329238474369f32 * (angle as f32));
        self.sceGuSetMatrix(2, world);
    }
    pub(crate) fn drawDoor(&self, id: i32, angle: i32, base: i32, local: i32) {
        let locals = self.locals(128);
        let mut model: i32 = 0;
        let mut batch: i32 = 0;
        let mut i: i32 = 0;
        let world = locals.at(0);
        let offset = locals.at(64);
        let mut vertices: i32 = 0;
        let mut vertices2: i32 = 0;
        if !(self.i32(data::doorTask) != 0) {
            return;
        }
        model = self.i32(data::tileModels) + id * 12;
        batch = self.i32(model + field::TileModel_batches);
        self.panelTransform(world, offset, base, local, 0, angle);
        i = 0;
        'cycle1: while i < 6 {
            if (self.u16(batch + field::DrawBatch_count) as i32) != 0 {
                self.bindTexture((self.u8(batch + field::DrawBatch_texture) as i32) + 587);
                vertices = self.i32(batch + field::DrawBatch_data);
                vertices = vertices + 16;
                self.sceGuDrawArray(
                    3,
                    449,
                    self.u16(batch + field::DrawBatch_count) as i32,
                    0,
                    vertices,
                );
            }
            {
                i = i.wrapping_add(1);
                {
                    let prior_value = batch;
                    batch = prior_value.wrapping_add(8);
                }
            };
        }
        self.panelTransform(world, offset, base, local, 1, angle);
        batch = self.i32(model + field::TileModel_batches);
        i = 0;
        'cycle2: while i < 6 {
            if (self.u16(batch + field::DrawBatch_count) as i32) != 0 {
                self.bindTexture((self.u8(batch + field::DrawBatch_texture) as i32) + 587);
                vertices2 = self.i32(batch + field::DrawBatch_data);
                vertices2 = vertices2 + 16;
                self.sceGuDrawArray(
                    3,
                    449,
                    self.u16(batch + field::DrawBatch_count) as i32,
                    0,
                    vertices2,
                );
            }
            {
                i = i.wrapping_add(1);
                {
                    let prior_value = batch;
                    batch = prior_value.wrapping_add(8);
                }
            };
        }
    }
}
