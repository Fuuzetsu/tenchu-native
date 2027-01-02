use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn loadMissionStage(&self, done: i32, mission: i32) {
        let load: i32 = self.createTask(
            data::updateMissionLoad,
            4097,
            84,
            1,
            2,
            data::missionLoadName,
            0,
            0,
            0,
        );
        self.put_i32(load + field::MissionLoad_done, done);
        self.put_i32(self.i32(load + field::MissionLoad_done), 0);
        self.put_i32(load + field::MissionLoad_mission, mission);
        self.put_i32(load + field::MissionLoad_buffer, self.gameAlloc(0xe000, 1));
    }
    pub(crate) fn updateMissionLoad(&self, task: i32) {
        let load: i32 = task;
        match self.i32(load + field::MissionLoad_step) {
            0 => {
                self.put_i32(load + field::MissionLoad_ready, 0);
                if 0 < self.requestRead(
                    data::stageHeaderFile,
                    self.i32(load + field::MissionLoad_buffer),
                    self.i32(load + field::MissionLoad_mission) * 2048,
                    2048,
                    load + field::MissionLoad_ready,
                ) {
                    self.put_i32(
                        load + field::MissionLoad_step,
                        self.i32(load + field::MissionLoad_step).wrapping_add(1),
                    );
                }
            }
            1 => {
                if self.i32(load + field::MissionLoad_ready) != 0 {
                    self.memcpy(
                        data::currentStage,
                        self.i32(load + field::MissionLoad_buffer),
                        1732,
                    );
                    self.put_i32(
                        load + field::MissionLoad_step,
                        self.i32(load + field::MissionLoad_step).wrapping_add(1),
                    );
                }
            }
            2 => {
                self.put_i32(load + field::MissionLoad_ready, 0);
                if 0 < self.requestRead(
                    data::stageSceneFile,
                    self.i32(load + field::MissionLoad_buffer),
                    self.i32(load + field::MissionLoad_mission) * 0xe000,
                    0xe000,
                    load + field::MissionLoad_ready,
                ) {
                    self.put_i32(
                        load + field::MissionLoad_step,
                        self.i32(load + field::MissionLoad_step).wrapping_add(1),
                    );
                }
            }
            3 => {
                if self.i32(load + field::MissionLoad_ready) != 0 {
                    self.memcpy(
                        data::currentStage + field::MissionStage_scenes,
                        self.i32(load + field::MissionLoad_buffer),
                        0xd8ce,
                    );
                    self.gameFree(self.i32(load + field::MissionLoad_buffer));
                    self.put_i32(self.i32(load + field::MissionLoad_done), 1);
                    self.endTask(task);
                }
            }
            _ => {}
        }
    }
}
