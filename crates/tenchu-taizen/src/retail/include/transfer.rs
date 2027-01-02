use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn bufferUsed(&self, buffer: i32) -> i32 {
        let mut i: u32 = 0;
        'cycle1: while i < self.u32(data::transfersThisFrame) {
            if buffer == self.i32(data::transferBuffers + (i as i32) * 4) {
                return 1;
            }
            i = i.wrapping_add(1);
        }
        0
    }
    pub(crate) fn markBuffer(&self, buffer: i32) {
        let mut i: u32 = 0;
        'cycle1: while i < self.u32(data::transfersThisFrame) {
            i = i.wrapping_add(1);
        }
        self.put_i32(
            data::transferBuffers + (self.u32(data::transfersThisFrame) as i32) * 4,
            buffer,
        );
        self.put_u32(
            data::transfersThisFrame,
            self.u32(data::transfersThisFrame).wrapping_add(1),
        );
    }
    pub(crate) fn transferLength(&self, request: i32, framed: i32) -> u16 {
        let mut capacity: u32 = 0;
        if self.i32(request + field::PeerRequest_in) != 0 {
            if framed != 0 {
                capacity = self
                    .u32(request + field::PeerRequest_capacity)
                    .wrapping_sub(32);
            } else {
                capacity = self.u32(request + field::PeerRequest_capacity)
            }
        } else {
            capacity = 0xffff
        }
        if self
            .u32(request + field::PeerRequest_length)
            .wrapping_sub(self.u32(request + field::PeerRequest_transferred))
            < capacity
        {
            return self
                .u32(request + field::PeerRequest_length)
                .wrapping_sub(self.u32(request + field::PeerRequest_transferred))
                as u16;
        }
        (capacity as u32)
            .wrapping_sub(self.u32(request + field::PeerRequest_transferred) % capacity)
            as u16
    }
}
