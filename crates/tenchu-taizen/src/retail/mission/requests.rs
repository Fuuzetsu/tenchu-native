use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn freeRequest(&self) -> i32 {
        let mut i: i32 = 0;
        'cycle1: while i < 64 {
            if !(self.i32((data::peerRequests + i * 100) + field::PeerRequest_kind) != 0) {
                return data::peerRequests + i * 100;
            }
            i = i.wrapping_add(1);
        }
        0
    }
    pub(crate) fn appendRequest(&self, request: i32) {
        let mut tail: i32 = 0;
        self.put_i32(request + field::PeerRequest_finished, 0);
        self.put_u32(request + field::PeerRequest_transferred, 0);
        self.put_i32(request + field::PeerRequest_step, 0);
        self.put_u32(request + field::PeerRequest_headerSize, 0);
        self.put_i32(request + field::PeerRequest_retries, 0);
        self.put_i32(request + field::PeerRequest_retryDelay, 0);
        if !(self.i32(data::requestHead) != 0) {
            self.put_i32(data::requestHead, request);
            self.put_i32(request + field::PeerRequest_next, 0);
        } else {
            tail = self.i32(data::requestHead);
            'cycle1: while self.i32(tail + field::PeerRequest_next) != 0 {
                tail = self.i32(tail + field::PeerRequest_next);
            }
            self.put_i32(request + field::PeerRequest_next, 0);
            if tail != 0 {
                self.put_i32(tail + field::PeerRequest_next, request);
            }
        }
    }
    pub(crate) fn sendSessionInput(
        &self,
        code: u16,
        socket: i32,
        address: i32,
        port: u16,
        out: i32,
        length: i32,
        in_: i32,
        capacity: i32,
        status: i32,
        reply: i32,
    ) -> i32 {
        let locals = self.locals(16);
        let mut request: i32 = 0;
        let empty = locals.at(0);
        self.memset(empty, 0, 6);
        request = self.freeRequest();
        if !(request != 0) {
            return 0;
        }
        if !(self.memcmp(empty, address, 6) != 0) {
            return -1;
        }
        if socket < 0 {
            return -1;
        }
        self.put_i32(status, 0);
        if (code as i32) == 0 {
            self.put_i32(request + field::PeerRequest_framed, 0);
        } else {
            self.put_i32(request + field::PeerRequest_framed, 1);
        }
        self.put_i32(request + field::PeerRequest_kind, 4);
        self.put_i32(request + field::PeerRequest_socket, socket);
        self.put_i32(request + field::PeerRequest_in, in_);
        self.put_u32(request + field::PeerRequest_capacity, capacity as u32);
        self.put_u16(request + field::PeerRequest_code, code);
        self.put_i32(request + field::PeerRequest_cursor, out);
        self.put_i32(request + field::PeerRequest_out, out);
        if address != 0 {
            self.memcpy(request + field::PeerRequest_address, address, 6);
        }
        self.put_u16(request + field::PeerRequest_port, port);
        self.put_u32(request + field::PeerRequest_length, length as u32);
        self.put_i32(request + field::PeerRequest_status, status);
        self.put_i32(request + field::PeerRequest_channel, 0);
        self.put_i32(request + field::PeerRequest_reply, reply);
        self.appendRequest(request);
        1
    }
    pub(crate) fn sendSessionCommand(
        &self,
        code: u16,
        socket: i32,
        address: i32,
        port: u16,
        out: i32,
        length: i32,
        in_: i32,
        capacity: i32,
        status: i32,
        reply: i32,
    ) -> i32 {
        let locals = self.locals(16);
        let mut request: i32 = 0;
        let empty = locals.at(0);
        self.memset(empty, 0, 6);
        request = self.freeRequest();
        if !(request != 0) {
            return 0;
        }
        if !(self.memcmp(empty, address, 6) != 0) {
            return -1;
        }
        if socket < 0 {
            return -1;
        }
        self.put_i32(status, 0);
        if (code as i32) == 0 {
            self.put_i32(request + field::PeerRequest_framed, 0);
        } else {
            self.put_i32(request + field::PeerRequest_framed, 1);
        }
        self.put_i32(request + field::PeerRequest_kind, 5);
        self.put_i32(request + field::PeerRequest_socket, socket);
        self.put_i32(request + field::PeerRequest_in, in_);
        self.put_u32(request + field::PeerRequest_capacity, capacity as u32);
        self.put_u16(request + field::PeerRequest_code, code);
        self.put_i32(request + field::PeerRequest_cursor, out);
        self.put_i32(request + field::PeerRequest_out, out);
        if address != 0 {
            self.memcpy(request + field::PeerRequest_address, address, 6);
        }
        self.put_u16(request + field::PeerRequest_port, port);
        self.put_u32(request + field::PeerRequest_length, length as u32);
        self.put_i32(request + field::PeerRequest_status, status);
        self.put_i32(request + field::PeerRequest_channel, 0);
        self.put_i32(request + field::PeerRequest_reply, reply);
        self.appendRequest(request);
        1
    }
    pub(crate) fn listenForCommands(
        &self,
        socket: i32,
        address: i32,
        out: i32,
        length: i32,
        in_: i32,
        capacity: i32,
        status: i32,
        reply: i32,
    ) -> i32 {
        let request: i32 = self.freeRequest();
        if !(request != 0) {
            return 0;
        }
        self.put_i32(status, 0);
        self.put_i32(request + field::PeerRequest_framed, 0);
        self.put_i32(request + field::PeerRequest_kind, 8);
        self.put_i32(request + field::PeerRequest_socket, socket);
        self.put_i32(request + field::PeerRequest_in, in_);
        self.put_u32(request + field::PeerRequest_capacity, capacity as u32);
        self.put_u16(request + field::PeerRequest_code, 0);
        self.put_i32(request + field::PeerRequest_cursor, out);
        self.put_i32(request + field::PeerRequest_out, out);
        if address != 0 {
            self.memcpy(request + field::PeerRequest_address, address, 6);
        }
        self.put_u16(request + field::PeerRequest_port, 0);
        self.put_u32(request + field::PeerRequest_length, length as u32);
        self.put_i32(request + field::PeerRequest_status, status);
        self.put_i32(request + field::PeerRequest_channel, 0);
        self.put_i32(request + field::PeerRequest_reply, reply);
        self.appendRequest(request);
        self.put_i32(request + field::PeerRequest_framed, 1);
        1
    }
    pub(crate) fn listenForInput(
        &self,
        socket: i32,
        address: i32,
        out: i32,
        length: i32,
        in_: i32,
        capacity: i32,
        status: i32,
        reply: i32,
    ) -> i32 {
        let request: i32 = self.freeRequest();
        if !(request != 0) {
            return 0;
        }
        self.put_i32(status, 0);
        self.put_i32(request + field::PeerRequest_framed, 0);
        self.put_i32(request + field::PeerRequest_kind, 9);
        self.put_i32(request + field::PeerRequest_socket, socket);
        self.put_i32(request + field::PeerRequest_in, in_);
        self.put_u32(request + field::PeerRequest_capacity, capacity as u32);
        self.put_u16(request + field::PeerRequest_code, 0);
        self.put_i32(request + field::PeerRequest_cursor, out);
        self.put_i32(request + field::PeerRequest_out, out);
        if address != 0 {
            self.memcpy(request + field::PeerRequest_address, address, 6);
        }
        self.put_u16(request + field::PeerRequest_port, 0);
        self.put_u32(request + field::PeerRequest_length, length as u32);
        self.put_i32(request + field::PeerRequest_status, status);
        self.put_i32(request + field::PeerRequest_channel, 0);
        self.put_i32(request + field::PeerRequest_reply, reply);
        self.appendRequest(request);
        self.put_i32(request + field::PeerRequest_framed, 1);
        1
    }
    pub(crate) fn acceptCommandChannel(
        &self,
        local: u16,
        port: u16,
        address: i32,
        status: i32,
        channel: i32,
        reply: i32,
    ) -> i32 {
        let request: i32 = self.freeRequest();
        if !(request != 0) {
            return 0;
        }
        self.put_i32(status, 0);
        self.put_i32(channel + field::PeerChannel_socket, -1);
        self.put_i32(channel + field::PeerChannel_listener, -1);
        self.put_u16(
            channel + field::PeerChannel_port,
            (if 1 == 1 { 0xffff } else { port as i32 }) as u16,
        );
        self.put_u16(channel + field::PeerChannel_localPort, local);
        if 1 == 3 {
            self.memcpy(channel + field::PeerChannel_address, address, 6);
        }
        self.put_i32(request + field::PeerRequest_framed, 0);
        self.put_i32(request + field::PeerRequest_kind, 1);
        self.put_i32(request + field::PeerRequest_socket, 0);
        self.put_i32(request + field::PeerRequest_in, 0);
        self.put_u32(request + field::PeerRequest_capacity, 0);
        self.put_u16(request + field::PeerRequest_code, 0);
        self.put_i32(request + field::PeerRequest_cursor, 0);
        self.put_i32(request + field::PeerRequest_out, 0);
        if address != 0 {
            self.memcpy(request + field::PeerRequest_address, address, 6);
        }
        self.put_u16(request + field::PeerRequest_port, port);
        self.put_u32(request + field::PeerRequest_length, 0);
        self.put_i32(request + field::PeerRequest_status, status);
        self.put_i32(request + field::PeerRequest_channel, channel);
        self.put_i32(request + field::PeerRequest_reply, reply);
        self.appendRequest(request);
        1
    }
    pub(crate) fn connectCommandChannel(
        &self,
        local: u16,
        port: u16,
        address: i32,
        status: i32,
        channel: i32,
        reply: i32,
    ) -> i32 {
        let request: i32 = self.freeRequest();
        if !(request != 0) {
            return 0;
        }
        self.put_i32(status, 0);
        self.put_i32(channel + field::PeerChannel_socket, -1);
        self.put_i32(channel + field::PeerChannel_listener, -1);
        self.put_u16(
            channel + field::PeerChannel_port,
            (if 2 == 1 { 0xffff } else { port as i32 }) as u16,
        );
        self.put_u16(channel + field::PeerChannel_localPort, local);
        if 2 == 3 {
            self.memcpy(channel + field::PeerChannel_address, address, 6);
        }
        self.put_i32(request + field::PeerRequest_framed, 0);
        self.put_i32(request + field::PeerRequest_kind, 2);
        self.put_i32(request + field::PeerRequest_socket, 0);
        self.put_i32(request + field::PeerRequest_in, 0);
        self.put_u32(request + field::PeerRequest_capacity, 0);
        self.put_u16(request + field::PeerRequest_code, 0);
        self.put_i32(request + field::PeerRequest_cursor, 0);
        self.put_i32(request + field::PeerRequest_out, 0);
        if address != 0 {
            self.memcpy(request + field::PeerRequest_address, address, 6);
        }
        self.put_u16(request + field::PeerRequest_port, port);
        self.put_u32(request + field::PeerRequest_length, 0);
        self.put_i32(request + field::PeerRequest_status, status);
        self.put_i32(request + field::PeerRequest_channel, channel);
        self.put_i32(request + field::PeerRequest_reply, reply);
        self.appendRequest(request);
        1
    }
    pub(crate) fn openInputChannel(
        &self,
        local: u16,
        port: u16,
        address: i32,
        status: i32,
        channel: i32,
        reply: i32,
    ) -> i32 {
        let request: i32 = self.freeRequest();
        if !(request != 0) {
            return 0;
        }
        self.put_i32(status, 0);
        self.put_i32(channel + field::PeerChannel_socket, -1);
        self.put_i32(channel + field::PeerChannel_listener, -1);
        self.put_u16(
            channel + field::PeerChannel_port,
            (if 3 == 1 { 0xffff } else { port as i32 }) as u16,
        );
        self.put_u16(channel + field::PeerChannel_localPort, local);
        if 3 == 3 {
            self.memcpy(channel + field::PeerChannel_address, address, 6);
        }
        self.put_i32(request + field::PeerRequest_framed, 0);
        self.put_i32(request + field::PeerRequest_kind, 3);
        self.put_i32(request + field::PeerRequest_socket, 0);
        self.put_i32(request + field::PeerRequest_in, 0);
        self.put_u32(request + field::PeerRequest_capacity, 0);
        self.put_u16(request + field::PeerRequest_code, 0);
        self.put_i32(request + field::PeerRequest_cursor, 0);
        self.put_i32(request + field::PeerRequest_out, 0);
        if address != 0 {
            self.memcpy(request + field::PeerRequest_address, address, 6);
        }
        self.put_u16(request + field::PeerRequest_port, port);
        self.put_u32(request + field::PeerRequest_length, 0);
        self.put_i32(request + field::PeerRequest_status, status);
        self.put_i32(request + field::PeerRequest_channel, channel);
        self.put_i32(request + field::PeerRequest_reply, reply);
        self.appendRequest(request);
        1
    }
    pub(crate) fn cancelSocket(&self, request: i32, socket: i32) {
        let mut cancel: i32 = 0;
        if (socket != -1) && (socket != -2) {
            if socket == self.i32(request + field::PeerRequest_socket) {
                cancel = cancel | 1;
            }
        } else if socket == -2 {
            cancel = cancel | 1;
        }
        if cancel != 0 {
            self.put_i32(self.i32(request + field::PeerRequest_status), -1);
            self.put_i32(request + field::PeerRequest_finished, 1);
        }
    }
    pub(crate) fn cancelTransfer(&self, request: i32, socket: i32, port: u16) {
        self.cancelSocket(request, socket);
    }
    pub(crate) fn cancelInputListener(&self, request: i32, socket: i32, port: u16) {
        self.cancelSocket(request, socket);
    }
    pub(crate) fn pendingTransfers(&self) -> i32 {
        let mut count: i32 = 0;
        let mut request: i32 = self.i32(data::requestHead);
        'cycle1: while request != 0 {
            if (self.i32(request + field::PeerRequest_kind) == 4)
                || (self.i32(request + field::PeerRequest_kind) == 5)
            {
                count = count.wrapping_add(1);
            }
            request = self.i32(request + field::PeerRequest_next);
        }
        count
    }
}
