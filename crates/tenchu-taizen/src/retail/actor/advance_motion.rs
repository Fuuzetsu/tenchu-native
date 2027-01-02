use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn advanceActorMotion(&self, actor: i32) {
        let mut entry: i32 = 0;
        let mut block_id = 15;
        'jump: loop {
            match block_id {
                0 => {
                    break;
                }
                1 => {
                    self.adjustMotionHeight(
                        self.i32(data::terrainTrace),
                        actor + field::Actor_model,
                        self.u16(entry + field::ActorMotion_sourceModel) as i32,
                    );
                    block_id = 8;
                    continue 'jump;
                    block_id = 0;
                    continue 'jump;
                }
                2 => {
                    entry = self.i32(actor + field::Actor_partnerMotions)
                        + self.i32(actor + field::Actor_motion) * 6;
                    block_id = 1;
                    continue 'jump;
                }
                3 => {
                    entry = self.i32(actor + field::Actor_motions)
                        + self.i32(actor + field::Actor_motion) * 6;
                    block_id = 1;
                    continue 'jump;
                }
                4 => {
                    block_id = if (self.u64(actor + field::Actor_statusFlags) & 0x20000000) != 0 {
                        2
                    } else {
                        3
                    };
                }
                5 => {
                    block_id = 11;
                    continue 'jump;
                    block_id = 4;
                    continue 'jump;
                }
                6 => {
                    {
                        let place = actor + field::Actor_statusFlags;
                        self.put_u64(place, self.u64(place) | 4);
                    };
                    block_id = 5;
                    continue 'jump;
                }
                7 => {
                    block_id = 6;
                    continue 'jump;
                }
                8 => {
                    return;
                    block_id = 7;
                    continue 'jump;
                }
                9 => {
                    block_id = 8;
                    continue 'jump;
                }
                10 => {
                    block_id = 4;
                    continue 'jump;
                    block_id = 9;
                    continue 'jump;
                }
                11 => {
                    block_id = if !((self.u64(actor + field::Actor_actionFlags) & 4) != 0) {
                        10
                    } else {
                        9
                    };
                }
                12 => {
                    block_id = 11;
                    continue 'jump;
                }
                13 => {
                    block_id = 6;
                    continue 'jump;
                    block_id = 12;
                    continue 'jump;
                }
                14 => {
                    block_id = if self.advanceModel(actor + field::Actor_model, actor) != 0 {
                        13
                    } else {
                        12
                    };
                }
                15 => {
                    block_id = 14;
                    continue 'jump;
                }
                _ => unreachable!(),
            }
        }
    }
}
