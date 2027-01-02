use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn updateCommandListener(&self, request: i32) {
        let locals = self.locals(16);
        let mut result: i32 = 0;
        let size = locals.at(0);
        let mut bytes: u16 = 0;
        let mut payload: u16 = 0;
        let mut packet: i32 = 0;
        let mut again: i32 = 0;
        if self.bufferUsed(self.i32(request + field::PeerRequest_in)) != 0 {
            return;
        }
        self.markBuffer(self.i32(request + field::PeerRequest_in));
        'cycle1: loop {
            let mut choice2 = self.i32(request + field::PeerRequest_step);
            'cases2: loop {
                match choice2 {
                    0 => {
                        self.put_i32(
                            request + field::PeerRequest_cursor,
                            self.i32(request + field::PeerRequest_in),
                        );
                        self.put_u32(request + field::PeerRequest_transferred, 0);
                        self.put_u32(
                            request + field::PeerRequest_length,
                            if 0 != 0 {
                                self.u32(request + field::PeerRequest_capacity)
                            } else {
                                32
                            },
                        );
                        self.put_i32(
                            request + field::PeerRequest_step,
                            self.i32(request + field::PeerRequest_step).wrapping_add(1),
                        );
                        choice2 = 1;
                        continue 'cases2;
                    }
                    1 => {
                        self.put_u32(size, self.transferLength(request, 0) as u32);
                        if 0 != 0 {
                            result = self.sceNetAdhocPdpRecv(
                                self.i32(request + field::PeerRequest_socket),
                                request + field::PeerRequest_address,
                                request + field::PeerRequest_port,
                                self.i32(request + field::PeerRequest_cursor),
                                size,
                                0x1312d00,
                                1,
                            );
                        } else {
                            result = self.sceNetAdhocPtpRecv(
                                self.i32(request + field::PeerRequest_socket),
                                self.i32(request + field::PeerRequest_cursor),
                                size,
                                0x1312d00,
                                1,
                            )
                        }
                        if result >= 0 {
                            bytes = self.u32(size) as u16;
                            {
                                let place = request + field::PeerRequest_cursor;
                                self.put_i32(place, self.i32(place) + (bytes as i32) * 1);
                            };
                            {
                                let place = request + field::PeerRequest_transferred;
                                self.put_u32(place, self.u32(place).wrapping_add(bytes as u32));
                            };
                            if 0 != 0 {
                                packet = self.i32(request + field::PeerRequest_packet);
                                self.put_u32(
                                    request + field::PeerRequest_length,
                                    self.u32(packet + field::PacketHeader_size),
                                );
                                if self.u32(request + field::PeerRequest_transferred)
                                    >= self.u32(request + field::PeerRequest_length)
                                {
                                    if self.i32(request + field::PeerRequest_framed) != 0 {
                                        self.processPeerPacket(request, packet);
                                        if self
                                            .u32(packet + field::PacketHeader_offset)
                                            .wrapping_add(
                                                self.u32(packet + field::PacketHeader_size),
                                            )
                                            >= self.u32(packet + field::PacketHeader_total)
                                        {
                                            self.put_i32(
                                                self.i32(request + field::PeerRequest_status),
                                                self.u16(packet + field::PacketHeader_code) as i32,
                                            );
                                        }
                                    }
                                    self.put_i32(request + field::PeerRequest_step, 0);
                                    break 'cases2;
                                }
                                self.put_i32(
                                    request + field::PeerRequest_step,
                                    self.i32(request + field::PeerRequest_step).wrapping_add(1),
                                );
                            } else if self.u32(request + field::PeerRequest_transferred)
                                >= self.u32(request + field::PeerRequest_length)
                            {
                                self.put_u32(
                                    request + field::PeerRequest_length,
                                    self.u32(
                                        self.i32(request + field::PeerRequest_packet)
                                            + field::PacketHeader_size,
                                    ),
                                );
                                self.put_i32(
                                    request + field::PeerRequest_step,
                                    self.i32(request + field::PeerRequest_step).wrapping_add(1),
                                );
                            }
                        } else {
                            if ((result as u32) != 0x80410715) && ((result as u32) != 0x80410709) {
                                self.put_i32(self.i32(request + field::PeerRequest_status), result);
                                if self.i32(request + field::PeerRequest_reply) != 0 {
                                    self.dispatch(
                                        self.i32(request + field::PeerRequest_reply),
                                        &[request as i32, result as i32],
                                    );
                                }
                                self.put_i32(request + field::PeerRequest_finished, 1);
                                again = 0;
                            } else if (result as u32) == 0x80410715 {
                                again = 0;
                                self.put_i32(request + field::PeerRequest_step, 0);
                            } else {
                                again = 0
                            }
                            break 'cases2;
                        }
                        choice2 = 2;
                        continue 'cases2;
                    }
                    2 => {
                        self.put_u32(size, self.transferLength(request, 0) as u32);
                        if 0 != 0 {
                            result = self.sceNetAdhocPdpRecv(
                                self.i32(request + field::PeerRequest_socket),
                                request + field::PeerRequest_address,
                                request + field::PeerRequest_port,
                                self.i32(request + field::PeerRequest_cursor),
                                size,
                                0x1312d00,
                                1,
                            );
                        } else {
                            result = self.sceNetAdhocPtpRecv(
                                self.i32(request + field::PeerRequest_socket),
                                self.i32(request + field::PeerRequest_cursor),
                                size,
                                0x1312d00,
                                1,
                            )
                        }
                        if result >= 0 {
                            payload = self.u32(size) as u16;
                            {
                                let place = request + field::PeerRequest_cursor;
                                self.put_i32(place, self.i32(place) + (payload as i32) * 1);
                            };
                            {
                                let place = request + field::PeerRequest_transferred;
                                self.put_u32(place, self.u32(place).wrapping_add(payload as u32));
                            };
                            if self.u32(request + field::PeerRequest_transferred)
                                >= self.u32(request + field::PeerRequest_length)
                            {
                                packet = self.i32(request + field::PeerRequest_packet);
                                self.put_u32(
                                    request + field::PeerRequest_length,
                                    self.u32(packet + field::PacketHeader_size),
                                );
                                if self.i32(request + field::PeerRequest_framed) != 0 {
                                    self.processPeerPacket(request, packet);
                                    if self
                                        .u32(packet + field::PacketHeader_offset)
                                        .wrapping_add(self.u32(packet + field::PacketHeader_size))
                                        >= self.u32(packet + field::PacketHeader_total)
                                    {
                                        self.put_i32(
                                            self.i32(request + field::PeerRequest_status),
                                            self.u16(packet + field::PacketHeader_code) as i32,
                                        );
                                    }
                                }
                                self.put_i32(request + field::PeerRequest_step, 0);
                            }
                        } else if (result as u32) != 0x80410709 {
                            self.put_i32(self.i32(request + field::PeerRequest_status), result);
                            self.put_i32(request + field::PeerRequest_finished, 1);
                            again = 0;
                        }
                        break 'cases2;
                    }
                    _ => {}
                }
                break;
            }
            if !(again != 0) {
                break 'cycle1;
            }
        }
    }
    pub(crate) fn updateInputListener(&self, request: i32) {
        let locals = self.locals(16);
        let mut result: i32 = 0;
        let size = locals.at(0);
        let mut bytes: u16 = 0;
        let mut payload: u16 = 0;
        let mut packet: i32 = 0;
        let mut again: i32 = 0;
        if self.bufferUsed(self.i32(request + field::PeerRequest_in)) != 0 {
            return;
        }
        self.markBuffer(self.i32(request + field::PeerRequest_in));
        'cycle1: loop {
            let mut choice2 = self.i32(request + field::PeerRequest_step);
            'cases2: loop {
                match choice2 {
                    0 => {
                        self.put_i32(
                            request + field::PeerRequest_cursor,
                            self.i32(request + field::PeerRequest_in),
                        );
                        self.put_u32(request + field::PeerRequest_transferred, 0);
                        self.put_u32(
                            request + field::PeerRequest_length,
                            if 1 != 0 {
                                self.u32(request + field::PeerRequest_capacity)
                            } else {
                                32
                            },
                        );
                        self.put_i32(
                            request + field::PeerRequest_step,
                            self.i32(request + field::PeerRequest_step).wrapping_add(1),
                        );
                        choice2 = 1;
                        continue 'cases2;
                    }
                    1 => {
                        self.put_u32(size, self.transferLength(request, 0) as u32);
                        if 1 != 0 {
                            result = self.sceNetAdhocPdpRecv(
                                self.i32(request + field::PeerRequest_socket),
                                request + field::PeerRequest_address,
                                request + field::PeerRequest_port,
                                self.i32(request + field::PeerRequest_cursor),
                                size,
                                0x1312d00,
                                1,
                            );
                        } else {
                            result = self.sceNetAdhocPtpRecv(
                                self.i32(request + field::PeerRequest_socket),
                                self.i32(request + field::PeerRequest_cursor),
                                size,
                                0x1312d00,
                                1,
                            )
                        }
                        if result >= 0 {
                            bytes = self.u32(size) as u16;
                            {
                                let place = request + field::PeerRequest_cursor;
                                self.put_i32(place, self.i32(place) + (bytes as i32) * 1);
                            };
                            {
                                let place = request + field::PeerRequest_transferred;
                                self.put_u32(place, self.u32(place).wrapping_add(bytes as u32));
                            };
                            if 1 != 0 {
                                packet = self.i32(request + field::PeerRequest_packet);
                                self.put_u32(
                                    request + field::PeerRequest_length,
                                    self.u32(packet + field::PacketHeader_size),
                                );
                                if self.u32(request + field::PeerRequest_transferred)
                                    >= self.u32(request + field::PeerRequest_length)
                                {
                                    if self.i32(request + field::PeerRequest_framed) != 0 {
                                        self.processPeerPacket(request, packet);
                                        if self
                                            .u32(packet + field::PacketHeader_offset)
                                            .wrapping_add(
                                                self.u32(packet + field::PacketHeader_size),
                                            )
                                            >= self.u32(packet + field::PacketHeader_total)
                                        {
                                            self.put_i32(
                                                self.i32(request + field::PeerRequest_status),
                                                self.u16(packet + field::PacketHeader_code) as i32,
                                            );
                                        }
                                    }
                                    self.put_i32(request + field::PeerRequest_step, 0);
                                    break 'cases2;
                                }
                                self.put_i32(
                                    request + field::PeerRequest_step,
                                    self.i32(request + field::PeerRequest_step).wrapping_add(1),
                                );
                            } else if self.u32(request + field::PeerRequest_transferred)
                                >= self.u32(request + field::PeerRequest_length)
                            {
                                self.put_u32(
                                    request + field::PeerRequest_length,
                                    self.u32(
                                        self.i32(request + field::PeerRequest_packet)
                                            + field::PacketHeader_size,
                                    ),
                                );
                                self.put_i32(
                                    request + field::PeerRequest_step,
                                    self.i32(request + field::PeerRequest_step).wrapping_add(1),
                                );
                            }
                        } else {
                            if ((result as u32) != 0x80410715) && ((result as u32) != 0x80410709) {
                                self.put_i32(self.i32(request + field::PeerRequest_status), result);
                                if self.i32(request + field::PeerRequest_reply) != 0 {
                                    self.dispatch(
                                        self.i32(request + field::PeerRequest_reply),
                                        &[request as i32, result as i32],
                                    );
                                }
                                self.put_i32(request + field::PeerRequest_finished, 1);
                                again = 0;
                            } else if (result as u32) == 0x80410715 {
                                again = 0;
                                self.put_i32(request + field::PeerRequest_step, 0);
                            } else {
                                again = 0
                            }
                            break 'cases2;
                        }
                        choice2 = 2;
                        continue 'cases2;
                    }
                    2 => {
                        self.put_u32(size, self.transferLength(request, 0) as u32);
                        if 1 != 0 {
                            result = self.sceNetAdhocPdpRecv(
                                self.i32(request + field::PeerRequest_socket),
                                request + field::PeerRequest_address,
                                request + field::PeerRequest_port,
                                self.i32(request + field::PeerRequest_cursor),
                                size,
                                0x1312d00,
                                1,
                            );
                        } else {
                            result = self.sceNetAdhocPtpRecv(
                                self.i32(request + field::PeerRequest_socket),
                                self.i32(request + field::PeerRequest_cursor),
                                size,
                                0x1312d00,
                                1,
                            )
                        }
                        if result >= 0 {
                            payload = self.u32(size) as u16;
                            {
                                let place = request + field::PeerRequest_cursor;
                                self.put_i32(place, self.i32(place) + (payload as i32) * 1);
                            };
                            {
                                let place = request + field::PeerRequest_transferred;
                                self.put_u32(place, self.u32(place).wrapping_add(payload as u32));
                            };
                            if self.u32(request + field::PeerRequest_transferred)
                                >= self.u32(request + field::PeerRequest_length)
                            {
                                packet = self.i32(request + field::PeerRequest_packet);
                                self.put_u32(
                                    request + field::PeerRequest_length,
                                    self.u32(packet + field::PacketHeader_size),
                                );
                                if self.i32(request + field::PeerRequest_framed) != 0 {
                                    self.processPeerPacket(request, packet);
                                    if self
                                        .u32(packet + field::PacketHeader_offset)
                                        .wrapping_add(self.u32(packet + field::PacketHeader_size))
                                        >= self.u32(packet + field::PacketHeader_total)
                                    {
                                        self.put_i32(
                                            self.i32(request + field::PeerRequest_status),
                                            self.u16(packet + field::PacketHeader_code) as i32,
                                        );
                                    }
                                }
                                self.put_i32(request + field::PeerRequest_step, 0);
                            }
                        } else if (result as u32) != 0x80410709 {
                            self.put_i32(self.i32(request + field::PeerRequest_status), result);
                            self.put_i32(request + field::PeerRequest_finished, 1);
                            again = 0;
                        }
                        break 'cases2;
                    }
                    _ => {}
                }
                break;
            }
            if !(again != 0) {
                break 'cycle1;
            }
        }
    }
}
