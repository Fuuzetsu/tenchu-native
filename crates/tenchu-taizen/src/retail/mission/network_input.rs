use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn readNetworkInput(&self, slot: i32, input: i32) {
        let mut i: i32 = 0;
        let mut frame: i32 = 0;
        let mut latest: i32 = 0;
        let buffer: i32 = data::inputFrames + slot * 1024;
        if !(input != 0) {
            return;
        }
        if !(self.u16(data::inputSync + field::InputSync_stageSync) != 0) {
            self.put_u16(input + field::InputPacket_buttons, 0);
            self.put_u8(input + field::InputPacket_x, 128);
            self.put_u8(input + field::InputPacket_y, 128);
            return;
        }
        frame = buffer;
        i = 0;
        'cycle1: while i < 128 {
            if (self.u16(frame + field::InputFrame_number) as i32)
                == (self.u16((data::inputSync + field::InputSync_nextInputFrame) + slot * 2) as i32)
            {
                break 'cycle1;
            }
            {
                i = i.wrapping_add(1);
                {
                    let prior_value = frame;
                    frame = prior_value.wrapping_add(8);
                }
            };
        }
        if i != 128 {
            self.memcpy(input, frame, 4);
            if (self.u16((data::inputSync + field::InputSync_nextInputFrame) + slot * 2) as i32)
                == (self.u16((data::inputSync + field::InputSync_firstInputFrame) + slot * 2)
                    as i32)
            {
                self.clearInputHistory();
            }
            {
                let place = (data::inputSync + field::InputSync_nextInputFrame) + slot * 2;
                self.put_u16(place, self.u16(place).wrapping_add(1));
            };
            self.put_u16(
                (data::inputSync + field::InputSync_lastReadIndex) + slot * 2,
                i as u16,
            );
            return;
        } else {
            frame = buffer;
            latest = -1;
            i = 0;
            'cycle2: while i < 128 {
                if latest < (self.u16(frame + field::InputFrame_number) as i32) {
                    latest = self.u16(frame + field::InputFrame_number) as i32;
                }
                {
                    i = i.wrapping_add(1);
                    {
                        let prior_value = frame;
                        frame = prior_value.wrapping_add(8);
                    }
                };
            }
            self.put_u16(input + field::InputPacket_buttons, 0);
            self.put_u8(input + field::InputPacket_x, 128);
            self.put_u8(input + field::InputPacket_y, 128);
        }
    }
    pub(crate) fn queueInputFrame(&self, slot: i32, frame: i32) -> i32 {
        let mut i: i32 = 0;
        let buffer: i32 = data::inputFrames + slot * 1024;
        if ((self.u16((data::inputSync + field::InputSync_receivedCount) + slot * 2) as i32)
            - (self.u16((data::inputSync + field::InputSync_nextInputFrame) + slot * 2) as i32))
            > (128 - 1)
        {
            return 0;
        }
        i = 0;
        'cycle1: while i < 128 {
            if (self.u16(frame + field::InputFrame_number) as i32)
                == (self.u16((buffer + i * 8) + field::InputFrame_number) as i32)
            {
                return 0;
            }
            i = i.wrapping_add(1);
        }
        self.memcpy(
            buffer
                + (self.u16((data::inputSync + field::InputSync_writeIndex) + slot * 2) as i32) * 8,
            frame,
            8,
        );
        self.put_u16(
            (data::inputSync + field::InputSync_writeIndex) + slot * 2,
            (((self.u16((data::inputSync + field::InputSync_writeIndex) + slot * 2) as i32) + 1)
                % 128) as u16,
        );
        {
            let place = (data::inputSync + field::InputSync_receivedCount) + slot * 2;
            self.put_u16(place, self.u16(place).wrapping_add(1));
        };
        if (self.u16((data::inputSync + field::InputSync_minimumFrame) + slot * 2) as i32) < 2 {
            self.put_u16(
                (data::inputSync + field::InputSync_minimumFrame) + slot * 2,
                self.u16(frame + field::InputFrame_number),
            );
        } else {
            self.put_u16(
                (data::inputSync + field::InputSync_minimumFrame) + slot * 2,
                (if (self.u16((data::inputSync + field::InputSync_minimumFrame) + slot * 2) as i32)
                    < (self.u16(frame + field::InputFrame_number) as i32)
                {
                    self.u16((data::inputSync + field::InputSync_minimumFrame) + slot * 2) as i32
                } else {
                    self.u16(frame + field::InputFrame_number) as i32
                }) as u16,
            );
        }
        self.put_u16(
            (data::inputSync + field::InputSync_maximumFrame) + slot * 2,
            (if (self.u16((data::inputSync + field::InputSync_maximumFrame) + slot * 2) as i32)
                > (self.u16(frame + field::InputFrame_number) as i32)
            {
                self.u16((data::inputSync + field::InputSync_maximumFrame) + slot * 2) as i32
            } else {
                self.u16(frame + field::InputFrame_number) as i32
            }) as u16,
        );
        1
    }
    pub(crate) fn receiveInputFrames(&self, slot: i32, batch: i32) -> i32 {
        let mut frame: i32 = 0;
        let mut i: u32 = 0;
        'cycle1: while i < self.u32(batch + field::InputBatch_count) {
            frame = (batch + field::InputBatch_frames) + (i as i32) * 8;
            if (self.u16(frame + field::InputFrame_number) as i32) >= 2 {
                if self.queueInputFrame(slot, frame) != 0 {
                    self.put_u16(
                        (data::inputSync + field::InputSync_lastRemoteFrame) + slot * 2,
                        (if (self
                            .u16((data::inputSync + field::InputSync_lastRemoteFrame) + slot * 2)
                            as i32)
                            > (self.u16(frame + field::InputFrame_number) as i32)
                        {
                            self.u16(
                                (data::inputSync + field::InputSync_lastRemoteFrame) + slot * 2,
                            ) as i32
                        } else {
                            self.u16(frame + field::InputFrame_number) as i32
                        }) as u16,
                    );
                }
            }
            i = i.wrapping_add(1);
        }
        1
    }
    pub(crate) fn oldestInputBatch(&self) -> i32 {
        let mut oldest: i32 = -1;
        let mut number: u16 = 0xffff;
        let mut i: i32 = 0;
        'cycle1: while i < 4 {
            if (self.i32((data::outgoingBatches + i * 48) + field::OutgoingBatch_pending) != 0)
                && ((self.u16(
                    ((((data::outgoingBatches + i * 48) + field::OutgoingBatch_data)
                        + field::InputBatch_frames)
                        + 0)
                        + field::InputFrame_number,
                ) as i32)
                    < (number as i32))
            {
                oldest = i;
                number = self.u16(
                    ((((data::outgoingBatches + i * 48) + field::OutgoingBatch_data)
                        + field::InputBatch_frames)
                        + 0)
                        + field::InputFrame_number,
                );
            }
            i = i.wrapping_add(1);
        }
        if oldest < 0 {
            return 0;
        }
        data::outgoingBatches + oldest * 48
    }
    pub(crate) fn advanceNetworkInput(&self) -> i32 {
        let mut slot: u32 = 0;
        let result: i32 = 0;
        match self.i32(data::inputSync + field::InputSync_step) {
            0 => {
                slot = 0;
                'cycle2: while slot < self.u32(data::playerCount) {
                    if self
                        .i32((data::inputSync + field::InputSync_playersReady) + (slot as i32) * 4)
                        != 1
                    {
                        break 'cycle2;
                    }
                    slot = slot.wrapping_add(1);
                }
                if slot == self.u32(data::playerCount) {
                    self.put_u16(data::inputSync + field::InputSync_playerSync, 1);
                    self.seedRandom(self.u32(
                        (data::session + field::NetworkSession_listing)
                            + field::SessionListing_seed,
                    ));
                    self.put_i32(
                        data::inputSync + field::InputSync_step,
                        self.i32(data::inputSync + field::InputSync_step)
                            .wrapping_add(1),
                    );
                }
            }
            1 => {
                slot = 0;
                'cycle3: while slot < self.u32(data::playerCount) {
                    if self
                        .i32((data::inputSync + field::InputSync_stagesReady) + (slot as i32) * 4)
                        != 1
                    {
                        break 'cycle3;
                    }
                    slot = slot.wrapping_add(1);
                }
                if slot == self.u32(data::playerCount) {
                    self.put_i32(
                        data::inputSync + field::InputSync_step,
                        self.i32(data::inputSync + field::InputSync_step)
                            .wrapping_add(1),
                    );
                    self.put_u32(data::gameFrame, 0);
                }
            }
            2 => {
                self.sendInputFrames();
                if ((self.u16(
                    (data::inputSync + field::InputSync_minimumFrame)
                        + self.i32(data::session + field::NetworkSession_localSlot) * 2,
                ) as i32)
                    >= 2)
                    && ((self.u16(
                        (data::inputSync + field::InputSync_maximumFrame)
                            + self.i32(data::session + field::NetworkSession_localSlot) * 2,
                    ) as i32)
                        >= 4)
                {
                    self.put_u16(data::inputSync + field::InputSync_stageSync, 1);
                    self.put_i32(
                        data::inputSync + field::InputSync_step,
                        self.i32(data::inputSync + field::InputSync_step)
                            .wrapping_add(1),
                    );
                    slot = 0;
                    'cycle4: while slot < self.u32(data::playerCount) {
                        self.put_u16(
                            (data::inputSync + field::InputSync_firstInputFrame)
                                + (slot as i32) * 2,
                            self.put_u16(
                                (data::inputSync + field::InputSync_nextInputFrame)
                                    + (slot as i32) * 2,
                                2,
                            ),
                        );
                        slot = slot.wrapping_add(1);
                    }
                }
            }
            3 => {
                self.sendInputFrames();
            }
            _ => {}
        }
        result
    }
    pub(crate) fn networkInputReady(&self) -> i32 {
        let mut frame: i32 = 0;
        let mut i: i32 = 0;
        let mut slot: u32 = 0;
        if !(self.u16(data::inputSync + field::InputSync_stageSync) != 0) {
            return 1;
        }
        slot = 0;
        'cycle1: while slot < self.u32(data::playerCount) {
            frame = data::inputFrames + (slot as i32) * 1024;
            i = 0;
            'cycle2: while i < 128 {
                if (self.u16(frame + field::InputFrame_number) as i32)
                    == (self.u16(
                        (data::inputSync + field::InputSync_nextInputFrame) + (slot as i32) * 2,
                    ) as i32)
                {
                    break 'cycle2;
                }
                {
                    i = i.wrapping_add(1);
                    {
                        let prior_value = frame;
                        frame = prior_value.wrapping_add(8);
                    }
                };
            }
            if i == 128 {
                return 0;
            }
            slot = slot.wrapping_add(1);
        }
        1
    }
    pub(crate) fn stageSynchronized(&self) -> i32 {
        self.u16(data::inputSync + field::InputSync_stageSync) as i32
    }
    pub(crate) fn playersSynchronized(&self) -> i32 {
        self.u16(data::inputSync + field::InputSync_playerSync) as i32
    }
    pub(crate) fn setupNetworkPlayers(&self) {
        let mut i: i32 = 0;
        self.setNetworkInterrupt(0);
        self.put_i32(
            data::session + field::NetworkSession_playerCount,
            self.countNetworkPlayers(2),
        );
        self.put_i32(data::session + field::NetworkSession_localSlot, -1);
        i = 0;
        'cycle1: while i < self.i32(data::session + field::NetworkSession_playerCount) {
            if !(self.memcmp(
                ((data::session + field::NetworkSession_peers) + i * 24760)
                    + field::NetworkPeer_address,
                data::lobby + field::NetworkLobby_address,
                6,
            ) != 0)
            {
                self.put_i32(data::session + field::NetworkSession_localSlot, i);
            }
            i = i.wrapping_add(1);
        }
        self.put_i16(
            data::difficulty,
            self.i8(
                (data::session + field::NetworkSession_listing) + field::SessionListing_difficulty
            ) as i16,
        );
        self.put_i8(
            data::profileData + field::SaveProfile_mode,
            self.i8((data::session + field::NetworkSession_listing) + field::SessionListing_mode),
        );
        self.setLocalPlayerSlot(self.i32(data::session + field::NetworkSession_localSlot));
        self.setPlayerCount(self.i32(data::session + field::NetworkSession_playerCount) as u32);
        i = 0;
        'cycle2: while (i as u32) < self.u32(data::playerCount) {
            self.setPlayerCharacter(
                i,
                self.i32(
                    (((data::session + field::NetworkSession_peers) + i * 24760)
                        + field::NetworkPeer_loadout)
                        + field::PeerLoadout_character,
                ),
            );
            self.setSelectedItems(
                i,
                (((data::session + field::NetworkSession_peers) + i * 24760)
                    + field::NetworkPeer_loadout)
                    + field::PeerLoadout_items,
            );
            self.setPlayerOptions(
                i,
                (((data::session + field::NetworkSession_peers) + i * 24760)
                    + field::NetworkPeer_profile)
                    + field::PeerProfile_options,
            );
            if self.i32(data::session + field::NetworkSession_localSlot) == i {
                self.initPlayerInput(i, i + 5);
            } else {
                self.initPlayerInput(i, i + 9);
            }
            i = i.wrapping_add(1);
        }
        self.memset(data::frameHistory, 0, 2056);
        self.memset(data::inputSync, 0, 88);
        self.memset(data::outgoingBatches, 0, 192);
        self.memset(data::inputFrames, 0, 2048);
        self.put_i32(data::lobby + field::NetworkLobby_inputWait, 0);
        self.put_i32(data::lobby + field::NetworkLobby_interrupted, 0);
    }
    pub(crate) fn setSelectedItems(&self, slot: i32, items: i32) {
        self.memcpy(data::selectedItems + slot * 18, items, 18);
    }
    pub(crate) fn broadcastCommand(&self, command: u16) {
        let locals = self.locals(16);
        let mut peer: i32 = 0;
        let mut i: i32 = 0;
        let recipient = locals.at(0);
        i = 0;
        'cycle1: while i < 2 {
            peer = (data::session + field::NetworkSession_peers) + i * 24760;
            if (self.isRemotePeer(peer) != 0)
                && (self.i32(
                    ((peer + field::NetworkPeer_channels) + field::PeerChannels_command)
                        + field::PeerChannel_socket,
                ) >= 0)
            {
                self.put_i32(recipient + field::Local_peer, peer);
                self.sendSessionCommand(
                    command,
                    self.i32(
                        ((self.i32(recipient + field::Local_peer) + field::NetworkPeer_channels)
                            + field::PeerChannels_command)
                            + field::PeerChannel_socket,
                    ),
                    ((self.i32(recipient + field::Local_peer) + field::NetworkPeer_channels)
                        + field::PeerChannels_command)
                        + field::PeerChannel_address,
                    self.u16(
                        ((self.i32(recipient + field::Local_peer) + field::NetworkPeer_channels)
                            + field::PeerChannels_command)
                            + field::PeerChannel_port,
                    ),
                    ((self.i32(recipient + field::Local_peer) + field::NetworkPeer_channels)
                        + field::PeerChannels_command)
                        + field::PeerChannel_buffer,
                    0,
                    ((self.i32(recipient + field::Local_peer) + field::NetworkPeer_channels)
                        + field::PeerChannels_command)
                        + field::PeerChannel_buffer,
                    8192,
                    self.i32(recipient + field::Local_peer) + field::NetworkPeer_commandStatus,
                    data::handlePeerReply,
                );
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn sendHostCommand(&self, command: u16) {
        let peer: i32 = (data::session + field::NetworkSession_peers) + 0;
        if (self.isRemotePeer(peer) != 0)
            && (self.i32(
                ((peer + field::NetworkPeer_channels) + field::PeerChannels_command)
                    + field::PeerChannel_socket,
            ) >= 0)
        {
            self.sendSessionCommand(
                command,
                self.i32(
                    ((peer + field::NetworkPeer_channels) + field::PeerChannels_command)
                        + field::PeerChannel_socket,
                ),
                ((peer + field::NetworkPeer_channels) + field::PeerChannels_command)
                    + field::PeerChannel_address,
                self.u16(
                    ((peer + field::NetworkPeer_channels) + field::PeerChannels_command)
                        + field::PeerChannel_port,
                ),
                ((peer + field::NetworkPeer_channels) + field::PeerChannels_command)
                    + field::PeerChannel_buffer,
                0,
                ((peer + field::NetworkPeer_channels) + field::PeerChannels_command)
                    + field::PeerChannel_buffer,
                8192,
                peer + field::NetworkPeer_commandStatus,
                data::handlePeerReply,
            );
        }
    }
    pub(crate) fn requestPeerInfo(&self, peer: i32) -> i32 {
        self.sendSessionCommand(
            1,
            self.i32(
                ((peer + field::NetworkPeer_channels) + field::PeerChannels_command)
                    + field::PeerChannel_socket,
            ),
            ((peer + field::NetworkPeer_channels) + field::PeerChannels_command)
                + field::PeerChannel_address,
            self.u16(
                ((peer + field::NetworkPeer_channels) + field::PeerChannels_command)
                    + field::PeerChannel_port,
            ),
            ((peer + field::NetworkPeer_channels) + field::PeerChannels_command)
                + field::PeerChannel_buffer,
            0,
            ((peer + field::NetworkPeer_channels) + field::PeerChannels_command)
                + field::PeerChannel_buffer,
            8192,
            peer + field::NetworkPeer_commandStatus,
            data::handlePeerReply,
        )
    }
    pub(crate) fn broadcastPeerInfo(&self) -> i32 {
        if self.isNetworkHost() == 0 {
            return 0;
        }
        self.broadcastCommand(2);
        1
    }
    pub(crate) fn setNetworkReady(&self, ready: i32) -> i32 {
        if self.isNetworkHost() != 0 {
            self.put_i32(
                ((data::session + field::NetworkSession_peers) + 0) + field::NetworkPeer_ready,
                ready,
            );
            self.broadcastReady();
            return 1;
        }
        self.sendSessionCommand(
            (if ready == 0 { 4 } else { 5 }) as u16,
            self.i32(
                ((((data::session + field::NetworkSession_peers) + 0)
                    + field::NetworkPeer_channels)
                    + field::PeerChannels_command)
                    + field::PeerChannel_socket,
            ),
            ((((data::session + field::NetworkSession_peers) + 0) + field::NetworkPeer_channels)
                + field::PeerChannels_command)
                + field::PeerChannel_address,
            self.u16(
                ((((data::session + field::NetworkSession_peers) + 0)
                    + field::NetworkPeer_channels)
                    + field::PeerChannels_command)
                    + field::PeerChannel_port,
            ),
            ((((data::session + field::NetworkSession_peers) + 0) + field::NetworkPeer_channels)
                + field::PeerChannels_command)
                + field::PeerChannel_buffer,
            0,
            ((((data::session + field::NetworkSession_peers) + 0) + field::NetworkPeer_channels)
                + field::PeerChannels_command)
                + field::PeerChannel_buffer,
            8192,
            ((data::session + field::NetworkSession_peers) + 0) + field::NetworkPeer_commandStatus,
            data::handlePeerReply,
        )
    }
    pub(crate) fn broadcastReady(&self) -> i32 {
        let mut peer: i32 = 0;
        let mut result: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < 2 {
            peer = (data::session + field::NetworkSession_peers) + i * 24760;
            if (self.isRemotePeer(peer) != 0)
                && (self.i32(
                    ((peer + field::NetworkPeer_channels) + field::PeerChannels_command)
                        + field::PeerChannel_socket,
                ) >= 0)
            {
                result = self.sendSessionCommand(
                    6,
                    self.i32(
                        ((peer + field::NetworkPeer_channels) + field::PeerChannels_command)
                            + field::PeerChannel_socket,
                    ),
                    ((peer + field::NetworkPeer_channels) + field::PeerChannels_command)
                        + field::PeerChannel_address,
                    self.u16(
                        ((peer + field::NetworkPeer_channels) + field::PeerChannels_command)
                            + field::PeerChannel_port,
                    ),
                    ((peer + field::NetworkPeer_channels) + field::PeerChannels_command)
                        + field::PeerChannel_buffer,
                    0,
                    ((peer + field::NetworkPeer_channels) + field::PeerChannels_command)
                        + field::PeerChannel_buffer,
                    8192,
                    peer + field::NetworkPeer_commandStatus,
                    data::handlePeerReply,
                );
            }
            i = i.wrapping_add(1);
        }
        result
    }
    pub(crate) fn syncNetworkPlayers(&self) {
        if self.isNetworkHost() != 0 {
            self.broadcastCommand(8194);
        } else {
            self.sendHostCommand(8194);
        }
        self.put_u16(data::inputSync + field::InputSync_playersSent, 1);
    }
    pub(crate) fn syncNetworkStage(&self) {
        if self.isNetworkHost() != 0 {
            self.broadcastCommand(8195);
        } else {
            self.sendHostCommand(8195);
        }
    }
    pub(crate) fn recordLocalFrame(&self, number: u16, frame: i32) {
        self.memcpy(frame, data::localInput, 4);
        self.put_u16(frame + field::InputFrame_number, number);
        self.put_u16(
            data::inputSync + field::InputSync_localCount,
            self.u16(data::inputSync + field::InputSync_localCount)
                .wrapping_add(1),
        );
        self.queueInputFrame(
            self.i32(data::session + field::NetworkSession_localSlot),
            frame,
        );
    }
    pub(crate) fn freeInputBatch(&self) -> i32 {
        let mut i: i32 = 0;
        'cycle1: while i < 4 {
            if !(self.i32((data::outgoingBatches + i * 48) + field::OutgoingBatch_pending) != 0) {
                return data::outgoingBatches + i * 48;
            }
            i = i.wrapping_add(1);
        }
        0
    }
    pub(crate) fn sendInputFrames(&self) {
        let mut i: i32 = 0;
        let mut result: i32 = 0;
        let mut j: i32 = 0;
        let mut batch: i32 = 0;
        let mut peer: i32 = 0;
        let mut index: i32 = 0;
        let mut count: i32 = 0;
        if self.i32(data::lobby + field::NetworkLobby_interrupted) != 0 {
            return;
        }
        self.put_u16(
            data::inputSync + field::InputSync_localFrame,
            ((self.u16(data::inputSync + field::InputSync_localCount) as i32) + 2) as u16,
        );
        index = (self.u16(data::inputSync + field::InputSync_localCount) as i32) % 128;
        self.recordLocalFrame(
            self.u16(data::inputSync + field::InputSync_localFrame),
            ((data::frameHistory
                + self.i32(data::session + field::NetworkSession_localSlot) * 1028)
                + field::FrameHistory_frames)
                + index * 8,
        );
        batch = self.freeInputBatch();
        if !(batch != 0) {
            return;
        }
        count = if (self.u16(data::inputSync + field::InputSync_localCount) as i32) > 5 {
            5
        } else {
            self.u16(data::inputSync + field::InputSync_localCount) as i32
        };
        i = 0;
        'cycle1: while i < count {
            j = 0;
            'cycle2: while j < 128 {
                if (self.u16(
                    (((data::frameHistory
                        + self.i32(data::session + field::NetworkSession_localSlot) * 1028)
                        + field::FrameHistory_frames)
                        + j * 8)
                        + field::InputFrame_number,
                ) as i32)
                    == (((self.u16(data::inputSync + field::InputSync_localCount) as i32) + 1) - i)
                {
                    self.memcpy(
                        ((batch + field::OutgoingBatch_data) + field::InputBatch_frames) + i * 8,
                        ((data::frameHistory
                            + self.i32(data::session + field::NetworkSession_localSlot) * 1028)
                            + field::FrameHistory_frames)
                            + j * 8,
                        8,
                    );
                    break 'cycle2;
                }
                j = j.wrapping_add(1);
            }
            if j == 128 {
                return;
            }
            i = i.wrapping_add(1);
        }
        self.put_i32(batch + field::OutgoingBatch_pending, 1);
        self.put_u32(
            (batch + field::OutgoingBatch_data) + field::InputBatch_count,
            count as u32,
        );
        j = 0;
        'cycle3: while j < 2 {
            peer = (data::session + field::NetworkSession_peers) + j * 24760;
            if (self.isRemotePeer(peer) != 0)
                && (self.i32(
                    ((peer + field::NetworkPeer_channels) + field::PeerChannels_input)
                        + field::PeerChannel_socket,
                ) >= 0)
            {
                result = self.sendSessionInput(
                    9,
                    self.i32(
                        ((peer + field::NetworkPeer_channels) + field::PeerChannels_input)
                            + field::PeerChannel_socket,
                    ),
                    ((peer + field::NetworkPeer_channels) + field::PeerChannels_input)
                        + field::PeerChannel_address,
                    self.u16(
                        ((peer + field::NetworkPeer_channels) + field::PeerChannels_input)
                            + field::PeerChannel_port,
                    ),
                    (((peer + field::NetworkPeer_channels) + field::PeerChannels_input)
                        + field::PeerChannel_packets)
                        + ((self.u32(data::inputBufferIndex) & 31) as i32) * 256,
                    0,
                    (((peer + field::NetworkPeer_channels) + field::PeerChannels_input)
                        + field::PeerChannel_packets)
                        + ((self.u32(data::inputBufferIndex) & 31) as i32) * 256,
                    256,
                    peer + field::NetworkPeer_inputStatus,
                    data::handlePeerReply,
                );
                self.put_u32(
                    data::inputBufferIndex,
                    self.u32(data::inputBufferIndex).wrapping_add(1),
                );
            }
            j = j.wrapping_add(1);
        }
        if result > 0 {
            {
                let place = data::inputSync + field::InputSync_sentCount;
                self.put_u16(
                    place,
                    ((self.u16(place) as i32) + ((count as u16) as i32)) as u16,
                );
            };
        }
    }
    pub(crate) fn publishNetworkItems(&self) -> i32 {
        self.memcpy(
            data::lobby + field::NetworkLobby_items,
            data::selectedItems,
            18,
        );
        self.memcpy(
            (((data::session + field::NetworkSession_peers) + 0) + field::NetworkPeer_loadout)
                + field::PeerLoadout_items,
            data::selectedItems,
            18,
        );
        if self.isNetworkHost() != 0 {
            return self.broadcastPeerInfo();
        }
        self.sendSessionCommand(
            8,
            self.i32(
                ((((data::session + field::NetworkSession_peers) + 0)
                    + field::NetworkPeer_channels)
                    + field::PeerChannels_command)
                    + field::PeerChannel_socket,
            ),
            ((((data::session + field::NetworkSession_peers) + 0) + field::NetworkPeer_channels)
                + field::PeerChannels_command)
                + field::PeerChannel_address,
            self.u16(
                ((((data::session + field::NetworkSession_peers) + 0)
                    + field::NetworkPeer_channels)
                    + field::PeerChannels_command)
                    + field::PeerChannel_port,
            ),
            ((((data::session + field::NetworkSession_peers) + 0) + field::NetworkPeer_channels)
                + field::PeerChannels_command)
                + field::PeerChannel_buffer,
            0,
            ((((data::session + field::NetworkSession_peers) + 0) + field::NetworkPeer_channels)
                + field::PeerChannels_command)
                + field::PeerChannel_buffer,
            8192,
            ((data::session + field::NetworkSession_peers) + 0) + field::NetworkPeer_commandStatus,
            data::handlePeerReply,
        )
    }
    pub(crate) fn publishNetworkCharacter(&self) -> i32 {
        self.put_i32(
            data::lobby + field::NetworkLobby_character,
            self.i32(data::playerCharacters),
        );
        self.put_i32(
            (((data::session + field::NetworkSession_peers) + 0) + field::NetworkPeer_loadout)
                + field::PeerLoadout_character,
            self.i32(data::playerCharacters),
        );
        if self.isNetworkHost() != 0 {
            return self.broadcastPeerInfo();
        }
        self.sendSessionCommand(
            7,
            self.i32(
                ((((data::session + field::NetworkSession_peers) + 0)
                    + field::NetworkPeer_channels)
                    + field::PeerChannels_command)
                    + field::PeerChannel_socket,
            ),
            ((((data::session + field::NetworkSession_peers) + 0) + field::NetworkPeer_channels)
                + field::PeerChannels_command)
                + field::PeerChannel_address,
            self.u16(
                ((((data::session + field::NetworkSession_peers) + 0)
                    + field::NetworkPeer_channels)
                    + field::PeerChannels_command)
                    + field::PeerChannel_port,
            ),
            ((((data::session + field::NetworkSession_peers) + 0) + field::NetworkPeer_channels)
                + field::PeerChannels_command)
                + field::PeerChannel_buffer,
            0,
            ((((data::session + field::NetworkSession_peers) + 0) + field::NetworkPeer_channels)
                + field::PeerChannels_command)
                + field::PeerChannel_buffer,
            8192,
            ((data::session + field::NetworkSession_peers) + 0) + field::NetworkPeer_commandStatus,
            data::handlePeerReply,
        )
    }
}
