use crate::settings::{self, BloodStyle};
use tenchu_rfd::gpu;

fn style(value: BloodStyle) -> gpu::BloodStyle {
    match value {
        BloodStyle::Off => gpu::BloodStyle::Off,
        BloodStyle::Original => gpu::BloodStyle::Original,
        BloodStyle::OriginalHd => gpu::BloodStyle::OriginalHd,
        BloodStyle::Modern => gpu::BloodStyle::Modern,
    }
}

pub(super) fn options(blood: &settings::Blood) -> gpu::BloodOptions {
    let [r, g, b, mode] = settings::blood_palette::uniform(blood, [64. / 255., 0., 0.]);
    gpu::BloodOptions {
        hit: style(blood.hit),
        ground: style(blood.ground),
        death: style(blood.death),
        amount: f32::from(blood.amount) / 100.,
        death_size: f32::from(blood.death_size) / 100.,
        pigment: if mode == 0. {
            gpu::BloodOptions::default().pigment
        } else {
            [r, g, b]
        },
    }
}
