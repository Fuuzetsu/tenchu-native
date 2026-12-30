use super::super::graphics::Options;
use super::Session;
use crate::{
    debug::inspection::Scene,
    settings::menu::{Item, Page},
};
use glam::{Mat4, Vec3};
use tenchu_assets::Result;
use tenchu_kurenai::{camera, combat::Hit, world::World};

fn ray(
    world: &World,
    options: &Options,
    size: [f32; 2],
    pointer: [f32; 2],
) -> Option<(Vec3, Vec3)> {
    let count = if options.split(world) { 2 } else { 1 };
    let aspect = options.aspect(world);
    let split = (count == 2).then_some(options.split_layout);
    let (index, x, y) = (0..count).find_map(|index| {
        let [left, top, width, height] = aspect.viewport(size, index, split);
        let x = (pointer[0] - left) / width;
        let y = (pointer[1] - top) / height;
        ((0.0..1.).contains(&x) && (0.0..1.).contains(&y)).then_some((index, x, y))
    })?;
    let lens = options.projection(world, index);
    // Intersect the pointer's horizontal and vertical clip planes. This
    // keeps roll and off-centre lenses without inverting the GS depth.
    let rows = Mat4::from_cols_array_2d(&aspect.clip(lens.matrix)).transpose();
    let right = rows.x_axis - (2. * x - 1.) * rows.w_axis;
    let down = rows.y_axis - (1. - 2. * y) * rows.w_axis;
    let dir = down.truncate().cross(right.truncate()).try_normalize()?;
    Some((lens.eye, dir))
}

fn body_distance(body: Hit, origin: Vec3, dir: Vec3) -> Option<f32> {
    let Hit::Cylinder {
        center,
        offset,
        radius,
        height,
    } = body
    else {
        return None;
    };
    let local = origin - (center + offset);
    let flat = dir.with_y(0.);
    let a = flat.length_squared();
    let b = flat.dot(local);
    let c = local.with_y(0.).length_squared() - radius * radius;
    let (mut near, mut far) = (0f32, f32::INFINITY);
    if a > 0. {
        let discriminant = b * b - a * c;
        if discriminant < 0. {
            return None;
        }
        let root = discriminant.sqrt();
        near = near.max((-b - root) / a);
        far = (-b + root) / a;
    } else if c > 0. {
        return None;
    }
    if dir.y != 0. {
        let base = -local.y / dir.y;
        let top = (height - local.y) / dir.y;
        near = near.max(base.min(top));
        far = far.min(base.max(top));
    } else if !(height.min(0.)..=height.max(0.)).contains(&local.y) {
        return None;
    }
    (near <= far).then_some(near)
}

impl Session {
    pub(super) fn cancel_pick(&mut self) -> bool {
        let d = &mut self.debug;
        let active = d.teleport_armed || d.pick_actor_position || d.click_teleport || d.click_kill;
        d.teleport_armed = false;
        d.pick_actor_position = false;
        d.click_teleport = false;
        d.click_kill = false;
        active
    }

    pub(super) fn arm_pick(&mut self, item: Item) -> Result<()> {
        if self.campaign.world().is_none() || self.multiplayer.active() {
            return Err("Start a local mission to use the pointer.".into());
        }
        let off = (self.debug.click_kill && item == Item::ClickKill)
            || (self.debug.click_teleport && item == Item::ClickTeleport);
        self.cancel_pick();
        if !off {
            let d = &mut self.debug;
            d.teleport_armed = item == Item::PickTeleport;
            d.pick_actor_position = item == Item::PickActorPosition;
            d.click_teleport = item == Item::ClickTeleport;
            d.click_kill = item == Item::ClickKill;
            let player = d.kurenai.coop.then_some(d.kurenai.player + 1);
            self.close();
            self.notice = Some(match item {
                Item::ClickKill => "Click or tap an enemy to defeat it. Esc cancels.".into(),
                Item::ClickTeleport | Item::PickTeleport if let Some(player) = player => {
                    format!("Click or tap a surface to move player {player}. Esc cancels.")
                }
                _ => "Click or tap a stage surface. Esc cancels.".into(),
            });
        }
        Ok(())
    }

    pub(super) fn pointer(&mut self, size: [u32; 2], at: [f32; 2]) -> bool {
        if !self.focused || self.menu_active() || self.dialog.active() {
            return false;
        }
        let d = &self.debug;
        let picking = d.teleport_armed || d.pick_actor_position || d.click_teleport || d.click_kill;
        if !picking
            && d.sound_triggers
            && !d.photo_mode
            && !self.multiplayer.active()
            && let Some(message) =
                self.sounds
                    .preview(at, self.campaign.mixer(), self.audio.as_ref())
        {
            self.notice = Some(message);
            return true;
        }
        if (picking || d.camera.is_some())
            && let Err(error) = self.pick(size.map(|n| n as f32), at)
        {
            self.notice = Some(error);
        }
        picking
    }

    fn pick(&mut self, size: [f32; 2], at: [f32; 2]) -> Result<()> {
        let Some(w) = self.campaign.world() else {
            return Ok(());
        };
        let Some((eye, dir)) = ray(w, &self.options(), size, at) else {
            return Ok(());
        };
        let surface = camera::surface(&w.stage, eye, eye + dir * 50000.);
        let d = &mut self.debug;
        if d.teleport_armed || d.pick_actor_position || d.click_teleport {
            let hit = surface.ok_or("No stage surface under the pointer.")?;
            d.target = hit.round().as_ivec3().to_array().into();
            if d.pick_actor_position {
                d.pick_actor_position = false;
                self.panel.select_page(Page::Actor);
                self.panel.open = true;
                self.notice = None;
                self.reset_input();
            } else {
                self.actor_tool(Item::Teleport)?;
                self.debug.teleport_armed = false;
            }
        } else {
            let limit = surface
                .filter(|_| !d.xray)
                .map_or(f32::INFINITY, |p| eye.distance(p));
            let hit = w
                .actors()
                .filter_map(|actor| {
                    let body = w.mission.combat.object(Some(actor.id))?.body;
                    let distance = body_distance(body, eye, dir)?;
                    (distance <= limit).then_some((distance, actor.id))
                })
                .min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((_, id)) = hit {
                d.selected_actor = id;
                if d.click_kill {
                    self.actor_tool(Item::KillActor)?;
                } else {
                    self.notice = Some(format!("Selected actor #{id}"));
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
pub(super) fn check_split(w: &World, options: Options) {
    let size = [1200., 900.];
    assert!(options.split(w));
    assert!(ray(w, &options, size, [300., 224.]).is_none());
    assert!(ray(w, &options, size, [900., 676.]).is_none());
    for i in 0..2 {
        let (eye, dir) = ray(w, &options, size, [600. * i as f32 + 450., 337.5]).unwrap();
        let lens = w.projection_for(i);
        assert_eq!(eye, lens.eye);
        let p = lens.project(eye + dir * 450.).unwrap();
        // Large stage coordinates lose fractional bits in the dot
        // products. Compare at the 12.4 precision of the GS viewport.
        assert_eq!((p.x * 16.).round(), 2176. * 16.);
        assert_eq!((p.y * 16.).round(), 1992. * 16.);
    }

    let mut wide = options.clone();
    wide.widescreen = true;
    for i in 0..2 {
        let view = w.projection_for(i);
        for x in [32., 256., 480.] {
            let pointer = [i as f32 * 512. + x, 144.];
            let size = [1024., 288.];
            assert_eq!(ray(w, &options, size, pointer).is_some(), x == 256.);
            let (eye, dir) = ray(w, &wide, size, pointer).unwrap();
            assert_eq!(eye, view.eye);
            let p = view.project(eye + dir * 450.).unwrap();
            assert!(((p.x - 2048.) * 0.75 + 256. - x).abs() < 1. / 16.);
            assert!((p.y - 2048.).abs() < 1. / 16.);
        }
        assert!(ray(w, &wide, size, [600. * i as f32 + 300., 279.]).is_none());
        let mut stacked = wide.clone();
        stacked.split_layout = crate::settings::KurenaiSplit::Stacked;
        let panel_y = 450. * i as f32 + 225.;
        assert!(ray(w, &stacked, size, [199., panel_y]).is_none());
        assert!(ray(w, &stacked, size, [1000., panel_y]).is_none());
        let expected = ray(w, &wide, [1024., 288.], [512. * i as f32 + 384., 144.]);
        assert_eq!(ray(w, &stacked, size, [800., panel_y]), expected);
    }
}

#[test]
fn signed_cylinder_picking() {
    let body = Hit::Cylinder {
        center: Vec3::new(20., 70., 100.),
        radius: 20.,
        height: -140.,
        offset: Vec3::X * -20.,
    };
    assert_eq!(body_distance(body, Vec3::ZERO, Vec3::Z), Some(80.));
    assert_eq!(
        body_distance(body, Vec3::new(0., -80., 101.), Vec3::Y),
        Some(10.)
    );
    assert_eq!(body_distance(body, Vec3::new(0., -80., 79.), Vec3::Y), None);
    assert_eq!(body_distance(body, Vec3::Z * 150., Vec3::Z), None);
    assert_eq!(body_distance(body, Vec3::Y * 75., Vec3::Z), None);
}
