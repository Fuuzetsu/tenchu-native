use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn initHitManager(&self) {
        let mut i: i32 = 0;
        self.put_i32(
            data::hitboxes,
            self.gameAlloc((300 as u32).wrapping_mul(4) as i32, 0),
        );
        i = 0;
        'cycle1: while i < 300 {
            self.put_i32(self.i32(data::hitboxes) + i * 4, 0);
            i = i.wrapping_add(1);
        }
        self.put_i16(data::hitboxCapacity, 300);
        self.put_i16(data::hitboxCount, 0);
        self.put_i32(data::enemyProbeActor, 0);
        self.put_i32(
            data::extraBoxes,
            self.gameAlloc((300 as u32).wrapping_mul(4) as i32, 0),
        );
        i = 0;
        'cycle2: while i < 300 {
            self.put_i32(self.i32(data::extraBoxes) + i * 4, 0);
            i = i.wrapping_add(1);
        }
        self.put_i16(data::extraBoxCapacity, 300);
        self.put_i16(data::extraBoxCount, 0);
        self.put_i32(
            data::actorList,
            self.gameAlloc(((2 * 300) as u32).wrapping_mul(4) as i32, 0),
        );
        i = 0;
        'cycle3: while i < 300 {
            self.put_i32(self.i32(data::actorList) + i * 4, 0);
            i = i.wrapping_add(1);
        }
        self.put_i16(data::actorListCapacity, 300);
        self.put_i16(data::actorCount, 0);
        self.put_i32(data::actorListIndex, 0);
        self.put_i32(data::playerProbeActor, 0);
        i = 0;
        'cycle4: while i < 2 {
            self.unregisterCollisionPlayer(i);
            i = i.wrapping_add(1);
        }
        self.setHitRanges(0.0f32, 0.0f32);
    }
    pub(crate) fn setHitRanges(&self, playerRange: f32, objectRange: f32) {
        if playerRange <= 50.0f32 {
            self.put_f32(data::playerHitRange, 300.0f32);
        } else {
            self.put_f32(data::playerHitRange, playerRange);
        }
        if objectRange <= 50.0f32 {
            self.put_f32(data::hitboxRange, 200.0f32);
        } else {
            self.put_f32(data::hitboxRange, objectRange);
        }
    }
    pub(crate) fn prepareHitList(&self) {
        let mut player: i32 = 0;
        let mut box_: i32 = 0;
        let mut i: i32 = 0;
        self.sortHitboxes();
        self.buildActorList();
        i = 0;
        'cycle1: while i < 2 {
            if {
                player = self.i32(data::collisionPlayers + i * 4);
                player
            } != 0
            {
                self.put_i32(
                    player + field::Actor_lastContact,
                    self.put_i32(player + field::Actor_contactActor, 0),
                );
            }
            i = i.wrapping_add(1);
        }
        if !(self.i16(data::hitboxCount) != 0) {
            return;
        }
        i = 0;
        'cycle2: while i < (self.i16(data::hitboxCount) as i32) {
            box_ = self.i32(self.i32(data::hitboxes) + i * 4);
            self.put_i32(
                box_ + field::Hitbox_lastContact,
                self.put_i32(box_ + field::Hitbox_contactActor, 0),
            );
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn updateHitManager(&self, task: i32) {
        self.resetHitCounts();
        self.prepareHitList();
        if !((self.u32(data::controlMask) & 8) != 0) {
            self.detectHits();
        }
    }
    pub(crate) fn releaseHitLists(&self) {
        let mut i: i32 = 0;
        self.endTask(self.i32(data::hitManager));
        if self.i32(data::extraBoxes) != 0 {
            self.gameFree(self.i32(data::extraBoxes));
            self.put_i32(data::extraBoxes, 0);
        }
        if self.i32(data::hitboxes) != 0 {
            self.gameFree(self.i32(data::hitboxes));
            self.put_i32(data::hitboxes, 0);
        }
        if self.i32(data::actorList) != 0 {
            self.gameFree(self.i32(data::actorList));
            self.put_i32(data::actorList, 0);
        }
        i = 0;
        'cycle1: while i < 2 {
            self.put_i32(data::collisionPlayers + i * 4, 0);
            i = i.wrapping_add(1);
        }
        self.put_i32(data::hitManager, 0);
    }
    pub(crate) fn cleanupHitManager(&self, task: i32) -> i32 {
        self.releaseHitLists();
        1
    }
    pub(crate) fn startHitManager(&self) {
        self.put_i32(
            data::hitManager,
            self.createTask(
                data::updateHitManager,
                -32760,
                64,
                0,
                2,
                0x34f5e0,
                data::cleanupHitManager,
                data::cleanupHitManager,
                0,
            ),
        );
        self.initHitManager();
    }
    pub(crate) fn stopHitManager(&self) {
        self.releaseHitLists();
    }
    pub(crate) fn resetHitCounts(&self) {
        if self.i32(data::hitPeak) < self.i32(data::hitTotal) {
            self.put_i32(data::hitPeak, self.i32(data::hitTotal));
        }
        self.put_i32(data::hitTotal, 0);
        self.put_i32(data::hitIndex, 0);
    }
}
