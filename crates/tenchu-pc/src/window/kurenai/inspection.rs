//! Actor edits and overlays. Builder clips against ordinary 0..1 depth while
//! Kurenai's renderer uses a reversed GS Z buffer.
use super::super::graphics::{self, WireVertex};
use super::{Graphics, Session};
use crate::debug::{self, Anchor, Debug, Label, inspection::Scene, overlay::Builder};
use glam::{Mat4, Vec3};
use tenchu_kurenai::{combat::Hit, ground::Ground, world::World};

type Color = [f32; 3];

pub(super) fn ring(b: &mut Builder, center: Vec3, x: Vec3, z: Vec3, color: Color) {
    let mut previous = center + x;
    for i in 1..=20 {
        let (s, c) = (i as f32 * std::f32::consts::TAU / 20.).sin_cos();
        let next = center + x * c + z * s;
        b.line(previous, next, color);
        previous = next;
    }
}

fn tube(b: &mut Builder, start: Vec3, end: Vec3, r: f32, color: Color) {
    let axis = (end - start).try_normalize().unwrap_or(Vec3::Y);
    let x = axis.any_orthonormal_vector();
    let z = axis.cross(x);
    for center in [start, end] {
        ring(b, center, x * r, z * r, color);
    }
    for off in [x, -x, z, -z] {
        b.line(start + off * r, end + off * r, color);
    }
}

fn shape(b: &mut Builder, hit: Hit, color: Color) {
    match hit {
        Hit::None => {}
        Hit::Cylinder {
            center,
            offset,
            height,
            radius,
        } => {
            let a = center + offset;
            tube(b, a, a + Vec3::Y * height, radius, color);
        }
        Hit::Sphere { center, radius } => {
            for (x, z) in [(Vec3::X, Vec3::Z), (Vec3::X, Vec3::Y), (Vec3::Y, Vec3::Z)] {
                ring(b, center, x * radius, z * radius, color);
            }
        }
        Hit::Vector { start, end, radius } => {
            b.line(start, end, color);
            if radius > 0. {
                tube(b, start, end, radius, color);
            }
        }
        Hit::Box { center, extent } => b.box_at(center - extent, center + extent, color),
    }
}

fn hitboxes(b: &mut Builder, w: &World) {
    let combat = &w.mission.combat;
    for actor in combat
        .players
        .iter()
        .flatten()
        .chain(&combat.targets)
        .chain(&combat.spikes)
        .chain(&combat.breakables)
    {
        shape(b, actor.body, [0., 0.9, 1.]);
        for (slot, hit) in actor.strike.slots.iter().zip(actor.strike.hits) {
            if slot.as_ref().is_some_and(|s| s.shape != 0) {
                shape(b, hit, [1., 0.6, 0.]);
            }
        }
    }
}

fn sight(b: &mut Builder, w: &World, d: &Debug, index: usize) {
    use tenchu_kurenai::{collision::sight_limit, enemy::SightStance};
    let stance = match d.sight_stance {
        1 => SightStance::Stand,
        2 => SightStance::Sneak,
        _ => SightStance::Player,
    };
    let player = w
        .partner
        .as_deref()
        .filter(|p| index == 1 && p.visible)
        .map_or(&w.player, |p| &p.player);
    for slot in 0..w.roster.slot_count() {
        let Some(e) = w.roster.get(slot) else {
            continue;
        };
        let c = &e.unit.actor;
        if e.state.sleep || c.life < 1. || c.flags & 0x4000 != 0 || e.state.retire_step.is_some() {
            continue;
        }
        let Some(s) = e.sight(&w.data, &w.mission, player, stance) else {
            continue;
        };
        let visible = s.sees(&w.stage);
        if d.inspect_actor && c.id == d.selected_actor {
            let state = if s.hidden {
                "hidden"
            } else if visible {
                "clear"
            } else if s.target.is_some() {
                "blocked"
            } else {
                "outside"
            };
            b.labels.push(Label(
                Anchor::TopLeft([10., 100.]),
                format!(
                    "P{} sight   {:.1} / {:.1} m   {state}",
                    index + 1,
                    s.distance * 0.01,
                    s.range * 0.01
                ),
                [0.9, 0.9, 0.7],
            ));
        }
        if s.range <= 0. {
            continue;
        }
        let color = if visible {
            [1., 0.3, 0.18]
        } else if s.hidden {
            [0.65; 3]
        } else {
            [1., 0.88, 0.25]
        };
        // Horizontal and vertical sections through the eye. Each sample
        // uses the ground grid and the same face filters as the sight test.
        for (width, steps, level) in [(s.horizontal, 32, true), (s.vertical, 12, false)] {
            let mut last = None;
            for i in 0..=steps {
                let angle = width * (2. * i as f32 / steps as f32 - 1.);
                let (yaw, pitch) = if level {
                    (s.facing + angle, 0.)
                } else {
                    (s.facing, angle)
                };
                let (x, z) = yaw.sin_cos();
                let (y, flat) = pitch.sin_cos();
                let ray = Vec3::new(x * flat, y, z * flat) * s.range;
                let end = sight_limit(&w.stage, s.eye, ray);
                if let Some(p) = last {
                    b.line(p, end, color);
                }
                if i % (steps / 4) == 0 {
                    b.line(s.eye, end, color);
                }
                last = Some(end);
            }
        }
        if let Some(target) = s.target {
            if visible {
                b.line(s.eye, target, [1., 0.1, 0.1]);
            } else {
                b.line(
                    s.eye,
                    sight_limit(&w.stage, s.eye, target - s.eye),
                    [0.4, 0.75, 1.],
                );
            }
        }
    }
}

fn patrols(b: &mut Builder, w: &World) {
    let ground = Ground::new(&w.stage);
    for i in 0..w.roster.slot_count() {
        let Some(e) = w.roster.get(i) else { continue };
        let Some(route) = w
            .roster
            .layout
            .placements
            .get(e.state.placement)
            .and_then(|row| row.routes.get(usize::from(e.state.patrol.route)))
        else {
            continue;
        };
        let mut last = None;
        for command in &route.commands {
            if matches!(command.code, 5 | 11) {
                let mut p = Vec3::new(
                    f32::from(command.x) * 10.,
                    e.unit.actor.position.y,
                    f32::from(command.z) * 10.,
                );
                let h = ground.height(p);
                if h.attribute.is_some() {
                    p.y = h.y;
                }
                p.y -= 10.;
                if let Some(a) = last {
                    b.line(a, p, [0.45, 1., 0.45]);
                }
                b.line(p, p - Vec3::Y * 40., [1., 1., 0.35]);
                last = Some(p);
            }
            if command.flags & 2 != 0 {
                break;
            }
        }
    }
}

const RANGE: f32 = 2000.;

fn terrain(b: &mut Builder, w: &World, eye: Vec3) {
    let ground = Ground::new(&w.stage);
    for bank in &w.stage.ground {
        let [left, top] = bank.origin;
        let s = bank.spacing;
        let x0 = ((eye.x - left - RANGE) / s).floor() as usize;
        let z0 = ((top - eye.z - RANGE) / s).floor() as usize;
        let x1 = (((eye.x - left + RANGE) / s).ceil() as usize).min(bank.dimensions[0]);
        let z1 = (((top - eye.z + RANGE) / s).ceil() as usize).min(bank.dimensions[1]);
        for z in z0..z1 {
            for x in x0..x1 {
                let p = Vec3::new(
                    left + (x as f32 + 0.5) * s,
                    eye.y,
                    top - (z as f32 + 0.5) * s,
                );
                if let Some(quad) = ground.quad(p) {
                    let [a, right, lower, _] = quad.vertices;
                    if a.x != left + x as f32 * s || a.z != top - z as f32 * s {
                        continue;
                    }
                    let color = if ground.height(p).attribute.is_some() {
                        [0.25, 0.82, 0.42]
                    } else {
                        [1., 0.4, 0.25]
                    };
                    b.line(a, right, color);
                    b.line(a, lower, color);
                    b.line(right, lower, color);
                }
            }
        }
    }
    for group in &w.stage.groups {
        if group.flags & 0x10 != 0
            || eye.distance(Vec3::from(group.sphere.center)) > RANGE + group.sphere.radius
        {
            continue;
        }
        for face in &group.faces {
            if eye.distance(Vec3::from(face.sphere.center)) > RANGE + face.sphere.radius {
                continue;
            }
            let [a, c, d] = face.vertices.map(Vec3::from);
            let color = if group.flags & 0x40 != 0 {
                [1., 0.75, 0.12]
            } else {
                [0.27, 0.54, 1.]
            };
            b.line(a, c, color);
            b.line(c, d, color);
            b.line(d, a, color);
        }
    }
}

fn events(b: &mut Builder, w: &World, eye: Vec3) {
    let Some(grid) = w.stage.events.get(1) else {
        return;
    };
    let (low, high) = (eye - Vec3::splat(RANGE), eye + Vec3::splat(RANGE));
    for area in grid.regions(|id| id > 0) {
        let mut min = Vec3::from(area.low);
        let mut max = Vec3::from(area.high);
        if min.cmpgt(high).any() || max.cmplt(low).any() {
            continue;
        }
        min.y = min.y.max(low.y);
        max.y = max.y.min(high.y);
        b.box_at(min, max, [1., 0.4, 0.78]);
    }
}

fn actors(b: &mut Builder, w: &World, d: &Debug) {
    for a in w.actors() {
        let selected = a.id == d.selected_actor;
        if d.labels
            && let Some(xy) = b.project(a.position - Vec3::Y * (a.height + 24.))
        {
            b.labels.push(Label(
                Anchor::SmallProjected(xy),
                format!("#{}  {:02x}  HP {}", a.id, a.kind, a.health),
                if selected {
                    [1., 0.85, 0.2]
                } else {
                    [0.7, 0.95, 1.]
                },
            ));
        }
        if d.inspect_actor && selected {
            let [x, y, z] = a.position.to_array();
            b.inspection([
                format!("Actor #{}   Model {}   HP {}", a.id, a.kind, a.health),
                format!("X {x:.1}   Y {y:.1}   Z {z:.1}"),
            ]);
            if let Some((count, extra)) = w.mission.detections(a.id) {
                b.labels.push(Label(
                    Anchor::TopLeft([10., 102.]),
                    format!("Detections {count}   Damage +{extra}%"),
                    [1., 0.85, 0.2],
                ));
            }
            if let Some(c) = w.mission.combat.object(Some(a.id)) {
                b.labels.push(Label(
                    Anchor::TopLeft([10., 80.]),
                    format!(
                        "Action {}   Step {}   Motion {}",
                        c.action, c.step, c.motion
                    ),
                    [0.7, 0.95, 1.],
                ));
            }
        }
    }
}

fn light_markers(b: &mut Builder, w: &World, options: &graphics::Options) {
    let (sources, effects) = graphics::room_lights(w, options.split(w));
    for (i, light) in sources.iter().chain(&options.debug_light).enumerate() {
        if !light.is_point() {
            continue;
        }
        let p = Vec3::from_array(light.position);
        let peak = light.color.into_iter().fold(1., f32::max);
        let color = light.color.map(|v| (v / peak).clamp(0.35, 1.));
        let offset = Vec3::splat(8.);
        b.box_at(p - offset, p + offset, color);
        if let Some(xy) = b.project(p) {
            let name = if i == sources.len() {
                "Movable".to_owned()
            } else if i < effects.start {
                format!("Stage {}", i + 1)
            } else if i < effects.end {
                format!("Effect {}", i + 1 - effects.start)
            } else {
                format!("Partner {}", i + 1 - effects.end)
            };
            b.labels.push(Label(
                Anchor::SmallProjected(xy),
                format!("{name} · {:.1} m", light.radius * 0.01),
                color,
            ));
        }
    }
}

fn scene(
    w: &World,
    d: &Debug,
    index: usize,
    view: tenchu_kurenai::projection::Projection,
    aspect: graphics::Aspect,
) -> Builder {
    let matrix = Mat4::from_cols_array_2d(&aspect.clip(view.matrix));
    let mut normal = matrix.transpose();
    normal.z_axis = normal.w_axis - normal.z_axis;
    let mut b = Builder::new(normal.transpose(), aspect.ratio(), d.xray);
    if d.collision || d.collision_only {
        terrain(&mut b, w, view.eye);
    }
    if d.events {
        events(&mut b, w, view.eye);
    }
    if d.hitboxes {
        hitboxes(&mut b, w);
    }
    if d.sight {
        sight(&mut b, w, d, index);
    }
    if d.patrols {
        patrols(&mut b, w);
    }
    d.draw_trail(&mut b);
    if d.labels || d.inspect_actor {
        actors(&mut b, w, d);
    }
    b
}

fn finish(b: Builder, vertices: &mut Vec<WireVertex>) -> Vec<Label> {
    let result = b.finish();
    vertices.extend(result.geometry.vertices.into_iter().map(|v| WireVertex {
        screen: v.position,
        color: v.color,
    }));
    result.labels
}

fn fit_labels(labels: &mut [Label], [left, top, width, height]: [f32; 4], size: egui::Vec2) {
    for Label(anchor, _, _) in labels {
        match anchor {
            Anchor::Projected([x, y]) | Anchor::SmallProjected([x, y]) => {
                *x = (left + *x * width) / size.x;
                *y = (top + *y * height) / size.y;
            }
            Anchor::TopLeft([x, y]) => {
                *x += left;
                *y += top;
            }
            _ => {}
        }
    }
}

impl Session {
    pub(super) fn focus_light(&mut self) -> tenchu_assets::Result<()> {
        let w = self
            .campaign
            .world()
            .ok_or("Start a mission before inspecting lights.")?;
        let eye = self.debug.inspection_eye(w)?;
        let nearest = graphics::room_lights(w, self.options().split(w))
            .0
            .iter()
            .filter(|light| light.is_point())
            .map(|light| Vec3::from_array(light.position))
            .min_by(|a, b| {
                eye.distance_squared(*a)
                    .total_cmp(&eye.distance_squared(*b))
            })
            .ok_or("No active stage or effect lights in this scene.")?;
        self.debug.focus_position(w, nearest)?;
        self.settings.graphics.lighting.markers = true;
        self.close();
        Ok(())
    }

    pub(super) fn edit_patrols(
        &mut self,
        event: crate::enemy_replacements::Event,
    ) -> tenchu_assets::Result<()> {
        use crate::enemy_replacements::Event;
        if self.multiplayer.active() || self.randomizer.active() || self.rewind.preview {
            return Err("Guard replacements require a local, unrandomized mission.".into());
        }
        match event {
            Event::Focus(slot) => {
                let anchor = self.campaign.guard_position(slot)?;
                let world = self
                    .campaign
                    .world()
                    .ok_or("Start a Kurenai mission first.")?;
                self.debug.focus_position(world, anchor - Vec3::Y * 75.)?;
            }
            Event::ReturnCamera => self.debug.return_camera(),
            Event::Apply { key, lineup } => {
                self.restore_death()?;
                self.campaign.restart_with_patrols(&key, lineup.clone())?;
                if lineup.is_empty() {
                    self.settings.enemy_replacements.remove(&key);
                } else {
                    self.settings.enemy_replacements.insert(key, lineup);
                }
                self.clear_history();
                self.pads = Default::default();
                self.cancel_pick();
                self.debug.return_camera();
                self.debug.photo_mode = false;
                self.paused = false;
                self.close();
                self.store.write(&self.settings)?;
            }
        }
        Ok(())
    }

    pub(super) fn actor_catalog(&mut self) {
        self.panel.actor_models.clear();
        if self.multiplayer.active() || self.rewind.preview {
            self.panel.kurenai_patrols = Default::default();
        } else {
            self.campaign.patrol_editor(&mut self.panel.kurenai_patrols);
        }
        if let Some(w) = self.campaign.world() {
            self.panel
                .actor_models
                .extend(w.actor_templates().map(|(index, d)| {
                    let row = &w.roster.layout.placements[index];
                    let role = match d.category {
                        100..1000 => "Civilian",
                        9000..10000 => "Boss",
                        _ => "Enemy",
                    };
                    (
                        index.to_string(),
                        format!(
                            "#{} · {role} · model {} · AI {} · {} HP",
                            index + 1,
                            d.model,
                            row.guard_mode,
                            d.life as i32
                        ),
                    )
                }));
        }
    }

    pub(super) fn actor_tool(
        &mut self,
        item: crate::settings::menu::Item,
    ) -> tenchu_assets::Result<()> {
        use crate::settings::menu::Item::*;
        use tenchu_kurenai::world::ActorEdit;

        if self.multiplayer.active() {
            return Err("Actor edits are unavailable in network play.".into());
        }
        let w = self
            .campaign
            .world_mut()
            .ok_or("Start a mission to edit actors.")?;
        let mut id = if item == Teleport {
            w.practice_player(&self.debug)?
        } else {
            self.debug.selected_actor
        };
        let mut destination = Vec3::from_array(self.debug.target.to_array().map(|v| v as f32));
        if matches!(item, MoveActor | Teleport | SpawnActor) && self.debug.snap_to_floor {
            destination = w
                .floor_below(destination)
                .ok_or("No floor below the destination.")?;
        }
        match item {
            ActorPosition => {
                let actor = w.actor(id).ok_or("Select an actor in this mission.")?;
                self.debug.target = actor.position.round().as_ivec3().to_array().into();
                return Ok(());
            }
            SpawnActor => {
                let source = self
                    .panel
                    .spawn_model
                    .parse()
                    .map_err(|_| "Choose a mission actor.")?;
                id = w.spawn_actor(
                    source,
                    destination,
                    self.panel.spawn_yaw,
                    &mut super::host_timer(),
                )?;
                self.debug.selected_actor = id;
            }
            KillActor => w.edit_actor(id, ActorEdit::Defeat)?,
            RemoveActor => w.edit_actor(id, ActorEdit::Remove)?,
            MoveActor | Teleport => w.edit_actor(id, ActorEdit::Move(destination))?,
            _ => return Err("Unknown actor command.".into()),
        }
        if self.rewind.preview {
            self.rewind.branch()?;
            self.rewind.sync(&mut self.debug);
        }
        self.notice = Some(if item == SpawnActor {
            format!("Placed actor #{id}")
        } else {
            format!("Edited actor #{id}")
        });
        Ok(())
    }

    pub(super) fn recenter_orbit(&mut self) -> bool {
        let Some(actor) = self
            .campaign
            .world()
            .and_then(|w| self.debug.followed_inspection(w))
        else {
            return false;
        };
        self.orbit.recenter(actor);
        true
    }

    pub(super) fn follow_actor(&mut self, elapsed: f32) {
        if self.debug.camera_actor.is_none() {
            return;
        }
        let Some((world, actor)) = self
            .campaign
            .world()
            .and_then(|world| self.debug.followed_inspection(world).map(|a| (world, a)))
        else {
            self.debug.return_camera();
            return;
        };
        // Orbit distances are in millimetres, the stage is in centimetres.
        let mut target = crate::navigation::Target::from(actor);
        target.position *= 10.;
        let settings = &self.settings.navigation;
        self.orbit
            .observe(u64::from(world.mission.total_count), target);
        if self.focused && !self.menu_active() && !self.dialog.active() {
            if self.controls.take_recenter() {
                self.orbit.recenter(target);
            }
            self.orbit
                .analog_look(self.controls.sticks()[1], elapsed, settings);
        }
        let center = actor.position - Vec3::Y * actor.height * 0.6;
        let mut camera = self
            .orbit
            .camera_with(center * 10., elapsed, settings, |a, b| {
                let hit = tenchu_kurenai::camera::obstruction(&world.stage, a * 0.1, b * 0.1)?;
                Some(a.distance(hit * 10.) / a.distance(b))
            });
        camera.position *= 0.1;
        self.debug.follow_camera = Some(camera);
    }

    pub(super) fn inspection(&mut self, ctx: &egui::Context, graphics: &mut Graphics) {
        let d = &self.debug;
        self.sounds.begin_frame(
            self.audio.as_ref(),
            self.campaign.generation,
            d.sound_triggers
                && !d.photo_mode
                && !self.multiplayer.active()
                && self.campaign.world().is_some(),
        );
        for wires in &mut graphics.wires {
            wires.clear();
        }
        let markers = !self.settings.retro && self.settings.graphics.lighting.markers;
        if d.photo_mode
            || !(markers
                || d.collision
                || d.collision_only
                || d.events
                || d.hitboxes
                || d.sight
                || d.patrols
                || d.show_trail
                || d.sound_triggers
                || d.labels
                || d.inspect_actor)
            || self.multiplayer.active()
        {
            return;
        }
        let Some(w) = self.campaign.world() else {
            return;
        };
        let opts = self.options();
        let count = if opts.split(w) { 2 } else { 1 };
        let size = ctx.screen_rect().size();
        if size.x <= 0. || size.y <= 0. {
            return;
        }
        let aspect = opts.aspect(w);
        for index in 0..count {
            let view = opts.projection(w, index);
            let mut b = scene(w, d, index, view, aspect);
            if markers {
                light_markers(&mut b, w, &opts);
            }
            let [left, top, width, height] = aspect.viewport(
                [size.x, size.y],
                index,
                (count == 2).then_some(opts.split_layout),
            );
            if d.sound_triggers {
                self.sounds.draw(
                    ctx,
                    egui::Rect::from_min_size(egui::pos2(left, top), egui::vec2(width, height)),
                    &mut b,
                    self.campaign.mixer(),
                    w,
                );
            }
            let mut labels = finish(b, &mut graphics.wires[index]);
            fit_labels(&mut labels, [left, top, width, height], size);
            debug::overlay::paint_labels(ctx, &labels);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tenchu_assets::kurenai::player::Hero;
    use tenchu_kurenai::{Assets, mission::Mission, player::Control, save::Save};

    fn build(
        w: &World,
        d: &Debug,
        index: usize,
        view: tenchu_kurenai::projection::Projection,
        aspect: graphics::Aspect,
        vertices: &mut Vec<WireVertex>,
    ) -> Vec<Label> {
        finish(scene(w, d, index, view, aspect), vertices)
    }

    fn check_wide(
        assets: &Assets<impl tenchu_assets::ReadAt>,
        w: &mut World,
        g: &mut Graphics,
    ) -> tenchu_assets::Result<()> {
        use crate::settings::KurenaiSplit;
        use graphics::Aspect;
        let mut debug = Debug::default();
        debug.hitboxes = true;
        debug.labels = true;
        debug.xray = true;
        let render = |g: &mut Graphics, wide, hud, stacked, name| {
            let [width, height] = if stacked { [512, 576] } else { [1024, 288] };
            let target = g.gpu.capture_target([width, height]);
            let [width, height] = [width, height].map(|v| v as f32);
            g.options.split_layout = if stacked {
                KurenaiSplit::Stacked
            } else {
                KurenaiSplit::SideBySide
            };
            g.options.widescreen = wide;
            g.options.hud = hud;
            let aspect = g.options.aspect(w);
            assert!((aspect == Aspect::Wide) == wide);
            for index in 0..2 {
                let wires = &mut g.wires[index];
                wires.clear();
                let camera = w.projection_for(index);
                let mut labels = build(w, &debug, index, camera, aspect, wires);
                fit_labels(
                    &mut labels,
                    aspect.viewport([width, height], index, Some(g.options.split_layout)),
                    egui::vec2(width, height),
                );
                let mut checked = 0;
                for actor in w.actors() {
                    let key = format!("#{}  ", actor.id);
                    let Some(Label(Anchor::SmallProjected([x, y]), _, _)) =
                        labels.iter().find(|l| l.1.starts_with(&key))
                    else {
                        continue;
                    };
                    let p = camera
                        .project(actor.position - Vec3::Y * (actor.height + 24.))
                        .unwrap();
                    let (cx, cy) = if stacked {
                        (256., 144. + index as f32 * 288.)
                    } else {
                        (256. + index as f32 * 512., 144.)
                    };
                    assert!((width * x - cx - (p.x - 2048.) * 0.75).abs() < 0.125);
                    assert!((height * y - cy - (p.y - 2048.) * (288. / 224.)).abs() < 0.125);
                    checked += 1;
                }
                assert!(checked > 0);
            }
            g.draw(assets, w, &target)?;
            if let Some(path) = std::env::var_os("TENCHU_MODEL_REVIEW") {
                crate::capture::read_image(
                    &g.gpu.device,
                    &g.gpu.queue,
                    &target,
                    &std::path::Path::new(&path).join(format!("kurenai-{name}.png")),
                )?;
            }
            crate::capture::read_pixels(&g.gpu.device, &g.gpu.queue, &target)
        };
        let ordinary = render(g, false, false, false, "split-4x3")?;
        let expanded = render(g, true, false, false, "split-16x9")?;
        let cockpit = render(g, true, true, false, "split-hud")?;
        let stacked = render(g, true, true, true, "stacked-hud")?;
        g.options.hud_scale = 1.25;
        let large = render(g, true, true, false, "split-hud125")?;
        for index in 0..2 {
            let mut moved = 0;
            let mut different = 0;
            let mut edges = 0;
            let mut hud_changes = 0;
            for y in 0..288 {
                for x in 0..512 {
                    let at = 4 * (1024 * y + 512 * index + x);
                    let rgb = at..at + 3;
                    let a = &ordinary[rgb.clone()];
                    let b = &expanded[rgb.clone()];
                    if (64..448).contains(&x) {
                        different += usize::from(a.iter().zip(b).any(|(a, b)| a.abs_diff(*b) > 8));
                    } else {
                        assert_eq!(a, &[0, 0, 0]);
                        edges += usize::from(b != [0, 0, 0]);
                    }
                    let other = 4 * (512 * (288 * index + y) + x);
                    moved += usize::from(
                        cockpit[rgb.clone()]
                            .iter()
                            .zip(&stacked[other..other + 3])
                            .any(|(a, b)| a.abs_diff(*b) > 8),
                    );
                    hud_changes += usize::from(cockpit[rgb.clone()] != large[rgb]);
                }
            }
            // The original 384-pixel center should remain aligned, including
            // the projected wire overlays, except for raster edge rounding.
            assert!(
                moved < 1475,
                "player {index} differs in {moved} pixels after stacking"
            );
            assert!(different < 1106, "center changed by {different} pixels");
            assert!(edges > 3600, "only {edges} side pixels");
            assert!(hud_changes > 50, "only {hud_changes} HUD pixels changed");
        }
        w.mission.in_cutscene = true;
        assert!(g.options.aspect(w) == Aspect::Original);
        w.mission.in_cutscene = false;
        w.mission.game.cutscene_status = 1;
        assert!(g.options.aspect(w) == Aspect::Original);
        w.mission.game.cutscene_status = 0;
        g.options = Default::default();
        g.wires = Default::default();
        Ok(())
    }

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
    fn kurenai_disc_inspection_split_screen() -> tenchu_assets::Result<()> {
        let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
        let save = Save::default();
        let mut w = save.loadout(Hero::for_episode(3).unwrap()).load_world(
            &assets,
            0,
            Mission::new(3, 1),
            &save,
        )?;
        w.enable_coop(&assets, 0)?;
        w.story = None;
        w.mission.game.cutscene_status = 0;
        w.mission.game.cutscene_mode = 0;
        w.mission.game.hidden = false;
        for _ in 0..64 {
            w.tick_coop(
                [&Default::default(), &Default::default()],
                [Control::default(); 2],
                &mut || 7,
            )?;
        }
        let mut g = pollster::block_on(async {
            let adapter = wgpu::Instance::default()
                .request_adapter(&Default::default())
                .await
                .unwrap();
            Graphics::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
        })?;
        super::super::pick::check_split(&w, g.options.clone());
        check_wide(&assets, &mut w, &mut g)?;
        let target = g.gpu.capture_target([768, 288]);
        let read = |g: &mut Graphics| -> tenchu_assets::Result<Vec<u8>> {
            g.draw(&assets, &w, &target)?;
            crate::capture::read_pixels(&g.gpu.device, &g.gpu.queue, &target)
        };
        let plain = read(&mut g)?;
        let mut d = Debug::default();
        d.hitboxes = true;
        d.labels = true;
        d.inspect_actor = true;
        d.selected_actor = w.player.actor.id;
        d.xray = true;
        let labels = build(
            &w,
            &d,
            1,
            w.projection_for(1),
            g.options.aspect(&w),
            &mut g.wires[1],
        );
        assert!(labels.iter().any(|l| l.1.contains("Actor #")));
        assert!(!g.wires[1].is_empty());
        let hit = read(&mut g)?;
        let mut changed = 0;
        for (a, b) in plain.chunks_exact(768 * 4).zip(hit.chunks_exact(768 * 4)) {
            assert_eq!(&a[..384 * 4], &b[..384 * 4]);
            changed += a.iter().zip(b).filter(|(a, b)| a != b).count();
        }
        assert!(changed > 50);
        d.xray = false;
        g.wires[1].clear();
        build(
            &w,
            &d,
            1,
            w.projection_for(1),
            g.options.aspect(&w),
            &mut g.wires[1],
        );
        assert_ne!(read(&mut g)?, hit);
        let mut inspect = Debug::default();
        inspect.sight = true;
        inspect.xray = true;
        let e = (0..w.roster.slot_count())
            .filter_map(|i| w.roster.get(i))
            .find(|e| !e.state.sleep && e.unit.actor.flags & 0x4000 == 0 && e.unit.actor.life > 0.)
            .unwrap();
        inspect.selected_actor = e.unit.actor.id;
        inspect.inspect_actor = true;
        let eye = e.unit.actor.stage_position;
        let projection = tenchu_kurenai::projection::Projection::player(
            tenchu_kurenai::player::View {
                eye: eye - Vec3::Y * 1500.,
                target: eye,
                ..Default::default()
            },
            450.,
        );
        let mut path = Debug::default();
        path.show_trail = true;
        let mut bounds = Vec::new();
        path.record_trails(1, eye, Some(eye + Vec3::Z * 100.));
        path.record_trails(2, eye + Vec3::X * 200., Some(eye - Vec3::X * 100.));
        for index in 0..2 {
            build(
                &w,
                &path,
                index,
                projection,
                graphics::Aspect::Original,
                &mut bounds,
            );
            assert!(bounds.iter().any(|v| v.color == [1., 0.85, 0.2]));
            assert!(bounds.iter().any(|v| v.color == [0.8, 0.45, 1.]));
            bounds.clear();
        }
        path.clear_trail();
        build(
            &w,
            &path,
            1,
            projection,
            graphics::Aspect::Original,
            &mut bounds,
        );
        assert!(bounds.is_empty());
        for i in 0..2 {
            bounds.clear();
            let labels = build(
                &w,
                &inspect,
                i,
                projection,
                g.options.aspect(&w),
                &mut bounds,
            );
            assert!(
                labels
                    .iter()
                    .any(|l| l.1.contains(&format!("P{} sight", i + 1)))
            );
            assert!(!bounds.is_empty());
        }
        d.collision = true;
        d.patrols = true;
        d.events = true;
        build(
            &w,
            &d,
            0,
            w.projection_for(0),
            g.options.aspect(&w),
            &mut g.wires[0],
        );
        assert!(
            g.wires[0]
                .iter()
                .all(|vertex| vertex.screen.iter().all(|x| x.is_finite()))
        );
        Ok(())
    }
}
