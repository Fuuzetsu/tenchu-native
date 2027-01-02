use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn listenWhenReady(&self, command: i32, incoming: i32, ready: i32) -> i32 {
        if (command > 0) && (incoming > 0) {
            if self.listenForCommands(
                self.i32(
                    ((self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                        + field::NetworkPeer_channels)
                        + field::PeerChannels_incoming)
                        + field::PeerChannel_socket,
                ),
                ((self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                    + field::NetworkPeer_channels)
                    + field::PeerChannels_incoming)
                    + field::PeerChannel_address,
                self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                    + field::NetworkPeer_profile,
                52,
                ((self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                    + field::NetworkPeer_channels)
                    + field::PeerChannels_incoming)
                    + field::PeerChannel_buffer,
                8192,
                self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                    + field::NetworkPeer_incomingStatus,
                0,
            ) != 0
            {
                return ready;
            }
        } else if (command < 0) || (incoming < 0) {
            return -2147483606;
        }
        -1
    }
    pub(crate) fn startInputListener(&self, ready: i32) -> i32 {
        let mut status: i32 = 0;
        if !(self.i32(data::lobby + field::NetworkLobby_selectedPeer) != 0) {
            return -2147483606;
        }
        status = self.i32(
            self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                + field::NetworkPeer_inputStatus,
        );
        if status > 0 {
            if self.listenForInput(
                self.i32(
                    ((self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                        + field::NetworkPeer_channels)
                        + field::PeerChannels_input)
                        + field::PeerChannel_socket,
                ),
                ((self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                    + field::NetworkPeer_channels)
                    + field::PeerChannels_input)
                    + field::PeerChannel_address,
                0,
                0,
                ((self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                    + field::NetworkPeer_channels)
                    + field::PeerChannels_input)
                    + field::PeerChannel_buffer,
                8192,
                self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                    + field::NetworkPeer_inputStatus,
                0,
            ) != 0
            {
                return ready;
            }
        } else if status < 0 {
            return -2147483606;
        }
        -1
    }
    pub(crate) fn waitForProfile(&self) -> i32 {
        let mut status: i32 = 0;
        if !(self.i32(data::lobby + field::NetworkLobby_selectedPeer) != 0) {
            return -2147483606;
        }
        status = self.i32(
            self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                + field::NetworkPeer_incomingStatus,
        );
        if status > 0 {
            return 0x800001e;
        }
        if status < 0 {
            return -2147483606;
        }
        -1
    }
    pub(crate) fn openGuestInput(&self) -> i32 {
        let mut next: i32 = 0;
        if !(self.i32(data::lobby + field::NetworkLobby_selectedPeer) != 0) {
            return -1;
        }
        next = if self.openInputChannel(
            self.u16(
                ((self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                    + field::NetworkPeer_channels)
                    + field::PeerChannels_input)
                    + field::PeerChannel_localPort,
            ),
            self.u16(
                ((self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                    + field::NetworkPeer_channels)
                    + field::PeerChannels_input)
                    + field::PeerChannel_port,
            ),
            ((self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                + field::NetworkPeer_channels)
                + field::PeerChannels_input)
                + field::PeerChannel_address,
            self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                + field::NetworkPeer_inputStatus,
            (self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                + field::NetworkPeer_channels)
                + field::PeerChannels_input,
            0,
        ) != 0
        {
            0x4000010
        } else {
            -1
        };
        if next == 0x4000010 {
            self.selectLobbyPeer(self.getNetworkOption());
        }
        next
    }
    pub(crate) fn updateNetwork(&self) -> i32 {
        let mut next: i32 = 0;
        let mut incoming: i32 = 0;
        let mut status: i32 = 0;
        let result: i32 = 0;
        self.expireLobbyPeers();
        self.checkPeerConnections();
        let mut choice1 = self.i32(data::lobby + field::NetworkLobby_state);
        'cases1: loop {
            match choice1 {
                0x8000016 => {
                    break 'cases1;
                }
                1 => {
                    self.scanForPeers();
                    break 'cases1;
                }
                2 => {
                    self.updatePeerScan();
                    break 'cases1;
                }
                6 => {
                    self.beginNetworkSetup();
                    break 'cases1;
                }
                10 | 7 => {
                    self.pollNetworkSetup();
                    break 'cases1;
                }
                0x10000025 => {
                    self.setupNetworkPlayers();
                    self.put_i32(data::lobby + field::NetworkLobby_state, 0x10000026);
                    break 'cases1;
                }
                12 => {
                    self.disconnectNetwork();
                    break 'cases1;
                }
                9 | 11 => {
                    self.pollNetworkDisconnect();
                    break 'cases1;
                }
                -2147483607 => {
                    break 'cases1;
                }
                0x8000018 => {
                    status = self.connectCommandChannel(
                        self.u16(
                            ((self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                                + field::NetworkPeer_channels)
                                + field::PeerChannels_command)
                                + field::PeerChannel_localPort,
                        ),
                        self.u16(
                            ((self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                                + field::NetworkPeer_channels)
                                + field::PeerChannels_command)
                                + field::PeerChannel_port,
                        ),
                        ((self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                            + field::NetworkPeer_channels)
                            + field::PeerChannels_command)
                            + field::PeerChannel_address,
                        self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                            + field::NetworkPeer_commandStatus,
                        (self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                            + field::NetworkPeer_channels)
                            + field::PeerChannels_command,
                        0,
                    );
                    next = if status != 0 { 0x8000019 } else { -1 };
                    if next < 0 {
                        break 'cases1;
                    }
                    self.put_i32(data::lobby + field::NetworkLobby_state, next);
                    choice1 = 0x8000019;
                    continue 'cases1;
                }
                0x8000019 => {
                    status = self.connectCommandChannel(
                        self.u16(
                            ((self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                                + field::NetworkPeer_channels)
                                + field::PeerChannels_incoming)
                                + field::PeerChannel_localPort,
                        ),
                        self.u16(
                            ((self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                                + field::NetworkPeer_channels)
                                + field::PeerChannels_incoming)
                                + field::PeerChannel_port,
                        ),
                        ((self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                            + field::NetworkPeer_channels)
                            + field::PeerChannels_incoming)
                            + field::PeerChannel_address,
                        self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                            + field::NetworkPeer_incomingStatus,
                        (self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                            + field::NetworkPeer_channels)
                            + field::PeerChannels_incoming,
                        0,
                    );
                    next = if status != 0 { 0x800001a } else { -1 };
                    if next >= 0 {
                        self.put_i32(data::lobby + field::NetworkLobby_state, next);
                    }
                    break 'cases1;
                }
                0x800001a => {
                    status = self.openInputChannel(
                        self.u16(
                            ((self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                                + field::NetworkPeer_channels)
                                + field::PeerChannels_input)
                                + field::PeerChannel_localPort,
                        ),
                        self.u16(
                            ((self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                                + field::NetworkPeer_channels)
                                + field::PeerChannels_input)
                                + field::PeerChannel_port,
                        ),
                        ((self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                            + field::NetworkPeer_channels)
                            + field::PeerChannels_input)
                            + field::PeerChannel_address,
                        self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                            + field::NetworkPeer_inputStatus,
                        (self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                            + field::NetworkPeer_channels)
                            + field::PeerChannels_input,
                        0,
                    );
                    next = if status != 0 { 0x800001b } else { -1 };
                    if next >= 0 {
                        self.put_i32(data::lobby + field::NetworkLobby_state, next);
                    }
                    break 'cases1;
                }
                0x400000d => {
                    self.memcpy(
                        self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                            + field::NetworkPeer_address,
                        (data::lobbyPeers + self.getNetworkOption() * 24760)
                            + field::NetworkPeer_address,
                        6,
                    );
                    self.memcpy(
                        self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                            + field::NetworkPeer_channels,
                        (data::lobbyPeers + self.getNetworkOption() * 24760)
                            + field::NetworkPeer_channels,
                        0x6048,
                    );
                    status = self.acceptCommandChannel(
                        self.u16(
                            ((self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                                + field::NetworkPeer_channels)
                                + field::PeerChannels_incoming)
                                + field::PeerChannel_localPort,
                        ),
                        self.u16(
                            ((self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                                + field::NetworkPeer_channels)
                                + field::PeerChannels_incoming)
                                + field::PeerChannel_port,
                        ),
                        ((self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                            + field::NetworkPeer_channels)
                            + field::PeerChannels_incoming)
                            + field::PeerChannel_address,
                        self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                            + field::NetworkPeer_incomingStatus,
                        (self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                            + field::NetworkPeer_channels)
                            + field::PeerChannels_incoming,
                        0,
                    );
                    next = if status != 0 { 0x400000e } else { -1 };
                    if next >= 0 {
                        self.put_i32(data::lobby + field::NetworkLobby_state, next);
                    }
                    break 'cases1;
                }
                0x400000e => {
                    if self.i32(data::lobby + field::NetworkLobby_selectedPeer) != 0 {
                        if self.acceptCommandChannel(
                            self.u16(
                                ((self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                                    + field::NetworkPeer_channels)
                                    + field::PeerChannels_command)
                                    + field::PeerChannel_localPort,
                            ),
                            self.u16(
                                ((self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                                    + field::NetworkPeer_channels)
                                    + field::PeerChannels_command)
                                    + field::PeerChannel_port,
                            ),
                            ((self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                                + field::NetworkPeer_channels)
                                + field::PeerChannels_command)
                                + field::PeerChannel_address,
                            self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                                + field::NetworkPeer_commandStatus,
                            (self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                                + field::NetworkPeer_channels)
                                + field::PeerChannels_command,
                            0,
                        ) != 0
                        {
                            next = 0x400000f;
                        } else {
                            next = -1
                        }
                    } else {
                        next = -1
                    }
                    if next >= 0 {
                        self.put_i32(data::lobby + field::NetworkLobby_state, next);
                    }
                    break 'cases1;
                }
                0x400000f => {
                    next = self.openGuestInput();
                    if next >= 0 {
                        self.put_i32(data::lobby + field::NetworkLobby_state, next);
                    }
                    break 'cases1;
                }
                0x800001b => {
                    if !(self.i32(data::lobby + field::NetworkLobby_selectedPeer) != 0) {
                        next = -2147483606;
                    } else {
                        status = self.i32(
                            self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                                + field::NetworkPeer_commandStatus,
                        );
                        incoming = self.i32(
                            self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                                + field::NetworkPeer_incomingStatus,
                        );
                        next = self.listenWhenReady(status, incoming, 0x800001c);
                    }
                    if next >= 0 {
                        self.put_i32(data::lobby + field::NetworkLobby_state, next);
                    }
                    break 'cases1;
                }
                0x4000010 => {
                    if !(self.i32(data::lobby + field::NetworkLobby_selectedPeer) != 0) {
                        next = -2147483606;
                    } else {
                        status = self.i32(
                            self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                                + field::NetworkPeer_commandStatus,
                        );
                        incoming = self.i32(
                            self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                                + field::NetworkPeer_incomingStatus,
                        );
                        next = self.listenWhenReady(status, incoming, 0x4000011);
                    }
                    if next >= 0 {
                        self.put_i32(data::lobby + field::NetworkLobby_state, next);
                    }
                    break 'cases1;
                }
                0x800001c => {
                    next = self.startInputListener(0x800001d);
                    if next >= 0 {
                        self.put_i32(data::lobby + field::NetworkLobby_state, next);
                    }
                    break 'cases1;
                }
                0x4000011 => {
                    next = self.startInputListener(0x4000012);
                    if next >= 0 {
                        self.put_i32(data::lobby + field::NetworkLobby_state, next);
                    }
                    break 'cases1;
                }
                0x4000012 => {
                    status = self
                        .requestPeerInfo(self.i32(data::lobby + field::NetworkLobby_selectedPeer));
                    next = if status != 0 { 0x4000013 } else { -1 };
                    if next < 0 {
                        break 'cases1;
                    }
                    self.put_i32(data::lobby + field::NetworkLobby_state, next);
                    choice1 = 0x4000013;
                    continue 'cases1;
                }
                0x4000013 => {
                    status = self.i32(
                        self.i32(data::lobby + field::NetworkLobby_selectedPeer)
                            + field::NetworkPeer_commandStatus,
                    );
                    if status > 0 {
                        next = 0x4000014;
                    } else if status < 0 {
                        next = 0x4000015;
                    } else {
                        next = -1
                    }
                    if next >= 0 {
                        self.put_i32(data::lobby + field::NetworkLobby_state, next);
                    }
                    break 'cases1;
                }
                0x800001d => {
                    next = self.waitForProfile();
                    if next >= 0 {
                        self.put_i32(data::lobby + field::NetworkLobby_state, next);
                    }
                    break 'cases1;
                }
                0x10000023 => {
                    if !(self.pendingTransfers() != 0) {
                        self.broadcastCommand(8193);
                        self.put_i32(data::lobby + field::NetworkLobby_state, 0x10000024);
                    }
                    break 'cases1;
                }
                0x10000024 => {
                    if !(self.pendingTransfers() != 0) {
                        self.put_i32(data::lobby + field::NetworkLobby_state, 0x10000025);
                    }
                    break 'cases1;
                }
                0x10000026 => {
                    self.put_i32(data::lobby + field::NetworkLobby_state, 0x20000027);
                    choice1 = 0x20000027;
                    continue 'cases1;
                }
                0x20000027 => {
                    self.advanceNetworkInput();
                    break 'cases1;
                }
                0x40000028 => {
                    break 'cases1;
                }
                _ => {}
            }
            break;
        }
        if self.i32(data::lobby + field::NetworkLobby_state) > 3 {
            if self.checkNetworkError() != 0 {
                self.put_i32(data::lobby + field::NetworkLobby_phase, -1);
            }
            if self.i32(data::lobby + field::NetworkLobby_state) == 0x20000027 {
                if !(self.i32(data::lobby + field::NetworkLobby_interrupted) != 0) {
                    self.put_i32(data::lobby + field::NetworkLobby_inputWait, 0);
                    'cycle2: loop {
                        self.updatePeerRequests();
                        if self.networkInputReady() != 0 {
                            break 'cycle2;
                        }
                        self.put_i32(
                            data::lobby + field::NetworkLobby_inputWait,
                            self.i32(data::lobby + field::NetworkLobby_inputWait)
                                .wrapping_add(1),
                        );
                        if self.i32(data::lobby + field::NetworkLobby_inputWait) > 599 {
                            self.put_i32(data::lobby + field::NetworkLobby_interrupted, 1);
                            break 'cycle2;
                        }
                        self.defer_peer();
                        break 'cycle2;
                    }
                }
            } else {
                self.updatePeerRequests();
            }
        }
        result
    }
}
