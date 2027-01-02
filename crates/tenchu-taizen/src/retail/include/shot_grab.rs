use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn actor107Grab66(&self, actor: i32) {
        let mut victim: i32 = 0;
        let mut block_id = 41;
        'jump: loop {
            match block_id {
                0 => {
                    break;
                }
                1 => {
                    block_id = 16;
                    continue 'jump;
                    block_id = 0;
                    continue 'jump;
                }
                2 => {
                    self.stopKillCamera(actor, 0x20000000);
                    block_id = 1;
                    continue 'jump;
                }
                3 => block_id = if 0 != 0 { 2 } else { 1 },
                4 => {
                    block_id = 3;
                    continue 'jump;
                }
                5 => {
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) & ((!64) as u32));
                    };
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) & !4);
                    };
                    self.blendToIdle(actor, 0, 0);
                    block_id = 4;
                    continue 'jump;
                }
                6 => block_id = if self.motionEnded(actor) != 0 { 5 } else { 4 },
                7 => {
                    self.unlinkActors(actor);
                    {
                        let place = actor + field::Actor_motionEvents;
                        self.put_i8(place, ((self.i8(place) as i32) & !1) as i8);
                    };
                    block_id = 20;
                    continue 'jump;
                    block_id = 6;
                    continue 'jump;
                }
                8 => {
                    self.createEffect(104, 0, 0, actor, 0);
                    block_id = 7;
                    continue 'jump;
                }
                9 => {
                    block_id = 23;
                    continue 'jump;
                    block_id = 8;
                    continue 'jump;
                }
                10 => {
                    self.put_i16(actor + field::Actor_stance, 0);
                    block_id = 9;
                    continue 'jump;
                }
                11 => {
                    block_id = 10;
                    continue 'jump;
                }
                12 => {
                    return;
                    block_id = 11;
                    continue 'jump;
                }
                13 => {
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    block_id = 29;
                    continue 'jump;
                    block_id = 12;
                    continue 'jump;
                }
                14 => {
                    self.startKillCamera(actor, victim, 32);
                    block_id = 13;
                    continue 'jump;
                }
                15 => {
                    block_id = 14;
                    continue 'jump;
                }
                16 => {
                    return;
                    block_id = 15;
                    continue 'jump;
                }
                17 => {
                    block_id = 16;
                    continue 'jump;
                }
                18 => {
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) & ((!64) as u32));
                    };
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) & !4);
                    };
                    self.blendToIdle(actor, 0, 0);
                    block_id = 17;
                    continue 'jump;
                    block_id = 17;
                    continue 'jump;
                }
                19 => {
                    block_id = 6;
                    continue 'jump;
                    block_id = 18;
                    continue 'jump;
                }
                20 => {
                    block_id = if (self.i32(victim + field::Actor_action) == 67)
                        || (self.i32(victim + field::Actor_action) == 44)
                    {
                        19
                    } else {
                        18
                    };
                }
                21 => {
                    block_id = 20;
                    continue 'jump;
                }
                22 => {
                    block_id = 8;
                    continue 'jump;
                    block_id = 21;
                    continue 'jump;
                }
                23 => {
                    block_id = if ((self.i8(actor + field::Actor_motionEvents) as i32) & 1) != 0 {
                        22
                    } else {
                        21
                    };
                }
                24 => {
                    block_id = 23;
                    continue 'jump;
                }
                25 => {
                    block_id = 10;
                    continue 'jump;
                    block_id = 24;
                    continue 'jump;
                }
                26 => {
                    block_id = if ((self.f32((actor + field::Actor_position) + field::Vec4_y)
                        - self.f32((victim + field::Actor_position) + field::Vec4_y))
                        as f32)
                        .abs()
                        > 220.0f32
                    {
                        25
                    } else {
                        24
                    };
                }
                27 => {
                    block_id = 26;
                    continue 'jump;
                }
                28 => {
                    block_id = 12;
                    continue 'jump;
                    block_id = 27;
                    continue 'jump;
                }
                29 => {
                    block_id = if self.checkGrabEscape(actor, victim) != 0 {
                        28
                    } else {
                        27
                    };
                }
                30 => {
                    block_id = 29;
                    continue 'jump;
                }
                31 => {
                    return;
                    block_id = 30;
                    continue 'jump;
                }
                32 => {
                    block_id = 14;
                    continue 'jump;
                    block_id = 31;
                    continue 'jump;
                }
                33 => {
                    block_id = if !(self.checkGrabEscape(actor, victim) != 0) {
                        32
                    } else {
                        31
                    };
                }
                34 => {
                    block_id = 33;
                    continue 'jump;
                }
                35 => {
                    self.alignLift(actor, victim, 186, 1);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    block_id = 17;
                    continue 'jump;
                    block_id = 34;
                    continue 'jump;
                }
                36 => {
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    block_id = 35;
                    continue 'jump;
                }
                37 => {
                    block_id = 17;
                    continue 'jump;
                    block_id = 36;
                    continue 'jump;
                }
                38 => {
                    block_id = if !(self.i16(victim + field::Actor_actionStep) != 0) {
                        37
                    } else {
                        36
                    };
                }
                39 => {
                    self.beginLift(actor);
                    block_id = 38;
                    continue 'jump;
                }
                40 => {
                    block_id = match self.i16(actor + field::Actor_actionStep) as i32 {
                        3 => 30,
                        2 => 34,
                        1 => 35,
                        0 => 39,
                        _ => 17,
                    };
                }
                41 => {
                    victim = self.i32(actor + field::Actor_victim);
                    block_id = 40;
                    continue 'jump;
                }
                _ => unreachable!(),
            }
        }
    }
    pub(crate) fn actor11Grab66(&self, actor: i32) {
        let mut victim: i32 = 0;
        let mut block_id = 41;
        'jump: loop {
            match block_id {
                0 => {
                    break;
                }
                1 => {
                    block_id = 16;
                    continue 'jump;
                    block_id = 0;
                    continue 'jump;
                }
                2 => {
                    self.stopKillCamera(actor, 0x20000000);
                    block_id = 1;
                    continue 'jump;
                }
                3 => block_id = if 1 != 0 { 2 } else { 1 },
                4 => {
                    block_id = 3;
                    continue 'jump;
                }
                5 => {
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) & ((!64) as u32));
                    };
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) & !4);
                    };
                    self.blendToIdle(actor, 0, 0);
                    block_id = 4;
                    continue 'jump;
                }
                6 => block_id = if self.motionEnded(actor) != 0 { 5 } else { 4 },
                7 => {
                    self.unlinkActors(actor);
                    {
                        let place = actor + field::Actor_motionEvents;
                        self.put_i8(place, ((self.i8(place) as i32) & !1) as i8);
                    };
                    block_id = 20;
                    continue 'jump;
                    block_id = 6;
                    continue 'jump;
                }
                8 => {
                    self.createEffect(104, 0, 0, actor, 0);
                    block_id = 7;
                    continue 'jump;
                }
                9 => {
                    block_id = 23;
                    continue 'jump;
                    block_id = 8;
                    continue 'jump;
                }
                10 => {
                    self.put_i16(actor + field::Actor_stance, 0);
                    block_id = 9;
                    continue 'jump;
                }
                11 => {
                    block_id = 10;
                    continue 'jump;
                }
                12 => {
                    return;
                    block_id = 11;
                    continue 'jump;
                }
                13 => {
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    block_id = 29;
                    continue 'jump;
                    block_id = 12;
                    continue 'jump;
                }
                14 => {
                    self.startKillCamera(actor, victim, 32);
                    block_id = 13;
                    continue 'jump;
                }
                15 => {
                    block_id = 14;
                    continue 'jump;
                }
                16 => {
                    return;
                    block_id = 15;
                    continue 'jump;
                }
                17 => {
                    block_id = 16;
                    continue 'jump;
                }
                18 => {
                    {
                        let place = actor + field::Actor_flags;
                        self.put_u32(place, self.u32(place) & ((!64) as u32));
                    };
                    {
                        let place = actor + field::Actor_actionFlags;
                        self.put_u64(place, self.u64(place) & !4);
                    };
                    self.blendToIdle(actor, 0, 0);
                    block_id = 17;
                    continue 'jump;
                    block_id = 17;
                    continue 'jump;
                }
                19 => {
                    block_id = 6;
                    continue 'jump;
                    block_id = 18;
                    continue 'jump;
                }
                20 => {
                    block_id = if (self.i32(victim + field::Actor_action) == 67)
                        || (self.i32(victim + field::Actor_action) == 44)
                    {
                        19
                    } else {
                        18
                    };
                }
                21 => {
                    block_id = 20;
                    continue 'jump;
                }
                22 => {
                    block_id = 8;
                    continue 'jump;
                    block_id = 21;
                    continue 'jump;
                }
                23 => {
                    block_id = if ((self.i8(actor + field::Actor_motionEvents) as i32) & 1) != 0 {
                        22
                    } else {
                        21
                    };
                }
                24 => {
                    block_id = 23;
                    continue 'jump;
                }
                25 => {
                    block_id = 10;
                    continue 'jump;
                    block_id = 24;
                    continue 'jump;
                }
                26 => {
                    block_id = if ((self.f32((actor + field::Actor_position) + field::Vec4_y)
                        - self.f32((victim + field::Actor_position) + field::Vec4_y))
                        as f32)
                        .abs()
                        > 220.0f32
                    {
                        25
                    } else {
                        24
                    };
                }
                27 => {
                    block_id = 26;
                    continue 'jump;
                }
                28 => {
                    block_id = 12;
                    continue 'jump;
                    block_id = 27;
                    continue 'jump;
                }
                29 => {
                    block_id = if self.checkGrabEscape(actor, victim) != 0 {
                        28
                    } else {
                        27
                    };
                }
                30 => {
                    block_id = 29;
                    continue 'jump;
                }
                31 => {
                    return;
                    block_id = 30;
                    continue 'jump;
                }
                32 => {
                    block_id = 14;
                    continue 'jump;
                    block_id = 31;
                    continue 'jump;
                }
                33 => {
                    block_id = if !(self.checkGrabEscape(actor, victim) != 0) {
                        32
                    } else {
                        31
                    };
                }
                34 => {
                    block_id = 33;
                    continue 'jump;
                }
                35 => {
                    self.alignLift(actor, victim, 186, 1);
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    block_id = 17;
                    continue 'jump;
                    block_id = 34;
                    continue 'jump;
                }
                36 => {
                    self.put_i16(
                        actor + field::Actor_actionStep,
                        self.i16(actor + field::Actor_actionStep).wrapping_add(1),
                    );
                    block_id = 35;
                    continue 'jump;
                }
                37 => {
                    block_id = 17;
                    continue 'jump;
                    block_id = 36;
                    continue 'jump;
                }
                38 => {
                    block_id = if !(self.i16(victim + field::Actor_actionStep) != 0) {
                        37
                    } else {
                        36
                    };
                }
                39 => {
                    self.beginLift(actor);
                    block_id = 38;
                    continue 'jump;
                }
                40 => {
                    block_id = match self.i16(actor + field::Actor_actionStep) as i32 {
                        3 => 30,
                        2 => 34,
                        1 => 35,
                        0 => 39,
                        _ => 17,
                    };
                }
                41 => {
                    victim = self.i32(actor + field::Actor_victim);
                    block_id = 40;
                    continue 'jump;
                }
                _ => unreachable!(),
            }
        }
    }
}
