//! Optional opaque stage lighting. Kurenai computes two nearest
//! lights per actor. Preserve those slots and reuse their sources in
//! the host's separate world-space grid.
use super::{Light, Options, World, model_lights, weather::UNITS};
use crate::lighting::{self, Source, Sources};
use glam::{Mat4, Vec3};
use std::{borrow::Cow, ops::Range};

pub(in crate::window::kurenai) fn room_lights(
    world: &World,
    partner: bool,
) -> (Cow<'_, [Light]>, Range<usize>) {
    let mut lights = model_lights(world);
    let effects = world.display.lights.len()..lights.len();
    if partner
        && let Some(p) = &world.partner
        && p.separate_view(&world.mission)
    {
        let remote = if let Some(bank) = p.room_lights() {
            Cow::Borrowed(bank)
        } else {
            // Old checkpoints and freshly placed actors have no saved
            // remote search. Keep the original unmodulated preview.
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
            if extra == 0 {
                return (lights, effects);
            }
            Cow::Owned(world.display.environment.lights(eye, extra))
        };
        // Groups can match both masks. Keep the lead copy on overlap.
        for lamp in remote.iter() {
            if !lights.iter().any(|l| l.same_source(lamp)) {
                lights.to_mut().push(*lamp);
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
    pub(in crate::window::kurenai) fn preview_shadows(&mut self) {
        self.shading = true;
        self.shadows = false;
        self.lighting.shadow_preview();
        self.lighting.shadows = false;
        self.lighting.directional.intensity = 0;
        self.sky.enabled = false;
    }

    pub(in crate::window::kurenai) fn stage_lights(&self, world: &World) -> Vec<lighting::Light> {
        if !self.shading
            || !self.lighting.enabled
            || self.lighting.count == 0
            || self.lighting.intensity == 0
        {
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

/// Shadow slots are shared, including in a single-view network draw.
/// Reserve the first for the movable light. Then let each camera pick
/// its nearest visible source before either gets another turn.
pub(super) fn shadow_order(
    lights: &mut [lighting::Light],
    options: &Options,
    first: (Mat4, Vec3),
    second: Option<(Mat4, Vec3)>,
) {
    let budget = lights.len().min(usize::from(options.lighting.shadow_count));
    let start = usize::from(options.debug_light.is_some());
    if start >= budget {
        return;
    }
    let camera = |(clip, eye)| (crate::renderer::Frustum::new(clip), eye);
    let first = camera(first);
    let second = second.map(camera);
    for i in start..budget {
        let (volume, eye) = if !(i - start).is_multiple_of(2) {
            second.as_ref().unwrap_or(&first)
        } else {
            &first
        };
        let nearest = lights[i..]
            .iter()
            .enumerate()
            .filter(|(_, l)| volume.contains([l.position; 2], l.radius))
            .min_by(|(_, a), (_, b)| {
                eye.distance_squared(a.position)
                    .total_cmp(&eye.distance_squared(b.position))
            });
        if let Some((offset, _)) = nearest {
            lights.swap(i, i + offset);
        }
    }
}

pub(super) fn caster_rooms(options: &Options, world: &World, scene: &super::Scenery) -> Vec<usize> {
    let resident = &world.streaming.resident;
    let mut chunks = if options.all_areas && options.camera.is_some() {
        super::areas::Areas::selection(scene, resident, world.stage.episode)
    } else {
        Vec::new()
    };
    if let Some(rooms) = super::submitted_rooms(world) {
        for (slots, mask) in rooms {
            chunks.extend(scene.visible_mask(&slots, mask));
        }
    } else if chunks.is_empty() {
        let mask = world.background_mask(world.player.actor.position.into());
        chunks.extend(scene.visible_mask(resident, mask));
    }
    chunks.sort_unstable();
    chunks.dedup();
    chunks
}
