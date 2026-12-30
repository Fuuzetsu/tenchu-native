use super::*;
use tenchu_assets::kurenai::{Start, character::SELECTORS};

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_tutorial_guard_recovers() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut stage = assets.stage(32).unwrap();
    stage.object_visibility.fill(u32::MAX);
    let layout = assets.enemy_layout(32, 0).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    data.load_enemies(&assets, &layout).unwrap();
    let row = &layout.placements[0];
    assert_eq!(row.guard_mode, 54);
    let [x, y, z, _] = row.position;
    let mut p = Player::new(
        &data,
        Start {
            position: [x, y, z - 80.],
            yaw: 0.,
        },
    )
    .unwrap();
    let mut m = Mission::new(32, 1);
    m.mode = GameMode::Tutorial;
    p.actor.strike.id = 1;
    p.actor.strike.flags = 0x41;
    p.actor.strike.damage = 10.;
    m.register_player(&mut p.actor);
    let mut roster = Roster::make(layout, &mut m, &mut || 0).unwrap();
    let slot = roster.add(0, &mut m, &mut || 0).unwrap().unwrap();
    for _ in 0..2 {
        roster
            .initialize(&data, &stage, &mut m, |_| true, &mut || 0)
            .unwrap();
    }
    let a = &mut roster.get_mut(slot).unwrap().unit;
    a.actor.last_hit = Some(p.actor.id);
    a.actor.hit_confirmed = 1;
    m.pending_precaution = 17;
    assert!(m.damage_hit(
        &mut a.actor,
        &mut a.model,
        &stage,
        0,
        &data.rates,
        &mut || 0
    ));
    let mut samples = 0;
    let mut trace = Vec::new();
    for tick in 0..=214 {
        roster
            .tick_enemy(slot, &data, &stage, &mut p, &mut m, &mut || {
                samples += 1;
                0
            })
            .unwrap();
        let c = &roster.get(slot).unwrap().unit.actor;
        if trace
            .last()
            .is_none_or(|&(_, motion, _)| motion != c.motion)
        {
            trace.push((tick, c.motion, samples));
        }
    }
    // Mode 54 still draws the recovery-roll sample before resuming patrol.
    assert_eq!(
        trace,
        [
            (0, 41, 3),
            (32, 42, 3),
            (69, 61, 3),
            (159, 62, 4),
            (214, 8, 4)
        ]
    );
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_enemy_attack_motions() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let stage = assets.stage(0).unwrap();
    let mut data = Resources::load(&assets, Hero::Ayame).unwrap();
    let (mut attacks, mut chains) = (0, 0);
    for selector in 2..SELECTORS {
        let def = assets.character(selector).unwrap();
        if def.id != selector {
            let base = assets.character(def.id).unwrap();
            assert_eq!(def.motions, base.motions);
            assert_eq!(def.actions, base.actions);
            continue;
        }
        for entry in def.enemy_chains.iter().flatten() {
            let motion = def.motions[entry.id as usize].unwrap();
            let bank = assets.motions(motion.resource).unwrap().unwrap();
            assert!(bank.clip(motion.id).is_some());
            chains += 1;
        }
        for action in 0x32..=0x41 {
            if !def.actions[action] {
                continue;
            }
            let action = action as i32;
            let (mut p, mut m, mut roster) =
                attacking_guard(&assets, &stage, &mut data, selector as u8, action, 250.);
            m.enemy_control = 1;
            if action == 0x32 {
                roster.get_mut(1).unwrap().unit.actor.action_flags |= 4;
            }
            for tick in 1..=480 {
                roster
                    .tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)
                    .unwrap_or_else(|e| {
                        panic!("selector {selector} action {action:#x} tick {tick}: {e}")
                    });
                let a = &roster.get(1).unwrap().unit;
                assert_eq!(
                    Some(a.selected_motion),
                    def.motions[a.actor.motion as usize]
                );
                if a.actor.action != action {
                    break;
                }
                // Semimaru stays asleep until a wake command.
                if tick == 480 {
                    assert_eq!((selector, action, a.actor.motion), (49, 0x41, 152));
                }
            }
            attacks += 1;
        }
    }
    assert_eq!((attacks, chains), (215, 158));
}
