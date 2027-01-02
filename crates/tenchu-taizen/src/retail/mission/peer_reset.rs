use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn resetGuestPeers(&self) {
        let mut peer: i32 = 0;
        let mut i: i32 = 0;
        self.put_i32(data::lobby + field::NetworkLobby_selection, 0);
        self.put_i32(
            ((data::session + field::NetworkSession_peers) + 0) + field::NetworkPeer_ready,
            0,
        );
        i = 1;
        'cycle1: while i < 4 {
            peer = (data::session + field::NetworkSession_peers) + i * 24760;
            self.resetPeer(peer);
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn resetAllPeers(&self) {
        let mut peer: i32 = 0;
        let mut i: i32 = 0;
        self.put_i32(data::lobby + field::NetworkLobby_selectedPeer, 0);
        self.put_i32(data::lobby + field::NetworkLobby_selection, 0);
        i = 0;
        'cycle1: while i < 4 {
            peer = (data::session + field::NetworkSession_peers) + i * 24760;
            self.resetPeer(peer);
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn findOrAddPeer(
        &self,
        result: i32,
        address: i32,
        peers: i32,
        capacity: u32,
        found: i32,
    ) -> i32 {
        let mut i: u32 = 0;
        self.put_i32(result, 0);
        if found != 0 {
            self.put_i32(found, 0);
        }
        i = 0;
        'cycle1: while i < capacity {
            if self.memcmp(
                (peers + (i as i32) * 24760) + field::NetworkPeer_address,
                address,
                6,
            ) == 0
            {
                self.put_i32(result, peers + (i as i32) * 24760);
                if found != 0 {
                    self.put_i32(found, 1);
                }
                return i as i32;
            }
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle2: while i < capacity {
            if self.i32((peers + (i as i32) * 24760) + field::NetworkPeer_state) == 0 {
                self.put_i32((peers + (i as i32) * 24760) + field::NetworkPeer_state, 1);
                self.memcpy(
                    (peers + (i as i32) * 24760) + field::NetworkPeer_address,
                    address,
                    6,
                );
                self.put_i32(result, peers + (i as i32) * 24760);
                return i as i32;
            }
            i = i.wrapping_add(1);
        }
        -1
    }
    pub(crate) fn selectLobbyPeer(&self, index: i32) -> i32 {
        self.sceKernelWaitSema(self.i32(data::lobby + field::NetworkLobby_semaphore), 1, 0);
        if self.sceNetAdhocMatchingSelectTarget(
            self.i32(data::lobby + field::NetworkLobby_matching),
            (data::lobbyPeers + index * 24760) + field::NetworkPeer_address,
            0,
            0,
        ) >= 0
        {
            if self.i32((data::lobbyPeers + index * 24760) + field::NetworkPeer_state) == 2 {
                self.put_i32(
                    (data::lobbyPeers + index * 24760) + field::NetworkPeer_state,
                    8,
                );
            }
        }
        self.sceKernelSignalSema(self.i32(data::lobby + field::NetworkLobby_semaphore), 1);
        0
    }
    pub(crate) fn clearLobbyHost(&self) {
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
    }
    pub(crate) fn leaveNetworkHost(&self) -> i32 {
        let mut address: i32 = 0;
        let mut i: i32 = 0;
        let mut target: i32 = 0;
        let mut block_id = 17;
        'jump: loop {
            match block_id {
                0 => {
                    break;
                }
                1 => {
                    return 0;
                    block_id = 0;
                    continue 'jump;
                }
                2 => {
                    self.setNetworkState(4);
                    block_id = 1;
                    continue 'jump;
                }
                3 => {
                    self.clearLobbyHost();
                    block_id = 2;
                    continue 'jump;
                }
                4 => {
                    block_id = 3;
                    continue 'jump;
                }
                5 => block_id = if i < 4 { 10 } else { 4 },
                6 => {
                    i = i.wrapping_add(1);
                    block_id = 5;
                    continue 'jump;
                }
                7 => {
                    block_id = 6;
                    continue 'jump;
                }
                8 => {
                    self.put_i32((data::lobbyPeers + i * 24760) + field::NetworkPeer_state, 2);
                    block_id = 4;
                    continue 'jump;
                    block_id = 7;
                    continue 'jump;
                }
                9 => {
                    block_id = if self.memcmp(
                        (data::lobbyPeers + i * 24760) + field::NetworkPeer_address,
                        address,
                        6,
                    ) == 0
                    {
                        8
                    } else {
                        7
                    };
                }
                10 => {
                    block_id = 9;
                    continue 'jump;
                }
                11 => {
                    i = 0;
                    block_id = 5;
                    continue 'jump;
                }
                12 => {
                    address = self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                        + field::NetworkPeer_address;
                    block_id = 11;
                    continue 'jump;
                }
                13 => {
                    block_id = 2;
                    continue 'jump;
                    block_id = 12;
                    continue 'jump;
                }
                14 => {
                    block_id = if self.sceNetAdhocMatchingCancelTarget(
                        self.i32(data::lobby + field::NetworkLobby_matching),
                        target,
                    ) < 0
                    {
                        13
                    } else {
                        12
                    };
                }
                15 => {
                    target = self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                        + field::NetworkPeer_address;
                    block_id = 14;
                    continue 'jump;
                }
                16 => {
                    block_id = if self.i32(data::lobby + field::NetworkLobby_selectedPeer) != 0 {
                        15
                    } else {
                        3
                    };
                }
                17 => {
                    block_id = 16;
                    continue 'jump;
                }
                _ => unreachable!(),
            }
        }
        0
    }
    pub(crate) fn acceptSelectedPeer(&self) -> i32 {
        let address: i32 =
            self.i32(data::lobby + field::NetworkLobby_selectedPeer) + field::NetworkPeer_address;
        self.sceKernelWaitSema(self.i32(data::lobby + field::NetworkLobby_semaphore), 1, 0);
        if self.sceNetAdhocMatchingSelectTarget(
            self.i32(data::lobby + field::NetworkLobby_matching),
            address,
            0,
            0,
        ) >= 0
        {
            if self.i32(
                self.i32(data::lobby + field::NetworkLobby_selectedPeer) + field::NetworkPeer_state,
            ) == 2
            {
                self.put_i32(
                    self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                        + field::NetworkPeer_state,
                    8,
                );
            }
            self.broadcastPeerInfo();
        }
        self.sceKernelSignalSema(self.i32(data::lobby + field::NetworkLobby_semaphore), 1);
        0
    }
    pub(crate) fn closeNetworkHost(&self) -> i32 {
        let mut target: i32 = 0;
        if self.i32(data::lobby + field::NetworkLobby_selectedPeer) != 0 {
            target = self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                + field::NetworkPeer_address;
            if self.sceNetAdhocMatchingCancelTarget(
                self.i32(data::lobby + field::NetworkLobby_matching),
                target,
            ) >= 0
            {
                self.put_i32(
                    self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                        + field::NetworkPeer_state,
                    2,
                );
                self.removeSessionPeer(
                    self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                        + field::NetworkPeer_address,
                );
            }
            self.sceKernelSignalSema(self.i32(data::lobby + field::NetworkLobby_semaphore), 1);
            self.setNetworkState(0x8000016);
            return 0;
        }
        0
    }
    pub(crate) fn checkPeerConnections(&self) {
        let mut i: i32 = 0;
        let mut count: i32 = 0;
        let mut state: i32 = 0;
        let mut state2: i32 = 0;
        let mut peer: i32 = 0;
        if self.isNetworkHost() != 0 {
            state =
                ((self.i32(data::lobby + field::NetworkLobby_state) as u32) & 0xff000000) as i32;
            if (state == 0x20000000) || (state == 0x40000028) {
                count = 0;
                i = 0;
                'cycle1: while i < 2 {
                    if self.isRemotePeer((data::session + field::NetworkSession_peers) + i * 24760)
                        != 0
                    {
                        count = count.wrapping_add(1);
                    }
                    i = i.wrapping_add(1);
                }
                if count == 0 {
                    self.setNetworkInterrupt(1);
                }
            }
        } else {
            state2 =
                ((self.i32(data::lobby + field::NetworkLobby_state) as u32) & 0xff000000) as i32;
            if (((state2 == 0x20000000) || (state2 == 0x10000000)) || (state2 == 0x8000000))
                || (state2 == 0x40000028)
            {
                peer = (data::session + field::NetworkSession_peers) + 0;
                if ((self.i32(
                    ((peer + field::NetworkPeer_channels) + field::PeerChannels_incoming)
                        + field::PeerChannel_socket,
                ) < 0)
                    || (self.i32(
                        ((peer + field::NetworkPeer_channels) + field::PeerChannels_command)
                            + field::PeerChannel_socket,
                    ) < 0))
                    || (self.i32(
                        ((peer + field::NetworkPeer_channels) + field::PeerChannels_input)
                            + field::PeerChannel_socket,
                    ) < 0)
                {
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
                    if state2 == 0x20000000 {
                        self.setNetworkInterrupt(1);
                    }
                    self.setNetworkState(4);
                }
            }
        }
    }
    pub(crate) fn expireLobbyPeers(&self) {
        let locals = self.locals(16);
        let empty = locals.at(0);
        let mut peer: i32 = 0;
        let mut i: i32 = 0;
        self.memset(empty, 0, 6);
        if self.i32(data::lobby + field::NetworkLobby_state) != 4 {
            return;
        }
        i = 0;
        'cycle1: while i < 4 {
            peer = data::lobbyPeers + i * 24760;
            if self.memcmp(peer + field::NetworkPeer_address, empty, 6) != 0 {
                self.put_i32(
                    peer + field::NetworkPeer_lifetime,
                    self.i32(peer + field::NetworkPeer_lifetime).wrapping_sub(1),
                );
                if self.i32(peer + field::NetworkPeer_lifetime) <= 0 {
                    self.resetPeer(peer);
                }
            }
            i = i.wrapping_add(1);
        }
    }
}
