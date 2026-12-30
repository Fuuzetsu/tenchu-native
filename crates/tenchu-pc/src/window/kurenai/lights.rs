//! Optional opaque stage lighting. Kurenai computes two nearest
//! lights per actor. Preserve those slots and reuse their sources in
//! the host's separate world-space grid.
use super::{Light, Options, World, model_lights, weather::UNITS};
use crate::lighting::{self, Source, Sources};
use glam::Vec3;
use std::{borrow::Cow, ops::Range};

pub(in crate::window::kurenai) fn room_lights(
    world: &World,
    partner: bool,
) -> (Cow<'_, [Light]>, Range<usize>) {
    let mut lights = model_lights(world);
    let effects = world.display.lights.len()..lights.len();
    if partner
        && let Some(p) = &world.partner
        && world.mission.game.cutscene_status & 1 == 0
    {
        let areas = |position| {
            world
                .streaming
                .layout
                .visibility(
                    &world.stage,
                    position,
                    world.mission.game.cutscene_status,
                    world.mission.game.judgment,
                    0,
                )
                .areas
        };
        let eye = p.player.actor.position.into();
        let extra = areas(eye) & !areas(world.player.actor.position.into());
        if extra != 0 {
            for lamp in world.display.environment.lights(eye, extra) {
                // A group can match both masks. Prefer the lead copy
                // with its tick's flicker already applied.
                if !lights.iter().any(|l| {
                    l.position == lamp.position && l.flags == lamp.flags && l.radius == lamp.radius
                }) {
                    lights.to_mut().push(lamp);
                }
            }
        }
    }
    (lights, effects)
}

fn source(lamp: &Light, effect: bool, sources: &mut Sources) {
    if !lamp.is_point() || lamp.radius <= 0. {
        return;
    }
    // The stage task splits candles (0x6000), torches (0x8400) and
    // andon lanterns (0x200) into separate particle banks.
    let fire = lamp.flags & (0x6000 | 0x8400) != 0;
    let bank = if fire || effect {
        &mut sources.fires
    } else {
        &mut sources.lamps
    };
    bank.push(Source {
        name: String::new(),
        light: lighting::Light {
            flame: fire || lamp.flags & 0x300 != 0,
            emission_radius: 0.,
            position: Vec3::from(lamp.position) * UNITS,
            color: lamp.color,
            // Use the model search cutoff for the falloff boundary.
            radius: 2.5 * lamp.radius * UNITS,
        },
    });
}

impl Options {
    pub(in crate::window::kurenai) fn stage_lights(&self, world: &World) -> Vec<lighting::Light> {
        if !self.shading || !self.lighting.enabled || self.lighting.count == 0 {
            return Vec::new();
        }
        let (lamps, effects) = room_lights(world, self.split(world));
        let mut sources = Sources::default();
        for (i, lamp) in lamps.iter().enumerate() {
            source(lamp, effects.contains(&i), &mut sources);
        }
        let focus = world.player.actor.position * UNITS;
        let debug = self.debug_light.map(|l| Vec3::from(l.position) * UNITS);
        lighting::select(&self.lighting, focus, debug, sources)
            .into_iter()
            .map(|source| source.light)
            .collect()
    }
}
