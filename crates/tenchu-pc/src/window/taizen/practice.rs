//! Tools operate on the actual mission roster. Camera positions are in centimetres.
use super::*;
use crate::{
    debug::{InventorySlot, camera::Camera},
    settings::menu::Item,
};
use glam::Vec3;
use tenchu_taizen::practice::{Practice, View as Lens};

#[derive(Default)]
pub(super) struct Tools {
    pub cursor: Option<winit::dpi::PhysicalPosition<f64>>,
    follow: Option<usize>,
    bag: Vec<(i16, u8)>,
    edits: std::collections::BTreeMap<i16, u8>,
    started: bool,
}
fn aim(eye: Vec3, focus: Vec3, fov: f32) -> Camera {
    let d = (focus - eye).normalize_or_zero();
    Camera {
        position: eye,
        yaw: d.x.atan2(d.z),
        pitch: (-d.y).asin().clamp(-1.56, 1.56),
        fov,
    }
}
impl Session {
    pub(super) fn reset_mission_tools(&mut self) {
        self.clear_history();
        self.practice = Default::default();
        self.world = Default::default();
        self.partner_world = Default::default();
        self.debug.return_camera();
        self.debug.bookmark = None;
        self.debug.light = None;
        self.debug.light_follow = false;
        self.debug.photo_mode = false;
        self.debug.selected_actor = 0;
        self.debug.inspect_actor = false;
        self.debug.inventory.clear();
    }
    pub(super) fn require_solo(&self) -> Result<()> {
        if self.peer.is_some()
            || self.multiplayer.active()
            || self.rewind.preview
            || !self.game.mission_active()
        {
            return Err("Resume a solo mission first.".into());
        }
        Ok(())
    }
    pub(super) fn rules(&self) -> Practice {
        if self.peer.is_some() {
            return Practice::default();
        }
        Practice {
            invulnerable: self.debug.god_mode,
            hidden: self.debug.stealth,
            sight: self.debug.sight_percent,
            active: self.settings.keep_enemies_active,
            independent: self.settings.independent_attacks,
            guards: self.orders(),
            quick_dodge: self.settings.quick_shuriken_dodge,
            bonus: self.world.encounters.bonus(self.settings.damage_escalation),
        }
    }
    fn orders(&self) -> Vec<tenchu_taizen::practice::Orders> {
        use tenchu_core::ai::profiles::{Combat, Idle};
        use tenchu_taizen::practice::{Approach, Orders, Patrol};
        let settings = self.settings.behavior_profiles;
        if !settings.enabled {
            return Vec::new();
        }
        let mut orders = vec![Orders::default(); 65];
        for a in self.game.actors().filter(|a| a.slot != 0) {
            let choice = self
                .world
                .overrides
                .get(&a.slot)
                .copied()
                .unwrap_or_default();
            let approach = match settings.assignment(a.slot, a.id, choice.combat) {
                Combat::Original | Combat::Mixed => Approach::Authored,
                Combat::Coward => Approach::Withdraw,
                Combat::Reckless => Approach::Press,
                Combat::Cautious => Approach::Defend,
                Combat::Flanker => Approach::Flank,
                Combat::Watchman => Approach::Hold,
            };
            let patrol = match choice.idle.unwrap_or(settings.idle) {
                Idle::Original => Patrol::Authored,
                Idle::Patrol => Patrol::Route,
                Idle::Lookout => Patrol::Stationary,
                Idle::TracePlayer => Patrol::Track,
            };
            orders[a.slot] = Orders {
                approach,
                patrol,
                quick_turns: settings.quick_turns,
                sight: None,
            };
        }
        orders
    }
    pub(super) fn live_rules(&self) -> Practice {
        let mut rules = self.rules();
        if self.peer.is_none() && self.settings.environment_sight.enabled {
            let graphics = &self.settings.graphics;
            let w = self.world.weather.sample(&graphics.weather, 1.);
            let daylight = self
                .world
                .clock
                .sample(&graphics.sky, 1.)
                .map_or(0., |d| d.day);
            let mut exposure =
                self.settings
                    .environment_sight
                    .exposure(daylight, w.conditions, w.flash > 0.);
            let base = rules.sight;
            rules.sight = exposure.adjust(base, Default::default(), Default::default());
            if exposure.lit > exposure.daylight
                && let Some(player) = self.game.actor(0)
            {
                let position =
                    |p: Vec3| tenchu_core::math::Position::from(p.round().as_ivec3().to_array());
                exposure.lights.extend(
                    self.game
                        .fires()
                        .map(|p| (position(p), i32::from(graphics.lighting.radius) * 100)),
                );
                if !exposure.lights.is_empty() {
                    rules.guards.resize(65, Default::default());
                    for a in self.game.actors().filter(|a| a.slot != 0) {
                        rules.guards[a.slot].sight = Some(exposure.adjust(
                            base,
                            position(a.position),
                            position(player.position),
                        ));
                    }
                }
            }
        }
        rules
    }
    pub(super) fn loadout(&mut self) {
        if self.peer.is_some()
            || !self.game.mission_active()
            || self.game.menu_controls()
            || self.game.actor(0).is_none()
        {
            return;
        }
        let prefs = &self.settings.experiment;
        if !self.practice.started {
            self.practice.started = true;
            self.practice.bag = self.game.inventory();
            if prefs.remember && prefs.armor {
                let _ = self.game.set_armor(true);
            }
        } else if prefs.reduce_item_counts {
            return;
        }
        if prefs.remember_items {
            for &(id, _) in &self.practice.bag {
                if let Some(&Some(n)) = prefs
                    .taizen_items
                    .as_flattened()
                    .get(id.wrapping_sub(0x2710) as usize)
                    && !self.game.inventory().contains(&(id, n))
                {
                    let _ = self.game.set_quantity(id, n);
                }
            }
        }
    }
    pub(super) fn remember_counts(&mut self) {
        if self.settings.experiment.remember_items {
            for (&id, &n) in &self.practice.edits {
                if let Some(v) = self
                    .settings
                    .experiment
                    .taizen_items
                    .as_flattened_mut()
                    .get_mut(id.wrapping_sub(0x2710) as usize)
                {
                    *v = Some(n);
                }
            }
        } else {
            self.practice.edits.clear();
        }
    }
    pub(super) fn refresh_practice(&mut self) {
        let d = &mut self.debug;
        if self.game.actor(d.selected_actor).is_none() {
            d.selected_actor = 0;
        }
        d.actor_behavior = (d.selected_actor != 0).then(|| {
            self.world
                .overrides
                .get(&d.selected_actor)
                .copied()
                .unwrap_or_default()
        });
        d.actor_combat = d.actor_behavior.and_then(|rules| {
            self.game.actor(d.selected_actor).map(|a| {
                self.settings
                    .behavior_profiles
                    .assignment(a.slot, a.id, rules.combat)
            })
        });
        d.bandages = self.world.bleeding.as_ref().map(|b| b.bandages);
        d.armor = self.game.actor(0).is_some_and(|p| p.armor);
        let mut bag = self.game.inventory();
        const NAMES: [&str; 7] = [
            "Equipment 1",
            "Equipment 2",
            "Equipment 3",
            "Equipment 4",
            "Equipment 5",
            "Equipment 6",
            "Equipment 7",
        ];
        for &(id, _) in &self.practice.bag {
            if !bag.iter().any(|e| e.0 == id) {
                bag.push((id, 0));
            }
        }
        d.inventory = bag
            .into_iter()
            .enumerate()
            .map(|(slot, (id, count))| InventorySlot {
                id: id as usize,
                name: NAMES.get(slot).copied().unwrap_or("Starting equipment"),
                count,
            })
            .collect();
    }
    pub(super) fn lens(&self) -> Lens {
        let mut view = self
            .world
            .animation
            .phase
            .and_then(|a| self.world.animation.poses.view(a))
            .unwrap_or_else(|| self.game.view());
        if let Some(c) = self.debug.camera.or(self.debug.follow_camera) {
            view.eye = c.position;
            view.focus = c.position + c.forward();
            view.fov = c.fov.to_radians();
        }
        view
    }
    fn camera(&self) -> Result<Camera> {
        let view = self.lens();
        if !self.game.playing() || !view.world().is_finite() || view.near <= 0. {
            return Err("Enter a mission to use the camera.".into());
        }
        Ok(aim(view.eye, view.focus, view.fov.to_degrees()))
    }
    fn focus(&mut self, slot: usize, overhead: bool) -> Result<()> {
        let mut c = self.camera()?;
        let actor = self.game.actor(slot).ok_or("Actor is unavailable.")?;
        if overhead {
            c.pitch = -1.55;
        }
        c.position = actor.center - c.forward() * if overhead { 1600. } else { 360. };
        self.debug.camera = Some(c);
        self.close_tools();
        Ok(())
    }
    pub(super) fn move_camera(&mut self, dt: f32) {
        if let Some(slot) = self.practice.follow {
            if let Some(actor) = self.game.actor(slot) {
                let mut c = aim(actor.center, actor.center + Vec3::Z, 48.);
                c.yaw = actor.yaw;
                c.pitch = -0.28;
                c.position = actor.center
                    - c.forward() * (f32::from(self.settings.navigation.distance) * 10.);
                self.debug.follow_camera = Some(c);
                self.update = true;
            } else {
                self.practice.follow = None;
                self.debug.return_camera();
            }
        } else if let Some(c) = &mut self.debug.camera {
            let old = (c.position, c.yaw, c.pitch);
            c.advance(
                &self.controls,
                dt,
                f32::from(self.debug.flight_speed) * 100.,
                &self.settings.navigation,
            );
            self.update |= old != (c.position, c.yaw, c.pitch);
        }
    }
    pub(super) fn point_at(&mut self, area: egui::Rect, point: egui::Pos2) -> Result<()> {
        self.require_solo()?;
        let ndc = (point - area.center()) * 2. / area.size();
        let lens = self.lens();
        let ray = lens
            .world()
            .inverse()
            .project_point3(Vec3::new(ndc.x, -ndc.y, 1.));
        let origin = lens.eye;
        if self.debug.click_kill {
            let dir = (ray - origin).normalize_or_zero();
            let victim = self
                .game
                .actors()
                .filter(|a| a.slot != 0 && a.health > 0.)
                .filter_map(|a| {
                    let t = (a.center - origin).dot(dir);
                    let mut delta = origin + dir * t - a.center;
                    delta.y *= a.radius / (a.height * 0.5).max(a.radius);
                    (t > 0. && delta.length() < a.radius).then_some((a.slot, t))
                })
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .ok_or("No actor at this point.")?;
            return self.game.defeat(victim.0);
        }
        let hit = self
            .world
            .floor
            .as_ref()
            .and_then(|floor| floor.cast(origin * 10., ray * 10.))
            .ok_or("No collision surface at this point.")?;
        let slot = if self.debug.pick_actor_position {
            self.debug.selected_actor
        } else {
            0
        };
        self.debug.teleport_armed = false;
        self.debug.pick_actor_position = false;
        self.game
            .move_actor(slot, hit.position / 10., self.debug.snap_to_floor)
    }
    pub(super) fn practice_edit(&mut self, item: Item, delta: Option<i32>) -> Result<bool> {
        use Item::*;
        let change = delta.unwrap_or(0);
        let toggle = |old: bool| delta.is_some() && !old;
        let reset = delta.is_none();
        let slot = self.debug.selected_actor;
        if matches!(
            item,
            GodMode
                | Stealth
                | SightDistance
                | Armor
                | KillActor
                | RemoveActor
                | ClickKill
                | ClickTeleport
                | PickActorPosition
                | PickTeleport
                | Teleport
                | MoveActor
                | GiveItems
                | ClearItems
                | Inventory(_)
                | KeepEnemiesActive
        ) {
            self.require_solo()?;
        }
        if matches!(
            item,
            FreeCamera | FocusPlayer | FocusActor | Overhead | RestoreCamera
        ) {
            self.practice.follow = None;
            self.debug.follow_camera = None;
        }
        let d = &mut self.debug;
        match item {
            ActorCombat | ActorIdle => {
                self.require_solo()?;
                if slot == 0 {
                    return Err("Select a guard first.".into());
                }
                settings::behavior::change_actor(
                    self.world.overrides.entry(slot).or_default(),
                    item,
                    change,
                    reset,
                );
            }
            PickTeleport | PickActorPosition => {
                d.teleport_armed = true;
                d.pick_actor_position = item == PickActorPosition;
                d.click_kill = false;
                self.close_tools();
            }
            ClickTeleport => {
                d.click_teleport = toggle(d.click_teleport);
                d.click_kill = false;
            }
            ClickKill => {
                d.click_kill = toggle(d.click_kill);
                d.click_teleport = false;
            }
            UseBandage | Bandages => {
                self.require_solo()?;
                let b = self
                    .world
                    .bleeding
                    .as_mut()
                    .ok_or("Enable bleeding and advance one tick first.")?;
                if item == UseBandage {
                    b.request_bandage();
                } else {
                    b.bandages = if reset {
                        b.settings.bandages
                    } else {
                        (i32::from(b.bandages) + change).clamp(0, 99) as u16
                    };
                }
            }
            GodMode => d.god_mode = toggle(d.god_mode),
            Stealth => d.stealth = toggle(d.stealth),
            SightDistance => {
                d.sight_percent = if reset {
                    100
                } else {
                    (i32::from(d.sight_percent) + change * 25).clamp(0, 400) as u16
                }
            }
            Armor => self.game.set_armor(toggle(d.armor))?,
            KeepEnemiesActive => {
                self.settings.keep_enemies_active = toggle(self.settings.keep_enemies_active);
                self.save_common()?;
            }
            RemoveActor => self.game.remove_actor(slot)?,
            KillActor => self.game.defeat(slot)?,
            GiveItems | ClearItems | Inventory(_) => {
                for it in &d.inventory {
                    if let Inventory(id) = item
                        && it.id != id
                    {
                        continue;
                    }
                    let id = it.id as i16;
                    let n = if reset {
                        self.practice
                            .bag
                            .iter()
                            .find(|e| e.0 == id)
                            .map_or(0, |e| e.1)
                    } else if item == ClearItems {
                        0
                    } else if item == GiveItems {
                        10
                    } else {
                        (i32::from(it.count) + change).clamp(0, 25) as u8
                    };
                    self.game.set_quantity(id, n)?;
                    if reset {
                        self.practice.edits.remove(&id);
                    } else {
                        self.practice.edits.insert(id, n);
                    }
                    if self.settings.experiment.remember_items
                        && let Some(v) = self
                            .settings
                            .experiment
                            .taizen_items
                            .as_flattened_mut()
                            .get_mut(id.wrapping_sub(0x2710) as usize)
                    {
                        *v = (!reset).then_some(n);
                    }
                }
                if self.settings.experiment.remember_items {
                    self.save_common()?;
                }
            }
            Actor => {
                let slots = self.game.actors().map(|a| a.slot).collect::<Vec<_>>();
                if slots.is_empty() {
                    return Err("Enter a mission to select an actor.".into());
                }
                d.selected_actor = if reset {
                    0
                } else {
                    settings::edit::cycle(slot, &slots, change)
                };
                if self.practice.follow.is_some() {
                    self.practice.follow = Some(d.selected_actor);
                }
            }
            InspectActor => d.inspect_actor = toggle(d.inspect_actor),
            Hitboxes => d.hitboxes = toggle(d.hitboxes),
            Sight => d.sight = toggle(d.sight),
            Collision => d.collision = toggle(d.collision),
            Labels => d.labels = toggle(d.labels),
            Trail => d.show_trail = toggle(d.show_trail),
            SnapFloor => d.snap_to_floor = toggle(d.snap_to_floor),
            Target(axis) => {
                d.target[axis] = if reset {
                    0
                } else {
                    d.target[axis].saturating_add(change * 10)
                }
            }
            CameraPosition | PlayerPosition | ActorPosition => {
                let pos = if item == CameraPosition {
                    self.camera()?.position
                } else {
                    self.game
                        .actor(if item == PlayerPosition { 0 } else { slot })
                        .ok_or("Actor is unavailable.")?
                        .position
                };
                self.debug.target = pos.round().as_ivec3().to_array().into();
            }
            Teleport | MoveActor => {
                let pos = Vec3::from_array(std::array::from_fn(|i| d.target[i] as f32));
                self.game.move_actor(
                    if item == Teleport { 0 } else { slot },
                    pos,
                    d.snap_to_floor,
                )?;
            }
            FreeCamera => {
                if reset || d.camera.is_some() {
                    d.return_camera();
                } else {
                    self.debug.camera = Some(self.camera()?);
                    self.close_tools();
                }
            }
            FlightSpeed => {
                d.flight_speed = if reset {
                    crate::debug::Debug::default().flight_speed
                } else {
                    (i32::from(d.flight_speed) + change * 2).clamp(2, 100) as u16
                }
            }
            Fov => {
                let mut c = self.camera()?;
                c.fov = if reset {
                    self.game.view().fov.to_degrees()
                } else {
                    (c.fov + change as f32 * 5.).clamp(20., 110.)
                };
                self.practice.follow = None;
                self.debug.return_camera();
                self.debug.camera = Some(c);
            }
            FocusPlayer | Overhead => self.focus(0, item == Overhead)?,
            FocusActor => self.focus(slot, false)?,
            FollowActor => {
                d.return_camera();
                if reset || self.practice.follow.is_some() {
                    self.practice.follow = None;
                } else {
                    self.camera()?;
                    self.practice.follow = Some(slot);
                    self.close_tools();
                }
            }
            DebugLight | PlaceLight | PlayerLight | FollowLight | LightAxis(_) | FocusLight => {
                let c = self.camera()?;
                let d = &mut self.debug;
                if item == FocusLight {
                    let position = d
                        .light_at(c.position)
                        .or_else(|| {
                            self.game.fires().min_by(|a, b| {
                                a.distance_squared(c.position)
                                    .total_cmp(&b.distance_squared(c.position))
                            })
                        })
                        .ok_or("Place a light first.")?;
                    let mut eye = c.position;
                    if eye.distance(position) < 100. {
                        eye = position - c.forward() * 350.;
                    }
                    self.practice.follow = None;
                    d.return_camera();
                    d.camera = Some(aim(eye, position, c.fov));
                    self.close_tools();
                    return Ok(true);
                }
                let mut pos = d.light_at(c.position).unwrap_or(c.position);
                if let LightAxis(axis) = item {
                    pos[axis] = if reset {
                        c.position[axis]
                    } else {
                        (pos[axis] + change as f32 * 50.).clamp(-320000., 320000.)
                    };
                }
                d.light = match item {
                    DebugLight if reset || d.light.is_some() => None,
                    PlayerLight => Some(
                        self.game
                            .actor(0)
                            .ok_or("No player in this scene.")?
                            .position
                            + Vec3::new(200., -400., 200.),
                    ),
                    DebugLight | PlaceLight => Some(c.position),
                    _ => Some(pos),
                };
                d.light_follow = item == FollowLight && !reset && !d.light_follow;
            }
            SaveCamera => self.debug.bookmark = Some(self.camera()?),
            RestoreCamera => {
                d.camera = Some(d.bookmark.ok_or("Save a camera position first.")?);
                self.close_tools();
            }
            _ => return Ok(false),
        }
        if self.settings.experiment.remember
            && matches!(item, GodMode | Stealth | Armor | ClickTeleport | ClickKill)
        {
            self.refresh_practice();
            self.settings.experiment.capture(
                settings::runtime::Runtime::Taizen,
                &mut self.debug,
                item,
                reset,
            );
            self.save_common()?;
        }
        Ok(true)
    }
    pub(super) fn overlays(&self, p: &egui::Painter, rect: egui::Rect) {
        use egui::{Color32, Stroke, pos2};
        let d = &self.debug;
        if d.photo_mode || self.room.is_some() || !self.game.playing() {
            return;
        }
        let camera = self.lens().world();
        let project = |v: Vec3| {
            let q = camera * v.extend(1.);
            (q.w > 0. && q.z.abs() < q.w).then(|| {
                pos2(
                    rect.center().x + rect.width() * 0.5 * q.x / q.w,
                    rect.center().y - rect.height() * 0.5 * q.y / q.w,
                )
            })
        };
        let line = |a, b, color| {
            if let (Some(a), Some(b)) = (project(a), project(b)) {
                p.line_segment([a, b], Stroke::new(1.2f32, color));
            }
        };
        let light = &self.settings.graphics.lighting;
        if light.markers && !self.settings.retro {
            for source in d
                .light_at(self.lens().eye)
                .into_iter()
                .chain(self.game.fires().filter(|_| light.fires))
            {
                if let Some(point) = project(source) {
                    p.circle_stroke(point, 7., Stroke::new(2.0_f32, Color32::YELLOW));
                    p.circle_filled(point, 2., Color32::WHITE);
                }
            }
        }
        if d.show_trail {
            for (&a, &b) in self.world.trail.iter().zip(self.world.trail.iter().skip(1)) {
                line(a, b, Color32::LIGHT_GREEN);
            }
        }
        if d.collision {
            let eye = self.lens().eye;
            self.game.terrain(|corners, _| {
                if corners[0].distance_squared(eye) < 2500f32.powi(2) {
                    for i in 0..3 {
                        line(
                            corners[i],
                            corners[(i + 1) % 3],
                            Color32::from_rgba_unmultiplied(70, 190, 255, 90),
                        );
                    }
                }
            });
        }
        for a in self.game.actors() {
            let selected = a.slot == d.selected_actor;
            let color = if selected {
                Color32::YELLOW
            } else {
                Color32::LIGHT_BLUE
            };
            let top = a.center * 2. - a.position;
            if d.labels || selected && d.inspect_actor {
                let mut text = format!(
                    "#{} · ID {}   {:.0}/{:.0}",
                    a.slot, a.id, a.health, a.maximum
                );
                if selected && d.inspect_actor {
                    text += &format!(
                        "\n{:.0?}\nAction {}  Mode {}  Reaction {:04x}",
                        a.position.to_array(),
                        a.action,
                        a.mode,
                        a.reaction
                    );
                }
                if let Some(point) = project(top - Vec3::Y * 16.) {
                    p.text(
                        point,
                        egui::Align2::CENTER_BOTTOM,
                        text,
                        egui::FontId::monospace(13.),
                        color,
                    );
                }
            }
            let offset = |angle: f32| Vec3::new(angle.sin(), 0., angle.cos());
            if d.hitboxes {
                for i in 0..16 {
                    let offset1 = offset(i as f32 * std::f32::consts::TAU / 16.) * a.radius;
                    let offset2 = offset((i + 1) as f32 * std::f32::consts::TAU / 16.) * a.radius;
                    for c in [top, a.position] {
                        line(c + offset1, c + offset2, color);
                    }
                    if i % 4 == 0 {
                        line(top + offset1, a.position + offset1, color);
                    }
                }
            }
            if d.sight && a.slot > 0 && a.health > 0. {
                let ray = |i| a.center + offset(a.yaw + a.angle * (i as f32 / 10. - 1.)) * a.sight;
                for i in 0..20 {
                    line(ray(i), ray(i + 1), Color32::LIGHT_RED);
                }
                for i in [0, 20] {
                    line(a.center, ray(i), Color32::LIGHT_RED);
                }
            }
        }
    }
}
