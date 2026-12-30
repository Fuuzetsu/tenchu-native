use super::Session;
use crate::settings::Navigation;
use glam::Vec2;
use tenchu_kurenai::{input::Pad, world::World};

#[derive(Default)]
pub(super) struct MouseCamera {
    dragging: bool,
    motion: Vec2,
}

impl Session {
    fn mouse_camera_active(&self) -> bool {
        self.settings.kurenai_mouse_camera
            && self.focused
            && !self.paused
            && self.debug.camera.is_none()
            && self.debug.camera_actor.is_none()
            && (!self.menu_active() || !self.multiplayer.open && self.network_view().is_some())
            && self.in_play()
    }

    pub(super) fn mouse_button(&mut self, pressed: bool) {
        self.mouse = MouseCamera {
            dragging: pressed && self.mouse_camera_active(),
            ..Default::default()
        };
    }

    pub(super) fn mouse_motion(&mut self, dx: f64, dy: f64) {
        if self.mouse.dragging && self.mouse_camera_active() {
            self.mouse.motion += Vec2::new(dx as f32, dy as f32);
        }
    }
}

impl MouseCamera {
    pub fn sample(
        &mut self,
        pad: &mut Pad,
        world: Option<&World>,
        slot: usize,
        navigation: &Navigation,
    ) {
        let motion = std::mem::take(&mut self.motion);
        if motion == Vec2::ZERO {
            return;
        }
        let Some(w) = world.filter(|w| w.playing() && !w.mission.game.paused) else {
            return;
        };
        let camera = if slot == 0 {
            &w.camera
        } else if let Some(p) = w.partner.as_ref().filter(|p| p.visible) {
            &p.camera
        } else {
            return;
        };
        if !camera.scripted() {
            Self::turn(pad, camera.mode, motion, navigation);
        }
    }

    fn turn(pad: &mut Pad, mode: usize, motion: Vec2, navigation: &Navigation) {
        let target = match mode {
            0..=3 => &mut pad.right,
            0x17..=0x26 => &mut pad.left,
            _ => return,
        };
        let delta = [
            motion.x,
            if navigation.invert_y {
                motion.y
            } else {
                -motion.y
            },
        ];
        for (axis, travel) in target.iter_mut().zip(delta) {
            // Only replace a neutral axis. Bins 3..=5 give no turn in
            // the JP camera tables. A short drag should reach bin 2 or 6.
            if axis.abs_diff(127) <= 15 && travel != 0. {
                let amount = travel * 4. * f32::from(navigation.mouse_sensitivity) / 100.;
                *axis = (127. + 49. * travel.signum() + amount).round() as u8;
            }
        }
    }
}

#[test]
fn mouse_stick_respects_active_axes_and_aim_direction() {
    use tenchu_kurenai::input::Port;
    let mut nav = Navigation::default();
    let mut port = Port::default();
    let mut pad = Pad {
        right: [0, 127],
        ..Default::default()
    };
    MouseCamera::turn(&mut pad, 0, Vec2::ONE, &nav);
    port.update(pad);
    assert_eq!(pad.right[0], 0);
    assert_eq!(pad.left, [127; 2]);
    assert!(port.axes[1] < 3);
    let mut aim = Pad::default();
    nav.invert_y = true;
    MouseCamera::turn(&mut aim, 0x24, Vec2::splat(2.), &nav);
    port.update(aim);
    assert_eq!(aim.right, [127; 2]);
    assert!(port.axes[2] > 5 && port.axes[3] > 5);
    let mut fast = Pad::default();
    nav.mouse_sensitivity = 300;
    MouseCamera::turn(&mut fast, 0x17, Vec2::splat(2.), &nav);
    assert!(fast.left[0] > aim.left[0]);
    let mut wall = Pad::default();
    MouseCamera::turn(&mut wall, 11, Vec2::splat(100.), &nav);
    assert_eq!(wall, Pad::default());
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_mouse_camera() -> tenchu_assets::Result<()> {
    use super::{Campaign, Disc, Players, Settings, Storage, Store};
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let disc = Disc::open(crate::source::open_disc(path.as_ref())?)?;
    let root = std::env::temp_dir().join(format!("tenchu-krn-pointer-{}", std::process::id()));
    let mut s = Session::with_campaign(
        Campaign::open(disc, Storage::volatile(), Some((0, 0)), true)?,
        Settings::default(),
        Store {
            path: root.join("settings.json"),
        },
        Players::Keyboard,
        None,
        crate::settings::library::Manager::new(root.join("presets.json")),
    );
    for _ in 0..90 {
        s.campaign.tick(&mut s.pads.ports, &mut || 7)?;
    }
    assert!(s.in_play());
    let w = s.campaign.world_mut().unwrap();
    w.camera.mode = 0;
    w.partner.as_mut().unwrap().camera.mode = 0x25;
    let sample = |s: &mut Session, slot| {
        let mut pad = Pad::default();
        s.mouse
            .sample(&mut pad, s.campaign.world(), slot, &s.settings.navigation);
        pad
    };
    s.mouse_button(true);
    s.mouse_motion(24., 0.);
    assert_eq!(sample(&mut s, 0), Pad::default());
    s.settings.kurenai_mouse_camera = true;
    s.mouse_button(true);
    s.mouse_motion(12., 0.);
    s.mouse_motion(12., 0.);
    let follow = sample(&mut s, 0);
    assert_eq!(follow.right, [255, 127]);
    assert_eq!(follow.left, [127; 2]);
    assert_eq!(sample(&mut s, 0), Pad::default());
    s.mouse_motion(-24., 0.);
    let aim = sample(&mut s, 1);
    assert_eq!(aim.left, [0, 127]);
    assert_eq!(aim.right, [127; 2]);
    s.mouse_motion(16., 0.);
    s.reset_input();
    s.mouse_motion(16., 0.);
    assert_eq!(sample(&mut s, 0), Pad::default());
    Ok(())
}
