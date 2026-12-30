//! The source writes a half-alpha default to every piece. Only the
//! multi-floor layouts for episodes 7–10 and 15 change that default.
use crate::{
    Stage,
    mission::{GameMode, Mission},
};
use glam::Vec3;
use tenchu_assets::kurenai::minimap::Transform;

pub(super) struct Background {
    pub transform: Transform,
    pub alpha: [u8; 9],
    pub goal: Option<Goal>,
}

pub(super) enum Goal {
    Exit([f32; 2]),
    Point([f32; 2]),
}

fn floor(episode: u8, block: u8, p: Vec3) -> u8 {
    match (episode, block) {
        (7 | 8, 1 | 4) if p.y > -1250. => block + 1,
        (7 | 8, 7) if p.y > -2850. => 8,
        (7 | 8, 10) if p.y > -1950. => 11,
        (9 | 10, 1) if p.y <= -1499. => 2,
        (9 | 10, 5) => 1,
        (9 | 10, 8 | 10) => {
            if p.y <= -1300. {
                3
            } else {
                1
            }
        }
        (9 | 10, 9) => {
            if p.x < 2745. {
                1
            } else {
                3
            }
        }
        (9 | 10, 11) => {
            if p.y <= -1555. {
                3
            } else {
                1
            }
        }
        (9 | 10, 12) => {
            if p.y <= -1400. {
                3
            } else {
                1
            }
        }
        (15, 4) if p.y <= -2700. => 5,
        _ => block,
    }
}

pub(super) fn part(stage: &Stage, m: &Mission, p: Vec3) -> u8 {
    if m.mode == GameMode::Preview {
        return 0;
    }
    let index = match stage.episode {
        7..=10 => 4,
        15 => 3,
        _ => return 0,
    };
    let block = stage
        .events
        .get(index)
        .map_or(0, |grid| grid.lookup(p.into()));
    floor(stage.episode, block, p)
}

pub(super) fn background(
    mut transform: Transform,
    m: &Mission,
    part: u8,
    complete: bool,
    alpha: u8,
) -> Background {
    use Goal::{Exit, Point};
    let easy = m.difficulty == 0;
    // minimapSetBGAlpha reads glbGameJudgStep. The episode task can
    // advance several states while the same objective is still active.
    let step = m.game.judgment;
    let half = alpha / 2;
    let mut pieces = [half; 9];
    let goal = match m.episode {
        0 if easy => Some(Exit([8182., -6795.2])),
        1 => Some(Exit([12751., -2904.])),
        3 if step == 2 => Some(Exit([4346.5, -6411.3])),
        4 if easy => Some(Exit([4350., -4840.])),
        5 if easy => Some(Exit([13500., -1522.])),
        6 => Some(Exit([631.3, -6945.5])),
        7 | 8 => match part {
            6 => {
                transform.offset = [120., 70.];
                transform.origin = [-85., 13.];
                pieces[1..].fill(0);
                Some(Point([6302., -2450.]))
            }
            1..=5 => {
                pieces[0] = 0;
                pieces[5..].fill(0);
                None
            }
            _ => {
                transform = Transform {
                    offset: [278., 130.],
                    origin: [-439., 30.],
                    scale: [0.0275, -0.0275],
                };
                pieces[..5].fill(0);
                Some(if step == 5 {
                    Exit([12192., -2170.])
                } else {
                    Point([14090., -1046.])
                })
            }
        },
        9 | 10 => {
            let hide = m.episode == 10 && step == 2;
            let far = half / 4;
            if (1..=7).contains(&part) {
                let (first, rest) = if part == 1 { (half, far) } else { (far, half) };
                pieces[..5].copy_from_slice(&[
                    first,
                    rest,
                    rest,
                    if hide { 0 } else { first },
                    if hide { 0 } else { rest },
                ]);
            }
            match m.episode {
                10 if !hide => Some(Point([2410., -2810.])),
                _ if hide || easy => Some(Exit([6040., -1205.])),
                _ => None,
            }
        }
        11 => Some(Exit([3180., -7510.])),
        12 => Some(Exit([2965., -7540.])),
        13 => Some(Exit([4306., -10200.])),
        14 if complete => Some(Exit([4306., -10200.])),
        15 => match part {
            1..=3 => {
                pieces[2] = 0;
                None
            }
            4 | 5 => {
                transform = Transform {
                    offset: [117., 60.],
                    origin: [-990., -294.],
                    scale: [0.054, -0.054],
                };
                pieces[..2].fill(0);
                Some(Exit([20812., -8875.]))
            }
            _ => None,
        },
        16 if step == 2 => Some(Exit([1120., -1899.])),
        17 => Some(Exit([1120., -1899.])),
        _ => None,
    };
    Background {
        transform,
        alpha: pieces,
        goal,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn floors_and_hidden_annex() {
        let mut p = Vec3::new(2745., -1250., 0.);
        assert_eq!(floor(7, 1, p), 1);
        p.y += 0.25;
        assert_eq!(floor(8, 1, p), 2);
        assert_eq!(floor(10, 9, p), 3);
        p.x -= 0.25;
        assert_eq!(floor(10, 9, p), 1);
        let mut m = Mission::new(10, 1);
        let t = Transform {
            offset: [0.; 2],
            origin: [0.; 2],
            scale: [1.; 2],
        };
        m.game.episode_step = 2;
        m.game.judgment = 1;
        let a = background(t, &m, 1, false, 128);
        assert_eq!(&a.alpha[..5], &[64, 16, 16, 64, 16]);
        assert!(matches!(a.goal, Some(Goal::Point(_))));
        m.game.judgment = 2;
        let b = background(t, &m, 3, false, 128);
        assert_eq!(&b.alpha[..5], &[16, 64, 64, 0, 0]);
        assert!(matches!(b.goal, Some(Goal::Exit(_))));
    }

    #[test]
    fn exits_wait_for_the_mission_objective() {
        for (episode, step) in [(7, 5), (8, 5), (16, 2)] {
            let mut m = Mission::new(episode, 1);
            let t = Transform {
                offset: [0.; 2],
                origin: [0.; 2],
                scale: [1.; 2],
            };
            m.game.episode_step = step;
            m.game.judgment = step as i16 - 1;
            let before = background(t, &m, 8, false, 128);
            if episode == 16 {
                assert!(before.goal.is_none());
            } else {
                assert!(matches!(before.goal, Some(Goal::Point(_))));
            }
            m.game.episode_step += 1;
            m.game.judgment += 1;
            assert!(matches!(
                background(t, &m, 8, false, 128).goal,
                Some(Goal::Exit(_))
            ));
        }
    }
}
