use super::{draw::Fan, *};
use crate::effects::View;
use tenchu_assets::{Result, darkness::rain::Rain};

#[derive(Default, Clone, serde::Serialize, serde::Deserialize)]
pub(super) struct Drop {
    p: Vec3,
    size: f32,
}

pub(super) fn draw(
    drops: &mut [Drop],
    view: &mut View,
    tables: &Rain,
    garden: bool,
    advance: bool,
    rng: &mut Random,
    joint: impl Fn(u32) -> Result<Vec3>,
) -> Result<()> {
    let mut slot = 0;
    for _ in 0..drops.len() {
        let drop = &mut drops[slot];
        if advance {
            let [from, to] = tables.bones[rng.below(15) as usize];
            let a = joint(from)?;
            let b = joint(to)?;
            let weight = rng.unit();
            drop.p = if weight <= 0. {
                a
            } else {
                a * (1. - weight) + b * weight
            };
            drop.p.y -= rng.unit() * 20.;
            drop.size = rng.unit() * 25. + 15.;
        }
        let tile = if garden {
            4
        } else if advance {
            rng.below(4) as usize
        } else {
            0
        };
        let mut world = view.facing(drop.p);
        world[3][3] = 1.;
        let fan = Fan {
            world,
            size: drop.size * 0.33,
            uv: tables.tiles[tile],
            edge: 0x202020,
            color: 0x2a808080,
        };
        // A rejected drop uses up an iteration but leaves the pointer in place.
        if fan.draw(view, false) {
            slot += 1;
        }
    }
    Ok(())
}
