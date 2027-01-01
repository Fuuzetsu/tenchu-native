mod overlay;
use super::{
    Debug, Game, Result, Session,
    view::{aspect, viewport, widescreen},
};
use crate::{
    debug::{
        camera::Camera,
        inspection::{Actor, Scene},
    },
    navigation::{Orbit, Target},
    settings::{
        menu::{Item, Menu},
        runtime::Runtime,
    },
};
use glam::{Mat4, Vec3};
use winit::event::{ElementState, MouseButton, WindowEvent};

const STAGE: Vec3 = Vec3::new(1., -1., 1.);
const PLAYER_SLOTS: usize = 2;

fn yaw(heading: f32) -> i16 {
    (heading * 4096. / std::f32::consts::TAU).round() as i16
}

impl Scene for Game {
    fn millimetres_per_unit(&self) -> f32 {
        crate::renderer::darkness::UNITS
    }
    fn camera(&self) -> Option<Camera> {
        if !matches!(self.state().mode, 3 | 5) {
            return None;
        }
        let view = self.frame().primary_view()?;
        let inverse = view.view.inverse();
        let forward = inverse.z_axis.truncate().normalize() * STAGE;
        Some(Camera {
            position: inverse.w_axis.truncate() * STAGE,
            yaw: forward.x.atan2(forward.z),
            pitch: (-forward.y).clamp(-1., 1.).asin(),
            fov: (2. * view.projection.y_axis.y.recip().atan()).to_degrees(),
        })
    }
    fn player(&self) -> usize {
        0
    }
    fn actors(&self) -> impl Iterator<Item = Actor> {
        self.state()
            .players
            .iter()
            .enumerate()
            .filter(|(_, p)| p.maximum > 0.)
            .map(|(id, p)| Actor {
                id,
                root: p.model as usize,
                kind: p.model as i16,
                health: p.health as i16,
                position: p.position.into(),
                height: p.height,
                yaw: yaw(p.heading),
                suspended: false,
            })
            .chain(self.actors().iter().map(|a| Actor {
                id: a.slot as usize + PLAYER_SLOTS,
                root: a.model as usize,
                kind: a.model as i16,
                health: a.health as i16,
                position: a.position.into(),
                height: a.height,
                yaw: yaw(a.heading),
                suspended: a.combat & 0x4000 != 0,
            }))
    }
}

pub(super) fn projection(game: &Game, camera: Camera) -> Option<Mat4> {
    let mut p = game.frame().primary_view()?.projection;
    let scale = (0.5 * camera.fov.to_radians()).tan().recip();
    p.x_axis.x *= scale / p.y_axis.y;
    p.y_axis.y = scale;
    Some(p * Mat4::look_to_lh(camera.position * STAGE, camera.forward() * STAGE, Vec3::Y))
}

#[derive(Default)]
pub(super) struct Inspection {
    orbit: Orbit,
    pub(super) play_orbit: Orbit,
    pub cinematic: super::cinematic::Cinematic,
    thumb: bool,
    cursor: Option<[f32; 2]>,
    active: bool,
    markers: Vec<overlay::sounds::Marker>,
    preview: Option<u16>,
    pub trail: std::collections::VecDeque<Vec3>,
}

pub(super) fn slot(id: usize) -> Result<i32> {
    id.checked_sub(PLAYER_SLOTS)
        .map(|i| i as i32)
        .ok_or_else(|| "Select a non-player actor.".into())
}

fn position(game: &mut Game, debug: &Debug) -> Result<[f32; 3]> {
    let point = debug.target.to_array().map(|v| v as f32);
    if debug.snap_to_floor {
        game.floor(point)?
            .ok_or_else(|| "No floor below this destination.".into())
    } else {
        Ok(point)
    }
}

fn focus(game: &Game, debug: &mut Debug, item: Item) -> Result<()> {
    if item == Item::FocusPlayer {
        debug.selected_actor = 0;
    }
    let actor = game
        .actor(debug.selected_actor)
        .ok_or("Select an actor in a mission.")?;
    let center = actor.position + Vec3::Y * actor.height * 0.55;
    let camera = debug.inspection_camera(game)?;
    let overhead = item == Item::Overhead;
    camera.pitch = if overhead { -1.55 } else { -0.3 };
    camera.position = center - camera.forward() * if overhead { 1800. } else { 600. };
    Ok(())
}

pub(super) fn behavior(game: &Game, debug: &mut Debug) {
    let info = slot(debug.selected_actor)
        .ok()
        .and_then(|slot| game.guard_behavior(slot));
    debug.actor_combat = info.and_then(|(_, combat)| combat);
    debug.actor_behavior = info.map(|(overrides, _)| overrides);
}

pub(super) fn catalog(game: &Game, menu: &mut Menu) {
    menu.actor_models.clear();
    for actor in game.actors() {
        let name = format!(
            "Model {} · AI {} · #{}",
            actor.model,
            actor.id,
            actor.slot + 2
        );
        menu.actor_models.push((actor.slot.to_string(), name));
    }
}

pub(super) fn change(
    game: &mut Game,
    debug: &mut Debug,
    menu: &Menu,
    item: Item,
    delta: Option<i32>,
) -> Result<bool> {
    use Item::*;
    match item {
        DebugLight | LightAxis(_) | FollowLight | Actor | Target(_) | SnapFloor | InspectActor
        | FreeCamera | FlightSpeed | Fov | FollowActor | Hitboxes | Collision | CollisionOnly
        | Xray | Labels | Sight | SightStance | Patrols | Events | SoundTriggers | Trail => {
            return match delta {
                Some(step) => debug.change_tool(game, item, step),
                None => debug.reset_tool(game, item),
            };
        }
        PlaceLight | PlayerLight | PlayerPosition | CameraPosition | SaveCamera | RestoreCamera
            if delta.is_some() =>
        {
            return debug.change_tool(game, item, 1);
        }
        _ => {}
    }
    if delta.is_none() {
        return Ok(false);
    }
    match item {
        FocusPlayer | FocusActor | Overhead => focus(game, debug, item)?,
        ActorPosition => {
            let actor = game
                .actor(debug.selected_actor)
                .ok_or("Select an actor in a mission.")?;
            debug.target = actor.position.round().as_ivec3().to_array().into();
        }
        Teleport | MoveActor | SpawnActor => {
            let pos = position(game, debug)?;
            match item {
                Teleport => game.move_player(0, pos)?,
                MoveActor => game.move_actor(slot(debug.selected_actor)?, pos)?,
                _ => {
                    let source = menu
                        .spawn_model
                        .parse::<i32>()
                        .map_err(|_| "Choose a mission actor first.")?;
                    let added =
                        game.spawn_actor(source, pos, f32::from(menu.spawn_yaw).to_radians())?;
                    debug.selected_actor = added as usize + PLAYER_SLOTS;
                }
            }
        }
        KillActor => game.kill_actor(slot(debug.selected_actor)?)?,
        RemoveActor => game.remove_actor(slot(debug.selected_actor)?)?,
        PickActorPosition | PickTeleport => {
            if !game.state().playing() {
                return Err("Start a mission before picking a floor.".into());
            }
            debug.pick_actor_position = item == PickActorPosition;
            debug.teleport_armed = item == PickTeleport;
        }
        _ => return Ok(false),
    }
    Ok(true)
}

fn ray(
    game: &Game,
    debug: &Debug,
    size: [u32; 2],
    cursor: [f32; 2],
    wide: bool,
) -> Option<(Vec3, Vec3)> {
    let view = game.frame().primary_view()?;
    let [x, y, w, h] = viewport(size, wide);
    let [vx, vy, vw, vh] = view.viewport.map(|v| v as f32);
    let u = ((cursor[0] - x) * 640. / w - vx) / vw;
    let v = ((cursor[1] - y) * 480. / h - vy) / vh;
    if !(0.0..=1.).contains(&u) || !(0.0..=1.).contains(&v) {
        return None;
    }
    let camera = debug
        .camera
        .or(debug.follow_camera)
        .or_else(|| game.camera())?;
    // Unproject a direction without subtracting nearly equal points at
    // Xbox stage coordinates tens of thousands of units from the origin.
    let tangent = (0.5 * camera.fov.to_radians()).tan();
    let right = camera.forward().cross(Vec3::NEG_Y).normalize();
    let up = right.cross(camera.forward());
    let ratio = (vw / vh) * if wide { 4. / 3. } else { 1. };
    let dir = camera.forward() + (right * (2. * u - 1.) * ratio + up * (1. - 2. * v)) * tangent;
    Some((camera.position, dir.try_normalize()?))
}

impl Session {
    pub(super) fn recenter_orbit(&mut self) {
        if let Some(actor) = self.debug.followed_inspection(&self.game) {
            self.inspection.orbit.recenter(actor);
        } else if self.settings.rfd_camera_relative {
            self.inspection.play_orbit = Orbit::default();
        }
    }

    pub(super) fn play_camera(&mut self, pads: &[Option<tenchu_rfd::Pad>; 4], blocked: bool) {
        let s = self.game.state();
        let player = &s.players[0];
        if !self.settings.rfd_camera_relative
            || !s.playing()
            || s.flags & 0x0400_0000 != 0
            || self.debug.camera.is_some()
            || self.debug.camera_actor.is_some()
            || s.mission_flags & 1 != 0
            || player.health <= 0.
        {
            self.game.set_orbit(None);
            self.inspection.play_orbit = Orbit::default();
            self.inspection.thumb = false;
            return;
        }
        let target = Target {
            id: 0,
            root: player.model as usize,
            position: Vec3::from(player.position) * 10.,
            yaw: yaw(player.heading),
        };
        let orbit = &mut self.inspection.play_orbit;
        orbit.observe(u64::from(s.total), target);
        let pad = pads
            .get(s.player_ports[0] as usize)
            .copied()
            .flatten()
            .unwrap_or_default();
        let clicked = pad.buttons & tenchu_rfd::Pad::RIGHT_THUMB != 0;
        if !blocked && clicked && !self.inspection.thumb && !self.settings.rfd_sheathing.enabled {
            orbit.recenter(target);
        }
        self.inspection.thumb = clicked;
        let nav = &self.settings.navigation;
        if self.game.orbit_visible() && !blocked {
            let stick = glam::Vec2::from_array(pad.right.map(f32::from)) / 32768.;
            orbit.analog_look(stick, 1. / tenchu_rfd::TICKS_PER_SECOND as f32, nav);
        }
        self.game.set_orbit(Some(tenchu_rfd::OrbitView {
            yaw: orbit.yaw,
            pitch: orbit.pitch,
            distance: f32::from(nav.distance) * 10.,
            align_aim: self.settings.rfd_align_aim,
        }));
    }

    pub(super) fn camera_matrix(&self) -> Option<Mat4> {
        if let Some(camera) = self.debug.camera.or(self.debug.follow_camera) {
            projection(&self.game, camera)
        } else {
            self.inspection.cinematic.sample(&self.settings)
        }
    }

    pub(super) fn cancel_tool(&mut self) -> bool {
        let d = &mut self.debug;
        if d.pick_actor_position || d.teleport_armed {
            d.pick_actor_position = false;
            d.teleport_armed = false;
        } else if d.click_kill || d.click_teleport {
            d.click_kill = false;
            d.click_teleport = false;
            self.settings
                .experiment
                .capture(Runtime::Darkness, d, Item::ClickKill, false);
            self.save_settings();
        } else if d.camera.is_some() || d.camera_actor.is_some() {
            d.return_camera();
        } else {
            return false;
        }
        true
    }

    pub(super) fn stop_preview(&mut self) {
        if self.inspection.preview.take().is_some()
            && let Some(audio) = &self.audio
        {
            audio.preview(None);
        }
        self.inspection.markers.clear();
    }

    pub(super) fn camera_tick(&mut self, elapsed: f32, blocked: bool) {
        let active = matches!(self.game.state().mode, 3 | 5);
        if !active
            || !self.debug.sound_triggers
            || self.debug.photo_mode
            || self.randomizer.open()
            || self.launcher
            || !self.focused
        {
            self.stop_preview();
        }
        if self.inspection.active && !active {
            self.debug.return_camera();
            self.debug.bookmark = None;
            self.debug.selected_actor = 0;
            self.inspection = Inspection::default();
        }
        self.inspection.active = active;
        if !active {
            return;
        }
        let d = &mut self.debug;
        if let Some(actor) = d.followed_inspection(&self.game) {
            let mut target = Target::from(actor);
            // Shared orbit distances use ten units per Xbox stage unit.
            target.position *= 10.;
            let orbit = &mut self.inspection.orbit;
            orbit.observe(u64::from(self.game.state().total), target);
            if !blocked {
                if self.controls.take_recenter() {
                    orbit.recenter(target)
                }
                orbit.analog_look(
                    self.controls.sticks()[1],
                    elapsed,
                    &self.settings.navigation,
                );
            }
            let center = actor.position + Vec3::Y * actor.height * 0.6;
            let mut camera =
                orbit.camera_with(center * 10., elapsed, &self.settings.navigation, |a, b| {
                    let pos = self.game.trace((a * 0.1).into(), (b * 0.1).into()).ok()??;
                    Some(a.distance(Vec3::from(pos) * 10.) / a.distance(b))
                });
            camera.position *= 0.1;
            d.follow_camera = Some(camera);
        } else if d.camera_actor.is_some() {
            d.return_camera();
        }
        if !blocked && let Some(camera) = &mut d.camera {
            camera.advance(
                &self.controls,
                elapsed,
                f32::from(d.flight_speed) * 100.,
                &self.settings.navigation,
            );
        }
    }

    pub(super) fn camera_event(&mut self, event: &WindowEvent, size: [u32; 2]) {
        if self.panel.open || self.randomizer.open() || self.launcher || !self.focused {
            return;
        }
        match event {
            WindowEvent::CursorMoved { position, .. } => {
                self.inspection.cursor = Some([position.x as f32, position.y as f32])
            }
            WindowEvent::CursorLeft { .. } => self.inspection.cursor = None,
            WindowEvent::Touch(touch) if touch.phase == winit::event::TouchPhase::Started => {
                if let Err(e) = self.pick_sound([touch.location.x as f32, touch.location.y as f32])
                {
                    self.notice(e);
                }
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Middle,
                ..
            } => self.recenter_orbit(),
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Right,
                ..
            } => self.debug.looking = *state == ElementState::Pressed,
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                if let Some(cursor) = self.inspection.cursor
                    && let Err(e) = self.pick(size, cursor)
                {
                    self.notice(e)
                }
            }
            _ => {}
        }
    }

    pub(super) fn look(&mut self, dx: f64, dy: f64) {
        if !self.debug.looking
            || self.panel.open
            || self.randomizer.open()
            || self.launcher
            || !self.focused
        {
            return;
        }
        let nav = &self.settings.navigation;
        if let Some(camera) = &mut self.debug.camera {
            let scale = f64::from(nav.mouse_sensitivity) / 100.;
            camera.mouse_look(dx * scale, dy * scale, nav);
        } else if self.debug.camera_actor.is_some() {
            self.inspection.orbit.mouse(dx, dy, nav);
        } else if self.game.orbit_visible() && self.settings.rfd_camera_relative {
            self.inspection.play_orbit.mouse(dx, dy, nav);
        }
    }

    fn pick(&mut self, size: [u32; 2], cursor: [f32; 2]) -> Result<()> {
        if self.pick_sound(cursor)? {
            return Ok(());
        }
        let Some((origin, dir)) = ray(
            &self.game,
            &self.debug,
            size,
            cursor,
            widescreen(&self.game, &self.settings),
        ) else {
            return Ok(());
        };
        let d = &mut self.debug;
        if d.pick_actor_position || d.teleport_armed || d.click_teleport {
            let pos = self
                .game
                .trace(origin.into(), (origin + dir * 50000.).into())?
                .ok_or("No floor under the pointer.")?;
            d.target = pos.map(|v| v.round() as i32).into();
            if !d.pick_actor_position {
                self.game.move_player(0, pos)?;
            }
            if d.pick_actor_position {
                self.panel.open = true;
            }
            d.pick_actor_position = false;
            d.teleport_armed = false;
        } else if d.camera.is_some() || d.click_kill {
            let hit = Scene::actors(&self.game)
                .filter_map(|a| {
                    if d.click_kill && a.id < 2 {
                        return None;
                    }
                    let radius = if a.id < 2 {
                        self.game.state().players[a.id].radius
                    } else {
                        self.game
                            .actors()
                            .iter()
                            .find(|n| n.slot as usize + 2 == a.id)?
                            .radius
                    };
                    let ext = Vec3::new(radius, 0., radius);
                    let near = crate::debug::ray_box(
                        origin,
                        dir,
                        a.position - ext + Vec3::Y * a.height.min(-1.),
                        a.position + ext,
                    )?;
                    Some((near, a.id))
                })
                .min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((_, id)) = hit {
                d.selected_actor = id;
                if d.click_kill {
                    self.game.kill_actor(slot(id)?)?;
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tenchu_rfd::fixtures;

    #[test]
    #[ignore = "requires a user-supplied Xbox disc"]
    fn primary_camera_and_picking() -> Result<()> {
        let path = std::path::PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        for split in [false, true] {
            let mut game = Game::open(
                crate::source::open_disc(&path)?,
                None,
                Box::new(fixtures::EndMovies),
            )?;
            if split {
                fixtures::split_screen(&mut game, true)?
            } else {
                fixtures::story(&mut game, true, |_| Ok(()))?
            }
            let initial = *game.state();
            let mut d = Debug::default();
            let mut menu = Menu::default();
            catalog(&game, &mut menu);
            let view = game.frame().primary_view().ok_or("No gameplay view")?;
            assert_eq!(Runtime::Darkness.unavailable(Item::Events), None);
            assert!(change(&mut game, &mut d, &menu, Item::Events, Some(1))?);
            assert!(d.events);
            assert!(change(&mut game, &mut d, &menu, Item::Events, None)?);
            assert!(!d.events);
            assert_eq!(Runtime::Darkness.unavailable(Item::SoundTriggers), None);
            assert!(change(
                &mut game,
                &mut d,
                &menu,
                Item::SoundTriggers,
                Some(1)
            )?);
            assert!(d.sound_triggers);
            assert!(change(&mut game, &mut d, &menu, Item::SoundTriggers, None)?);
            assert!(!d.sound_triggers);
            assert_eq!(game.state().total, initial.total);
            let width = if split { 320 } else { 640 };
            assert_eq!(view.viewport, [0, 0, width, 480]);
            for item in [
                Item::FreeCamera,
                Item::SaveCamera,
                Item::Actor,
                Item::Overhead,
                Item::RestoreCamera,
            ] {
                assert_eq!(Runtime::Darkness.unavailable(item), None);
                assert!(change(&mut game, &mut d, &menu, item, Some(1))?);
            }
            let camera = d.camera.unwrap();
            let matrix = projection(&game, camera).unwrap();
            for wide in [false, true] {
                for size in [[640, 480], [800, 1200], [1920, 1080]] {
                    let [x, y, w, h] = viewport(size, wide);
                    let side = width as f32 / 640.;
                    for (u, v) in [(0.5, 0.5), (0.2, 0.8), (0.75, 0.1)] {
                        let (eye, dir) =
                            ray(&game, &d, size, [x + w * side * u, y + h * v], wide).unwrap();
                        let p = (eye + dir * 1000.) * STAGE;
                        for m in [view.matrix(), matrix] {
                            let ndc = aspect(m, wide).project_point3(p);
                            assert!((ndc.x - (2. * u - 1.)).abs() < 0.0001, "{ndc:?}");
                            assert!((ndc.y - (1. - 2. * v)).abs() < 0.0001, "{ndc:?}");
                        }
                    }
                    if split {
                        assert!(ray(&game, &d, size, [x + w * 0.75, y + h * 0.5], wide).is_none());
                    }
                }
            }
            assert_eq!(initial, *game.state());
            if !split {
                assert!(!menu.actor_models.is_empty());
                assert!(change(
                    &mut game,
                    &mut d,
                    &menu,
                    Item::ActorPosition,
                    Some(1)
                )?);
                assert_eq!(
                    d.target.to_array(),
                    game.actors()[0].position.map(|v| v.round() as i32)
                );
                assert!(change(&mut game, &mut d, &menu, Item::Teleport, Some(1))?);
                assert_eq!(game.state().players[0].position, game.actors()[0].position);
                assert_eq!(initial.total, game.state().total);
            }
        }
        Ok(())
    }
}
