use crate::debug::{Anchor, Label, Overlay, overlay::Builder};
use glam::{Mat4, Vec3};
use tenchu_core::{
    game::{
        Game,
        arena::{Mode, Winner},
    },
    math::Position,
};

const HUD_TOP: f32 = if cfg!(target_os = "android") {
    104.0
} else {
    60.0
};

pub(in crate::window) fn chat_top(game: &Game) -> f32 {
    let rows = game
        .roster
        .arena
        .as_ref()
        .map_or(0, |arena| match arena.summary.settings.mode {
            Mode::Escort => 1,
            Mode::TeamKingOfTheHill => 2,
            Mode::KingOfTheHill => arena.summary.players.len().min(4),
            _ => 0,
        });
    HUD_TOP
        + if rows == 0 {
            56.0
        } else {
            44.0 + rows as f32 * 36.0
        }
}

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
    let y = HUD_TOP;
    let seconds = if state.settings.time_limit == 0 {
        state.elapsed / 30
    } else {
        u32::from(state.settings.time_limit).saturating_sub(state.elapsed / 30)
    };
    let player = &state.players[local];
    let scores = if state.settings.mode == Mode::Escort {
        format!("You: {}", if player.team == 0 { "Red" } else { "Blue" })
    } else if state.settings.mode.teams() {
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
    let target = if state.settings.mode == Mode::Escort {
        String::new()
    } else {
        format!(" / {}", state.settings.score_limit)
    };
    lines.labels.push(Label(
        Anchor::TopLeft([10.0, y]),
        format!(
            "{scores}{target} · {}:{:02} · {status}",
            seconds / 60,
            seconds % 60
        ),
        [0.9; 3],
    ));
    let red = [1.0, 0.4, 0.35];
    let blue = [0.4, 0.7, 1.0];
    match state.settings.mode {
        Mode::Escort => {
            if let Some(escort) = &state.escort {
                let team = if state.settings.escort_attackers == 0 {
                    "Red"
                } else {
                    "Blue"
                };
                let color = if state.settings.escort_attackers == 0 {
                    red
                } else {
                    blue
                };
                let status = match escort.status {
                    tenchu_core::game::arena::EscortStatus::Waiting => "Waiting for escort",
                    tenchu_core::game::arena::EscortStatus::Advancing => "Advancing",
                    tenchu_core::game::arena::EscortStatus::Contested => "CONTESTED",
                    tenchu_core::game::arena::EscortStatus::Reversing => "Defenders pushing back",
                };
                lines.labels.push(Label(
                    Anchor::Progress {
                        top: y + 44.0,
                        fraction: escort.progress() as f32 / 1000.0,
                    },
                    format!(
                        "{team} escort  {}.{}% · {status}",
                        escort.progress() / 10,
                        escort.progress() % 10
                    ),
                    color,
                ));
                ring(&mut lines, escort.position, 3000.0, color);
                marker(&mut lines, matrix, escort.position, "Courier".into(), color);
                for pair in escort.route.windows(2) {
                    lines.line(
                        point(pair[0]) - Vec3::Y * 40.0,
                        point(pair[1]) - Vec3::Y * 40.0,
                        color.map(|c| c * 0.7),
                    );
                }
                if let Some(&goal) = escort.route.last() {
                    marker(&mut lines, matrix, goal, "Escort goal".into(), color);
                }
            }
        }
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
            let leaders: Vec<(String, i32, [f32; 3])> = if state.settings.mode.teams() {
                (0..2)
                    .map(|t| {
                        (
                            if t == 0 { "Red".into() } else { "Blue".into() },
                            state.team_scores[t],
                            if t == 0 { red } else { blue },
                        )
                    })
                    .collect()
            } else {
                let mut slots: Vec<_> = (0..state.players.len()).collect();
                slots.sort_by_key(|&s| std::cmp::Reverse(state.players[s].score));
                slots
                    .into_iter()
                    .take(4)
                    .map(|s| {
                        (
                            name(s).into(),
                            state.players[s].score,
                            if s == local {
                                [0.5, 1.0, 0.7]
                            } else {
                                [0.9; 3]
                            },
                        )
                    })
                    .collect()
            };
            for (index, (name, score, color)) in leaders.into_iter().enumerate() {
                lines.labels.push(Label(
                    Anchor::Progress {
                        top: y + 44.0 + index as f32 * 36.0,
                        fraction: score as f32 / f32::from(state.settings.score_limit),
                    },
                    format!("{name}  {score} / {}", state.settings.score_limit),
                    color,
                ));
            }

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
                        format!("You are It · {}", state.settings.tag_rule.name())
                    } else {
                        format!("Keep away from {}", name(slot))
                    },
                    [1.0, 0.8, 0.4],
                ));
            }
        }
        _ => {}
    }
    let mut overlay = lines.finish();
    if state.settings.mode == Mode::CaptureTheFlag {
        let mut items = Builder::new(matrix, aspect, false);
        for (team, flag) in state.flags.iter().enumerate() {
            let color = if team == 0 { red } else { blue };
            let base =
                point(flag.position) - Vec3::Y * if flag.carrier.is_some() { 1800.0 } else { 0.0 };
            let top = base - Vec3::Y * 1200.0;
            items.line(base, top, [0.85; 3]);
            items.surface(
                [
                    top,
                    top + Vec3::X * 800.0,
                    top + Vec3::Y * 550.0,
                    top + Vec3::new(800.0, 550.0, 0.0),
                ],
                color,
            );
        }
        overlay.geometry.append(items.finish().geometry);
    }
    overlay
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
    let top = base - Vec3::Y * 3200.0;
    lines.line(base, top, color.map(|c| c * 0.65));
    let diamond = [
        top - Vec3::Y * 250.0,
        top + Vec3::X * 250.0,
        top + Vec3::Y * 250.0,
        top - Vec3::X * 250.0,
    ];
    for edge in 0..4 {
        lines.line(diamond[edge], diamond[(edge + 1) % 4], color);
    }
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

pub(in crate::window) fn players(
    game: &Game,
    names: &[String],
    local: usize,
    matrix: Mat4,
    aspect: f32,
    eye: Vec3,
    surfaces: &crate::visuals::surfaces::Surfaces,
) -> Vec<Label> {
    let projection = Builder::new(matrix, aspect, false);
    let mut labels = Vec::new();
    let state = game.roster.arena.as_ref().map(|s| &s.summary);
    let view = game.selected_player();
    let local_eye = point(game.player().position) - Vec3::Y * 1500.0;
    for slot in 0..game.player_count() {
        if !game.coop_connected(slot) {
            continue;
        }
        let actor = game.roster.get(game.player_actor(slot).unwrap());
        if actor.health <= 0 {
            continue;
        }
        let friend = state.is_none_or(|s| s.teammates(local, slot));
        let team = state
            .filter(|s| s.settings.mode.teams())
            .map(|s| s.players[slot].team);
        let color = team.map_or([0.55, 0.9, 1.0], |t| {
            if t == 0 {
                [1.0, 0.4, 0.35]
            } else {
                [0.4, 0.7, 1.0]
            }
        });
        let name = names.get(slot).map_or("Ninja", String::as_str);
        if friend && game.hud.map.mode >= 2 {
            let [x, y] = tenchu_core::hud::map::project(
                actor.position,
                game.mission.map_placement,
                &game.math,
            );
            let at = [
                0.5 + f32::from(x) / (240.0 * aspect),
                0.5 + f32::from(y) / 240.0,
            ];
            labels.push(Label(
                Anchor::SmallProjected(at),
                format!("◆ {name}"),
                color,
            ));
        }
        if slot == view {
            continue;
        }
        let target = point(actor.position) - Vec3::Y * 1400.0;
        if !friend && !clear_view(surfaces, eye, local_eye, target) {
            continue;
        }
        let show_name = friend || state.is_none_or(|s| s.settings.enemy_names);
        let show_health = friend || state.is_none_or(|s| s.settings.enemy_health);
        let text = match (show_name, show_health) {
            (true, true) => format!("{name} · {} HP", actor.health),
            (true, false) => name.to_owned(),
            (false, true) => format!("{} HP", actor.health),
            _ => continue,
        };
        if let Some(at) = projection.project(point(actor.position) - Vec3::Y * 2100.0) {
            labels.push(Label(Anchor::Projected(at), text, color));
        }
    }
    labels
}

fn clear_view(
    surfaces: &crate::visuals::surfaces::Surfaces,
    camera: Vec3,
    player: Vec3,
    target: Vec3,
) -> bool {
    !surfaces.blocked(camera, target) && !surfaces.blocked(player, target)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn enemy_labels_need_both_camera_and_player_line_of_sight() {
        use bytemuck::Zeroable;
        let wall = crate::visuals::surfaces::Surfaces::new(
            &[
                Vec3::new(0.0, -5000.0, -5000.0),
                Vec3::new(0.0, 5000.0, -5000.0),
                Vec3::new(0.0, 0.0, 5000.0),
            ]
            .map(|p| crate::render_mesh::Vertex {
                position: p.to_array(),
                ..crate::render_mesh::Vertex::zeroed()
            }),
        );
        let a = Vec3::new(-1000.0, 0.0, 0.0);
        let b = -a;
        assert!(!clear_view(&wall, a, a, b));
        assert!(
            !clear_view(&wall, b, a, b * 2.0),
            "camera peeking must not reveal a hidden enemy"
        );
        assert!(clear_view(&wall, a, a * 2.0, a * 3.0));
    }

    #[test]
    #[ignore = "requires TENCHU_DISC; checks actual painted HUD bounds without a window or GPU"]
    fn objective_scores_clear_status_and_chat_at_all_viewport_sizes() {
        let disc = std::env::var_os("TENCHU_DISC").unwrap();
        let assets =
            tenchu_assets::game::GameAssets::open(crate::source::open_disc(disc.as_ref()).unwrap())
                .unwrap();
        let names = ["Kage", "Yuki", "Ren", "Sora"].map(String::from);
        for mode in [Mode::KingOfTheHill, Mode::TeamKingOfTheHill, Mode::Escort] {
            let mut game = crate::session::Options::default().load(&assets).unwrap();
            game.enable_coop(4).unwrap();
            game.configure_arena(tenchu_core::game::arena::Settings {
                mode,
                protection_seconds: 0,
                ..Default::default()
            })
            .unwrap();
            let mut labels = overlay(&game, &names, 0, Mat4::IDENTITY, 16.0 / 9.0).labels;
            labels.retain(|Label(anchor, _, _)| {
                matches!(anchor, Anchor::TopLeft(_) | Anchor::Progress { .. })
            });
            for line in 0..3 {
                labels.push(Label(
                    Anchor::TopLeft([10.0, chat_top(&game) + line as f32 * 22.0]),
                    format!("[23:15:00] Ninja: chat message {line}"),
                    [1.0; 3],
                ));
            }
            for [width, height] in [
                [3840.0, 2160.0],
                [1280.0, 720.0],
                [853.0, 480.0],
                [640.0, 360.0],
            ] {
                let context = egui::Context::default();
                let output = context.run(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(width, height),
                        )),
                        ..Default::default()
                    },
                    |ctx| crate::debug::overlay::paint_labels(ctx, &labels),
                );
                let bounds: Vec<_> = output
                    .shapes
                    .iter()
                    .filter_map(|shape| match &shape.shape {
                        egui::Shape::Text(text) => Some(text.visual_bounding_rect().expand(3.0)),
                        _ => None,
                    })
                    .collect();
                assert_eq!(bounds.len(), labels.len());
                for (i, first) in bounds.iter().enumerate() {
                    for second in &bounds[i + 1..] {
                        assert!(
                            !first.intersects(*second),
                            "{mode:?}, {width}x{height}: {first:?} overlaps {second:?}"
                        );
                    }
                }
            }
        }
    }
}
