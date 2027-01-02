use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn engageOnSight(&self, actor: i32) -> u32 {
        let mut input: u32 = 0;
        if ((self.u32(actor + field::Actor_flags) & 0x81000000) != 0)
            && !((self.u32(actor + field::Actor_flags) & 0x30000) != 0)
        {
            input = 0x80000;
            self.signalPlayerAlert(actor, 1);
            self.put_u16(actor + field::Actor_reaction, 17);
            self.put_u16(actor + field::Actor_reactionStep, 0);
            self.put_i32(actor + field::Actor_reactionTimer, 0);
            return input;
        }
        self.turnTowardTarget(actor);
        input
    }
    pub(crate) fn alertInvestigatePlayers(&self, actor: i32) -> u32 {
        self.guardInvestigatePlayers(actor)
    }
    pub(crate) fn alertInvestigatePosition(&self, actor: i32) -> u32 {
        self.guardInvestigatePosition(actor)
    }
    pub(crate) fn alertInvestigateActor(&self, actor: i32) -> u32 {
        self.guardInvestigateActor(actor)
    }
    pub(crate) fn alertReaction10(&self, actor: i32) -> u32 {
        self.guardReaction10(actor)
    }
    pub(crate) fn resumeCombat(&self, actor: i32) -> u32 {
        let mut input: u32 = 0;
        if !((self.u32(actor + field::Actor_flags) & 0x8000) != 0) {
            if !((self.u32(actor + field::Actor_flags) & 0x20000) != 0) {
                self.playProfileSound(actor, 0);
                input = 0x80000;
            }
            return input;
        }
        let mut choice1 = self.u16(actor + field::Actor_reactionStep) as i32;
        'cases1: loop {
            match choice1 {
                0 => {
                    self.put_u16(actor + field::Actor_reactionSubstep, 0);
                    self.put_u16(
                        actor + field::Actor_reactionStep,
                        self.u16(actor + field::Actor_reactionStep).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    input = self.pursueEnemyTarget(actor, 2500.0f32, 0);
                    if (self.u32(actor + field::Actor_flags) & 0x81000000) != 0 {
                        if self.reserveAttacker(actor) != 0 {
                            self.playProfileSound(actor, 10);
                            self.signalPlayerAlert(actor, 1);
                            self.put_u16(actor + field::Actor_reaction, 17);
                            self.put_u16(actor + field::Actor_reactionStep, 0);
                            self.put_u16(actor + field::Actor_reactionSubstep, 0);
                            self.put_i32(actor + field::Actor_reactionTimer, 0);
                            {
                                let place = actor + field::Actor_flags;
                                self.put_u32(place, self.u32(place) | 0x80000000);
                            };
                            {
                                let place = actor + field::Actor_flags;
                                self.put_u32(place, self.u32(place) & ((!256) as u32));
                            };
                            return 1;
                        }
                        self.turnTowardTarget(actor);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        input
    }
}
