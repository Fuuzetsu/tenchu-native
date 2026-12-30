//! The selector runs before the player readiness check. Consumed stage flags
//! stay consumed even if the selected scene must wait for the end of an action.
use crate::{Stage, enemy::Roster, mission::Mission, player::Player};
use glam::Vec3;

pub(super) fn initial(episode: i16) -> usize {
    match episode {
        3 => 3,
        12 => 1,
        14 => 2,
        _ => 0,
    }
}

pub(super) fn select(
    m: &mut Mission,
    roster: &mut Roster,
    stage: &Stage,
    p: &Player,
    partner: Option<&Player>,
) -> Option<usize> {
    let position = p.actor.position;
    let cell = |p: &Player| {
        stage
            .events
            .get(1)
            .map_or(0, |grid| grid.lookup(p.actor.position.into()))
    };
    let mut block = cell(p);
    let g = &mut m.game;
    // EP14 starts in G. None of the six markers can touch the lead
    // there. Use the other hero's marker cell for the queued variant
    // only, leaving both the opening and the boss entrance to the lead.
    if (m.episode, block, g.judgment) == (14, b'G', 1)
        && g.stage_events & 0xfc != 0
        && let Some(marker) = partner.map(cell).filter(|&b| !matches!(b, b'F' | b'G'))
    {
        block = marker;
    }
    let scene = gate(
        m.episode,
        block,
        position,
        &mut g.judgment,
        &mut g.stage_events,
    )?;
    if matches!((m.episode, scene), (3, 3) | (8, 2)) || m.episode == 12 && block != b'F' {
        roster.clear_precaution(m);
    }
    Some(scene)
}

fn take(flags: &mut u32, mask: u32, scene: usize) -> Option<usize> {
    if *flags & mask == 0 {
        return None;
    }
    *flags &= !mask;
    Some(scene)
}

fn variant(flags: &mut u32, mask: u32, base: usize) -> Option<usize> {
    let bits = *flags & mask;
    if bits == 0 {
        return None;
    }
    let first = bits.trailing_zeros() - mask.trailing_zeros();
    take(flags, mask, base + first as usize)
}

fn gate(
    episode: i16,
    block: u8,
    position: Vec3,
    judgment: &mut i16,
    flags: &mut u32,
) -> Option<usize> {
    let [x, y, z] = position.to_array();
    let step = *judgment;
    match episode {
        0 => match (block, step) {
            (_, 1) => take(flags, 1, 1),
            (b'F', 0) if y > -1410. => Some(0),
            (6, 0)
                if y > -1410.
                    && (7600.0..=8800.).contains(&x)
                    && (-7100.0..=-5636.).contains(&z) =>
            {
                Some(0)
            }
            _ => None,
        },
        1 | 2 => match block {
            b'F' if step == 0 => Some(0),
            b'G' if y >= -1650. && episode == 1 && step == 1 => Some(1),
            b'G' if y >= -1650. && episode == 2 => take(flags, 1, 1),
            _ => None,
        },
        3 | 4 => match block {
            b'G' => (episode == 3 && step == 0).then_some(3),
            b'F' => (step == if episode == 3 { 2 } else { 0 }).then_some(0),
            _ => take(flags, 1, 1).or_else(|| take(flags, 2, 2)),
        },
        5 | 6 => match block {
            b'G' if episode == 5 && step == 1 => Some(1),
            b'G' if episode == 6 && step == 0 => Some(0),
            b'F' if episode == 5 && step == 0 => Some(0),
            b'F' if episode == 6 => {
                *judgment = 3;
                None
            }
            _ => None,
        },
        7 | 8 => match block {
            b'F' => (step == 0).then_some(0),
            b'G' => take(flags, 1, 2).or_else(|| (y <= -1300. && step == 1).then_some(1)),
            b'H' => (step == 3).then_some(3),
            b'I' => (y > -2000. && step == 3).then_some(5),
            b'J' => {
                if y > -1550. && matches!(step, 5 | 6) {
                    *judgment = 7;
                }
                None
            }
            _ => take(flags, 2, 4),
        },
        9 | 10 => match block {
            b'F' if step == 0 => Some(0),
            b'G' if step != if episode == 9 { 2 } else { 3 } => Some(1),
            b'H' if episode == 10 && step == 1 => Some(2),
            _ => None,
        },
        11 | 12 => match block {
            b'F' => (step == if episode == 11 { 0 } else { 1 }).then_some(0),
            _ if episode == 12 && step == 0 => take(flags, 1, 0),
            _ => None,
        },
        13 | 14 => match block {
            b'F' => (step == if episode == 13 { 0 } else { 1 }).then_some(0),
            b'G' => (episode == 14 && step == 0).then_some(2),
            _ if step == if episode == 13 { 1 } else { 2 } => take(flags, 1, 1),
            _ if episode == 14 && step == 1 => variant(flags, 0xfc, 3),
            _ => None,
        },
        15 if block == b'F' && step == 0 => Some(0),
        15 if step == 1 => take(flags, 1, 1).or_else(|| take(flags, 2, 2)),
        16 | 17 => match block {
            b'F' => (step == 0).then_some(0),
            b'G' => (step == if episode == 16 { 2 } else { 1 }).then_some(1),
            _ if episode == 16 && *flags & 0xf0 != 0 => {
                if step == 1 {
                    variant(flags, 0xf0, 5)
                } else {
                    None
                }
            }
            _ if *flags & 2 != 0 => {
                if step == if episode == 16 { 3 } else { 2 } {
                    take(flags, 2, 2)
                } else {
                    None
                }
            }
            _ if step == if episode == 16 { 4 } else { 3 } => take(flags, 4, 3),
            _ => None,
        },
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marker_groups_consume_together_and_can_block_later_flags() {
        let mut flags = 0x94 | 2;
        let mut step = 3;
        assert_eq!(gate(16, 0, Vec3::ZERO, &mut step, &mut flags), None);
        assert_eq!(flags, 0x96);
        step = 1;
        assert_eq!(gate(16, 0, Vec3::ZERO, &mut step, &mut flags), Some(5));
        assert_eq!(flags, 6);
        step = 4;
        assert_eq!(gate(16, 0, Vec3::ZERO, &mut step, &mut flags), None);
        step = 3;
        assert_eq!(gate(16, 0, Vec3::ZERO, &mut step, &mut flags), Some(2));
        step = 4;
        assert_eq!(gate(16, 0, Vec3::ZERO, &mut step, &mut flags), Some(3));
        assert_eq!(flags, 0);
        flags = 0x61;
        step = 1;
        assert_eq!(gate(14, b'G', Vec3::ZERO, &mut step, &mut flags), None);
        assert_eq!(gate(14, 0, Vec3::ZERO, &mut step, &mut flags), Some(6));
        assert_eq!(flags, 1);
    }

    #[test]
    fn route_completion_is_a_side_effect_without_a_scene() {
        let mut step = 6;
        let mut flags = 2;
        assert_eq!(gate(8, b'J', Vec3::Y * -1550., &mut step, &mut flags), None);
        assert_eq!(step, 6);
        assert_eq!(gate(8, b'J', Vec3::Y * -1549., &mut step, &mut flags), None);
        assert_eq!(step, 7);
        assert_eq!(flags, 2);
        assert_eq!(gate(6, b'F', Vec3::ZERO, &mut step, &mut flags), None);
        assert_eq!(step, 3);
    }

    #[test]
    fn first_battle_accepts_the_rectangle_boundary_but_not_the_upper_floor() {
        let mut step = 0;
        let mut flags = 1;
        let point = Vec3::new(8800., -1410., -7100.);
        assert_eq!(gate(0, 6, point, &mut step, &mut flags), None);
        assert_eq!(gate(0, 6, point + Vec3::Y, &mut step, &mut flags), Some(0));
        step = 1;
        assert_eq!(gate(0, b'F', point, &mut step, &mut flags), Some(1));
        assert_eq!(flags, 0);
    }
}
