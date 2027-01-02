use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn stealthPathBlocked(&self, attacker: i32, victim: i32, approach: i32) -> i32 {
        let locals = self.locals(288);
        let hit = locals.at(0);
        let delta = locals.at(240);
        let start = locals.at(256);
        let end = locals.at(272);
        let mut out: i32 = 0;
        let mut mask: u32 = 0x840000;
        let mut blocked: i32 = 0;
        self.defaultVector(delta);
        self.defaultVector(start);
        self.defaultVector(end);
        match approach {
            2 => {
                self.jointPosition(start, attacker + field::Actor_model, 1);
                self.jointPosition(end, victim + field::Actor_model, 1);
                self.subtractVector(delta, end, start);
                mask = mask | 0x20000;
            }
            3 | 4 => {
                if self.f32((attacker + field::Actor_position) + field::Vec4_y)
                    > (self.f32((victim + field::Actor_position) + field::Vec4_y) - 60.0f32)
                {
                    self.jointPosition(start, attacker + field::Actor_model, 1);
                    self.jointPosition(end, victim + field::Actor_model, 1);
                    {
                        let place = end + field::Vec4_y;
                        self.put_f32(
                            place,
                            self.f32(place)
                                + (0.8999999761581421f32
                                    * self.f32(
                                        self.i32(attacker + field::Actor_profile)
                                            + field::ActorProfile_bodyHeight,
                                    )),
                        );
                    };
                    self.subtractVector(delta, end, start);
                } else {
                    out = start;
                    self.storeVector(out, victim + field::Actor_position);
                    {
                        let place = start + field::Vec4_y;
                        self.put_f32(
                            place,
                            self.f32(place)
                                + (0.5f32
                                    * self.f32(
                                        self.i32(victim + field::Actor_profile)
                                            + field::ActorProfile_bodyHeight,
                                    )),
                        );
                    };
                    self.zeroVector(delta);
                    {
                        let place = delta + field::Vec4_y;
                        self.put_f32(
                            place,
                            self.f32(place)
                                + ((0.5f32
                                    * self.f32(
                                        self.i32(victim + field::Actor_profile)
                                            + field::ActorProfile_bodyHeight,
                                    ))
                                    + (0.5f32
                                        * self.f32(
                                            self.i32(attacker + field::Actor_profile)
                                                + field::ActorProfile_bodyHeight,
                                        ))),
                        );
                    };
                    if (self.traceTerrainWithNormal(
                        start,
                        self.f32((attacker + 80) + field::Actor_radius),
                        delta,
                        hit,
                        mask,
                        0,
                        0,
                    ) != 0)
                        && (self.i16(hit + field::TerrainHit_count) != 0)
                    {
                        return 1;
                    }
                    self.jointPosition(start, attacker + field::Actor_model, 1);
                    self.jointPosition(end, victim + field::Actor_model, 1);
                    self.subtractVector(delta, end, start);
                    mask = mask | 0x20000;
                }
            }
            5 => {
                out = start;
                self.storeVector(out, attacker + field::Actor_position);
                {
                    let place = start + field::Vec4_y;
                    self.put_f32(place, self.f32(place) - 60.0f32);
                };
                self.jointPosition(end, victim + field::Actor_model, 1);
                {
                    let place = end + field::Vec4_y;
                    self.put_f32(
                        place,
                        self.f32(place)
                            + self.f32(
                                self.i32(attacker + field::Actor_profile)
                                    + field::ActorProfile_bodyHeight,
                            ),
                    );
                };
                self.subtractVector(delta, end, start);
            }
            _ => {
                out = start;
                self.storeVector(out, attacker + field::Actor_position);
                {
                    let place = start + field::Vec4_y;
                    self.put_f32(place, self.f32(place) - 60.0f32);
                };
                self.jointPosition(end, victim + field::Actor_model, 1);
                self.subtractVector(delta, end, start);
            }
        }
        if (self.traceTerrainWithNormal(
            start,
            self.f32((attacker + 80) + field::Actor_radius),
            delta,
            hit,
            mask,
            0,
            0,
        ) != 0)
            && (self.i16(hit + field::TerrainHit_count) != 0)
        {
            blocked = 1;
        }
        blocked
    }
}
