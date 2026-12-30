use crate::mission::{HitEvent, Mission};
use tenchu_assets::kurenai::ui::{Blend, Quad, SOLID};

// T-FADE is independent of the story fade. Creation emits a plate before
// the priority 23000 task's first update.
#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct ClashFlash(Vec<Plate>);

#[derive(Debug, serde::Serialize, serde::Deserialize)]
struct Plate {
    // Saved by the co-op checkpoint extension alongside the technique timers.
    #[serde(skip)]
    viewer: Option<usize>,
    hold: i16,
    fade: i16,
    alpha: u8,
    step: u8,
}

impl Plate {
    fn event(&self) -> HitEvent {
        match self.viewer {
            Some(player) => HitEvent::PlayerClashFlash {
                player,
                alpha: self.alpha,
            },
            None => HitEvent::ClashFlash(self.alpha),
        }
    }
}

impl ClashFlash {
    pub(crate) fn viewers(&self) -> Option<Vec<Option<usize>>> {
        self.0
            .iter()
            .any(|p| p.viewer.is_some())
            .then(|| self.0.iter().map(|p| p.viewer).collect())
    }

    pub(crate) fn valid_viewers(&self, viewers: &[Option<usize>]) -> bool {
        self.0.len() == viewers.len() && viewers.iter().flatten().all(|&id| id < 2)
    }

    pub(crate) fn restore_viewers(&mut self, viewers: Vec<Option<usize>>) {
        for (p, viewer) in self.0.iter_mut().zip(viewers) {
            p.viewer = viewer;
        }
    }
}

impl Mission {
    pub(crate) fn start_clash_flash(
        &mut self,
        actor: &crate::character::Character,
        hold: i16,
        fade: i16,
    ) {
        self.start_flash(self.local_camera(actor), hold, fade);
    }

    fn start_flash(&mut self, viewer: Option<usize>, hold: i16, fade: i16) {
        let flash = Plate {
            viewer,
            hold,
            fade,
            alpha: 255,
            step: if fade > 0 { (255 / fade) as u8 } else { 0 },
        };
        self.hit_events.push(flash.event());
        self.game.clash_flash.0.insert(0, flash);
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
            self.hit_events.push(flash.event());
            true
        });
    }

    pub fn clash_plates(&self) -> impl Iterator<Item = Quad> + '_ {
        self.clash_plates_for(0)
    }

    pub fn clash_plates_for(&self, viewer: usize) -> impl Iterator<Item = Quad> + '_ {
        self.hit_events.iter().filter_map(move |event| {
            let alpha = match *event {
                HitEvent::ClashFlash(alpha) => alpha,
                HitEvent::PlayerClashFlash { player, alpha } if player == viewer => alpha,
                _ => return None,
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
    mission.start_flash(None, 0, 10);
    mission.start_flash(None, 1, 1);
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

#[test]
fn concurrent_local_and_shared_plates() {
    let mut m = Mission::new(0, 1);
    m.start_flash(Some(1), 0, 10);
    m.start_flash(None, 1, 1);
    m.tick_clash_flash(false, false);
    let plates = |m: &Mission, i| {
        m.clash_plates_for(i)
            .map(|q| q.color[0][3])
            .collect::<Vec<_>>()
    };
    assert_eq!(plates(&m, 0), [255, 0]);
    assert_eq!(plates(&m, 1), [255, 255, 0, 230]);
    m.hit_events.clear();
    m.tick_clash_flash(true, false);
    assert_eq!(plates(&m, 0), [0]);
    assert_eq!(plates(&m, 1), [0, 230]);
    m.hit_events.clear();
    m.tick_clash_flash(false, true);
    assert!(m.game.clash_flash.viewers().is_none());
    assert!(plates(&m, 1).is_empty());
}
