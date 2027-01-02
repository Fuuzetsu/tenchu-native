use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn packetByteSum(&self, mut data: i32, length: u32) -> u32 {
        let mut sum: u32 = 0;
        let mut i: u32 = 0;
        'cycle1: while i < length {
            sum = (sum as u32).wrapping_add(self.u8(data) as u32);
            sum = sum & 255;
            data = data.wrapping_add(1);
            i = i.wrapping_add(1);
        }
        sum & 255
    }
    pub(crate) fn completeChunk(&self, request: i32, result: i32, bytes: u16) -> i32 {
        if self
            .u32(request + field::PeerRequest_transferred)
            .wrapping_add(bytes as u32)
            >= self.u32(request + field::PeerRequest_length)
        {
            self.put_i32(self.i32(request + field::PeerRequest_status), 1);
            if self.i32(request + field::PeerRequest_reply) != 0 {
                self.dispatch(
                    self.i32(request + field::PeerRequest_reply),
                    &[request as i32, result as i32],
                );
            }
            self.put_i32(request + field::PeerRequest_finished, 1);
            return 1;
        }
        {
            let place = request + field::PeerRequest_cursor;
            self.put_i32(place, self.i32(place) + (bytes as i32) * 1);
        };
        {
            let place = request + field::PeerRequest_transferred;
            self.put_u32(place, self.u32(place).wrapping_add(bytes as u32));
        };
        0
    }
}
