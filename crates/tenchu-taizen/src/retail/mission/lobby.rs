use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn shutdownNetwork(&self) {
        if self.isNetworkHost() != 0 {
            self.closeNetworkHost();
        } else {
            self.leaveNetworkHost();
        }
        self.resetAllPeers();
        if 0 <= self.i32(data::lobby + field::NetworkLobby_handler) {
            self.sceNetAdhocctlDelHandler(self.i32(data::lobby + field::NetworkLobby_handler));
            self.put_i32(data::lobby + field::NetworkLobby_handler, -1);
        }
        self.put_i32(data::lobby + field::NetworkLobby_step, -1);
        self.sceNetAdhocctlTerm();
        self.sceNetAdhocTerm();
        self.sceNetTerm();
    }
    pub(crate) fn setNetworkRole(&self, role: i32) {
        self.put_i32(data::lobby + field::NetworkLobby_role, role);
        if self.isNetworkHost() == 0 {
            self.advertiseSession(0);
        } else {
            self.copyLobbyProfile(data::lobby + field::NetworkLobby_profile);
            self.addNetworkPeer(
                data::lobby + field::NetworkLobby_profile,
                data::lobby + field::NetworkLobby_address,
                0,
            );
        }
    }
    pub(crate) fn scanForPeers(&self) -> i32 {
        let locals = self.locals(16);
        let state = locals.at(0);
        let mut result: i32 = 0;
        self.put_i32(data::lobby + field::NetworkLobby_step, -1);
        self.put_u32(data::networkEvents, 0);
        self.sceNetAdhocctlGetState(state);
        result = self.sceNetAdhocctlScan();
        if result < 0 {
            self.setNetworkState(0);
        } else {
            match self.i32(data::lobby + field::NetworkLobby_state) {
                1 => {
                    self.setNetworkState(2);
                }
                _ => {}
            }
        }
        result
    }
    pub(crate) fn updatePeerScan(&self) -> i32 {
        let locals = self.locals(4512);
        let mut result: i32 = 0;
        let state = locals.at(0);
        let peers = locals.at(16);
        let mut peer: i32 = 0;
        let size = locals.at(4496);
        let mut block_id = 17;
        'jump: loop {
            match block_id {
                0 => {
                    break;
                }
                1 => {
                    block_id = 0;
                    continue 'jump;
                }
                2 => {
                    return result;
                    block_id = 1;
                    continue 'jump;
                }
                3 => {
                    block_id = 2;
                    continue 'jump;
                }
                4 => {
                    block_id = 3;
                    continue 'jump;
                }
                5 => {
                    block_id = 4;
                    continue 'jump;
                }
                6 => block_id = if peer != 0 { 8 } else { 5 },
                7 => {
                    peer = self.i32(peer + field::PeerList_next);
                    block_id = 6;
                    continue 'jump;
                }
                8 => {
                    self.put_i32(
                        data::lobby + field::NetworkLobby_step,
                        self.i32(data::lobby + field::NetworkLobby_step)
                            .wrapping_add(1),
                    );
                    block_id = 7;
                    continue 'jump;
                }
                9 => {
                    peer = peers;
                    block_id = 6;
                    continue 'jump;
                }
                10 => {
                    block_id = 9;
                    continue 'jump;
                }
                11 => {
                    block_id = if (result >= 0) && (self.i32(size) != 0) {
                        10
                    } else {
                        4
                    };
                }
                12 => {
                    self.takeNetworkError();
                    self.setNetworkState(4);
                    self.put_i32(data::lobby + field::NetworkLobby_step, 1);
                    self.put_i32(size, 4480);
                    result = self.sceNetAdhocctlGetPeerList(size, peers);
                    block_id = 11;
                    continue 'jump;
                }
                13 => {
                    block_id = if (result >= 0) && (self.i32(state) != 2) {
                        12
                    } else {
                        3
                    };
                }
                14 => {
                    result = self.sceNetAdhocctlGetState(state);
                    block_id = 13;
                    continue 'jump;
                }
                15 => {
                    block_id = 2;
                    continue 'jump;
                    block_id = 14;
                    continue 'jump;
                }
                16 => {
                    block_id = if !(((self.u32(data::networkEvents) & 1) != 0)
                        || ((self.u32(data::networkEvents) & 8) != 0))
                    {
                        15
                    } else {
                        14
                    };
                }
                17 => {
                    result = 0;
                    block_id = 16;
                    continue 'jump;
                }
                _ => unreachable!(),
            }
        }
        0
    }
    pub(crate) fn beginNetworkSetup(&self) -> i32 {
        let mut result: i32 = 0;
        self.put_i32(data::lobby + field::NetworkLobby_step, -1);
        self.put_i32(data::lobby + field::NetworkLobby_selection, 0);
        self.put_i32(data::lobby + field::NetworkLobby_phase, 0);
        self.put_i32(data::lobby + field::NetworkLobby_exitError, 0);
        self.resetNetworkDialogs();
        result = self.configureNetworkGroup(0);
        if result < 0 {
            self.setNetworkState(0);
        } else {
            self.setNetworkState(7);
        }
        result
    }
    pub(crate) fn disconnectNetwork(&self) -> i32 {
        self.stopMatching();
        if self.sceNetAdhocctlDisconnect() >= 0 {
            match self.i32(data::lobby + field::NetworkLobby_state) {
                0x10000025 => {
                    self.setNetworkState(9);
                }
                12 => {
                    self.setNetworkState(11);
                }
                _ => {}
            }
        }
        0
    }
    pub(crate) fn pollNetworkSetup(&self) -> i32 {
        let locals = self.locals(16);
        let mut result: i32 = 0;
        let status = locals.at(0);
        result = 0;
        self.put_i32(status, 0);
        self.networkSetupStatus(status);
        if 0 < self.i32(status) {
            match self.i32(data::lobby + field::NetworkLobby_state) {
                7 => {
                    result = self.startMatching(3);
                    if result < 0 {
                        self.put_i32(data::lobby + field::NetworkLobby_phase, -1);
                        self.setNetworkState(12);
                    } else {
                        self.put_i32(data::lobby + field::NetworkLobby_phase, 1);
                        self.setNetworkState(1);
                    }
                }
                10 => {
                    self.setNetworkState(0x10000026);
                }
                _ => {}
            }
        } else if self.i32(status) < 0 {
            self.put_i32(data::lobby + field::NetworkLobby_phase, -1);
            self.setNetworkState(12);
        }
        result
    }
    pub(crate) fn stopMatching(&self) {
        if 0 < self.i32(data::lobby + field::NetworkLobby_matching) {
            self.sceNetAdhocMatchingStop(self.i32(data::lobby + field::NetworkLobby_matching));
            self.sceNetAdhocMatchingDelete(self.i32(data::lobby + field::NetworkLobby_matching));
            self.put_i32(data::lobby + field::NetworkLobby_matching, 0);
        }
        self.sceNetAdhocMatchingTerm();
        if 0 < self.i32(data::lobby + field::NetworkLobby_semaphore) {
            self.sceKernelDeleteSema(self.i32(data::lobby + field::NetworkLobby_semaphore));
            self.put_i32(data::lobby + field::NetworkLobby_semaphore, 0);
        }
        self.put_i32(data::lobby + field::NetworkLobby_locked, 0);
    }
    pub(crate) fn pollNetworkDisconnect(&self) -> i32 {
        let locals = self.locals(16);
        let state = locals.at(0);
        let result: i32 = self.sceNetAdhocctlGetState(state);
        if (result >= 0) && (self.i32(state) == 0) {
            match self.i32(data::lobby + field::NetworkLobby_state) {
                11 => {
                    self.put_i32(data::lobby + field::NetworkLobby_phase, -1);
                    self.setNetworkState(0);
                }
                9 => {}
                _ => {}
            }
        }
        result
    }
}
