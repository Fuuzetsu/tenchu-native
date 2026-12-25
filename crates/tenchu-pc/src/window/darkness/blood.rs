mod bodies;
pub(super) use bodies::BodyStains;
mod severed;
mod weapons;
use super::{Game, weather};
use crate::{
    render_mesh::{self, Vertex},
    renderer::darkness::{Scene, UNITS},
    settings::{self, BloodStyle},
    visuals::blood::{Blood, SurfacePool},
};
use glam::{Mat3, Mat4, Vec3};
use std::{collections::BTreeMap, sync::Arc};
use tenchu_assets::texture::Image;
use tenchu_rfd::{
    BloodPatch,
    gpu::{self, Particle},
};

fn style(value: BloodStyle) -> gpu::BloodStyle {
    match value {
        BloodStyle::Off => gpu::BloodStyle::Off,
        BloodStyle::Original => gpu::BloodStyle::Original,
        BloodStyle::OriginalHd => gpu::BloodStyle::OriginalHd,
        BloodStyle::Modern => gpu::BloodStyle::Modern,
    }
}

fn options(blood: &settings::Blood) -> gpu::BloodOptions {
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

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Stains {
    #[serde(skip)]
    motion: Option<Arc<tenchu_rfd::Deformations>>,
    stage: Option<i32>,
    time: u32,
    #[serde(skip)]
    contacts: weather::Contacts,
    #[serde(with = "crate::savestate::json")]
    settings: settings::Blood,
    blood: Blood,
    weapons: weapons::Weapons,
    bodies: bodies::Bodies,
    bursts: severed::Bursts,
    patches: Vec<BloodPatch>,
    seen: BTreeMap<u32, u16>,
    cleared: u32,
    players: [Option<u64>; tenchu_rfd::arena::MAX_PLAYERS],
}

// Use the shared decal path with a local UV square. The page identifies
// the orientation in the Xbox atlas, including the four death pool tiles.
fn tile(index: u8) -> Image {
    Image {
        page: index.into(),
        palette: 0,
        uv: [0; 2],
        size: [256; 2],
    }
}

impl Stains {
    pub(super) fn capture<C: tenchu_assets::checkpoint::Capture>(
        &self,
        out: &mut C,
    ) -> std::result::Result<(), C::Error> {
        let Self {
            motion: _,
            stage,
            time,
            contacts: _,
            settings,
            blood,
            weapons,
            bodies,
            bursts,
            patches,
            seen,
            cleared,
            players,
        } = self;
        out.value(&(stage, time, crate::savestate::json::Borrowed(settings)))?;
        blood.capture(out)?;
        out.value(&(weapons, bodies, bursts, patches, seen, cleared, players))
    }

    pub fn clear(&mut self) {
        self.blood.clear();
        self.bursts.clear();
        self.bodies = bodies::Bodies::default();
        if let Some(patch) = self.patches.last() {
            self.cleared = self.cleared.max(patch.id);
        }
    }

    #[cfg(test)]
    pub fn advance(&mut self, game: &Game, s: &settings::Blood) {
        self.advance_with_motion(game, s, None);
    }

    #[cfg(test)]
    pub(super) fn body_hits(&mut self, game: &Game, wounds: &[tenchu_rfd::Wound]) {
        self.bodies.advance(
            game,
            &mut self.blood,
            &self.settings,
            wounds,
            self.motion.as_deref(),
        );
    }

    pub fn advance_with_motion(
        &mut self,
        game: &Game,
        s: &settings::Blood,
        motion: Option<&Arc<tenchu_rfd::Deformations>>,
    ) {
        let state = game.state();
        let weapons = s.weapons && s.amount != 0;
        let enabled = matches!(state.mode, 3 | 5) && s.active();
        if self.stage.is_some()
            && (!enabled || self.stage != Some(state.stage) || state.unpaused < self.time)
        {
            *self = Self::default();
        }
        if !enabled {
            return;
        }
        let moved = match (&self.motion, motion) {
            (None, None) => false,
            (Some(old), Some(new)) => !Arc::ptr_eq(old, new),
            _ => true,
        };
        if moved {
            self.motion = motion.cloned();
        }
        if self.active(s) && self.time == state.unpaused {
            if moved && (s.wounds() || s.gush(false)) {
                self.bodies
                    .advance(game, &mut self.blood, s, &[], self.motion.as_deref());
            }
            return;
        }
        let fresh = self.stage.is_none() || self.time != state.unpaused;
        let step = self.stage.is_none() || self.time / 2 != state.unpaused / 2;
        self.stage = Some(state.stage);
        self.time = state.unpaused;
        let tick = u64::from(self.time) / 2;
        self.bodies.track(game, &mut self.blood, s);
        game.blood_patches(&mut self.patches);
        let players = weather::players(game);
        if self.seen.is_empty()
            && self.patches.is_empty()
            && self.contacts.empty()
            && self.blood.weapon_parts().next().is_none()
            && self.blood.attached_parts().next().is_none()
            && self.blood.wound_parts().next().is_none()
            && self.blood.gush_parts().next().is_none()
            && (game.wounds().is_empty() || !(s.wounds() || s.gush(false)))
            && (!s.severed_bleeding() || game.separations().is_empty())
            && !self.blood.has_drops()
            && !(weapons && game.weapons().iter().any(|w| w.bleeding))
            && players.iter().all(|p| p.health > 0.)
        {
            self.settings = *s;
            return;
        }
        self.contacts.update(game, true, s.water());
        let ground = &self.contacts.surfaces;
        let water_changed = self.settings.water() != s.water();
        let pools_changed = self
            .blood
            .ground_tick(tick, ground, &[tile(0), tile(4), tile(8)], s);
        if fresh {
            self.bursts.advance(game, s, &mut self.blood, ground);
        } else if !s.severed_bleeding() {
            self.bursts.clear();
        }
        let marks_changed = self.settings.ground_changed(s);
        self.settings = *s;
        self.seen.retain(|id, _| {
            let present = self.patches.binary_search_by_key(id, |p| p.id).is_ok();
            if !present {
                self.blood.forget_surface_pool(*id as usize);
            }
            present
        });
        for p in &self.patches {
            if p.id <= self.cleared {
                continue;
            }
            let age = if p.pool { p.age.min(31) } else { 1 };
            let changed = if p.pool { pools_changed } else { marks_changed };
            let previous = self.seen.insert(p.id, age);
            if previous == Some(age) && !changed && !water_changed {
                continue;
            }
            let corners = p.corners.map(|p| p * UNITS);
            let started = tick.saturating_sub(u64::from(p.age.saturating_sub(1)) / 2);
            if s.water()
                && ground.contains(render_mesh::WATER)
                && (!p.pool || s.death != BloodStyle::Off && s.death_size != 0)
            {
                let center = corners.iter().copied().sum::<Vec3>() * 0.25;
                // Growing pools submit the same patch each tick. Only its
                // first contact starts a cloud.
                if previous.is_none() || water_changed {
                    let radius = if p.pool {
                        f32::from(s.death_size) * 1.5
                    } else {
                        90.
                    };
                    if self.blood.water_contact(
                        ground,
                        center,
                        radius * (f32::from(s.amount) / 100.).sqrt(),
                        started,
                    ) {
                        continue;
                    }
                } else if ground.water_at(center).is_some() {
                    continue;
                }
            }
            if p.pool {
                self.blood.surface_pool(
                    ground,
                    SurfacePool {
                        id: p.id as usize,
                        player: false,
                        corners,
                        image: tile(p.tile),
                        finished: age == 31,
                        tick: tick.saturating_sub(u64::from(p.age.saturating_sub(31)) / 2),
                    },
                );
            } else {
                self.blood.ground_stamp(
                    ground,
                    corners,
                    tile(p.tile),
                    started,
                    Some(corners[0].distance(corners[1]) * 0.5),
                );
            }
        }
        if weapons {
            self.weapons.advance(game, &mut self.blood, tick, step);
        } else {
            self.weapons = weapons::Weapons::default();
        }
        if s.wounds() || s.gush(false) {
            self.bodies.advance(
                game,
                &mut self.blood,
                s,
                if fresh { game.wounds() } else { &[] },
                self.motion.as_deref(),
            );
        } else {
            self.bodies = bodies::Bodies::default();
        }
        if step
            && (self.blood.wound_parts().next().is_some()
                || self.blood.gush_parts().next().is_some()
                || self.blood.has_drops())
        {
            let emitters = self.bodies.emitters(&self.blood);
            self.blood.advance_wounds(
                tick,
                &emitters,
                &self.contacts.surfaces,
                &[tile(0), tile(4), tile(8)],
            );
        }
        self.players(game, tick, pools_changed);
        if s.footprints || s.smears {
            let feet = game
                .feet()
                .iter()
                .filter(|_| s.footprints)
                .map(weather::foot_contact)
                .collect();
            let bodies = game
                .actors()
                .iter()
                .filter(|a| s.smears && a.alert == 16 && a.state & 0x8000 != 0 && a.health <= 0.)
                .map(|a| (a.slot as usize, Vec3::from_array(a.position) * UNITS))
                .collect();
            self.blood
                .trail_tick(tick, &self.contacts.surfaces, feet, bodies);
        }
    }

    fn active(&self, s: &settings::Blood) -> bool {
        self.stage.is_some() && self.settings == *s
    }

    /// Suppress only the Xbox marks replaced by diffusion. In Original
    /// mode other marks in the same queue still use the game renderer.
    pub fn submerged(&self, game: &Game, s: &settings::Blood) -> Vec<usize> {
        use tenchu_rfd::{Command, EffectLayer};
        if !s.water()
            || !self.active(s)
            || !self.contacts.surfaces.contains(render_mesh::WATER)
            || s.retained_ground() && s.custom_death(false)
        {
            return Vec::new();
        }
        game.frame()
            .commands
            .iter()
            .enumerate()
            .filter_map(|(i, cmd)| {
                let Command::Draw(draw) = cmd else {
                    return None;
                };
                match draw.layer {
                    EffectLayer::BloodMark if !s.retained_ground() => {}
                    EffectLayer::BloodPool if !s.custom_death(false) => {}
                    _ => return None,
                }
                let center = draw.blood_center()? * Vec3::new(UNITS, -UNITS, UNITS);
                self.contacts.surfaces.water_at(center).map(|_| i)
            })
            .collect()
    }

    pub fn weapon_coatings(
        &self,
        game: &Game,
        s: &settings::Blood,
        alpha: f32,
    ) -> Vec<gpu::WeaponCoating> {
        if !s.weapons || !self.active(s) {
            return Vec::new();
        }
        self.weapons
            .coatings(game, &self.blood, s.weapon_metal_only, alpha)
    }

    pub fn options(&self, s: &settings::Blood) -> gpu::BloodOptions {
        let mut options = options(s);
        if self.active(s) {
            if s.retained_ground() {
                options.ground = gpu::BloodStyle::Off;
            }
            if s.custom_death(false) {
                options.death = gpu::BloodStyle::Off;
            }
        }
        options
    }

    // The regular defeat task waits until the drop is finished. For the
    // optional player pool, follow the grounded half of the fall animation.
    fn players(&mut self, game: &Game, tick: u64, changed: bool) {
        for (index, player) in weather::players(game).iter().enumerate() {
            let start = &mut self.players[index];
            let id = usize::MAX - index;
            if !self.settings.custom_death(true)
                || player.maximum <= 0.
                || player.health > 0.
                || player.action != 23
                || player.phase != 4
                || player.state & 0x80 == 0
            {
                if start.take().is_some() {
                    self.blood.forget_surface_pool(id);
                }
                continue;
            }
            if start.is_none() && player.state & 1 == 0 {
                continue;
            }
            let age = tick - *start.get_or_insert(tick);
            if age > 39 && !changed {
                continue;
            }
            let center = Vec3::from_array(player.position) * UNITS;
            let radius = ((age.min(39) + 21) * 10) as f32;
            let corners = [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)]
                .map(|(x, z)| center + Vec3::new(x * radius, 0., z * radius));
            self.blood.surface_pool(
                &self.contacts.surfaces,
                SurfacePool {
                    id,
                    player: true,
                    corners,
                    image: tile(12),
                    finished: false,
                    tick,
                },
            );
        }
    }

    pub fn append(
        &self,
        game: &Game,
        s: &settings::Blood,
        (view, half): (Mat4, usize),
        decals: Option<&mut gpu::Decals>,
        out: &mut Vec<Particle>,
    ) {
        if !self.active(s) {
            return;
        }
        let projection = Scene::projection(view);
        let gpu = options(s);
        particles(
            game,
            gpu,
            Some(projection),
            &self.blood.pool_geometry().vertices,
            true,
            out,
        );
        if s.water() {
            let mut water = self
                .blood
                .water_geometry(&self.contacts.surfaces, (self.time & 1) as f32 * 0.5);
            if s.ground == BloodStyle::Modern {
                for v in &mut water.vertices {
                    v.color = gpu.pigment;
                }
            }
            particles(game, gpu, Some(projection), &water.vertices, false, out);
        }
        let mut vertices = Vec::new();
        if let Some(decals) = decals {
            self.blood.append_temporary_ground(&mut vertices);
            if self.blood.body_marks().next().is_some() {
                decals.bodies[half] = Some(out.len());
            }
            // The STAIN material is also used by airborne original-style
            // drops. Only terrain projections need a visible receiver.
            particles(game, gpu, Some(projection), &vertices, true, out);
            vertices.clear();
        } else {
            bodies::Bodies::append(
                game,
                &self.blood,
                half,
                self.motion.as_deref(),
                &mut vertices,
            );
            if s.weapons {
                self.weapons.append(&self.blood, half, &mut vertices);
            }
        }
        let basis = Scene::billboard(projection);
        if self.blood.has_drops() {
            self.blood
                .append_facing_drops(basis, 1., tile(0), &mut vertices);
        }
        particles(game, gpu, Some(projection), &vertices, false, out);
        self.bursts.append(s, projection, basis, out);
    }
}

fn particles(
    game: &Game,
    gpu: gpu::BloodOptions,
    projection: Option<Mat4>,
    vertices: &[Vertex],
    contact: bool,
    out: &mut Vec<Particle>,
) {
    for face in vertices.chunks_exact(3) {
        let clips = [0, 1, 2].map(|i| {
            let position = Vec3::from_array(face[i].position).extend(1.);
            projection.map_or(position, |matrix| matrix * position)
        });
        if projection.is_some()
            && (clips.iter().all(|p| p.z < 0.)
                || clips.iter().all(|p| p.z > p.w)
                || clips.iter().all(|p| p.x < -p.w)
                || clips.iter().all(|p| p.x > p.w)
                || clips.iter().all(|p| p.y < -p.w)
                || clips.iter().all(|p| p.y > p.w))
        {
            continue;
        }
        let flags = face[0].flags;
        if flags & render_mesh::WEAPON_COAT != 0 {
            for (v, clip) in face.iter().zip(clips) {
                out.push(Particle {
                    clip: clip.to_array(),
                    color: [v.opacity, 1., v.color[2], gpu.amount],
                    uv: [v.color[0], v.color[1]],
                    material: Particle::WEAPON,
                });
            }
            continue;
        }
        let textured = face[0].flags & render_mesh::TEXTURED != 0;
        let atlas = textured.then(|| game.blood_uv(face[0].page as u8));
        for (v, clip) in face.iter().zip(clips) {
            let (material, uv, [r, g, b]) = if let Some(a) = atlas {
                let [x, y] = v.uv.map(|c| c / 255.);
                let uv = std::array::from_fn(|i| {
                    a[0][i] + x * (a[1][i] - a[0][i]) + y * (a[2][i] - a[0][i])
                });
                let texture = if v.flags & render_mesh::BLOOD_HD != 0 {
                    Particle::BLOOD_HD
                } else {
                    Particle::BLOOD
                };
                (texture, uv, [64. / 255., 0., 0.])
            } else if flags & render_mesh::BLOOD_HD != 0 {
                (Particle::ROUND, v.uv, v.color)
            } else if flags & render_mesh::STAIN == 0 {
                let style = if flags & render_mesh::SOFT != 0 {
                    Particle::SOFT
                } else {
                    Particle::SOLID
                };
                (style, v.uv, v.color)
            } else if v.flags & render_mesh::SOFT != 0 {
                (Particle::STAIN, [v.color[0], v.color[1]], gpu.pigment)
            } else {
                (Particle::SOLID, [0.; 2], gpu.pigment)
            };
            out.push(Particle {
                clip: clip.to_array(),
                color: [r, g, b, v.opacity * gpu.amount],
                uv,
                material: if contact {
                    material | Particle::CONTACT
                } else {
                    material
                },
            });
        }
    }
}

#[derive(Default)]
pub(super) struct Ground {
    style: gpu::BloodOptions,
    pages: BTreeMap<usize, (Arc<Vec<Vertex>>, gpu::DecalPage)>,
}

impl Ground {
    pub fn prepare(
        &mut self,
        device: &wgpu::Device,
        game: &Game,
        stains: &Stains,
        settings: &settings::Blood,
        views: [Option<Mat4>; 2],
    ) -> gpu::Decals {
        if !stains.active(settings) || views == [None; 2] {
            self.pages.clear();
            return gpu::Decals::default();
        }
        let style = options(settings);
        if style != self.style {
            self.style = style;
            self.pages.clear();
        }
        let mut previous = std::mem::take(&mut self.pages);
        let mut pages = Vec::new();
        for (page, _) in stains.blood.projected_pages() {
            if page.is_empty() {
                continue;
            }
            // Hold the source Arc so a changed or evicted page cannot reuse its key.
            let key = Arc::as_ptr(page) as usize;
            let entry = previous.remove(&key).unwrap_or_else(|| {
                let mut vertices = Vec::with_capacity(page.len());
                particles(game, style, None, page, true, &mut vertices);
                (page.clone(), gpu::DecalPage::new(device, &vertices))
            });
            pages.push(entry.1.clone());
            self.pages.insert(key, entry);
        }
        gpu::Decals {
            views: views.map(|v| v.map(Scene::projection)),
            pages,
            bodies: [None; 2],
        }
    }
}
