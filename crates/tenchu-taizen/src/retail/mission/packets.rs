use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn buildPeerPacket(&self, code: u16, buffer: i32, capacity: u32) -> u32 {
        let mut i: u32 = 0;
        let mut header: i32 = 0;
        let mut payload: i32 = 0;
        let mut size: u32 = 0;
        let mut sum: u8 = 0;
        let mut peers: i32 = 0;
        let mut peer: i32 = 0;
        let mut batch: i32 = 0;
        let mut input: i32 = 0;
        if !(buffer != 0) {
            return 0xffffffff;
        }
        header = buffer;
        payload = header + 32;
        if ((code as i32) & 8192) != 0 {
            match code as i32 {
                8193 | 8196 => {
                    size = 4;
                    sum = self.packetByteSum(payload, size) as u8;
                }
                8194 | 8195 => {
                    size = 4;
                    sum = self.packetByteSum(payload, size) as u8;
                }
                _ => {
                    return 0xffffffff;
                }
            }
        } else {
            let mut choice2 = code as i32;
            'cases2: loop {
                match choice2 {
                    1 => {
                        self.memcpy(payload, data::lobby + field::NetworkLobby_profile, 52);
                        size = 52;
                        sum = self.packetByteSum(payload, size) as u8;
                        break 'cases2;
                    }
                    2 => {
                        peers = payload;
                        i = 0;
                        'cycle3: while i < 2 {
                            self.memcpy(
                                (peers + (i as i32) * 84) + field::PeerInfo_address,
                                ((data::session + field::NetworkSession_peers)
                                    + (i as i32) * 24760)
                                    + field::NetworkPeer_address,
                                6,
                            );
                            self.memcpy(
                                (peers + (i as i32) * 84) + field::PeerInfo_profile,
                                ((data::session + field::NetworkSession_peers)
                                    + (i as i32) * 24760)
                                    + field::NetworkPeer_profile,
                                52,
                            );
                            self.memcpy(
                                (peers + (i as i32) * 84) + field::PeerInfo_loadout,
                                ((data::session + field::NetworkSession_peers)
                                    + (i as i32) * 24760)
                                    + field::NetworkPeer_loadout,
                                24,
                            );
                            i = i.wrapping_add(1);
                        }
                        size = (2 as u32).wrapping_mul(84);
                        sum = self.packetByteSum(payload, size) as u8;
                        break 'cases2;
                        choice2 = 4;
                        continue 'cases2;
                    }
                    4 | 5 => {
                        if (code as i32) == 5 {
                            self.put_i32(payload, 1);
                        } else if (code as i32) == 4 {
                            self.put_i32(payload, 0);
                        }
                        size = 16;
                        sum = self.packetByteSum(payload, size) as u8;
                        break 'cases2;
                    }
                    6 => {
                        i = 0;
                        'cycle4: while i < 2 {
                            peer =
                                (data::session + field::NetworkSession_peers) + (i as i32) * 24760;
                            self.put_i32(
                                payload + (i as i32) * 4,
                                self.i32(peer + field::NetworkPeer_ready),
                            );
                            i = i.wrapping_add(1);
                        }
                        size = 16;
                        sum = self.packetByteSum(payload, size) as u8;
                        break 'cases2;
                    }
                    7 => {
                        self.put_i32(
                            payload,
                            self.i32(data::lobby + field::NetworkLobby_character),
                        );
                        size = 4;
                        sum = self.packetByteSum(payload, size) as u8;
                        break 'cases2;
                    }
                    8 => {
                        self.memcpy(payload, data::lobby + field::NetworkLobby_items, 18);
                        size = 18;
                        sum = self.packetByteSum(payload, size) as u8;
                        break 'cases2;
                    }
                    9 => {
                        batch = self.oldestInputBatch();
                        input = payload;
                        self.put_u32(
                            input + field::InputBatch_count,
                            self.u32((batch + field::OutgoingBatch_data) + field::InputBatch_count),
                        );
                        self.memcpy(
                            input + field::InputBatch_frames,
                            (batch + field::OutgoingBatch_data) + field::InputBatch_frames,
                            44,
                        );
                        self.put_i32(batch + field::OutgoingBatch_pending, 0);
                        size = 44;
                        sum = self.packetByteSum(payload, size) as u8;
                        break 'cases2;
                        choice2 = 999;
                        continue 'cases2;
                    }
                    _ => {
                        return 0xffffffff;
                    }
                }
                break;
            }
        }
        if (size as u32).wrapping_add(32) < capacity {
            self.put_u32(
                header + field::PacketHeader_size,
                (size as u32).wrapping_add(32),
            );
            self.put_u16(header + field::PacketHeader_code, code);
            self.put_u32(header + field::PacketHeader_offset, 0);
            self.put_u32(header + field::PacketHeader_total, size);
            self.put_u8(header + field::PacketHeader_sum, sum);
            return size;
        }
        0xffffffff
    }
    pub(crate) fn finishPeerPacket(&self, code: u16, buffer: i32, capacity: u32) {
        let mut input: i32 = 0;
        let mut i: u32 = 0;
        if !(buffer != 0) {
            return;
        }
        input = buffer + 32;
        if ((code as i32) & 8192) != 0 {
            match code as i32 {
                8193 | 8196 => {}
                8194 => {
                    self.put_i32(
                        (data::inputSync + field::InputSync_playersReady)
                            + self.i32(data::session + field::NetworkSession_localSlot) * 4,
                        1,
                    );
                }
                8195 => {
                    self.put_i32(
                        (data::inputSync + field::InputSync_stagesReady)
                            + self.i32(data::session + field::NetworkSession_localSlot) * 4,
                        1,
                    );
                }
                _ => {
                    return;
                }
            }
        } else {
            match code as i32 {
                1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 => {}
                9 => {
                    i = 0;
                    'cycle3: while i < self.u32(input + field::InputBatch_count) {
                        if (self.u16(data::inputSync + field::InputSync_firstSent) as i32) < 2 {
                            self.put_u16(
                                data::inputSync + field::InputSync_firstSent,
                                self.u16(
                                    ((input + field::InputBatch_frames) + (i as i32) * 8)
                                        + field::InputFrame_number,
                                ),
                            );
                        } else {
                            self.put_u16(
                                data::inputSync + field::InputSync_firstSent,
                                (if (self.u16(data::inputSync + field::InputSync_firstSent) as i32)
                                    < (self.u16(
                                        ((input + field::InputBatch_frames) + (i as i32) * 8)
                                            + field::InputFrame_number,
                                    ) as i32)
                                {
                                    self.u16(data::inputSync + field::InputSync_firstSent) as i32
                                } else {
                                    self.u16(
                                        ((input + field::InputBatch_frames) + (i as i32) * 8)
                                            + field::InputFrame_number,
                                    ) as i32
                                }) as u16,
                            );
                        }
                        self.put_u16(
                            data::inputSync + field::InputSync_lastSent,
                            (if (self.u16(data::inputSync + field::InputSync_lastSent) as i32)
                                > (self.u16(
                                    ((input + field::InputBatch_frames) + (i as i32) * 8)
                                        + field::InputFrame_number,
                                ) as i32)
                            {
                                self.u16(data::inputSync + field::InputSync_lastSent) as i32
                            } else {
                                self.u16(
                                    ((input + field::InputBatch_frames) + (i as i32) * 8)
                                        + field::InputFrame_number,
                                ) as i32
                            }) as u16,
                        );
                        i = i.wrapping_add(1);
                    }
                }
                _ => {
                    return;
                }
            }
        }
    }
    pub(crate) fn processPeerPacket(&self, request: i32, packet: i32) {
        let mut i: u32 = 0;
        let mut slot: i32 = 0;
        let mut peer: i32 = 0;
        let mut peers: i32 = 0;
        let mut stage: i32 = 0;
        let payload: i32 = packet + 32;
        if ((self.u16(packet + field::PacketHeader_code) as i32) & 8192) != 0 {
            match self.u16(packet + field::PacketHeader_code) as i32 {
                8193 => {
                    if self.isNetworkHost() != 0 {
                        if self.getNetworkState() == 0x8000016 {
                            self.setNetworkState(0x10000025);
                        } else {
                            self.getNetworkState();
                        }
                    } else if self.getNetworkState() == 0x8000017 {
                        self.setNetworkState(0x10000025);
                    } else {
                        self.getNetworkState();
                    }
                }
                8194 => {
                    slot = self.findPeerSlot(request + field::PeerRequest_address);
                    if slot < 0 {
                        return;
                    }
                    self.put_i32(
                        (data::inputSync + field::InputSync_playersReady) + slot * 4,
                        1,
                    );
                }
                8195 => {
                    slot = self.findPeerSlot(request + field::PeerRequest_address);
                    if slot < 0 {
                        return;
                    }
                    self.put_i32(
                        (data::inputSync + field::InputSync_stagesReady) + slot * 4,
                        1,
                    );
                }
                8196 => {
                    slot = self.findPeerSlot(request + field::PeerRequest_address);
                    if slot < 0 {
                        return;
                    }
                    self.put_i32(
                        ((data::session + field::NetworkSession_peers) + slot * 24760)
                            + field::NetworkPeer_accepted,
                        1,
                    );
                }
                _ => {}
            }
        } else {
            let mut choice2 = self.u16(packet + field::PacketHeader_code) as i32;
            'cases2: loop {
                match choice2 {
                    1 => {
                        peer = self.findPeer(request + field::PeerRequest_address);
                        if peer != 0 {
                            self.memcpy(peer + field::NetworkPeer_profile, payload, 52);
                        }
                        break 'cases2;
                    }
                    2 => {
                        peers = payload;
                        i = 0;
                        'cycle3: while i < 2 {
                            self.memcpy(
                                ((data::session + field::NetworkSession_peers)
                                    + (i as i32) * 24760)
                                    + field::NetworkPeer_address,
                                (peers + (i as i32) * 84) + field::PeerInfo_address,
                                6,
                            );
                            self.memcpy(
                                ((data::session + field::NetworkSession_peers)
                                    + (i as i32) * 24760)
                                    + field::NetworkPeer_profile,
                                (peers + (i as i32) * 84) + field::PeerInfo_profile,
                                52,
                            );
                            self.memcpy(
                                ((data::session + field::NetworkSession_peers)
                                    + (i as i32) * 24760)
                                    + field::NetworkPeer_loadout,
                                (peers + (i as i32) * 84) + field::PeerInfo_loadout,
                                24,
                            );
                            self.setPeerChannels(
                                ((data::session + field::NetworkSession_peers)
                                    + (i as i32) * 24760)
                                    + field::NetworkPeer_channels,
                                (peers + (i as i32) * 84) + field::PeerInfo_address,
                                6,
                                0xffff,
                                2,
                                0xffff,
                                11,
                                10,
                            );
                            i = i.wrapping_add(1);
                        }
                        break 'cases2;
                        choice2 = 3;
                        continue 'cases2;
                    }
                    3 => {
                        stage = data::currentStage;
                        stage = stage + (self.u32(packet + field::PacketHeader_offset) as i32) * 1;
                        self.memcpy(
                            stage,
                            payload,
                            self.u32(packet + field::PacketHeader_size).wrapping_sub(32),
                        );
                        slot = self.findPeerSlot(data::lobby + field::NetworkLobby_address);
                        self.put_i32(
                            ((data::session + field::NetworkSession_peers) + slot * 24760)
                                + field::NetworkPeer_accepted,
                            1,
                        );
                        self.isNetworkHost();
                        self.sendHostCommand(8196);
                        break 'cases2;
                        choice2 = 4;
                        continue 'cases2;
                    }
                    4 | 5 => {
                        peer = self.findPeer(request + field::PeerRequest_address);
                        if peer != 0 {
                            self.put_i32(peer + field::NetworkPeer_ready, self.i32(payload));
                            if self.isNetworkHost() != 0 {
                                self.broadcastReady();
                            }
                        }
                        break 'cases2;
                    }
                    6 => {
                        self.findPeer(request + field::PeerRequest_address);
                        i = 0;
                        'cycle4: while i < 2 {
                            peer =
                                (data::session + field::NetworkSession_peers) + (i as i32) * 24760;
                            self.put_i32(
                                peer + field::NetworkPeer_ready,
                                self.i32(payload + (i as i32) * 4),
                            );
                            i = i.wrapping_add(1);
                        }
                        break 'cases2;
                    }
                    7 => {
                        peer = self.findPeer(request + field::PeerRequest_address);
                        if peer != 0 {
                            self.put_i32(
                                (peer + field::NetworkPeer_loadout) + field::PeerLoadout_character,
                                self.i32(payload),
                            );
                            if self.isNetworkHost() != 0 {
                                self.broadcastPeerInfo();
                            }
                        }
                        break 'cases2;
                    }
                    8 => {
                        peer = self.findPeer(request + field::PeerRequest_address);
                        if peer != 0 {
                            self.memcpy(
                                (peer + field::NetworkPeer_loadout) + field::PeerLoadout_items,
                                payload,
                                18,
                            );
                            if self.isNetworkHost() != 0 {
                                self.broadcastPeerInfo();
                            }
                        }
                        break 'cases2;
                    }
                    9 => {
                        self.receiveInputFrames(
                            self.findPeerSlot(request + field::PeerRequest_address),
                            payload,
                        );
                        break 'cases2;
                    }
                    _ => {}
                }
                break;
            }
        }
    }
}
