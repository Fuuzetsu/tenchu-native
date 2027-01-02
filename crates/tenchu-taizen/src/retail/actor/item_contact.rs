use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn pickupWarning(&self, actor: i32, message: i32) {
        self.put_i16(
            (actor + field::Actor_inventory) + field::Inventory_message,
            message as i16,
        );
        self.put_i16(
            (actor + field::Actor_inventory) + field::Inventory_messageTimer,
            60,
        );
    }
    pub(crate) fn checkItemContact(&self, actor: i32) -> i32 {
        let mut item: i32 = 0;
        let mut kind: i32 = 0;
        let mut acceptsBait: i32 = 0;
        let mut result: i32 = 0;
        let mut block_id = 116;
        'jump: loop {
            match block_id {
                0 => {
                    break;
                }
                1 => {
                    block_id = 0;
                    continue 'jump;
                }
                2 => {
                    return 0;
                    block_id = 1;
                    continue 'jump;
                }
                3 => {
                    self.setActorAction(actor, 98);
                    self.reservePickup(item, actor, 0);
                    block_id = 35;
                    continue 'jump;
                    block_id = 2;
                    continue 'jump;
                }
                4 => {
                    self.unregisterMissionObject(item, 0x2782);
                    block_id = 3;
                    continue 'jump;
                }
                5 => {
                    self.setActorAction(actor, 98);
                    self.reservePickup(item, actor, 0);
                    block_id = 35;
                    continue 'jump;
                    block_id = 4;
                    continue 'jump;
                }
                6 => {
                    self.unregisterMissionObject(item, 0x2777);
                    block_id = 5;
                    continue 'jump;
                }
                7 => {
                    block_id = 59;
                    continue 'jump;
                    block_id = 6;
                    continue 'jump;
                }
                8 => {
                    result = self.canAddItem(
                        self.u16(item + field::HeldObject_pickupId) as i32,
                        actor + field::Actor_inventory,
                        self.i16(actor + field::Actor_id) as i32,
                    );
                    block_id = 7;
                    continue 'jump;
                }
                9 => {
                    block_id = 8;
                    continue 'jump;
                }
                10 => {
                    return 0;
                    block_id = 9;
                    continue 'jump;
                }
                11 => {
                    return 0;
                    block_id = 10;
                    continue 'jump;
                }
                12 => {
                    self.tossItemFrom(item, actor);
                    block_id = 11;
                    continue 'jump;
                }
                13 => {
                    block_id = 74;
                    continue 'jump;
                    block_id = 12;
                    continue 'jump;
                }
                14 => {
                    acceptsBait = 0;
                    block_id = 13;
                    continue 'jump;
                }
                15 => {
                    self.setActorAction(actor, 98);
                    self.reservePickup(item, actor, 0);
                    block_id = 35;
                    continue 'jump;
                    block_id = 14;
                    continue 'jump;
                }
                16 => {
                    self.pickupWarning(actor, 0);
                    return 0;
                    block_id = 15;
                    continue 'jump;
                }
                17 => {
                    block_id = if !(self.canAddItem(
                        self.i16((item + field::HeldObject_hit) + field::Hitbox_id) as i32,
                        actor + field::Actor_inventory,
                        self.i16(actor + field::Actor_id) as i32,
                    ) != 0)
                    {
                        16
                    } else {
                        15
                    };
                }
                18 => {
                    self.setActorAction(actor, 98);
                    self.reserveWeaponPickup(item, actor);
                    block_id = 35;
                    continue 'jump;
                    block_id = 17;
                    continue 'jump;
                }
                19 => {
                    self.pickupWarning(actor, 0);
                    return 0;
                    block_id = 18;
                    continue 'jump;
                }
                20 => {
                    block_id = if !(self.canAddItem(
                        self.i16((item + field::HeldObject_hit) + field::Hitbox_id) as i32,
                        actor + field::Actor_inventory,
                        self.i16(actor + field::Actor_id) as i32,
                    ) != 0)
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
                    self.pickupWarning(actor, 2);
                    return 0;
                    block_id = 21;
                    continue 'jump;
                }
                23 => block_id = if self.isProfile30(actor) != 0 { 22 } else { 21 },
                24 => {
                    block_id = 23;
                    continue 'jump;
                }
                25 => {
                    return 0;
                    block_id = 24;
                    continue 'jump;
                }
                26 => {
                    block_id = 98;
                    continue 'jump;
                    block_id = 25;
                    continue 'jump;
                }
                27 => {
                    kind = 0;
                    block_id = 26;
                    continue 'jump;
                }
                28 => {
                    block_id = 27;
                    continue 'jump;
                }
                29 => {
                    return 0;
                    block_id = 28;
                    continue 'jump;
                }
                30 => {
                    block_id = 29;
                    continue 'jump;
                }
                31 => {
                    return 0;
                    block_id = 30;
                    continue 'jump;
                }
                32 => {
                    block_id = 31;
                    continue 'jump;
                }
                33 => {
                    return 0;
                    block_id = 32;
                    continue 'jump;
                }
                34 => {
                    return 8;
                    block_id = 33;
                    continue 'jump;
                }
                35 => {
                    self.put_i32(actor + field::Actor_heldObject, item);
                    block_id = 34;
                    continue 'jump;
                }
                36 => {
                    block_id = 35;
                    continue 'jump;
                }
                37 => {
                    return 0;
                    block_id = 36;
                    continue 'jump;
                }
                38 => {
                    block_id = 4;
                    continue 'jump;
                    block_id = 37;
                    continue 'jump;
                }
                39 => {
                    block_id = if !(self
                        .i8(self.i32(actor + field::Actor_profile)
                            + field::ActorProfile_pickupPolicy)
                        != 0)
                    {
                        38
                    } else {
                        37
                    };
                }
                40 => {
                    block_id = 39;
                    continue 'jump;
                }
                41 => {
                    return 0;
                    block_id = 40;
                    continue 'jump;
                }
                42 => {
                    block_id = 6;
                    continue 'jump;
                    block_id = 41;
                    continue 'jump;
                }
                43 => {
                    block_id = if !(self
                        .i8(self.i32(actor + field::Actor_profile)
                            + field::ActorProfile_pickupPolicy)
                        != 0)
                    {
                        42
                    } else {
                        41
                    };
                }
                44 => {
                    block_id = 43;
                    continue 'jump;
                }
                45 => {
                    block_id = 44;
                    continue 'jump;
                }
                46 => {
                    block_id = 45;
                    continue 'jump;
                }
                47 => {
                    block_id = 46;
                    continue 'jump;
                }
                48 => {
                    block_id = 47;
                    continue 'jump;
                }
                49 => {
                    block_id = 48;
                    continue 'jump;
                }
                50 => {
                    return 0;
                    block_id = 49;
                    continue 'jump;
                }
                51 => {
                    block_id = 50;
                    continue 'jump;
                }
                52 => {
                    self.pickupWarning(actor, 0);
                    block_id = 51;
                    continue 'jump;
                }
                53 => block_id = if self.isPlayer(actor) != 0 { 52 } else { 51 },
                54 => {
                    block_id = 53;
                    continue 'jump;
                }
                55 => {
                    self.pickupWarning(actor, 2);
                    block_id = 50;
                    continue 'jump;
                }
                56 => block_id = if self.isPlayer(actor) != 0 { 55 } else { 50 },
                57 => block_id = if result == 0 { 54 } else { 56 },
                58 => {
                    block_id = 57;
                    continue 'jump;
                }
                59 => block_id = if result != 1 { 58 } else { 49 },
                60 => {
                    result = self.canAddItem(
                        self.i16((item + field::HeldObject_hit) + field::Hitbox_id) as i32,
                        actor + field::Actor_inventory,
                        self.i16(actor + field::Actor_id) as i32,
                    );
                    block_id = 59;
                    continue 'jump;
                }
                61 => {
                    block_id = 8;
                    continue 'jump;
                    block_id = 60;
                    continue 'jump;
                }
                62 => {
                    block_id = if (self.i16((item + field::HeldObject_hit) + field::Hitbox_id)
                        as i32)
                        == 0x2774
                    {
                        61
                    } else {
                        60
                    };
                }
                63 => {
                    block_id = 62;
                    continue 'jump;
                }
                64 => {
                    block_id = 10;
                    continue 'jump;
                    block_id = 63;
                    continue 'jump;
                }
                65 => {
                    block_id = if self
                        .i8(self.i32(actor + field::Actor_profile)
                            + field::ActorProfile_pickupPolicy)
                        != 0
                    {
                        64
                    } else {
                        63
                    };
                }
                66 => {
                    block_id = 65;
                    continue 'jump;
                }
                67 => {
                    self.setActorAction(actor, 99);
                    self.reservePickup(item, actor, 1);
                    block_id = 36;
                    continue 'jump;
                    block_id = 66;
                    continue 'jump;
                }
                68 => {
                    self.put_i32(actor + field::Actor_afflictionSource, 0);
                    block_id = 67;
                    continue 'jump;
                    block_id = 67;
                    continue 'jump;
                }
                69 => {
                    self.put_i32(
                        actor + field::Actor_afflictionSource,
                        self.i32(((item + field::HeldObject_hit) + 80) + field::Hitbox_owner),
                    );
                    block_id = 67;
                    continue 'jump;
                    block_id = 68;
                    continue 'jump;
                }
                70 => {
                    return 0;
                    block_id = 69;
                    continue 'jump;
                }
                71 => {
                    block_id =
                        match self.i8(self.i32(actor + field::Actor_profile)
                            + field::ActorProfile_pickupPolicy) as i32
                        {
                            2 => 68,
                            0 => 69,
                            1 => 70,
                            _ => 67,
                        };
                }
                72 => {
                    block_id = 71;
                    continue 'jump;
                }
                73 => {
                    block_id = 12;
                    continue 'jump;
                    block_id = 72;
                    continue 'jump;
                }
                74 => block_id = if !(acceptsBait != 0) { 73 } else { 72 },
                75 => {
                    block_id = 74;
                    continue 'jump;
                }
                76 => {
                    acceptsBait = 0;
                    block_id = 75;
                    continue 'jump;
                }
                77 => {
                    acceptsBait = 1;
                    block_id = 75;
                    continue 'jump;
                }
                78 => {
                    block_id = if self.i8(actor + field::Actor_ignoreItems) != 0 {
                        76
                    } else {
                        77
                    };
                }
                79 => {
                    block_id = 78;
                    continue 'jump;
                }
                80 => {
                    block_id = 14;
                    continue 'jump;
                    block_id = 79;
                    continue 'jump;
                }
                81 => {
                    block_id = if (self.u32(actor + field::Actor_flags) & 0x8000) != 0 {
                        80
                    } else {
                        79
                    };
                }
                82 => {
                    block_id = 81;
                    continue 'jump;
                }
                83 => {
                    block_id = 17;
                    continue 'jump;
                    block_id = 82;
                    continue 'jump;
                }
                84 => block_id = if self.isPlayer(actor) != 0 { 83 } else { 82 },
                85 => {
                    block_id = 84;
                    continue 'jump;
                }
                86 => {
                    return 0;
                    block_id = 85;
                    continue 'jump;
                }
                87 => {
                    block_id = 23;
                    continue 'jump;
                    block_id = 86;
                    continue 'jump;
                }
                88 => block_id = if self.isPlayer(actor) != 0 { 87 } else { 86 },
                89 => {
                    block_id = 88;
                    continue 'jump;
                }
                90 => {
                    block_id = 89;
                    continue 'jump;
                }
                91 => {
                    block_id = 90;
                    continue 'jump;
                }
                92 => {
                    block_id =
                        match self.i16((item + field::HeldObject_hit) + field::Hitbox_id) as i32 {
                            0x2782 => 40,
                            0x277d => 44,
                            0x277c => 45,
                            0x277b => 46,
                            0x277a => 47,
                            0x2777 => 48,
                            0x2719 => 85,
                            0x2765 => 89,
                            0x2767 => 90,
                            0x2766 => 91,
                            _ => 66,
                        };
                }
                93 => {
                    block_id = 92;
                    continue 'jump;
                }
                94 => {
                    block_id = 25;
                    continue 'jump;
                    block_id = 93;
                    continue 'jump;
                }
                95 => {
                    block_id = if (self.u32(item + field::HeldObject_flags) & 32) != 0 {
                        94
                    } else {
                        93
                    };
                }
                96 => {
                    block_id = 95;
                    continue 'jump;
                }
                97 => {
                    block_id = 2;
                    continue 'jump;
                    block_id = 96;
                    continue 'jump;
                }
                98 => {
                    block_id =
                        if (kind != 1) || !((self.u32(item + field::HeldObject_flags) & 4) != 0) {
                            97
                        } else {
                            96
                        };
                }
                99 => {
                    block_id = 98;
                    continue 'jump;
                }
                100 => {
                    kind = 3;
                    block_id = 99;
                    continue 'jump;
                }
                101 => {
                    kind = 1;
                    block_id = 99;
                    continue 'jump;
                }
                102 => {
                    kind = 2;
                    block_id = 99;
                    continue 'jump;
                }
                103 => {
                    block_id = 27;
                    continue 'jump;
                    block_id = 99;
                    continue 'jump;
                }
                104 => {
                    block_id = if ((self.i16((item + field::HeldObject_hit) + field::Hitbox_id)
                        as i32)
                        >= 0x2788)
                        && ((self.i16((item + field::HeldObject_hit) + field::Hitbox_id) as i32)
                            <= 0x4e1f)
                    {
                        102
                    } else {
                        103
                    };
                }
                105 => {
                    block_id = if ((self.i16((item + field::HeldObject_hit) + field::Hitbox_id)
                        as i32)
                        >= 10000)
                        && ((self.i16((item + field::HeldObject_hit) + field::Hitbox_id) as i32)
                            <= 0x2787)
                    {
                        101
                    } else {
                        104
                    };
                }
                106 => {
                    block_id = if ((self.i16((item + field::HeldObject_hit) + field::Hitbox_id)
                        as i32)
                        >= 0x2760)
                        && ((self.i16((item + field::HeldObject_hit) + field::Hitbox_id) as i32)
                            <= 0x2763)
                    {
                        100
                    } else {
                        105
                    };
                }
                107 => {
                    block_id = 106;
                    continue 'jump;
                }
                108 => {
                    block_id = 29;
                    continue 'jump;
                    block_id = 107;
                    continue 'jump;
                }
                109 => {
                    block_id = if self.i8(actor + field::Actor_contactKind) != 0 {
                        108
                    } else {
                        107
                    };
                }
                110 => {
                    block_id = 109;
                    continue 'jump;
                }
                111 => {
                    block_id = 31;
                    continue 'jump;
                    block_id = 110;
                    continue 'jump;
                }
                112 => block_id = if !(item != 0) { 111 } else { 110 },
                113 => {
                    item = self.i32(actor + field::Actor_contactActor);
                    block_id = 112;
                    continue 'jump;
                }
                114 => {
                    block_id = 33;
                    continue 'jump;
                    block_id = 113;
                    continue 'jump;
                }
                115 => {
                    block_id = if (self.i32(actor + field::Actor_action) as u32) > 10 {
                        114
                    } else {
                        113
                    };
                }
                116 => {
                    block_id = 115;
                    continue 'jump;
                }
                _ => unreachable!(),
            }
        }
        0
    }
}
