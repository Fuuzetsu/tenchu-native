use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn setMissionControl(&self, enabled: i32) {
        if enabled == 0 {
            {
                let place = data::controlMask;
                self.put_u32(place, self.u32(place) | 11);
            };
            {
                let place = data::roster + field::ActorRoster_controlFlags;
                self.put_u16(place, ((self.u16(place) as i32) | 1) as u16);
            };
        } else {
            {
                let place = data::controlMask;
                self.put_u32(place, self.u32(place) & ((!11) as u32));
            };
            {
                let place = data::roster + field::ActorRoster_controlFlags;
                self.put_u16(place, ((self.u16(place) as i32) & !1) as u16);
            };
        }
    }
    pub(crate) fn setActorControl(&self, enabled: i32) {
        if enabled == 0 {
            {
                let place = data::roster + field::ActorRoster_controlFlags;
                self.put_u16(place, ((self.u16(place) as i32) | 1) as u16);
            };
        } else {
            {
                let place = data::roster + field::ActorRoster_controlFlags;
                self.put_u16(place, ((self.u16(place) as i32) & !1) as u16);
            };
        }
    }
    pub(crate) fn setControlMode(&self, enabled: i32) {
        if enabled == 0 {
            {
                let place = data::controlMask;
                self.put_u32(place, self.u32(place) | 64);
            };
        } else {
            {
                let place = data::controlMask;
                self.put_u32(place, self.u32(place) & ((!64) as u32));
            };
        }
    }
    pub(crate) fn setPlayerControl(&self, enabled: i32, slot: u32) {
        if enabled == 0 {
            {
                let place = data::controlMask;
                self.put_u32(
                    place,
                    self.u32(place) | (1 as u32).wrapping_shl(slot as u32),
                );
            };
        } else {
            {
                let place = data::controlMask;
                self.put_u32(
                    place,
                    self.u32(place) & (!1 as u32).wrapping_shl(slot as u32),
                );
            };
        }
    }
}
