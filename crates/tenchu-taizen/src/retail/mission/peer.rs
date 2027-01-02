use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn cancelRemotePeers(&self) {
        let mut peer: i32 = 0;
        let mut i: i32 = 0;
        if self.isNetworkHost() != 0 {
            i = 0;
            'cycle1: while i < 2 {
                peer = (data::session + field::NetworkSession_peers) + i * 24760;
                if self.isRemotePeer(peer) != 0 {
                    self.sceNetAdhocMatchingCancelTarget(
                        self.i32(data::lobby + field::NetworkLobby_matching),
                        peer + field::NetworkPeer_address,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
    }
    pub(crate) fn isNetworkHost(&self) -> i32 {
        (self.i32(data::lobby + field::NetworkLobby_role) == 1) as i32
    }
    pub(crate) fn isRemotePeer(&self, peer: i32) -> i32 {
        let locals = self.locals(16);
        let empty = locals.at(0);
        self.memset(empty, 0, 6);
        if self.memcmp(peer + field::NetworkPeer_address, empty, 6) == 0 {
            return 0;
        }
        (self.memcmp(
            peer + field::NetworkPeer_address,
            data::lobby + field::NetworkLobby_address,
            6,
        ) != 0) as i32
    }
    pub(crate) fn countNetworkPlayers(&self, limit: i32) -> i32 {
        let locals = self.locals(16);
        let empty = locals.at(0);
        let mut i: i32 = 0;
        let mut count: i32 = 0;
        self.memset(empty, 0, 6);
        i = 0;
        'cycle1: while i < 2 {
            if self.memcmp(
                ((data::session + field::NetworkSession_peers) + i * 24760)
                    + field::NetworkPeer_address,
                empty,
                6,
            ) != 0
            {
                count = count.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        if count == 1 {
            count = -1;
        }
        count
    }
    pub(crate) fn allPeersReady(&self) -> i32 {
        let locals = self.locals(16);
        let empty = locals.at(0);
        let mut peer: i32 = 0;
        let mut i: i32 = 0;
        let mut count: i32 = 0;
        self.memset(empty, 0, 6);
        i = 0;
        'cycle1: while i < 2 {
            peer = (data::session + field::NetworkSession_peers) + i * 24760;
            if self.memcmp(peer + field::NetworkPeer_address, empty, 6) != 0 {
                if !(self.i32(peer + field::NetworkPeer_ready) != 0) {
                    return 0;
                }
                count = count.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        (count >= 2) as i32
    }
    pub(crate) fn occupiedPeerCount(&self) -> i32 {
        let locals = self.locals(16);
        let empty = locals.at(0);
        let mut i: i32 = 0;
        let mut count: i32 = 0;
        self.memset(empty, 0, 6);
        i = 0;
        'cycle1: while i < 2 {
            if self.memcmp(
                ((data::session + field::NetworkSession_peers) + i * 24760)
                    + field::NetworkPeer_address,
                empty,
                6,
            ) != 0
            {
                count = count.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        count
    }
    pub(crate) fn acceptedPeerCount(&self) -> i32 {
        let locals = self.locals(16);
        let empty = locals.at(0);
        let mut peer: i32 = 0;
        let mut i: i32 = 0;
        let mut count: i32 = 0;
        self.memset(empty, 0, 6);
        i = 0;
        'cycle1: while i < 2 {
            peer = (data::session + field::NetworkSession_peers) + i * 24760;
            if self.memcmp(peer + field::NetworkPeer_address, empty, 6) != 0 {
                if self.memcmp(
                    peer + field::NetworkPeer_address,
                    data::lobby + field::NetworkLobby_address,
                    6,
                ) == 0
                {
                    count = count.wrapping_add(1);
                } else if self.i32(
                    ((data::session + field::NetworkSession_peers) + i * 24760)
                        + field::NetworkPeer_accepted,
                ) != 0
                {
                    count = count.wrapping_add(1);
                }
            }
            i = i.wrapping_add(1);
        }
        count
    }
    pub(crate) fn setPeerChannels(
        &self,
        channels: i32,
        address: i32,
        localIn: u16,
        remoteIn: u16,
        localOut: u16,
        remoteOut: u16,
        localInputPort: u16,
        remoteInputPort: u16,
    ) {
        self.memcpy(
            (channels + field::PeerChannels_incoming) + field::PeerChannel_address,
            address,
            6,
        );
        self.memcpy(
            (channels + field::PeerChannels_command) + field::PeerChannel_address,
            address,
            6,
        );
        self.memcpy(
            (channels + field::PeerChannels_input) + field::PeerChannel_address,
            address,
            6,
        );
        self.put_u16(
            (channels + field::PeerChannels_incoming) + field::PeerChannel_localPort,
            localIn,
        );
        self.put_u16(
            (channels + field::PeerChannels_incoming) + field::PeerChannel_port,
            remoteIn,
        );
        self.put_u16(
            (channels + field::PeerChannels_command) + field::PeerChannel_localPort,
            localOut,
        );
        self.put_u16(
            (channels + field::PeerChannels_command) + field::PeerChannel_port,
            remoteOut,
        );
        self.put_u16(
            (channels + field::PeerChannels_input) + field::PeerChannel_localPort,
            localInputPort,
        );
        self.put_u16(
            (channels + field::PeerChannels_input) + field::PeerChannel_port,
            remoteInputPort,
        );
    }
    pub(crate) fn findPeer(&self, address: i32) -> i32 {
        let mut i: u32 = 0;
        'cycle1: while i < 2 {
            if !(self.memcmp(
                ((data::session + field::NetworkSession_peers) + (i as i32) * 24760)
                    + field::NetworkPeer_address,
                address,
                6,
            ) != 0)
            {
                return (data::session + field::NetworkSession_peers) + (i as i32) * 24760;
            }
            i = i.wrapping_add(1);
        }
        0
    }
    pub(crate) fn findPeerSlot(&self, address: i32) -> i32 {
        let mut i: u32 = 0;
        'cycle1: while i < 2 {
            if !(self.memcmp(
                ((data::session + field::NetworkSession_peers) + (i as i32) * 24760)
                    + field::NetworkPeer_address,
                address,
                6,
            ) != 0)
            {
                return i as i32;
            }
            i = i.wrapping_add(1);
        }
        -1
    }
    pub(crate) fn addNetworkPeer(&self, profile: i32, address: i32, slot: i32) -> i32 {
        let mut peer: i32 = 0;
        let mut i: i32 = 0;
        if slot < 0 {
            i = 0;
            'cycle1: while i < 2 {
                if self.i32(
                    ((data::session + field::NetworkSession_peers) + i * 24760)
                        + field::NetworkPeer_state,
                ) == 0
                {
                    break 'cycle1;
                }
                i = i.wrapping_add(1);
            }
            if i == 2 {
                return 0;
            }
            peer = (data::session + field::NetworkSession_peers) + i * 24760;
        } else {
            peer = (data::session + field::NetworkSession_peers) + slot * 24760
        }
        if address != 0 {
            self.memcpy(peer + field::NetworkPeer_address, address, 6);
        }
        if profile != 0 {
            self.memcpy(peer + field::NetworkPeer_profile, profile, 52);
        }
        self.put_i32(peer + field::NetworkPeer_state, 1);
        peer
    }
    pub(crate) fn copyLobbyProfile(&self, profile: i32) {
        self.memcpy(
            (data::session + field::NetworkSession_listing) + field::SessionListing_profile,
            profile,
            52,
        );
    }
    pub(crate) fn advertiseSession(&self, enabled: i32) -> i32 {
        self.put_i32(
            (data::session + field::NetworkSession_listing) + field::SessionListing_advertising,
            (enabled as i8) as i32,
        );
        self.sceNetAdhocMatchingSetHelloOpt(
            self.i32(data::lobby + field::NetworkLobby_matching),
            104,
            data::session + field::NetworkSession_listing,
        )
    }
    pub(crate) fn hasLobbyPeer(&self, index: i32) -> i32 {
        let locals = self.locals(16);
        let empty = locals.at(0);
        self.memset(empty, 0, 6);
        (self.memcmp(
            (data::lobbyPeers + index * 24760) + field::NetworkPeer_address,
            empty,
            6,
        ) != 0) as i32
    }
    pub(crate) fn onHostMatching(&self, id: i32, event: i32, address: i32, size: i32, data: i32) {
        let locals = self.locals(48);
        let text = locals.at(0);
        let peer = locals.at(32);
        let mut slot: i32 = 0;
        self.put_i32(peer, 0);
        self.sceNetEtherNtostr(address, text);
        match event {
            2 => {
                if {
                    slot = self.findOrAddPeer(
                        peer,
                        address,
                        data::session + field::NetworkSession_peers,
                        2,
                        0,
                    );
                    slot
                } < 0
                {
                    self.sceNetAdhocMatchingCancelTarget(
                        self.i32(data::lobby + field::NetworkLobby_matching),
                        address,
                    );
                    return;
                }
                if self.i32(data::lobby + field::NetworkLobby_state) == 0x8000016 {
                    self.put_i32(self.i32(peer) + field::NetworkPeer_state, 7);
                    self.memcpy(self.i32(peer) + field::NetworkPeer_address, address, 6);
                    self.put_i32(
                        data::lobby + field::NetworkLobby_selectedPeer,
                        self.i32(peer),
                    );
                    self.setPeerChannels(
                        self.i32(peer) + field::NetworkPeer_channels,
                        address,
                        (slot + 2) as u16,
                        2,
                        (slot + 6) as u16,
                        6,
                        10,
                        11,
                    );
                    self.setNetworkState(0x8000018);
                } else {
                    self.sceNetAdhocMatchingCancelTarget(
                        self.i32(data::lobby + field::NetworkLobby_matching),
                        address,
                    );
                }
            }
            5 => {
                if self.findOrAddPeer(
                    peer,
                    address,
                    data::session + field::NetworkSession_peers,
                    2,
                    0,
                ) < 0
                {
                    return;
                }
                self.removeSessionPeer(address);
                self.put_i32(self.i32(peer) + field::NetworkPeer_state, 0);
                if self.i32(data::lobby + field::NetworkLobby_selection) != 0 {
                    self.setNetworkState(0x800001f);
                } else {
                    self.setNetworkState(0x8000016);
                }
            }
            9 | 10 | 8 | 3 => {
                if self.findOrAddPeer(
                    peer,
                    address,
                    data::session + field::NetworkSession_peers,
                    2,
                    0,
                ) < 0
                {
                    return;
                }
                self.removeSessionPeer(address);
                self.memset(self.i32(peer), 0, 0x60b8);
                self.put_i32(self.i32(peer) + field::NetworkPeer_state, 0);
                if ((self.i32(data::lobby + field::NetworkLobby_state) as u32) & 0xff000000)
                    == 0x20000000
                {
                    self.put_i32(data::lobby + field::NetworkLobby_interrupted, 1);
                    self.setNetworkState(-2147483606);
                } else if (self.i32(data::lobby + field::NetworkLobby_state) as u32) != 0x80000029 {
                    self.setNetworkState(0x8000016);
                }
            }
            7 => {
                if self.findOrAddPeer(
                    peer,
                    address,
                    data::session + field::NetworkSession_peers,
                    2,
                    0,
                ) < 0
                {
                    return;
                }
                self.put_i32(self.i32(peer) + field::NetworkPeer_state, 9);
                self.sendSessionCommand(
                    3,
                    self.i32(
                        ((self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                            + field::NetworkPeer_channels)
                            + field::PeerChannels_command)
                            + field::PeerChannel_socket,
                    ),
                    ((self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                        + field::NetworkPeer_channels)
                        + field::PeerChannels_command)
                        + field::PeerChannel_address,
                    self.u16(
                        ((self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                            + field::NetworkPeer_channels)
                            + field::PeerChannels_command)
                            + field::PeerChannel_port,
                    ),
                    data::currentStage,
                    0x15920,
                    ((self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                        + field::NetworkPeer_channels)
                        + field::PeerChannels_command)
                        + field::PeerChannel_buffer,
                    8192,
                    self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                        + field::NetworkPeer_commandStatus,
                    0,
                );
            }
            _ => {}
        }
    }
    pub(crate) fn disconnectGuest(&self, address: i32) {
        if self.findPeer(address) != 0 {
            if self.i32(data::lobby + field::NetworkLobby_selectedPeer) != 0 {
                self.closeCommandChannel(
                    (self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                        + field::NetworkPeer_channels)
                        + field::PeerChannels_incoming,
                );
                self.closeCommandChannel(
                    (self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                        + field::NetworkPeer_channels)
                        + field::PeerChannels_command,
                );
                self.closeInputChannel(
                    (self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                        + field::NetworkPeer_channels)
                        + field::PeerChannels_input,
                );
                self.put_i32(data::lobby + field::NetworkLobby_selectedPeer, 0);
            }
            if ((self.i32(data::lobby + field::NetworkLobby_state) as u32) & 0xff000000)
                == 0x20000000
            {
                self.put_i32(data::lobby + field::NetworkLobby_interrupted, 1);
                self.setNetworkState(-2147483606);
            } else if (self.i32(data::lobby + field::NetworkLobby_state) as u32) != 0x80000029 {
                self.setNetworkState(4);
            }
        }
    }
    pub(crate) fn onGuestMatching(
        &self,
        id: i32,
        event: i32,
        address: i32,
        size: i32,
        listing: i32,
    ) {
        let locals = self.locals(64);
        let found = locals.at(0);
        let text = locals.at(16);
        let peer = locals.at(48);
        let mut slot: i32 = 0;
        self.put_i32(peer, 0);
        self.sceNetEtherNtostr(address, text);
        match event {
            1 => {
                slot = self.findOrAddPeer(peer, address, data::lobbyPeers, 4, found);
                if slot < 0 {
                    return;
                }
                if (size as u32) != 104 {
                    self.resetPeer(self.i32(peer));
                    return;
                }
                if self.i32(listing + field::SessionListing_advertising) == 0 {
                    self.resetPeer(self.i32(peer));
                    return;
                }
                self.put_i32(self.i32(peer) + field::NetworkPeer_lifetime, 240);
                self.put_i32(self.i32(peer) + field::NetworkPeer_state, 2);
                self.memcpy(self.i32(peer) + field::NetworkPeer_address, address, 6);
                self.setPeerChannels(
                    self.i32(peer) + field::NetworkPeer_channels,
                    address,
                    6,
                    0xffff,
                    2,
                    0xffff,
                    11,
                    10,
                );
                self.memcpy(
                    self.i32(peer) + field::NetworkPeer_profile,
                    listing + field::SessionListing_profile,
                    52,
                );
                self.memcpy(data::listings + slot * 104, listing, 104);
            }
            4 => {
                slot = self.findOrAddPeer(peer, address, data::lobbyPeers, 4, found);
                if slot < 0 {
                    return;
                }
                self.put_i32(self.i32(peer) + field::NetworkPeer_state, 0);
                if self.i32(data::lobby + field::NetworkLobby_selectedPeer) != 0 {
                    self.closeCommandChannel(
                        (self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                            + field::NetworkPeer_channels)
                            + field::PeerChannels_incoming,
                    );
                    self.closeCommandChannel(
                        (self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                            + field::NetworkPeer_channels)
                            + field::PeerChannels_command,
                    );
                    self.closeInputChannel(
                        (self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                            + field::NetworkPeer_channels)
                            + field::PeerChannels_input,
                    );
                    self.put_i32(data::lobby + field::NetworkLobby_selectedPeer, 0);
                }
                self.setNetworkState(0x4000015);
            }
            6 => {
                slot = self.findOrAddPeer(peer, address, data::lobbyPeers, 4, found);
                if slot < 0 {
                    return;
                }
                if self.i32(data::lobby + field::NetworkLobby_state) == 4 {
                    self.setNetworkState(5);
                }
            }
            3 | 8 | 9 => {
                slot = self.findOrAddPeer(peer, address, data::lobbyPeers, 4, found);
                if slot < 0 {
                    return;
                }
                self.disconnectGuest(address);
                self.resetPeer(self.i32(peer));
                self.put_i32(self.i32(peer) + field::NetworkPeer_state, 0);
            }
            10 => {
                slot = self.findOrAddPeer(peer, address, data::lobbyPeers, 4, found);
                if slot < 0 {
                    return;
                }
                self.disconnectGuest(address);
                self.resetPeer(self.i32(peer));
                self.put_i32(self.i32(peer) + field::NetworkPeer_state, 0);
            }
            7 => {
                slot = self.findOrAddPeer(peer, address, data::lobbyPeers, 4, found);
                if slot < 0 {
                    return;
                }
                self.put_i32(self.i32(peer) + field::NetworkPeer_state, 9);
                self.setPeerChannels(
                    ((data::session + field::NetworkSession_peers) + 0)
                        + field::NetworkPeer_channels,
                    address,
                    6,
                    0xffff,
                    2,
                    0xffff,
                    11,
                    10,
                );
                self.memcpy(
                    data::session + field::NetworkSession_product,
                    (self.i32(peer) + field::NetworkPeer_profile) + field::PeerProfile_product,
                    8,
                );
                self.memcpy(
                    data::session + field::NetworkSession_listing,
                    data::listings + self.getNetworkOption() * 104,
                    104,
                );
                self.setNetworkState(0x8000017);
            }
            2 => {
                self.sceNetAdhocMatchingCancelTarget(
                    self.i32(data::lobby + field::NetworkLobby_matching),
                    address,
                );
            }
            _ => {}
        }
    }
}
