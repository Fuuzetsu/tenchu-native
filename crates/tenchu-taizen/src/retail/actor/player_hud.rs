use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn playerHudVisible(&self) -> i32 {
        if ((self.u16(data::sceneFlags) as i32) & 1) != 0 {
            return 0;
        }
        ((self.u8(data::hidePlayerHud) as i32) != 1) as i32
    }
    pub(crate) fn currentHudStats(&self) -> i32 {
        if self.i32(data::playerHud + field::PlayerHud_actor) != 0 {
            return (data::playerHud + field::PlayerHud_players)
                + self.i32(data::playerHud + field::PlayerHud_slot) * 28;
        }
        0
    }
    pub(crate) fn isHudPlayer(&self, actor: i32) -> i32 {
        if self.i32(data::playerHud + field::PlayerHud_actor) != 0 {
            return (self.i32(data::playerHud + field::PlayerHud_actor) == actor) as i32;
        }
        0
    }
    pub(crate) fn resetHudDetection(&self, distance: f32, state: i32) {
        let mut player: i32 = 0;
        let mut i: u32 = 0;
        'cycle1: while i < self.u32(data::playerCount) {
            player = self.i32(data::players + (i as i32) * 4);
            if !(player != 0) {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            self.put_f32(
                ((data::playerHud + field::PlayerHud_players)
                    + (self.i16(player + field::Actor_slot) as i32) * 28)
                    + field::PlayerHealth_nearestDistance,
                distance,
            );
            self.put_i32(
                ((data::playerHud + field::PlayerHud_players)
                    + (self.i16(player + field::Actor_slot) as i32) * 28)
                    + field::PlayerHealth_detectionState,
                state,
            );
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn recordAwarenessDistances(&self, actor: i32) {
        let mut stats: i32 = 0;
        let mut player: i32 = 0;
        let mut slot: i32 = 0;
        let mut i: u32 = 0;
        'cycle1: while i < self.u32(data::playerCount) {
            player = self.i32(data::players + (i as i32) * 4);
            if !(player != 0) || (actor == player) {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            slot = self.i16(player + field::Actor_slot) as i32;
            stats = (data::playerHud + field::PlayerHud_players)
                + (self.i16(player + field::Actor_slot) as i32) * 28;
            if self.f32(stats + field::PlayerHealth_nearestDistance)
                > self.f32(
                    ((actor + field::Actor_awareness) + slot * 16)
                        + field::PlayerAwareness_distance,
                )
            {
                self.put_f32(
                    stats + field::PlayerHealth_nearestDistance,
                    self.f32(
                        ((actor + field::Actor_awareness) + slot * 16)
                            + field::PlayerAwareness_distance,
                    ),
                );
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn recordPlayerDistance(&self, actor: i32, distance: f32) {
        let stats: i32 = (data::playerHud + field::PlayerHud_players)
            + (self.i16(actor + field::Actor_slot) as i32) * 28;
        if self.f32(stats + field::PlayerHealth_nearestDistance) > distance {
            self.put_f32(stats + field::PlayerHealth_nearestDistance, distance);
        }
    }
    pub(crate) fn setHudPlayer(&self, actor: i32) {
        if !(self.i32(data::playerHud + field::PlayerHud_actor) != 0) {
            self.put_i32(data::playerHud + field::PlayerHud_actor, actor);
            self.put_i32(
                data::playerHud + field::PlayerHud_slot,
                self.i16(actor + field::Actor_slot) as i32,
            );
            return;
        }
        if self.i32(data::playerHud + field::PlayerHud_actor) == actor {
            self.put_i32(data::playerHud + field::PlayerHud_actor, actor);
            self.put_i32(
                data::playerHud + field::PlayerHud_slot,
                self.i16(actor + field::Actor_slot) as i32,
            );
            return;
        }
        self.put_i32(data::playerHud + field::PlayerHud_actor, actor);
        self.put_i32(
            data::playerHud + field::PlayerHud_slot,
            self.i16(actor + field::Actor_slot) as i32,
        );
    }
    pub(crate) fn resetPlayerHud(&self) {
        let mut player: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < 2 {
            player = self.i32(data::players + i * 4);
            if player != 0 {
                self.put_f32(
                    ((data::playerHud + field::PlayerHud_players)
                        + (self.i16(player + field::Actor_slot) as i32) * 28)
                        + field::PlayerHealth_health,
                    0.0f32,
                );
                self.put_f32(
                    ((data::playerHud + field::PlayerHud_players)
                        + (self.i16(player + field::Actor_slot) as i32) * 28)
                        + field::PlayerHealth_previousHealth,
                    0.0f32,
                );
                self.put_u32(
                    ((data::playerHud + field::PlayerHud_players)
                        + (self.i16(player + field::Actor_slot) as i32) * 28)
                        + field::PlayerHealth_flags,
                    0,
                );
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn showDamage(&self, actor: i32, alive: i32, flags: i32) {
        let mut i: u32 = 0;
        let mut bar: i32 = 0;
        if self.u32(data::playerHud + field::PlayerHud_hitCount) < 10 {
            i = 0;
            'cycle1: while i < self.u32(data::playerHud + field::PlayerHud_hitCount) {
                if (self.u16(actor + field::Actor_instanceId) as i32)
                    == (self.u16(
                        ((data::playerHud + field::PlayerHud_hits) + (i as i32) * 36)
                            + field::DamageBar_instanceId,
                    ) as i32)
                {
                    break 'cycle1;
                }
                i = i.wrapping_add(1);
            }
            bar = (data::playerHud + field::PlayerHud_hits) + (i as i32) * 36;
            self.put_u16(
                bar + field::DamageBar_previousHealth,
                (self.f32(actor + field::Actor_previousHealth) as i16) as u16,
            );
            self.put_u16(
                bar + field::DamageBar_health,
                (if alive != 0 {
                    (self.f32(actor + field::Actor_health) as i16) as i32
                } else {
                    0
                }) as u16,
            );
            self.put_u16(
                bar + field::DamageBar_maxHealth,
                (self.f32(actor + field::Actor_maxHealth) as i16) as u16,
            );
            self.put_u16(
                bar + field::DamageBar_frames,
                (if alive != 0 { 360 } else { 180 }) as u16,
            );
            self.put_u16(
                bar + field::DamageBar_instanceId,
                self.u16(actor + field::Actor_instanceId),
            );
            self.put_u16(bar + field::DamageBar_delay, 40);
            self.put_i32(bar + field::DamageBar_alpha, 128);
            self.put_u32(bar + field::DamageBar_color, 0);
            if (flags & 32) != 0 {
                self.put_u16(bar + field::DamageBar_flags, 32);
                self.put_u16(bar + field::DamageBar_flashFrame, 0);
            } else {
                self.put_u16(bar + field::DamageBar_flags, 0);
            }
            if i == self.u32(data::playerHud + field::PlayerHud_hitCount) {
                self.put_u32(
                    data::playerHud + field::PlayerHud_hitCount,
                    self.u32(data::playerHud + field::PlayerHud_hitCount)
                        .wrapping_add(1),
                );
            }
        }
    }
}
