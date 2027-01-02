use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn startResults(&self, next: i32) {
        let mut screen: i32 = 0;
        let mut screen2: i32 = 0;
        if (self.u32(data::missionRules) & 4) != 0 {
            screen = self.createTask(
                data::updateNetworkResults,
                0x3a98,
                236,
                1,
                2,
                data::networkResultsName,
                data::cleanupNetworkResults,
                data::cleanupNetworkResults,
                0,
            );
            self.put_i32(screen + field::NetworkResults_step, 0);
            self.put_i32(screen + field::NetworkResults_next, next);
            self.put_i32(screen + field::NetworkResults_destination, 0);
        } else {
            screen2 = self.createTask(
                data::updateResults,
                0x3a98,
                1372,
                1,
                2,
                data::resultsName,
                data::cleanupResults,
                data::cleanupResults,
                0,
            );
            self.put_i32(screen2 + field::Results_step, 0);
            self.put_i32(screen2 + field::Results_next, next);
            self.put_i32(screen2 + field::Results_destination, 0);
            self.put_i32(screen2 + field::Results_panel, 6);
        }
    }
    pub(crate) fn cleanupResults(&self, task: i32) -> i32 {
        self.endTask(task);
        1
    }
    pub(crate) fn cleanupNetworkResults(&self, task: i32) -> i32 {
        self.endTask(task);
        1
    }
}
