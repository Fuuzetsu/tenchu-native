use super::*;
use tenchu_assets::tenchu2::campaign::{Reward, Sequence};

fn map(kinds: &[i16]) -> Prepared {
    Prepared {
        name: "Objective fixture".into(),
        start: [0.; 4],
        surfaces: Vec::new(),
        texture_groups: Vec::new(),
        textures: Vec::new(),
        actors: kinds
            .iter()
            .enumerate()
            .map(|(source_slot, &source_kind)| crate::extra::Actor {
                source_slot,
                source_kind,
                kind: 46,
                response: 23,
                start: [0.; 4],
                patrol: Vec::new(),
            })
            .collect(),
        animals: Vec::new(),
    }
}

fn campaign(objective: Objective) -> Campaign {
    let mut starts = [[None; 11]; 3];
    starts[0][0] = Some(0);
    Campaign {
        sequences: vec![Sequence {
            kind: Kind::Gameplay(objective),
            resource: 0,
            next: None,
            failure: None,
        }],
        starts,
        rewards: [Reward {
            grand_masters: 0,
            item: 0,
        }; 7],
    }
}

fn player(position: [f32; 3]) -> Player {
    Player {
        position,
        vitals: Vitals {
            health: 100.,
            maximum: 100.,
        },
        busy: false,
    }
}

fn progress(objective: Objective, kinds: &[i16]) -> Progress {
    Progress::new(
        Mission::tenchu2(&campaign(objective), 0, &map(kinds)).unwrap(),
        kinds.len(),
    )
}

#[test]
fn source_targets_keep_last_match_and_player_fallback() {
    let mission = progress(
        Objective::Defeat {
            targets: [0xe1, 0xe2, 0],
        },
        &[0xe1, 0x20, 0xe1, 0xe2, 0x10, 0x70],
    );
    assert_eq!(
        mission.mission.targets,
        [Target::Actor(2), Target::Actor(3), Target::None]
    );
    assert_eq!(mission.mission.combatants, [0, 1, 2, 3]);
    let fallback = progress(
        Objective::Weaken {
            targets: [0xe3, 0, 0],
        },
        &[0xe1],
    );
    assert_eq!(fallback.mission.targets[0], Target::Player);
}

#[test]
fn arrival_preserves_signed_truncation_and_vertical_strictness() {
    let region = Region {
        center: [0; 3],
        radius: 0,
    };
    assert!(arrived(region, [-99.9, -299.9, 99.9]));
    assert!(!arrived(region, [-100., 0., 0.]));
    assert!(!arrived(region, [0., 300., 0.]));
    assert!(!arrived(region, [0., -300., 0.]));
}

#[test]
fn arrival_from_partner_overrides_detection_but_quota_does_not() {
    let region = Region {
        center: [5, 0, 0],
        radius: 0,
    };
    let mut reach = progress(
        Objective::Reach {
            region,
            unseen: true,
        },
        &[],
    );
    let players = [player([0.; 3]), player([500., 0., 0.])];
    assert_eq!(reach.update(10, &players, true), None);
    assert_eq!(reach.update(10, &players, true), None);
    assert_eq!(reach.update(11, &players, true), Some(Outcome::Arrived));
    let mut quota = progress(Objective::EliminateUnseen { count: 1 }, &[0x20]);
    quota.actors[0] = Some(Vitals {
        health: 0.,
        maximum: 100.,
    });
    quota.update(10, &players, true);
    assert_eq!(quota.update(11, &players, false), Some(Outcome::Detected));
}

#[test]
fn unloaded_target_does_not_count_as_dead_and_native_half_health_is_strict() {
    let players = [player([0.; 3])];
    let mut defeat = progress(
        Objective::Defeat {
            targets: [0xe1, 0, 0],
        },
        &[0xe1],
    );
    defeat.update(1, &players, false);
    assert_eq!(defeat.update(2, &players, false), None);
    defeat.actors[0] = Some(Vitals {
        health: 0.,
        maximum: 140.,
    });
    defeat.update(3, &players, false);
    assert_eq!(
        defeat.update(4, &players, false),
        Some(Outcome::TargetsDefeated)
    );
    let mut weaken = progress(
        Objective::Weaken {
            targets: [0xe1, 0, 0],
        },
        &[0xe1],
    );
    weaken.actors[0] = Some(Vitals {
        health: 70.,
        maximum: 140.,
    });
    weaken.update(1, &players, false);
    assert_eq!(weaken.update(2, &players, false), None);
    weaken.actors[0].as_mut().unwrap().health = 69.5;
    weaken.update(3, &players, false);
    assert_eq!(
        weaken.update(4, &players, false),
        Some(Outcome::BossWeakened)
    );
}

#[test]
fn pending_completion_waits_for_every_native_player_action() {
    let mut goal = progress(Objective::EliminateAll, &[0x20, 0x60]);
    goal.actors[0] = Some(Vitals {
        health: 0.,
        maximum: 100.,
    });
    let mut players = [player([0.; 3]), player([0.; 3])];
    players[1].busy = true;
    goal.update(1, &players, false);
    assert_eq!(goal.update(2, &players, false), None);
    players[1].busy = false;
    goal.update(3, &players, false);
    assert_eq!(goal.update(4, &players, false), Some(Outcome::AreaCleared));
    assert_eq!(goal.update(5, &players, false), None);
}
