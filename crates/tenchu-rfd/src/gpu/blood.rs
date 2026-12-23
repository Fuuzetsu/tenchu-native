//! Only the range emitted by an identified effect task is recolored.
//! Both views consume the original queue with its depth and draw order.
use crate::{Draw, EffectLayer};
use glam::{Mat4, Vec3};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BloodStyle {
    Off,
    #[default]
    Original,
    OriginalHd,
    Modern,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BloodOptions {
    pub hit: BloodStyle,
    pub ground: BloodStyle,
    pub death: BloodStyle,
    pub amount: f32,
    pub death_size: f32,
    pub pigment: [f32; 3],
}

impl Default for BloodOptions {
    fn default() -> Self {
        Self {
            hit: BloodStyle::Original,
            ground: BloodStyle::Original,
            death: BloodStyle::Original,
            amount: 1.,
            death_size: 1.,
            pigment: [0.32, 0.012, 0.018],
        }
    }
}

impl Draw {
    /// Center of a world-space blood mark in the renderer's coordinates.
    pub fn blood_center(&self) -> Option<Vec3> {
        if !matches!(self.layer, EffectLayer::BloodPool | EffectLayer::BloodMark)
            || self.strides[0] != 24
            || self.streams[0].len() != 96
        {
            return None;
        }
        let mut center = Vec3::ZERO;
        for vertex in self.streams[0].chunks_exact(24) {
            center += Vec3::from_array(bytemuck::pod_read_unaligned(&vertex[..12]));
        }
        Some(center * 0.25)
    }
}

impl BloodOptions {
    pub(super) fn style(self, layer: EffectLayer) -> Option<BloodStyle> {
        let style = match layer {
            EffectLayer::BloodSpray => self.hit,
            EffectLayer::BloodMark => self.ground,
            EffectLayer::BloodPool if self.death_size <= 0. => BloodStyle::Off,
            EffectLayer::BloodPool => self.death,
            _ => return None,
        };
        Some(if self.amount <= 0. {
            BloodStyle::Off
        } else {
            style
        })
    }

    pub(super) fn adjust(
        self,
        draw: &Draw,
        projection: &mut Mat4,
        overrides: &mut u32,
    ) -> [f32; 4] {
        let Some(style) = self.style(draw.layer) else {
            return [0.; 4];
        };
        let pool = draw.layer == EffectLayer::BloodPool;
        if pool
            && self.death_size != 1.
            && let Some(center) = draw.blood_center()
        {
            *projection = *projection
                * Mat4::from_translation(center)
                * Mat4::from_scale(Vec3::splat(self.death_size))
                * Mat4::from_translation(-center);
        }
        if style != BloodStyle::Modern {
            return [0., 0., 0., self.amount];
        }
        *overrides |= 64;
        let color = if draw.layer == EffectLayer::BloodSpray {
            [0.40, 0.009, 0.018]
        } else {
            self.pigment
        };
        let [r, g, b] = if draw.device.render[74] == 0x800b {
            color.map(|v| (1. - v) * 0.16)
        } else {
            color
        };
        [r, g, b, self.amount]
    }
}

/// A retained weapon mark, evaluated on its own mesh before scene lighting.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeaponCoating {
    pub attachment: usize,
    pub amount: f32,
    pub wet: f32,
    pub flow: [f32; 3],
    pub metal_only: bool,
}
