use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn dialogActive(&self, status: i32) -> i32 {
        if (status < 0) || (status == 0) {
            return 0;
        }
        1
    }
    pub(crate) fn networkBusy(&self) -> i32 {
        let mut busy: i32 = self.dialogActive(self.sceUtilityMsgDialogGetStatus());
        busy = busy | self.dialogActive(self.sceUtilityNetconfGetStatus());
        busy
    }
    pub(crate) fn configureNetwork(&self, action: i32, group: i32) -> i32 {
        self.put_i32(data::networkSetupResult, -1);
        self.put_i32(data::networkClosing, 0);
        self.memset(data::networkSetup, 0, 56);
        self.put_i32(
            (data::networkSetup + field::NetworkSetup_header) + field::DialogHeader_size,
            56,
        );
        self.put_i32(
            (data::networkSetup + field::NetworkSetup_header) + field::DialogHeader_buttonMode,
            0,
        );
        self.put_i32(
            (data::networkSetup + field::NetworkSetup_header)
                + field::DialogHeader_graphicsPriority,
            17,
        );
        self.put_i32(
            (data::networkSetup + field::NetworkSetup_header) + field::DialogHeader_accessPriority,
            19,
        );
        self.put_i32(
            (data::networkSetup + field::NetworkSetup_header) + field::DialogHeader_fontPriority,
            18,
        );
        self.put_i32(
            (data::networkSetup + field::NetworkSetup_header) + field::DialogHeader_soundPriority,
            16,
        );
        self.put_i32(data::networkSetup + field::NetworkSetup_action, action);
        if !(group != 0) {
            self.memset(data::networkGroup, 0, 8);
        } else {
            self.memcpy(data::networkGroup, group, 8);
        }
        self.put_i32(
            data::networkSetup + field::NetworkSetup_group,
            data::networkGroup,
        );
        self.sceUtilityNetconfInitStart(data::networkSetup)
    }
    pub(crate) fn updateNetworkSetup(&self) -> i32 {
        let mut result: i32 = 0;
        match self.sceUtilityNetconfGetStatus() {
            2 => {
                self.sceGuSync(3, 0);
                result = self.sceUtilityNetconfUpdate(1);
            }
            3 => {
                self.put_i32(data::networkClosing, 1);
                result = self.sceUtilityNetconfShutdownStart();
                if self.i32(
                    (data::networkSetup + field::NetworkSetup_header) + field::DialogHeader_result,
                ) < 0
                {
                    self.put_i32(
                        data::dialogError,
                        self.i32(
                            (data::networkSetup + field::NetworkSetup_header)
                                + field::DialogHeader_result,
                        ),
                    );
                }
            }
            0 => {
                if self.i32(data::networkClosing) != 0 {
                    self.put_i32(
                        data::networkSetupResult,
                        self.i32(
                            (data::networkSetup + field::NetworkSetup_header)
                                + field::DialogHeader_result,
                        ),
                    );
                    self.put_i32(data::networkClosing, 0);
                }
            }
            _ => {}
        }
        result
    }
    pub(crate) fn configureNetworkGroup(&self, group: i32) -> i32 {
        self.configureNetwork(2, group)
    }
    pub(crate) fn networkSetupStatus(&self, status: i32) -> i32 {
        let result: i32 = 0;
        if self.i32(data::networkSetupResult) != -1 {
            if self.i32(data::networkSetupResult) == 0 {
                self.put_i32(status, 1);
            } else {
                self.put_i32(status, -1);
            }
        }
        result
    }
    pub(crate) fn queueNetworkError(&self, error: i32) -> i32 {
        if !(error != 0) {
            return 0;
        }
        if !(self.i32(data::dialogError) != 0) {
            self.put_i32(data::dialogError, error);
            self.put_i32(data::pendingNetworkError, error);
        }
        self.i32(data::dialogError)
    }
    pub(crate) fn displayNetworkError(&self) -> i32 {
        let mut result: i32 = 0;
        if self.dialogActive(self.sceUtilityNetconfGetStatus()) != 0 {
            return 0;
        }
        if self.i32(data::networkSetupResult) != 0 {
            return 0;
        }
        if !(self.i32(data::dialogError) != 0) {
            return 0;
        }
        self.memset(data::errorDialog, 0, 580);
        self.put_i32(
            (data::errorDialog + field::ErrorDialog_header) + field::DialogHeader_size,
            580,
        );
        self.put_i32(
            (data::errorDialog + field::ErrorDialog_header) + field::DialogHeader_buttonMode,
            0,
        );
        self.put_i32(
            (data::errorDialog + field::ErrorDialog_header) + field::DialogHeader_graphicsPriority,
            17,
        );
        self.put_i32(
            (data::errorDialog + field::ErrorDialog_header) + field::DialogHeader_accessPriority,
            19,
        );
        self.put_i32(
            (data::errorDialog + field::ErrorDialog_header) + field::DialogHeader_fontPriority,
            18,
        );
        self.put_i32(
            (data::errorDialog + field::ErrorDialog_header) + field::DialogHeader_soundPriority,
            16,
        );
        self.put_i32(
            data::errorDialog + field::ErrorDialog_error,
            self.i32(data::dialogError),
        );
        self.put_i32(data::errorDialog + field::ErrorDialog_mode, 0);
        result = self.sceUtilityMsgDialogInitStart(data::errorDialog);
        if !(result != 0) {
            self.put_i32(data::dialogError, 0);
        }
        result
    }
    pub(crate) fn updateNetworkError(&self) -> i32 {
        let mut result: i32 = 0;
        match self.sceUtilityMsgDialogGetStatus() {
            2 => {
                self.sceGuSync(3, 0);
                result = self.sceUtilityMsgDialogUpdate(1);
            }
            3 => {
                result = self.sceUtilityMsgDialogShutdownStart();
                self.put_i32(data::pendingNetworkError, 0);
            }
            _ => {}
        }
        result
    }
    pub(crate) fn networkShutdownPending(&self) -> i32 {
        self.i32(data::pendingNetworkError)
    }
    pub(crate) fn resetNetworkDialogs(&self) {
        self.put_i32(data::dialogError, 0);
        self.put_i32(data::pendingNetworkError, 0);
        self.put_i32(data::networkSetupResult, -1);
        self.put_i32(data::networkClosing, 0);
    }
}
