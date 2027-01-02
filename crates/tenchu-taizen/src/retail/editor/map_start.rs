use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn initDefaultPlacements(&self) {
        if (self.i8(data::currentStage + field::MissionStage_storyMission) as i32) < 0 {
            if !(self.i8(data::currentStage + field::MissionStage_gameMode) != 0) {
                if (self.u8(self.i32(data::mapData) + field::MapData_layers) as i32) == 1 {
                    self.addPlacement(0, 1, 1, 1, -1, 225);
                } else {
                    self.addPlacement(1, 1, 1, 1, -1, 225);
                }
                match self.i8(data::currentStage + field::MissionStage_missionType) as i32 {
                    0 => {
                        self.addPlacement(1, 1, 5, 2, 1, 162);
                    }
                    1 | 2 => {
                        self.addPlacement(1, 1, 5, 2, -1, 168);
                    }
                    3 => {
                        self.addPlacement(1, 1, 7, 3, 1, 162);
                        self.addPlacement(1, 1, 3, 2, 1, 226);
                    }
                    4 => {
                        self.addPlacement(1, 1, 3, 9, 2, 226);
                        self.addPlacement(1, 3, 3, 2, 0, 0x80a2);
                    }
                    5 => {
                        self.addPlacement(1, 1, 5, 2, 0, 736);
                        self.addPlacement(1, 1, 7, 3, 1, 226);
                    }
                    6 => {
                        self.addPlacement(1, 1, 5, 2, 0, 736);
                        self.addPlacement(1, 2, 5, 3, 0, 736);
                        self.addPlacement(1, 3, 5, 4, 0, 736);
                    }
                    7 => {
                        self.addPlacement(1, 1, 5, 3, -1, 232);
                        self.addPlacement(1, 1, 7, 2, -1, 162);
                    }
                    _ => {}
                }
                self.put_i32(
                    self.i32(data::mapData) + field::MapData_activePlacements,
                    self.i32(
                        data::defaultPlacementCounts
                            + (self.i8(data::currentStage + field::MissionStage_missionType)
                                as i32)
                                * 4,
                    ),
                );
            } else {
                self.addPlacement(1, 1, 1, 1, -1, 225);
                self.addPlacement(1, 5, 1, 2, -1, 225);
                match self.i8(data::currentStage + field::MissionStage_missionType) as i32 {
                    0 => {
                        self.addPlacement(1, 1, 5, 3, 1, 162);
                    }
                    1 | 2 => {
                        self.addPlacement(1, 1, 5, 3, -1, 168);
                    }
                    6 => {
                        self.addPlacement(1, 1, 5, 3, 0, 736);
                        self.addPlacement(1, 2, 5, 4, 0, 736);
                        self.addPlacement(1, 3, 5, 5, 0, 736);
                    }
                    _ => {}
                }
                self.put_i32(
                    self.i32(data::mapData) + field::MapData_activePlacements,
                    self.i32(
                        data::defaultNetworkPlacements
                            + (self.i8(data::currentStage + field::MissionStage_missionType)
                                as i32)
                                * 4,
                    ),
                );
            }
        }
    }
    pub(crate) fn prepareMap(&self) {
        self.gumInitStacks(data::mapStacks, 4, 4, 8, 0);
        self.initMapData();
        self.resetMapData();
        self.setupMapCharacters();
        self.initDefaultPlacements();
        self.saveStageMap(data::stageMap);
    }
    pub(crate) fn prepareNetworkMap(&self) {
        self.gumInitStacks(data::mapStacks, 4, 4, 8, 0);
        self.initMapData();
        self.restoreStageMap(data::stageMap, data::currentStage + field::MissionStage_map);
        self.initNetworkMap();
        self.setupMapCharacters();
    }
}
