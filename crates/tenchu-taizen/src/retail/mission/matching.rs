use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn onMatchingEvent(&self, id: i32, event: i32, address: i32, size: i32, data: i32) {
        self.sceKernelWaitSema(self.i32(data::lobby + field::NetworkLobby_semaphore), 1, 0);
        if self.isNetworkHost() != 0 {
            self.onHostMatching(id, event, address, size, data);
        } else {
            self.onGuestMatching(id, event, address, size, data);
        }
        self.sceKernelSignalSema(self.i32(data::lobby + field::NetworkLobby_semaphore), 1);
    }
    pub(crate) fn startMatching(&self, mode: i32) -> i32 {
        let locals = self.locals(32);
        let text = locals.at(0);
        let mut result: i32 = 0;
        self.memset(data::session, 0, 0xc1ec);
        self.memset(data::lobbyPeers, 0, 0x182e0);
        self.memset(data::listings, 0, 416);
        self.put_i32(data::lobby + field::NetworkLobby_locked, 0);
        result = self.sceKernelCreateSema(0x36e844, 0, 1, 1, 0);
        if result < 0 {
            self.stopMatching();
            return result;
        }
        self.put_i32(data::lobby + field::NetworkLobby_semaphore, result);
        result = self.sceNetAdhocMatchingInit(0x20000);
        if result < 0 {
            self.stopMatching();
            return result;
        }
        self.sceNetGetLocalEtherAddr(data::lobby + field::NetworkLobby_address);
        self.memset(text, 0, 18);
        self.sceNetEtherNtostr(data::lobby + field::NetworkLobby_address, text);
        self.memcpy(
            (data::lobby + field::NetworkLobby_profile) + field::PeerProfile_name,
            data::profileData + field::SaveProfile_name,
            24,
        );
        self.put_u16(
            (data::lobby + field::NetworkLobby_profile) + field::PeerProfile_nameLength,
            self.u16(data::profileData + field::SaveProfile_nameLength),
        );
        self.memcpy(
            (data::lobby + field::NetworkLobby_profile) + field::PeerProfile_options,
            data::profileData + field::SaveProfile_options,
            8,
        );
        if mode == 2 {
            result = self.sceNetAdhocMatchingCreate(
                mode,
                2,
                1,
                8192,
                0x4c4b40,
                0x4c4b40,
                3,
                0x7a120,
                data::onMatchingEvent,
            );
        } else {
            self.put_i8((data::session + field::NetworkSession_product) + 0, 85);
            self.put_i8((data::session + field::NetworkSession_product) + 1, 76);
            self.put_i8((data::session + field::NetworkSession_product) + 2, 74);
            self.put_i8((data::session + field::NetworkSession_product) + 3, 83);
            self.put_i8((data::session + field::NetworkSession_product) + 4, 48);
            self.put_i8((data::session + field::NetworkSession_product) + 5, 48);
            self.put_i8((data::session + field::NetworkSession_product) + 6, 49);
            self.put_i8((data::session + field::NetworkSession_product) + 7, 56);
            self.memcpy(
                (data::lobby + field::NetworkLobby_profile) + field::PeerProfile_product,
                data::session + field::NetworkSession_product,
                8,
            );
            result = self.sceNetAdhocMatchingCreate(
                mode,
                2,
                1,
                8192,
                0x4c4b40,
                0x4c4b40,
                3,
                0x7a120,
                data::onMatchingEvent,
            );
        }
        if result < 0 {
            self.stopMatching();
            return result;
        }
        self.put_i32(data::lobby + field::NetworkLobby_matching, result);
        if mode != 2 {
            result = self.sceNetAdhocMatchingStart(
                self.i32(data::lobby + field::NetworkLobby_matching),
                16,
                8192,
                16,
                8192,
                104,
                data::session + field::NetworkSession_listing,
            );
        } else {
            result = self.sceNetAdhocMatchingStart(
                self.i32(data::lobby + field::NetworkLobby_matching),
                16,
                8192,
                16,
                8192,
                0,
                0,
            )
        }
        if result < 0 {
            self.stopMatching();
            return result;
        }
        0
    }
    pub(crate) fn publishSession(&self, difficulty: i32, mode: i32) {
        self.isNetworkHost();
        self.put_u16(
            (data::session + field::NetworkSession_listing) + field::SessionListing_titleLength,
            self.u16(data::currentStage + field::MissionStage_titleLength),
        );
        self.memcpy(
            (data::session + field::NetworkSession_listing) + field::SessionListing_title,
            data::currentStage + field::MissionStage_title,
            24,
        );
        self.put_i8(
            (data::session + field::NetworkSession_listing) + field::SessionListing_gameMode,
            self.i8(data::currentStage + field::MissionStage_gameMode),
        );
        self.put_i8(
            (data::session + field::NetworkSession_listing) + field::SessionListing_mapMode,
            self.i8(data::currentStage + field::MissionStage_mapMode),
        );
        self.put_i8(
            (data::session + field::NetworkSession_listing) + field::SessionListing_missionType,
            self.i8(data::currentStage + field::MissionStage_missionType),
        );
        self.put_i8(
            (data::session + field::NetworkSession_listing) + field::SessionListing_avoidDetection,
            self.i8(data::currentStage + field::MissionStage_avoidDetection),
        );
        self.put_i32(
            (data::session + field::NetworkSession_listing) + field::SessionListing_timeLimit,
            self.i32(data::currentStage + field::MissionStage_timeLimit),
        );
        self.put_i32(
            (data::session + field::NetworkSession_listing) + field::SessionListing_score,
            0,
        );
        if (self.i8(data::currentStage + field::MissionStage_gameMode) as i32) == 1 {
            if !(!((self.i32(data::profileData + field::SaveProfile_versusLosses)
                + self.i32(data::profileData + field::SaveProfile_versusWins))
                != 0))
            {
                self.put_i32(
                    (data::session + field::NetworkSession_listing) + field::SessionListing_score,
                    (self.i32(data::profileData + field::SaveProfile_versusWins) * 1000)
                        / (self.i32(data::profileData + field::SaveProfile_versusLosses)
                            + self.i32(data::profileData + field::SaveProfile_versusWins)),
                );
            } else {
                self.put_i32(
                    (data::session + field::NetworkSession_listing) + field::SessionListing_score,
                    0,
                );
            }
        } else if !(!(self.i32(data::profileData + field::SaveProfile_coopAttempts) != 0)) {
            self.put_i32(
                (data::session + field::NetworkSession_listing) + field::SessionListing_score,
                (self.i32(data::profileData + field::SaveProfile_coopClears) * 1000)
                    / self.i32(data::profileData + field::SaveProfile_coopAttempts),
            );
        } else {
            self.put_i32(
                (data::session + field::NetworkSession_listing) + field::SessionListing_score,
                0,
            );
        }
        self.put_i8(
            (data::session + field::NetworkSession_listing) + field::SessionListing_difficulty,
            difficulty as i8,
        );
        self.put_i8(
            (data::session + field::NetworkSession_listing) + field::SessionListing_mode,
            mode as i8,
        );
        self.advertiseSession(1);
    }
}
