use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn updateCommandSend(&self, request: i32) {
        let locals = self.locals(16);
        let size = locals.at(0);
        let mut result: i32 = 0;
        let mut headerSize: u8 = 0;
        let mut nonblocking: i32 = 0;
        let mut sum: u8 = 0;
        if self.bufferUsed(self.i32(request + field::PeerRequest_in)) != 0 {
            return;
        }
        self.markBuffer(self.i32(request + field::PeerRequest_in));
        let mut choice1 = self.i32(request + field::PeerRequest_step);
        'cases1: loop {
            match choice1 {
                0 => {
                    if self.i32(request + field::PeerRequest_in) != 0 {
                        self.put_i32(
                            request + field::PeerRequest_cursor,
                            self.i32(request + field::PeerRequest_in),
                        );
                        self.put_i32(
                            size,
                            self.transferLength(
                                request,
                                self.i32(request + field::PeerRequest_framed),
                            ) as i32,
                        );
                        if self.i32(request + field::PeerRequest_framed) != 0 {
                            self.put_u32(request + field::PeerRequest_headerSize, 32);
                            if self.i32(request + field::PeerRequest_in)
                                == self.i32(request + field::PeerRequest_out)
                            {
                                self.put_u32(
                                    request + field::PeerRequest_length,
                                    self.buildPeerPacket(
                                        self.u16(request + field::PeerRequest_code),
                                        self.i32(request + field::PeerRequest_in),
                                        self.u32(request + field::PeerRequest_capacity),
                                    ),
                                );
                            } else {
                                sum = self.packetByteSum(
                                    self.i32(request + field::PeerRequest_out)
                                        + (self.u32(request + field::PeerRequest_transferred)
                                            as i32)
                                            * 1,
                                    self.i32(size) as u32,
                                ) as u8;
                                self.put_u32(
                                    self.i32(request + field::PeerRequest_packet)
                                        + field::PacketHeader_size,
                                    (self.i32(size) as u32).wrapping_add(32),
                                );
                                self.put_u16(
                                    self.i32(request + field::PeerRequest_packet)
                                        + field::PacketHeader_code,
                                    self.u16(request + field::PeerRequest_code),
                                );
                                self.put_u32(
                                    self.i32(request + field::PeerRequest_packet)
                                        + field::PacketHeader_offset,
                                    self.u32(request + field::PeerRequest_transferred),
                                );
                                self.put_u32(
                                    self.i32(request + field::PeerRequest_packet)
                                        + field::PacketHeader_total,
                                    self.u32(request + field::PeerRequest_length),
                                );
                                self.put_u8(
                                    self.i32(request + field::PeerRequest_packet)
                                        + field::PacketHeader_sum,
                                    sum,
                                );
                                self.memcpy(
                                    self.i32(request + field::PeerRequest_packet) + 32,
                                    self.i32(request + field::PeerRequest_out)
                                        + (self.u32(request + field::PeerRequest_transferred)
                                            as i32)
                                            * 1,
                                    self.i32(size) as u32,
                                );
                            }
                        } else {
                            self.put_u32(request + field::PeerRequest_headerSize, 0);
                            self.memcpy(
                                self.i32(request + field::PeerRequest_cursor),
                                self.i32(request + field::PeerRequest_out)
                                    + (self.u32(request + field::PeerRequest_transferred) as i32)
                                        * 1,
                                self.i32(size) as u32,
                            );
                        }
                    } else {
                        self.put_i32(
                            request + field::PeerRequest_cursor,
                            self.i32(request + field::PeerRequest_out)
                                + (self.u32(request + field::PeerRequest_transferred) as i32) * 1,
                        );
                    }
                    self.put_i32(
                        request + field::PeerRequest_step,
                        self.i32(request + field::PeerRequest_step).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    self.put_i32(
                        size,
                        self.transferLength(request, self.i32(request + field::PeerRequest_framed))
                            as i32,
                    );
                    {
                        let place = size;
                        self.put_i32(
                            place,
                            self.i32(place)
                                + (self.u32(request + field::PeerRequest_headerSize) as i32),
                        );
                    };
                    nonblocking = 1;
                    if (self.i32(request + field::PeerRequest_framed) != 0)
                        && (((self.u16(
                            self.i32(request + field::PeerRequest_packet)
                                + field::PacketHeader_code,
                        ) as i32)
                            & 8192)
                            != 0)
                    {
                        nonblocking = 0;
                    }
                    result = self.sceNetAdhocPtpSend(
                        self.i32(request + field::PeerRequest_socket),
                        self.i32(request + field::PeerRequest_cursor),
                        size,
                        0x4c4b40,
                        nonblocking,
                    );
                    if result < 0 {
                        if (result as u32) != 0x80410709 {
                            self.put_i32(self.i32(request + field::PeerRequest_status), result);
                            if self.i32(request + field::PeerRequest_reply) != 0 {
                                self.dispatch(
                                    self.i32(request + field::PeerRequest_reply),
                                    &[request as i32, result as i32],
                                );
                            }
                            self.put_i32(request + field::PeerRequest_finished, 1);
                            break 'cases1;
                        }
                        break 'cases1;
                    } else {
                        headerSize = self.u32(request + field::PeerRequest_headerSize) as u8;
                        self.put_u32(request + field::PeerRequest_headerSize, 0);
                        {
                            let place = size;
                            self.put_i32(place, self.i32(place) - (headerSize as i32));
                        };
                        self.put_u32(
                            request + field::PeerRequest_chunkSize,
                            self.i32(size) as u32,
                        );
                        self.put_i32(request + field::PeerRequest_result, result);
                        self.put_i32(request + field::PeerRequest_step, 2);
                    }
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    nonblocking = 1;
                    if (self.i32(request + field::PeerRequest_framed) != 0)
                        && (((self.u16(
                            self.i32(request + field::PeerRequest_packet)
                                + field::PacketHeader_code,
                        ) as i32)
                            & 8192)
                            != 0)
                    {
                        nonblocking = 0;
                    }
                    result = self.sceNetAdhocPtpFlush(
                        self.i32(request + field::PeerRequest_socket),
                        0x4c4b40,
                        nonblocking,
                    );
                    if (result as u32) == 0x80410709 {
                        break 'cases1;
                    }
                    result = self.i32(request + field::PeerRequest_result);
                    if self.completeChunk(
                        request,
                        result,
                        self.u32(request + field::PeerRequest_chunkSize) as u16,
                    ) != 0
                    {
                        self.finishPeerPacket(
                            self.u16(request + field::PeerRequest_code),
                            self.i32(request + field::PeerRequest_in),
                            self.u32(request + field::PeerRequest_capacity),
                        );
                    } else {
                        self.put_i32(request + field::PeerRequest_step, 0);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
    pub(crate) fn updateInputSend(&self, request: i32) {
        let mut size: i32 = 0;
        let mut result: i32 = 0;
        let mut headerSize: u8 = 0;
        let mut sum: u8 = 0;
        let mut choice1 = self.i32(request + field::PeerRequest_step);
        'cases1: loop {
            match choice1 {
                0 => {
                    if self.i32(request + field::PeerRequest_in) != 0 {
                        self.put_i32(
                            request + field::PeerRequest_cursor,
                            self.i32(request + field::PeerRequest_in),
                        );
                        size = self
                            .transferLength(request, self.i32(request + field::PeerRequest_framed))
                            as i32;
                        if self.i32(request + field::PeerRequest_framed) != 0 {
                            self.put_u32(request + field::PeerRequest_headerSize, 32);
                            if self.i32(request + field::PeerRequest_in)
                                == self.i32(request + field::PeerRequest_out)
                            {
                                self.put_u32(
                                    request + field::PeerRequest_length,
                                    self.buildPeerPacket(
                                        self.u16(request + field::PeerRequest_code),
                                        self.i32(request + field::PeerRequest_in),
                                        self.u32(request + field::PeerRequest_capacity),
                                    ),
                                );
                            } else {
                                sum = self.packetByteSum(
                                    self.i32(request + field::PeerRequest_out)
                                        + (self.u32(request + field::PeerRequest_transferred)
                                            as i32)
                                            * 1,
                                    size as u32,
                                ) as u8;
                                self.put_u32(
                                    self.i32(request + field::PeerRequest_packet)
                                        + field::PacketHeader_size,
                                    (size as u32).wrapping_add(32),
                                );
                                self.put_u16(
                                    self.i32(request + field::PeerRequest_packet)
                                        + field::PacketHeader_code,
                                    self.u16(request + field::PeerRequest_code),
                                );
                                self.put_u32(
                                    self.i32(request + field::PeerRequest_packet)
                                        + field::PacketHeader_offset,
                                    self.u32(request + field::PeerRequest_transferred),
                                );
                                self.put_u32(
                                    self.i32(request + field::PeerRequest_packet)
                                        + field::PacketHeader_total,
                                    self.u32(request + field::PeerRequest_length),
                                );
                                self.put_u8(
                                    self.i32(request + field::PeerRequest_packet)
                                        + field::PacketHeader_sum,
                                    sum,
                                );
                                self.memcpy(
                                    self.i32(request + field::PeerRequest_packet) + 32,
                                    self.i32(request + field::PeerRequest_out)
                                        + (self.u32(request + field::PeerRequest_transferred)
                                            as i32)
                                            * 1,
                                    size as u32,
                                );
                            }
                        } else {
                            self.put_u32(request + field::PeerRequest_headerSize, 0);
                            self.memcpy(
                                self.i32(request + field::PeerRequest_cursor),
                                self.i32(request + field::PeerRequest_out)
                                    + (self.u32(request + field::PeerRequest_transferred) as i32)
                                        * 1,
                                size as u32,
                            );
                        }
                    } else {
                        self.put_i32(
                            request + field::PeerRequest_cursor,
                            self.i32(request + field::PeerRequest_out)
                                + (self.u32(request + field::PeerRequest_transferred) as i32) * 1,
                        );
                    }
                    self.put_i32(
                        request + field::PeerRequest_step,
                        self.i32(request + field::PeerRequest_step).wrapping_add(1),
                    );
                    choice1 = 1;
                    continue 'cases1;
                }
                1 => {
                    size = self
                        .transferLength(request, self.i32(request + field::PeerRequest_framed))
                        as i32;
                    size = size + (self.u32(request + field::PeerRequest_headerSize) as i32);
                    result = self.sceNetAdhocPdpSend(
                        self.i32(request + field::PeerRequest_socket),
                        request + field::PeerRequest_address,
                        self.u16(request + field::PeerRequest_port),
                        self.i32(request + field::PeerRequest_cursor),
                        size as u32,
                        0x4c4b40,
                        1,
                    );
                    if result < 0 {
                        if (result as u32) != 0x80410709 {
                            self.put_i32(self.i32(request + field::PeerRequest_status), result);
                            if self.i32(request + field::PeerRequest_reply) != 0 {
                                self.dispatch(
                                    self.i32(request + field::PeerRequest_reply),
                                    &[request as i32, result as i32],
                                );
                            }
                            self.put_i32(request + field::PeerRequest_finished, 1);
                            break 'cases1;
                        } else if ((result as u32) == 0x80410715) || ((result as u32) == 0x80410714)
                        {
                            if self.i32(request + field::PeerRequest_retries) <= 24 {
                                self.put_i32(request + field::PeerRequest_step, 3);
                                self.put_i32(request + field::PeerRequest_retryDelay, 0);
                                self.put_i32(
                                    request + field::PeerRequest_retries,
                                    self.i32(request + field::PeerRequest_retries)
                                        .wrapping_add(1),
                                );
                            } else {
                                self.put_i32(self.i32(request + field::PeerRequest_status), result);
                                if self.i32(request + field::PeerRequest_reply) != 0 {
                                    self.dispatch(
                                        self.i32(request + field::PeerRequest_reply),
                                        &[request as i32, result as i32],
                                    );
                                }
                                self.put_i32(request + field::PeerRequest_finished, 1);
                                break 'cases1;
                            }
                        }
                    } else {
                        headerSize = self.u32(request + field::PeerRequest_headerSize) as u8;
                        self.put_u32(request + field::PeerRequest_headerSize, 0);
                        size = size - (headerSize as i32);
                        self.put_u32(request + field::PeerRequest_chunkSize, size as u32);
                        self.put_i32(request + field::PeerRequest_result, result);
                        self.put_i32(request + field::PeerRequest_step, 2);
                    }
                    choice1 = 2;
                    continue 'cases1;
                }
                2 => {
                    result = self.i32(request + field::PeerRequest_result);
                    if self.completeChunk(
                        request,
                        result,
                        self.u32(request + field::PeerRequest_chunkSize) as u16,
                    ) != 0
                    {
                        self.finishPeerPacket(
                            self.u16(request + field::PeerRequest_code),
                            self.i32(request + field::PeerRequest_in),
                            self.u32(request + field::PeerRequest_capacity),
                        );
                    } else {
                        self.put_i32(request + field::PeerRequest_step, 0);
                    }
                    break 'cases1;
                }
                3 => {
                    self.put_i32(
                        request + field::PeerRequest_retryDelay,
                        self.i32(request + field::PeerRequest_retryDelay)
                            .wrapping_add(1),
                    );
                    if self.i32(request + field::PeerRequest_retryDelay) <= 4 {
                        self.put_i32(request + field::PeerRequest_step, 1);
                    }
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
    }
}
