use super::*;
use std::f32::consts::PI;
use tenchu_kurenai::{
    Stage,
    input::{CIRCLE, Pad, Port},
    player::{Control, View},
};

fn setup(
    assets: &Assets<impl ReadAt>,
    stage: &Stage,
    data: &mut Resources,
    action: i32,
) -> (Player, Mission, Roster) {
    let (p, mut m, mut roster) = attacking_guard(assets, stage, data, 15, action, -60.);
    m.master.precaution = 17;
    m.pending_precaution = 17;
    let c = &mut roster.get_mut(1).unwrap().unit.actor;
    c.update_contact(&mut m.combat, false);
    (p, m, roster)
}

fn start(
    data: &Resources,
    stage: &Stage,
    p: &mut Player,
    m: &mut Mission,
    roster: &mut Roster,
    level: u8,
) -> usize {
    let mut port = Port::default();
    port.update(Pad {
        buttons: CIRCLE,
        left: [127, level],
        ..Default::default()
    });
    let control = Control {
        view: View {
            yaw: PI,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut draws = 0;
    p.tick(data, stage, &port, control, m, &mut || {
        draws += 1;
        0
    })
    .unwrap();
    roster.apply_responses(data, m, 0).unwrap();
    draws
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_grab_selection() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut stage = assets.stage(0).unwrap();
    stage.start.yaw = 0.;
    for hero in [Hero::Ayame, Hero::Rin] {
        let mut data = Resources::load(&assets, hero).unwrap();
        for (action, level, alert, reverse, expected) in [
            (1, 52, 17, false, 0),
            (1, 51, 16, true, 0),
            (1, 51, 17, false, 0x42),
            (1, 0, 17, true, 0x43),
            (5, 0, 17, true, 0x42),
        ] {
            let (mut p, mut m, mut roster) = setup(&assets, &stage, &mut data, action);
            m.master.precaution = alert;
            data.rates.level[1].offset_reversal = 1.;
            data.rates.episode[0].offset_reversal = if reverse { 100. } else { -100. };
            let draws = start(&data, &stage, &mut p, &mut m, &mut roster, level);
            let c = &roster.get(1).unwrap().unit.actor;
            assert_eq!(
                p.actor.action, expected,
                "{hero:?} action {action} level {level} alert {alert}"
            );
            assert_eq!(draws, usize::from(action == 1 && expected != 0));
            if expected != 0 {
                assert_eq!(c.action, 0x85 - expected);
                assert_eq!(c.damage.target, p.actor.damage.target);
                assert_eq!(
                    p.actor.damage.source,
                    Some(if expected == 0x42 { p.actor.id } else { c.id })
                );
                assert_eq!(c.flags & 0x800000 != 0, action == 5);
            }
        }
    }
}
