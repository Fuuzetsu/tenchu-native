use crate::mission::{HitEvent, Mission};

// T-FADE is independent of the story fade. Creation emits a plate before
// the priority 23000 task's first update.
#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct ClashFlash {
    active: bool,
    hold: i16,
    fade: i16,
    alpha: u8,
}

impl Mission {
    pub(crate) fn start_clash_flash(&mut self) {
        self.game.clash_flash = ClashFlash {
            active: true,
            hold: 4,
            fade: 10,
            alpha: 255,
        };
        self.hit_events.push(HitEvent::ClashFlash(255));
    }

    pub fn tick_clash_flash(&mut self, paused: bool, shutdown: bool) {
        let flash = &mut self.game.clash_flash;
        if shutdown {
            flash.active = false;
        }
        if !flash.active {
            return;
        }
        if !paused {
            if flash.hold > 0 {
                flash.hold -= 1;
            }
            if flash.hold == 0 {
                flash.fade -= 1;
                if flash.fade < 0 {
                    flash.active = false;
                    return;
                }
                flash.alpha -= 255 / 10;
            }
        }
        self.hit_events.push(HitEvent::ClashFlash(flash.alpha));
    }
}
