use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn cleanupMeshBuild(&self, task: i32) -> i32 {
        self.releaseMapMeshes();
        self.endTask(task);
        1
    }
    pub(crate) fn extraBlocks(&self) -> i32 {
        let mut doors: i32 = 0;
        if (self.u8(self.i32(data::mapData) + field::MapData_staticMap) as i32) == 1 {
            doors = self.i32(self.i32(data::mapData) + field::MapData_doorBlocks);
        } else {
            doors = self.doorCount() * 2
        }
        self.i32(self.i32(data::mapData) + field::MapData_extraCount) + doors
    }
    pub(crate) fn startMeshBuild(&self, finished: i32) -> i32 {
        let build: i32 = self.createTask(
            data::buildMapMeshes,
            4097,
            108,
            0,
            2,
            data::meshTaskName,
            data::cleanupMeshBuild,
            data::cleanupMeshBuild,
            0,
        );
        if build != 0 {
            self.put_i32(build + field::MeshTask_step, 0);
            self.put_i32(
                build + field::MeshTask_layers,
                if (self.i8(data::currentStage + field::MissionStage_mapMode) as i32) == 12 {
                    self.u8(data::stageMap + field::MapData_layers) as i32
                } else {
                    (self.u8(data::stageMap + field::MapData_layers) as i32) + 1
                },
            );
            self.put_i32(build + field::MeshTask_layer, 0);
            self.put_i32(build + field::MeshTask_surfaceCount, 0);
            self.put_i32(
                build + field::MeshTask_width,
                self.u8(data::stageMap + field::MapData_width) as i32,
            );
            self.put_i32(
                build + field::MeshTask_depth,
                self.u8(data::stageMap + field::MapData_depth) as i32,
            );
            self.put_i32(
                build + field::MeshTask_totalLayers,
                self.i32(build + field::MeshTask_layers) + 1,
            );
            self.put_i32(build + field::MeshTask_extraCount, self.extraBlocks());
            self.put_i32(
                build + field::MeshTask_objectCount,
                self.i32(self.i32(data::mapData) + field::MapData_objectCount),
            );
            self.put_i32(build + field::MeshTask_result, data::collisionGrid);
            self.put_i32(build + field::MeshTask_finished, finished);
            return data::collisionGrid;
        }
        0
    }
    pub(crate) fn releaseMapMeshes(&self) {
        let mut z: i32 = 0;
        let mut x: i32 = 0;
        let mut layer: i32 = 0;
        let width: i32 = self.u8(data::stageMap + field::MapData_width) as i32;
        let depth: i32 = self.u8(data::stageMap + field::MapData_depth) as i32;
        let layers: i32 =
            if (self.i8(data::currentStage + field::MissionStage_mapMode) as i32) == 12 {
                self.u8(data::stageMap + field::MapData_layers) as i32
            } else {
                (self.u8(data::stageMap + field::MapData_layers) as i32) + 1
            };
        let extras: i32 = self.extraBlocks();
        let objects: i32 = self.i32(self.i32(data::mapData) + field::MapData_objectCount);
        self.resetSurfaces();
        layer = 0;
        'cycle1: while layer < layers {
            z = 0;
            'cycle2: while z < depth {
                x = 0;
                'cycle3: while x < width {
                    if self.i32(
                        (self.i32(self.i32(data::meshLayers) + layer * 4)
                            + (x + (z * width)) * 112)
                            + field::MeshBounds_triangles,
                    ) != 0
                    {
                        self.put_i32(
                            (self.i32(self.i32(data::meshLayers) + layer * 4)
                                + (x + (z * width)) * 112)
                                + field::MeshBounds_triangles,
                            0,
                        );
                    }
                    x = x.wrapping_add(1);
                }
                z = z.wrapping_add(1);
            }
            if self.i32(self.i32(data::meshLayers) + layer * 4) != 0 {
                self.put_i32(self.i32(data::meshLayers) + layer * 4, 0);
            }
            layer = layer.wrapping_add(1);
        }
        z = 0;
        'cycle4: while z < (extras + objects) {
            if self.i32(
                (self.i32(self.i32(data::meshLayers) + layer * 4) + z * 112)
                    + field::MeshBounds_triangles,
            ) != 0
            {
                self.put_i32(
                    (self.i32(self.i32(data::meshLayers) + layer * 4) + z * 112)
                        + field::MeshBounds_triangles,
                    0,
                );
            }
            z = z.wrapping_add(1);
        }
        if self.i32(self.i32(data::meshLayers) + layer * 4) != 0 {
            self.put_i32(self.i32(data::meshLayers) + layer * 4, 0);
        }
        if self.i32(data::meshLayers) != 0 {
            self.put_i32(data::meshLayers, 0);
        }
        if self.i32(data::meshCells) != 0 {
            self.put_i32(data::meshCells, 0);
        }
        self.gameFree(self.i32(data::meshBuffer));
        self.put_i32(data::meshBuffer, 0);
    }
}
