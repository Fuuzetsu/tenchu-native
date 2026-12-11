use crate::debug::{Anchor, Label, Overlay, overlay::Builder};
use glam::{Mat4, Vec3};
use tenchu_core::{
    game::{
        Game,
        arena::{Mode, Winner},
    },
    math::Position,
};

pub(in crate::window) fn overlay(
    game: &Game,
    names: &[String],
    local: usize,
    matrix: Mat4,
    aspect: f32,
) -> Overlay {
    let mut lines = Builder::new(matrix, aspect, true);
    let Some(state) = &game.roster.arena else {
        return lines.finish();
    };
    let state = &state.summary;
    let name = |slot: usize| names.get(slot).map_or("Ninja", String::as_str);
    let y = if cfg!(target_os = "android") {
        104.0
    } else {
        60.0
    };
    let seconds = if state.settings.time_limit == 0 {
        state.elapsed / 30
    } else {
        u32::from(state.settings.time_limit).saturating_sub(state.elapsed / 30)
    };
    let player = &state.players[local];
    let scores = if state.settings.mode.teams() {
        format!(
            "You: {} · Red {} · Blue {}",
            if player.team == 0 { "Red" } else { "Blue" },
            state.team_scores[0],
            state.team_scores[1]
        )
    } else {
        format!("Your score {}", player.score)
    };
    let status = if !player.alive {
        let spectate = if game.selected_player() != local {
            format!(" · watching {}", name(game.selected_player()))
        } else {
            String::new()
        };
        if state.settings.respawn {
            format!("Respawn in {} s{spectate}", player.respawn_in.div_ceil(30))
        } else {
            format!("Eliminated{spectate}")
        }
    } else if player.protected > 0 {
        format!("Spawn protection {} s", player.protected.div_ceil(30))
    } else if cfg!(target_os = "android") {
        "Settings: scores, room and chat".into()
    } else {
        "Tab / F1: scores and room · Enter: chat".into()
    };
    lines.labels.push(Label(
        Anchor::TopLeft([10.0, y]),
        format!(
            "{scores} / {} · {}:{:02} · {status}",
            state.settings.score_limit,
            seconds / 60,
            seconds % 60
        ),
        [0.9; 3],
    ));
    let red = [1.0, 0.4, 0.35];
    let blue = [0.4, 0.7, 1.0];
    match state.settings.mode {
        Mode::CaptureTheFlag => {
            for (team, flag) in state.flags.iter().enumerate() {
                let color = if team == 0 { red } else { blue };
                let team_name = if team == 0 { "Red" } else { "Blue" };
                ring(&mut lines, flag.base, 1500.0, color);
                let text = if let Some(slot) = flag.carrier {
                    format!("{team_name} flag · {}", name(slot))
                } else if flag.dropped > 0 {
                    format!("{team_name} flag · return {} s", flag.dropped.div_ceil(30))
                } else {
                    format!("{team_name} flag / base")
                };
                marker(&mut lines, matrix, flag.position, text, color);
                if !flag.home() {
                    marker(
                        &mut lines,
                        matrix,
                        flag.base,
                        format!("{team_name} base"),
                        color,
                    );
                }
            }
        }
        Mode::KingOfTheHill | Mode::TeamKingOfTheHill => {
            let text = match state.hill_owner {
                Some(Winner::Team(t)) => {
                    format!("Hill · {} controls", if t == 0 { "Red" } else { "Blue" })
                }
                Some(Winner::Player(slot)) => format!("Hill · {} controls", name(slot)),
                _ => "Hill · empty or contested".into(),
            };
            ring(&mut lines, state.hill, 3000.0, [1.0, 0.85, 0.3]);
            marker(&mut lines, matrix, state.hill, text, [1.0, 0.85, 0.3]);
        }
        Mode::Tag => {
            if let Some(slot) = state.it {
                let actor = game.roster.get(game.player_actor(slot).unwrap());
                marker(
                    &mut lines,
                    matrix,
                    actor.position,
                    format!("IT · {}", name(slot)),
                    [1.0, 0.65, 0.2],
                );
                lines.labels.push(Label(
                    Anchor::TopLeft([10.0, y + 22.0]),
                    if slot == local {
                        "You are It · touch another player".into()
                    } else {
                        format!("Keep away from {}", name(slot))
                    },
                    [1.0, 0.8, 0.4],
                ));
            }
        }
        _ => {}
    }
    lines.finish()
}
fn point(p: Position) -> Vec3 {
    Vec3::new(p.x as f32, p.y as f32, p.z as f32)
}
fn ring(lines: &mut Builder, p: Position, radius: f32, color: [f32; 3]) {
    let p = point(p) - Vec3::Y * 30.0;
    for i in 0..32 {
        let angle = |i| std::f32::consts::TAU * i as f32 / 32.0;
        lines.line(
            p + Vec3::new(angle(i).cos() * radius, 0.0, angle(i).sin() * radius),
            p + Vec3::new(
                angle(i + 1).cos() * radius,
                0.0,
                angle(i + 1).sin() * radius,
            ),
            color,
        );
    }
}
fn marker(lines: &mut Builder, matrix: Mat4, p: Position, text: String, color: [f32; 3]) {
    let base = point(p);
    let top = base - Vec3::Y * 5000.0;
    lines.line(base, top, color);
    lines.surface(
        [
            top,
            top + Vec3::X * 1400.0,
            top + Vec3::Y * 800.0,
            top + Vec3::new(1400.0, 800.0, 0.0),
        ],
        color,
    );
    let anchor = lines.project(top).unwrap_or_else(|| {
        let p = matrix * top.extend(1.0);
        let mut x = p.x;
        let mut y = -p.y;
        if p.w < 0.0 {
            x = -x;
            y = -y;
        }
        let scale = x.abs().max(y.abs()).max(1.0);
        x /= scale;
        y /= scale;
        [0.5 + x * 0.42, 0.5 + y * 0.34]
    });
    lines
        .labels
        .push(Label(Anchor::Projected(anchor), text, color));
}
