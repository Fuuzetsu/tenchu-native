//! A stage can register sliding panels for rooms it has not drawn.
//! Keep the two halves of each door together and check for the surrounding
//! structure in this viewport before adding them to the color and shadow passes.
use crate::{Command, Draw, EffectLayer};
use glam::{Mat4, Vec3};
use std::collections::BTreeMap;

#[derive(Default)]
pub(super) struct Doors([u64; 2]);

fn view(draw: &Draw) -> usize {
    usize::from(draw.device.viewport[0] != 0)
}

fn points(draw: &Draw) -> impl Iterator<Item = Vec3> + '_ {
    let stride = draw.strides[0] as usize;
    draw.indices.iter().map(move |&i| {
        let start = usize::from(i) * stride;
        Vec3::from_array(bytemuck::pod_read_unaligned(
            &draw.streams[0][start..start + 12],
        ))
    })
}

impl Doors {
    pub(super) fn skip(&self, draw: &Draw) -> bool {
        matches!(draw.layer, EffectLayer::DistantDoor(slot) if self.0[view(draw)] & (1<<slot) == 0)
    }

    pub(super) fn for_frame(commands: &[Command], enabled: bool) -> Self {
        let mut visible = Self::default();
        if !enabled {
            return visible;
        }
        let mut bounds = BTreeMap::new();
        for cmd in commands {
            if let Command::Draw(d) = cmd
                && let EffectLayer::DistantDoor(slot) = d.layer
            {
                let world = Mat4::from_cols_array_2d(&d.device.transforms[6]);
                let (low, high) = bounds
                    .entry((view(d), slot))
                    .or_insert((Vec3::MAX, Vec3::MIN));
                for v in points(d) {
                    let p = world.transform_point3(v);
                    *low = low.min(p);
                    *high = high.max(p);
                }
            }
        }
        if bounds.is_empty() {
            return visible;
        }
        for cmd in commands {
            let Command::Draw(d) = cmd else { continue };
            if d.device.shader != 0x142
                || d.device.target != 0
                || d.primitive != 6
                || d.strides[0] != 24
            {
                continue;
            }
            let side = view(d);
            let (min, max) =
                points(d).fold((Vec3::MAX, Vec3::MIN), |(a, b), v| (a.min(v), b.max(v)));
            bounds.retain(|&(eye, slot), &mut (low, high)| {
                // Allow the small gap between a panel and its jamb or track.
                let low = low - Vec3::splat(10.);
                let high = high + Vec3::splat(10.);
                if eye == side
                    && low.cmple(max).all()
                    && min.cmple(high).all()
                    && points(d).any(|p| p.cmpge(low).all() && p.cmple(high).all())
                {
                    visible.0[eye] |= 1 << slot;
                    false
                } else {
                    true
                }
            });
            if bounds.is_empty() {
                break;
            }
        }
        visible
    }
}
