use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn handlePeerReply(&self, request: i32, result: i32) {
        let mut i: i32 = 0;
        let mut peer: i32 = 0;
        if (result >= 0) && ((result as u32) != 0x80410709) {
            return;
        }
        self.printf(data::peerReplyError, &[]);
        i = 0;
        'cycle1: while i < 2 {
            peer = (data::session + field::NetworkSession_peers) + i * 24760;
            if self.isRemotePeer(peer) != 0 {
                if self.memcmp(
                    request + field::PeerRequest_address,
                    peer + field::NetworkPeer_address,
                    6,
                ) == 0
                {
                    self.closeCommandChannel(
                        (peer + field::NetworkPeer_channels) + field::PeerChannels_command,
                    );
                    self.closeCommandChannel(
                        (peer + field::NetworkPeer_channels) + field::PeerChannels_incoming,
                    );
                    self.closeInputChannel(
                        (peer + field::NetworkPeer_channels) + field::PeerChannels_input,
                    );
                }
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn initCommandChannel(&self, channel: i32) {
        self.memset(channel, 0, 8216);
        self.put_i32(channel + field::PeerChannel_listener, -1);
        self.put_i32(channel + field::PeerChannel_socket, -1);
        self.put_u16(channel + field::PeerChannel_port, 0xffff);
        self.put_u16(channel + field::PeerChannel_localPort, 0xffff);
    }
    pub(crate) fn initInputChannel(&self, channel: i32) {
        self.memset(channel, 0, 8216);
        self.put_i32(channel + field::PeerChannel_listener, -1);
        self.put_i32(channel + field::PeerChannel_socket, -1);
        self.put_u16(channel + field::PeerChannel_port, 0xffff);
        self.put_u16(channel + field::PeerChannel_localPort, 0xffff);
    }
    pub(crate) fn closeCommandChannel(&self, channel: i32) {
        self.rememberClosedSocket(
            self.i32(channel + field::PeerChannel_socket),
            self.u16(channel + field::PeerChannel_localPort),
        );
        if self.i32(channel + field::PeerChannel_socket) >= 0 {
            self.sceNetAdhocPtpClose(self.i32(channel + field::PeerChannel_socket), 0);
        }
        if self.i32(channel + field::PeerChannel_listener) >= 0 {
            self.sceNetAdhocPtpClose(self.i32(channel + field::PeerChannel_listener), 0);
        }
        self.initCommandChannel(channel);
    }
    pub(crate) fn closeInputChannel(&self, channel: i32) {
        self.rememberClosedSocket(
            self.i32(channel + field::PeerChannel_socket),
            self.u16(channel + field::PeerChannel_localPort),
        );
        if self.i32(channel + field::PeerChannel_socket) >= 0 {
            self.sceNetAdhocPdpDelete(self.i32(channel + field::PeerChannel_socket), 0);
        }
        self.initInputChannel(channel);
    }
    pub(crate) fn cancelChannel(
        &self,
        mut cancel: i32,
        socket: i32,
        port: u16,
        channel: i32,
    ) -> i32 {
        if (socket != -1) && (socket != -2) {
            if socket == self.i32(channel + field::PeerChannel_socket) {
                cancel = cancel | 1;
            }
        } else if socket == -2 {
            cancel = cancel | 1;
        }
        if ((port as i32) != 0xffff) && ((port as i32) != 0xfffe) {
            if (port as i32) == (self.u16(channel + field::PeerChannel_localPort) as i32) {
                cancel = cancel | 1;
            }
        } else if socket == 0xfffe {
            cancel = cancel | 1;
        }
        cancel
    }
    pub(crate) fn cancelCommandOpen(&self, request: i32, socket: i32, port: u16) {
        let cancel: i32 = 0;
        let channel: i32 = self.i32(request + field::PeerRequest_channel);
        if self.cancelChannel(cancel, socket, port, channel) != 0 {
            if self.i32(channel + field::PeerChannel_socket) >= 0 {
                self.sceNetAdhocPtpClose(self.i32(channel + field::PeerChannel_socket), 0);
            }
            if self.i32(channel + field::PeerChannel_listener) >= 0 {
                self.sceNetAdhocPtpClose(self.i32(channel + field::PeerChannel_listener), 0);
            }
            self.initCommandChannel(channel);
            self.put_i32(self.i32(request + field::PeerRequest_status), -1);
            self.put_i32(request + field::PeerRequest_finished, 1);
        }
    }
    pub(crate) fn cancelInputOpen(&self, request: i32, socket: i32, port: u16) {
        let cancel: i32 = 0;
        let channel: i32 = self.i32(request + field::PeerRequest_channel);
        if self.cancelChannel(cancel, socket, port, channel) != 0 {
            if self.i32(channel + field::PeerChannel_socket) >= 0 {
                self.sceNetAdhocPdpDelete(self.i32(channel + field::PeerChannel_socket), 0);
            }
            self.initInputChannel(channel);
            self.put_i32(self.i32(request + field::PeerRequest_status), -1);
            self.put_i32(request + field::PeerRequest_finished, 1);
        }
    }
}
