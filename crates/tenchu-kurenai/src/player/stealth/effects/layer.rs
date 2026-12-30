use crate::math::{sin_cos, wrap};
use tenchu_assets::kurenai::ui::{Blend, Quad};

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Layer {
    pub x: f32,
    pub y: f32,
    pub pivot: [f32; 2],
    pub dx: f32,
    pub dy: f32,
    pub w: f32,
    pub h: f32,
    pub scale: f32,
    pub angle: f32,
    pub timer: i16,
    pub phase: u8,
}

pub(super) fn fixed(value: f32) -> f32 {
    (value * 16.).trunc() / 16.
}

impl Layer {
    /// tessyuXRayGetX/Y uses the quantized direction, including for a
    /// zero rotation. Screen offsets narrow before the center is added.
    pub(super) fn quad(&self, page: usize, uv: [f32; 4], offset_scale: f32) -> Quad {
        let mut q = Quad::rect(
            page,
            [-self.w, -self.h, self.w, self.h],
            uv,
            [128; 4],
            Blend::Alpha,
        );
        q.xy = q.xy.map(|[x, y]| {
            let x = (x - self.pivot[0]) * self.scale;
            let y = (y - self.pivot[1]) * self.scale;
            let radius = (x * x + y * y).sqrt();
            let (s, c) = sin_cos(wrap(wrap(crate::math::atan2(x, y)) + self.angle));
            [
                256. + fixed(self.x * offset_scale + s * radius),
                112. + fixed((self.y * offset_scale + c * radius) * 0.625),
            ]
        });
        q
    }
}
