use crate::mission::{HitEvent, Mission};
use tenchu_assets::kurenai::ui::{Blend, Quad, SOLID};

// T-FADE is independent of the story fade. Creation emits a plate before
// the priority 23000 task's first update.
#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct ClashFlash(Vec<Plate>);

#[derive(Debug, serde::Serialize, serde::Deserialize)]
struct Plate {
    hold: i16,
    fade: i16,
    alpha: u8,
    step: u8,
}

impl Mission {
    pub(crate) fn start_clash_flash(&mut self, hold: i16, fade: i16) {
        self.game.clash_flash.0.insert(
            0,
            Plate {
                hold,
                fade,
                alpha: 255,
                step: if fade > 0 { (255 / fade) as u8 } else { 0 },
            },
        );
        self.hit_events.push(HitEvent::ClashFlash(255));
    }

    pub fn tick_clash_flash(&mut self, paused: bool, shutdown: bool) {
        if shutdown {
            self.game.clash_flash.0.clear();
            return;
        }
        self.game.clash_flash.0.retain_mut(|flash| {
            if !paused {
                if flash.hold > 0 {
                    flash.hold -= 1;
                }
                if flash.hold <= 0 {
                    flash.fade -= 1;
                    if flash.fade < 0 {
                        return false;
                    }
                    flash.alpha -= flash.step;
                }
            }
            self.hit_events.push(HitEvent::ClashFlash(flash.alpha));
            true
        });
    }

    pub fn clash_plates(&self) -> impl Iterator<Item = Quad> + '_ {
        self.hit_events.iter().filter_map(|event| {
            let HitEvent::ClashFlash(alpha) = *event else {
                return None;
            };
            Some(Quad::rect(
                SOLID,
                [0., 0., 512., 224.],
                [0.; 4],
                [128, 128, 128, alpha],
                Blend::Add,
            ))
        })
    }
}

#[test]
fn overlapping_crash_and_substitution_plates() {
    let mut mission = Mission::new(0, 1);
    mission.start_clash_flash(0, 10);
    mission.start_clash_flash(1, 1);
    let mut tick = |paused, shutdown| {
        mission.tick_clash_flash(paused, shutdown);
        let plates: Vec<_> = mission.clash_plates().map(|q| q.color[0][3]).collect();
        mission.hit_events.clear();
        plates
    };
    assert_eq!(tick(false, false), [255, 255, 0, 230]);
    assert_eq!(tick(true, false), [0, 230]);
    assert_eq!(tick(false, false), [205]);
    assert!(tick(false, true).is_empty());
}
