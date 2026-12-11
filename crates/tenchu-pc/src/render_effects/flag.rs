use super::{Surface, quad};
use tenchu_core::game::Game;

pub(super) fn draw(surfaces: &mut Vec<Surface>, game: &Game) {
    let Some([x, y]) = game.hud.flag_position(game.player()) else {
        return;
    };
    let scale = if game.hud.flag_selected() {
        1.0
    } else {
        2.0 / 3.0
    };
    let color = if game.hud.carried_flag == Some(0) {
        [0.95, 0.16, 0.12]
    } else {
        [0.20, 0.50, 1.0]
    };
    for (min, max, color) in [
        ([-7.0, -12.0], [-5.0, 12.0], [0.9, 0.85, 0.65]),
        ([-5.0, -12.0], [10.0, -2.0], color),
    ] {
        let points = [
            [min[0], min[1]],
            [max[0], min[1]],
            [min[0], max[1]],
            [max[0], max[1]],
        ]
        .map(|p| {
            [
                f32::from(x) + p[0] * scale,
                f32::from(y) + p[1] * scale,
                0.0,
            ]
        });
        surfaces.push(Surface {
            depth: 0.0,
            blend: 0,
            vertices: quad(points, [color; 4], None, 0),
        });
    }
}
