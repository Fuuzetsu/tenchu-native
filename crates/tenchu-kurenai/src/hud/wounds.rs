use super::{HudData, Quad, number};
use crate::wounds::Wound;
use tenchu_assets::kurenai::ui::SOLID;
use tenchu_core::game::bleeding::State;

fn fill(out: &mut Vec<Quad>, xy: [f32; 4], color: [u8; 4]) {
    out.push(super::sprite(SOLID, xy, [0.; 4], color));
}

pub(super) fn bandages(out: &mut Vec<Quad>, data: &HudData, wound: &Wound, slots: usize) {
    let Some(state) = wound.state().filter(|s| s.bandages != 0) else {
        return;
    };
    let (x, y) = if slots <= 8 {
        (464. - slots as f32 * 32., 196.)
    } else {
        (464., 152.)
    };
    let selected = wound.selected();
    let mut rect = |dx: f32, dy: f32, color| fill(out, [x - dx, y - dy, x + dx, y + dy], color);
    if selected {
        rect(16., 10., [240, 164, 35, 128]);
    }
    rect(14., 9., [24, 12, 8, 112]);
    rect(12., 7., [149, 131, 107, 128]);
    rect(10., 5., [225, 216, 182, 128]);
    rect(2., 4., [142, 15, 13, 128]);
    rect(7., 1., [142, 15, 13, 128]);
    number(
        out,
        data,
        [x as i32 - 11, y as i32 + 5],
        i32::from(state.bandages),
        false,
        [128; 4],
    );
}

pub(super) fn status(out: &mut Vec<Quad>, data: &HudData, state: &State, details: bool) {
    if !state.active {
        return;
    }
    let red = [198, 22, 21, 128];
    fill(out, [157., 187., 159., 190.], red);
    fill(out, [155., 189., 161., 191.], red);
    fill(out, [153., 191., 163., 195.], red);
    fill(out, [155., 195., 161., 196.], red);
    fill(out, [155., 191., 157., 193.], [255, 184, 125, 128]);
    if !details {
        return;
    }
    if state.settings.seconds == 0 {
        // Two dashes for an open-ended wound.
        for x in [170., 178.] {
            fill(out, [x, 191., x + 6., 192.], [237, 205, 174, 128]);
        }
    } else {
        number(
            out,
            data,
            [163, 188],
            state.remaining.div_ceil(30) as i32,
            false,
            [155, 128, 105, 128],
        );
    }
}
