use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn receiveBytes(&self, request: i32, datagram: i32) {
        let locals = self.locals(16);
        let mut result: i32 = 0;
        let size = locals.at(0);
        let mut bytes: u16 = 0;
        self.markBuffer(self.i32(request + field::PeerRequest_in));
        self.put_u32(size, self.transferLength(request, 0) as u32);
        if datagram != 0 {
            result = self.sceNetAdhocPdpRecv(
                self.i32(request + field::PeerRequest_socket),
                request + field::PeerRequest_address,
                request + field::PeerRequest_port,
                self.i32(request + field::PeerRequest_cursor),
                size,
                0x4c4b40,
                1,
            );
            if (result as u32) != 0x80410709 {
                result = 0;
            }
        } else {
            result = self.sceNetAdhocPtpRecv(
                self.i32(request + field::PeerRequest_socket),
                self.i32(request + field::PeerRequest_cursor),
                size,
                0x4c4b40,
                1,
            )
        }
        if result >= 0 {
            bytes = self.u32(size) as u16;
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
            } else {
                {
                    let place = request + field::PeerRequest_cursor;
                    self.put_i32(place, self.i32(place) + (bytes as i32) * 1);
                };
                {
                    let place = request + field::PeerRequest_transferred;
                    self.put_u32(place, self.u32(place).wrapping_add(bytes as u32));
                };
            }
        } else if (result as u32) != 0x80410709 {
            self.put_i32(self.i32(request + field::PeerRequest_status), result);
            if self.i32(request + field::PeerRequest_reply) != 0 {
                self.dispatch(
                    self.i32(request + field::PeerRequest_reply),
                    &[request as i32, result as i32],
                );
            }
            self.put_i32(request + field::PeerRequest_finished, 1);
        }
    }
    pub(crate) fn updateInputReceive(&self, request: i32) {
        if self.bufferUsed(self.i32(request + field::PeerRequest_in)) != 0 {
            return;
        }
        self.receiveBytes(request, 1);
    }
    pub(crate) fn updateCommandReceive(&self, request: i32) {
        if self.bufferUsed(self.i32(request + field::PeerRequest_in)) != 0 {
            return;
        }
        self.receiveBytes(request, 0);
    }
}
