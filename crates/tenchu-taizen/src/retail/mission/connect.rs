use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn formatAddresses(&self, remote: i32) {
        let locals = self.locals(64);
        let localText = locals.at(0);
        let remoteText = locals.at(32);
        self.memset(localText, 0, 19);
        self.sceNetEtherNtostr(data::lobby + field::NetworkLobby_address, localText);
        self.memset(remoteText, 0, 19);
        self.sceNetEtherNtostr(remote, remoteText);
    }
    pub(crate) fn updateCommandAccept(&self, request: i32) {
        let locals = self.locals(32);
        let mut channel: i32 = 0;
        let mut result: i32 = 0;
        let port = locals.at(0);
        let remote = locals.at(16);
        channel = self.i32(request + field::PeerRequest_channel);
        if self.i32(channel + field::PeerChannel_listener) < 0 {
            result = self.sceNetAdhocPtpListen(
                data::lobby + field::NetworkLobby_address,
                self.u16(channel + field::PeerChannel_localPort),
                0x4000,
                0x7d00,
                50,
                1,
                0,
            );
            self.put_i32(channel + field::PeerChannel_listener, result);
        }
        if (self.i32(channel + field::PeerChannel_listener) >= 0)
            && (self.i32(channel + field::PeerChannel_socket) < 0)
        {
            result = self.sceNetAdhocPtpAccept(
                self.i32(channel + field::PeerChannel_listener),
                remote + field::PeerAddress_bytes,
                port,
                0x4c4b40,
                1,
            );
            if result >= 0 {
                self.put_i32(channel + field::PeerChannel_socket, result);
                self.memcpy(channel + field::PeerChannel_remote, remote, 6);
                self.put_u16(channel + field::PeerChannel_port, self.u16(port));
                self.put_i32(self.i32(request + field::PeerRequest_status), 1);
                self.formatAddresses(remote + field::PeerAddress_bytes);
                if self.i32(request + field::PeerRequest_reply) != 0 {
                    self.dispatch(
                        self.i32(request + field::PeerRequest_reply),
                        &[request as i32, result as i32],
                    );
                }
                self.put_i32(request + field::PeerRequest_finished, 1);
            } else if (result as u32) != 0x80410709 {
                self.formatAddresses(remote + field::PeerAddress_bytes);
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
    }
    pub(crate) fn updateCommandConnect(&self, request: i32) {
        let mut result: i32 = 0;
        let channel: i32 = self.i32(request + field::PeerRequest_channel);
        if self.i32(channel + field::PeerChannel_socket) < 0 {
            result = self.sceNetAdhocPtpOpen(
                data::lobby + field::NetworkLobby_address,
                self.u16(channel + field::PeerChannel_localPort),
                channel + field::PeerChannel_address,
                self.u16(channel + field::PeerChannel_port),
                0x4000,
                0x7d00,
                50,
                0,
            );
            self.put_i32(channel + field::PeerChannel_socket, result);
        }
        if self.i32(channel + field::PeerChannel_socket) >= 0 {
            result = self.sceNetAdhocPtpConnect(
                self.i32(channel + field::PeerChannel_socket),
                0x4c4b40,
                1,
            );
            if result >= 0 {
                self.formatAddresses(channel + field::PeerChannel_address);
                self.put_i32(self.i32(request + field::PeerRequest_status), 1);
                if self.i32(request + field::PeerRequest_reply) != 0 {
                    self.dispatch(
                        self.i32(request + field::PeerRequest_reply),
                        &[request as i32, result as i32],
                    );
                }
                self.put_i32(request + field::PeerRequest_finished, 1);
            } else if (result as u32) != 0x80410709 {
                self.formatAddresses(channel + field::PeerChannel_address);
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
    }
    pub(crate) fn updateInputOpen(&self, request: i32) {
        let mut result: i32 = 0;
        let channel: i32 = self.i32(request + field::PeerRequest_channel);
        if self.i32(channel + field::PeerChannel_socket) < 0 {
            result = self.sceNetAdhocPdpCreate(
                data::lobby + field::NetworkLobby_address,
                self.u16(channel + field::PeerChannel_localPort),
                0x8000,
                0,
            );
            if result > 0 {
                self.put_i32(self.i32(request + field::PeerRequest_status), 1);
                self.put_i32(channel + field::PeerChannel_socket, result);
                if self.i32(request + field::PeerRequest_reply) != 0 {
                    self.dispatch(
                        self.i32(request + field::PeerRequest_reply),
                        &[request as i32, result as i32],
                    );
                }
                self.put_i32(request + field::PeerRequest_finished, 1);
            } else {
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
    }
}
