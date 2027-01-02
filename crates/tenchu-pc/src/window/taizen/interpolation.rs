use super::*;
use tenchu_taizen::render::interpolation::History;

#[derive(Default)]
pub(super) struct Animation {
    pub poses: History,
    pub phase: Option<f32>,
}

impl Animation {
    pub fn tick(&mut self, game: &Game, enabled: bool) {
        self.poses.advance(game, enabled);
        self.phase = None;
    }

    fn set_phase(&mut self, game: &Game, phase: Option<f32>) -> bool {
        // A room can wait several deadlines for the next confirmed input.
        // Never start the same pose pair again while it waits.
        if phase.is_none() || phase < self.phase {
            self.poses = History::default();
        }
        let phase = phase.filter(|_| self.poses.ready(game));
        let changed = self.phase != phase;
        self.phase = phase;
        changed
    }
}

impl Application {
    pub(super) fn sample_animation(&mut self) {
        let rate = if self.session.room.is_some() {
            100
        } else {
            self.rate()
        };
        let s = &mut self.session;
        let enabled = s.settings.graphics.interpolation
            && !s.settings.retro
            && !s.paused
            && !s.rewind.preview
            && self.focused
            && !s.tools_open()
            && s.media.frame().is_none()
            && rate != 0;
        let phase = enabled.then(|| {
            let remaining = self.next.saturating_duration_since(s.last);
            let tick = PERIOD * 100 / rate;
            (1. - remaining.div_duration_f32(tick)).clamp(0., 1.)
        });
        if let Some(r) = &mut s.room {
            s.update |= r.world.animation.set_phase(&r.games[r.slot], phase);
        } else {
            s.update |= s.world.animation.set_phase(&s.game, phase);
            if let Some(peer) = &s.peer {
                s.update |= s.partner_world.animation.set_phase(peer, phase);
            }
        }
    }

    pub(super) fn redraw_at(&self, window: &winit::window::Window) -> Instant {
        let s = &self.session;
        let smooth = |w: &effects::World| w.animation.phase.is_some();
        let active = if let Some(room) = &s.room {
            smooth(&room.world)
        } else {
            smooth(&s.world) || (s.peer.is_some() && smooth(&s.partner_world))
        };
        if !active {
            return self.next;
        }
        let refresh = window
            .current_monitor()
            .and_then(|m| m.refresh_rate_millihertz())
            .unwrap_or(60000)
            .clamp(30000, 360000);
        frame_deadline(s.last, self.next, refresh)
    }
}

// Anchor intermediate draws to the fixed tick boundary. Missing a display
// deadline skips only that presentation, without shifting the next tick.
fn frame_deadline(last: Instant, next: Instant, millihertz: u32) -> Instant {
    let interval = Duration::from_nanos(1_000_000_000_000 / u64::from(millihertz));
    let remaining = next
        .saturating_duration_since(last)
        .saturating_sub(interval / 2);
    next - interval * (remaining.as_nanos() / interval.as_nanos()) as u32
}

#[test]
fn late_redraws_keep_the_next_psp_deadline() {
    let start = Instant::now();
    let next = start + PERIOD;
    let ms = Duration::from_millis;
    let half = frame_deadline(start, next, 60_000);
    assert!(half > start + ms(16) && half < start + ms(17));
    assert_eq!(frame_deadline(start + ms(1), next, 60_000), half);
    assert_eq!(frame_deadline(half + ms(4), next, 60_000), next);
    assert_eq!(frame_deadline(next + ms(20), next, 60_000), next);
    let mut t = start;
    for _ in 0..4 {
        let previous = t;
        t = frame_deadline(previous, next, 120_000);
        assert!(t > previous + ms(8) && t < previous + ms(9));
    }
    assert_eq!(t, next);
}

#[test]
#[ignore = "needs TENCHU_TAIZEN_DISC"]
fn moving_poses_and_camera_are_display_only() -> Result<()> {
    use tenchu_taizen::render::{Artwork, Options};
    let path = Destination::Taizen.connected()?.ok_or("Missing disc")?;
    let launch = Launch::parse(&[
        "--mission".into(),
        "16".into(),
        "--character".into(),
        "2".into(),
    ])?;
    let mut app = Application::new(Assets::open(source::open_disc(&path)?)?, launch)?;
    app.focused = true;
    let s = &mut app.session;
    s.settings.graphics = Default::default();
    // The pose endpoints below use the disc textures from Game::render.
    s.settings.graphics.asset_pack = false;
    s.settings.graphics.interpolation = true;
    s.settings.retro = false;
    s.debug.speed = 100;
    s.settings.taizen.resolution = 1;
    for _ in 0..600 {
        let g = &mut s.game;
        g.tick(Input {
            buttons: if g.briefing_ready() || g.in_scene() && g.frame().is_multiple_of(12) {
                8
            } else {
                0
            },
            ..Default::default()
        })?;
        g.take_movie();
        if !g.menu_controls() {
            break;
        }
    }
    let mut before = s.game.view();
    for _ in 0..45 {
        before = s.game.view();
        s.game.tick(Input {
            y: 0,
            ..Default::default()
        })?;
        s.world.tick(&s.game, &s.settings.graphics);
    }
    let after = s.game.view();
    assert!(
        before.eye.distance(after.eye) > 0.1,
        "expected a moving gameplay camera"
    );
    let original = s.game.render();
    let memory = s.game.mission_memory().to_vec();
    app.next = s.last + PERIOD / 2;
    app.sample_animation();
    let s = &mut app.session;
    let mid = s.lens();
    assert!(mid.eye.abs_diff_eq(before.eye.lerp(after.eye, 0.5), 0.001));
    let mut frames = Vec::new();
    for alpha in [0., 0.5, 1.] {
        // Keep the camera fixed to isolate the joint and equipment transforms.
        let pose = s.world.animation.poses.sample(
            &s.game,
            alpha,
            crate::visuals::interpolation::blend_affine,
        );
        let pixels = s.game.render_frame(
            &Artwork::new(),
            Options {
                pose,
                ..Default::default()
            },
            |_| {},
        );
        if let Some(dir) = std::env::var_os("TAIZEN_VISUALS") {
            command::encode(
                std::fs::File::create(Path::new(&dir).join(format!("pose-{alpha}.png")))
                    .map_err(|e| e.to_string())?,
                [480, 272],
                &pixels,
            )?;
        }
        frames.push(pixels);
    }
    assert!(frames[2] == original);
    for endpoint in [&frames[0], &frames[2]] {
        assert!(
            endpoint
                .iter()
                .zip(&frames[1])
                .filter(|(a, b)| a != b)
                .count()
                > 1000
        );
    }
    assert!(s.pixels().1 != original);
    s.paused = true;
    app.sample_animation();
    assert!(app.session.pixels().1 == original);
    app.session.paused = false;
    app.session.settings.retro = true;
    app.sample_animation();
    assert!(app.session.pixels().1 == original);
    assert!(*app.session.game.mission_memory() == memory);
    Ok(())
}
