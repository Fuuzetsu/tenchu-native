use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn drawLayoutIcon(&self, window: i32, code: i32) {
        let mut index: i32 = 0;
        if code != -1 {
            index = code & 0xffffff;
            self.drawLobbyIcon(
                window,
                code,
                self.i32((data::lobbySprites + index * 48) + field::Sprite_x) as i16,
                self.i32((data::lobbySprites + index * 48) + field::Sprite_y) as i16,
            );
        }
    }
    pub(crate) fn openNetworkPanel(&self, index: i32, disabled: i32, data: i32, size: i32) -> i32 {
        let panel: i32 = data::networkPanels + index * 20;
        let style: i32 = data::networkPanelStyles + index * 36;
        self.put_i32(
            panel + field::NetworkPanel_window,
            self.createWindow(
                panel + field::NetworkPanel_result,
                self.u16(style + field::NetworkPanelStyle_priority) as i32,
                index as u32,
                self.u32(style + field::NetworkPanelStyle_flags),
                0.0f32,
                0.0f32,
                0.0f32,
                0.0f32,
                self.i32(style + field::NetworkPanelStyle_confirmSound),
                self.i32(style + field::NetworkPanelStyle_cancelSound),
                self.i32(style + field::NetworkPanelStyle_moveSound),
                self.i16(style + field::NetworkPanelStyle_style) as i32,
                self.i32(style + field::NetworkPanelStyle_timeout),
                self.i32(style + field::NetworkPanelStyle_selection),
                self.i32(style + field::NetworkPanelStyle_count),
                disabled,
                data,
                size,
                self.i32(style + field::NetworkPanelStyle_draw),
                data::releaseNetworkPanel,
            ),
        );
        panel
    }
    pub(crate) fn removeNetworkPanels(&self) {
        let mut panel: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < 27 {
            panel = data::networkPanels + i * 20;
            self.put_i32(panel + field::NetworkPanel_result, -1);
            if self.i32(panel + field::NetworkPanel_window) != 0 {
                self.endTask(self.i32(panel + field::NetworkPanel_window) + field::Window_task);
                self.put_i32(panel + field::NetworkPanel_window, 0);
            }
            i = i.wrapping_add(1);
        }
    }
}
