use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn resetPeer(&self, peer: i32) {
        if peer != 0 {
            self.closeCommandChannel(
                (peer + field::NetworkPeer_channels) + field::PeerChannels_incoming,
            );
            self.closeCommandChannel(
                (peer + field::NetworkPeer_channels) + field::PeerChannels_command,
            );
            self.closeInputChannel(
                (peer + field::NetworkPeer_channels) + field::PeerChannels_input,
            );
            self.memset(peer, 0, 0x60b8);
            self.initCommandChannel(
                (peer + field::NetworkPeer_channels) + field::PeerChannels_incoming,
            );
            self.initCommandChannel(
                (peer + field::NetworkPeer_channels) + field::PeerChannels_command,
            );
            self.initInputChannel((peer + field::NetworkPeer_channels) + field::PeerChannels_input);
        }
    }
    pub(crate) fn removeSessionPeer(&self, address: i32) {
        let locals = self.locals(16);
        let peer = locals.at(0);
        let mut slot: i32 = 0;
        let mut guest: i32 = 0;
        self.put_i32(peer, 0);
        slot = self.findOrAddPeer(
            peer,
            address,
            data::session + field::NetworkSession_peers,
            2,
            0,
        );
        if slot >= 0 {
            guest = (data::session + field::NetworkSession_peers) + slot * 24760;
            self.resetPeer(guest);
        }
    }
}
