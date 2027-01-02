use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn setNetworkState(&self, state: i32) {
        self.put_i32(data::lobby + field::NetworkLobby_state, state);
    }
    pub(crate) fn getNetworkState(&self) -> i32 {
        self.i32(data::lobby + field::NetworkLobby_state)
    }
    pub(crate) fn networkPhase(&self) -> i32 {
        self.i32(data::lobby + field::NetworkLobby_phase)
    }
    pub(crate) fn checkNetworkError(&self) -> i32 {
        let mut mode: i32 = 0;
        let mut error: i32 = 0;
        if self.sceUtilityNetconfGetStatus() > 0 {
            return 0;
        }
        if (self.i32(data::lobby + field::NetworkLobby_state) as u32) == 0x80000029 {
            return 0;
        }
        mode = ((self.i32(data::lobby + field::NetworkLobby_state) as u32) & 0xff000000) as i32;
        error = self.takeNetworkError();
        if !(error != 0) {
            return 0;
        }
        if (self.queueNetworkError(error) != 0)
            && !(self.i32(data::lobby + field::NetworkLobby_exitError) != 0)
        {
            self.put_i32(data::lobby + field::NetworkLobby_exitError, error);
            if mode == 0x20000000 {
                self.setNetworkInterrupt(1);
            }
            self.put_i32(data::lobby + field::NetworkLobby_state, -2147483607);
        }
        error
    }
    pub(crate) fn networkInterrupted(&self) -> i32 {
        self.i32(data::lobby + field::NetworkLobby_interrupted)
    }
    pub(crate) fn setNetworkInterrupt(&self, interrupted: i32) {
        self.put_i32(data::lobby + field::NetworkLobby_interrupted, interrupted);
    }
    pub(crate) fn networkExitMode(&self) -> i32 {
        self.i32(data::lobby + field::NetworkLobby_exitError)
    }
    pub(crate) fn takeNetworkError(&self) -> i32 {
        if (self.u32(data::networkEvents) & 1) != 0 {
            {
                let place = data::networkEvents;
                self.put_u32(place, self.u32(place) & ((!1) as u32));
            };
            return self.i32(data::networkError);
        }
        0
    }
    pub(crate) fn networkNoticeActive(&self) -> i32 {
        (self.i32((data::networkPanels + 380) + field::NetworkPanel_window) != 0) as i32
    }
    pub(crate) fn clearNetworkEvents(&self) {
        self.put_u32(data::networkEvents, 0);
        self.put_i32(data::networkError, 0);
    }
    pub(crate) fn onNetworkEvent(&self, event: i32, error: i32, arg: i32) {
        if event == 0 {
            self.put_i32(data::networkError, error);
            {
                let place = data::networkEvents;
                self.put_u32(place, self.u32(place) | 1);
            };
        } else if event == 1 {
            self.put_i32(data::networkError, 0);
            {
                let place = data::networkEvents;
                self.put_u32(place, self.u32(place) | 2);
            };
        } else if event == 2 {
            self.put_i32(data::networkError, 0);
            {
                let place = data::networkEvents;
                self.put_u32(place, self.u32(place) | 4);
            };
        } else if event == 3 {
            self.put_i32(data::networkError, 0);
            {
                let place = data::networkEvents;
                self.put_u32(place, self.u32(place) | 8);
            };
        } else if event == 4 {
            self.put_i32(data::networkError, 0);
            {
                let place = data::networkEvents;
                self.put_u32(place, self.u32(place) | 16);
            };
        }
    }
    pub(crate) fn setLobbySelection(&self, selection: i32) {
        self.put_i32(data::lobby + field::NetworkLobby_selection, selection);
    }
    pub(crate) fn setNetworkOption(&self, option: i32) {
        self.put_i32(data::networkOption, option);
    }
    pub(crate) fn getNetworkOption(&self) -> i32 {
        self.i32(data::networkOption)
    }
    pub(crate) fn lobbyStarting(&self) -> i32 {
        (self.i32(data::lobby + field::NetworkLobby_step) < 5) as i32
    }
    pub(crate) fn updateNetworkDialogs(&self) {
        if !(self.saveDialogActive() != 0) {
            self.displayNetworkError();
            self.updateNetworkError();
            self.updateNetworkSetup();
        }
    }
}
