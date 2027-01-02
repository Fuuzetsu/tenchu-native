use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn findNearbyActor(
        &self,
        actor: i32,
        range: f32,
        height: f32,
        avoid: u32,
        groups: u32,
    ) -> i32 {
        let mut other: i32 = 0;
        let mut dx: f32 = 0.0f32;
        let mut match_: i32 = 0;
        let mut dz: f32 = 0.0f32;
        let mut limit: f32 = 0.0f32;
        let mut distance: f32 = 0.0f32;
        let mut fallback: i32 = 0;
        let count: i32 = self.i16(data::actorCount) as i32;
        let list: i32 = self.i32(data::actorList);
        let radius: f32 = self.f32((actor + 80) + field::Actor_radius) + range;
        let mut i: i32 = 0;
        'cycle1: while i < count {
            other = self.i32(list + i * 4);
            if !(other != 0) {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            match_ = 0;
            if (((groups & 1) != 0) && ((self.i16(other + field::Actor_id) as i32) > 0))
                && ((self.i16(other + field::Actor_id) as i32) <= 5)
            {
                match_ = match_.wrapping_add(1);
            }
            if (((groups & 2) != 0) && ((self.i16(other + field::Actor_id) as i32) >= 1000))
                && ((self.i16(other + field::Actor_id) as i32) <= 1500)
            {
                match_ = match_.wrapping_add(1);
            }
            if (((groups & 4) != 0) && ((self.i16(other + field::Actor_id) as i32) >= 5100))
                && ((self.i16(other + field::Actor_id) as i32) <= 5300)
            {
                match_ = match_.wrapping_add(1);
            }
            if (((groups & 8) != 0) && ((self.i16(other + field::Actor_id) as i32) >= 9000))
                && ((self.i16(other + field::Actor_id) as i32) <= 9600)
            {
                match_ = match_.wrapping_add(1);
            }
            if !(match_ != 0) || (actor == other) {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if ((self.u64(other + field::Actor_actionFlags) & 0x1c020) != 0)
                || ((self.u64(other + field::Actor_statusFlags) & 0x800000) != 0)
            {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if ((self.f32(((other + 80) + field::Actor_collisionCenter) + field::Vec4_y)
                - self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_y))
                as f32)
                .abs()
                > height
            {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            dx = self.f32(((other + 80) + field::Actor_collisionCenter) + field::Vec4_x)
                - self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_x);
            dz = self.f32(((other + 80) + field::Actor_collisionCenter) + field::Vec4_z)
                - self.f32(((actor + 80) + field::Actor_collisionCenter) + field::Vec4_z);
            distance = (dx * dx) + (dz * dz);
            limit = radius + self.f32((other + 80) + field::Actor_radius);
            if distance > (limit * limit) {
                i = i.wrapping_add(1);
                continue 'cycle1;
            }
            if !((self.u64(other + field::Actor_actionFlags) & (avoid as u64)) != 0) {
                return other;
            }
            fallback = other;
            i = i.wrapping_add(1);
        }
        fallback
    }
}
