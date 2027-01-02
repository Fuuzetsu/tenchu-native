use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn loadConstructionMap(&self, done: i32) -> i32 {
        let mut load: i32 = 0;
        if (self.i8(data::currentStage + field::MissionStage_storyMission) as i32) < 0 {
            self.put_i8(done, 1);
            return 0;
        }
        load = self.createTask(
            data::readConstructionMap,
            4096,
            80,
            0,
            2,
            data::constructionMapName,
            0,
            0,
            0,
        );
        self.put_i32(load + field::ConstructionMapLoad_done, done);
        self.put_i32(load + field::ConstructionMapLoad_step, 0);
        1
    }
    pub(crate) fn readConstructionMap(&self, task: i32) {
        let load: i32 = task;
        match self.i32(load + field::ConstructionMapLoad_step) {
            0 => {
                self.put_i8(load + field::ConstructionMapLoad_ready, 0);
                self.put_i32(
                    load + field::ConstructionMapLoad_map,
                    self.gameAlloc(0x7990, 0),
                );
                self.put_i32(
                    load + field::ConstructionMapLoad_step,
                    self.i32(load + field::ConstructionMapLoad_step)
                        .wrapping_add(1),
                );
            }
            1 => {
                if 0 < self.requestRead(
                    data::constructionMapFile,
                    self.i32(load + field::ConstructionMapLoad_map),
                    (self.i8(data::currentStage + field::MissionStage_storyMission) as i32)
                        * 0x7990,
                    0x7990,
                    load + field::ConstructionMapLoad_ready,
                ) {
                    self.put_i32(
                        load + field::ConstructionMapLoad_step,
                        self.i32(load + field::ConstructionMapLoad_step)
                            .wrapping_add(1),
                    );
                }
            }
            2 => {
                if self.i8(load + field::ConstructionMapLoad_ready) != 0 {
                    self.memcpy(
                        data::currentStage + field::MissionStage_map,
                        self.i32(load + field::ConstructionMapLoad_map),
                        0x798c,
                    );
                    self.prepareNetworkMap();
                    self.put_i32(
                        load + field::ConstructionMapLoad_step,
                        self.i32(load + field::ConstructionMapLoad_step)
                            .wrapping_add(1),
                    );
                }
            }
            3 => {
                self.gameFree(self.i32(load + field::ConstructionMapLoad_map));
                self.put_i8(self.i32(load + field::ConstructionMapLoad_done), 1);
                self.endTask(task);
            }
            _ => {}
        }
    }
}
