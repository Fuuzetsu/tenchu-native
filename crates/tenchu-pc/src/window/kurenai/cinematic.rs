//! Presentation only. The source camera still drives input, visibility and effects.
use super::{Campaign, Settings};
use crate::visuals::stealth_camera::blend_orbit;
use glam::Vec3;
use tenchu_kurenai::{camera::obstruction, player::View, world::World};

type Pose = (View, f32);

#[derive(Default)]
pub(super) struct Cameras {
    generation: u64,
    views: [Blend; 2],
}

#[derive(Default)]
struct Blend {
    last: Option<Frame>,
    transition: Option<(Pose, u8)>,
}

struct Frame {
    tick: u32,
    position: Vec3,
    stealth: bool,
    pose: Pose,
}

impl Cameras {
    pub(super) fn advance(&mut self, campaign: &Campaign, settings: &Settings) {
        let Some(world) = campaign
            .world()
            .filter(|w| settings.graphics.stealth_camera && !settings.retro && w.playing())
        else {
            *self = Self::default();
            return;
        };
        if self.generation != campaign.generation {
            self.generation = campaign.generation;
            self.views = Default::default();
        }
        for (i, blend) in self.views.iter_mut().enumerate() {
            blend.advance(world, i);
        }
    }

    pub(super) fn sample(&self, campaign: &Campaign) -> [Option<Pose>; 2] {
        let Some(world) = campaign
            .world()
            .filter(|_| campaign.generation == self.generation)
        else {
            return [None; 2];
        };
        self.views.each_ref().map(|view| {
            view.transition?;
            let frame = view.last.as_ref()?;
            (frame.tick == world.mission.total_count).then_some(frame.pose)
        })
    }
}

impl Blend {
    fn advance(&mut self, w: &World, index: usize) {
        let (player, camera) = if index == 0 {
            (&w.player, &w.camera)
        } else if let Some(p) = w.partner.as_ref().filter(|p| p.separate_view(&w.mission)) {
            (&p.player, &p.camera)
        } else {
            *self = Self::default();
            return;
        };
        let stealth = camera.stealth_shot(player.actor.id);
        if camera.scripted() && !stealth {
            *self = Self::default();
            return;
        }
        let tick = w.mission.total_count;
        if w.mission.game.paused {
            if let Some(frame) = &mut self.last {
                frame.tick = tick;
            }
            return;
        }
        if self.last.as_ref().is_some_and(|f| f.tick == tick) {
            return;
        }
        let position = player.actor.position;
        let mut pose = (camera.view(), camera.focal());
        if let Some(last) = &self.last
            && last.tick.wrapping_add(1) == tick
            && (position - last.position).abs().max_element() < 200.
        {
            if last.stealth != stealth {
                self.transition = Some((last.pose, 0));
            }
        } else {
            self.transition = None;
        }
        if let Some(((from, focal), elapsed)) = self.transition {
            let step = elapsed + 1;
            let t = f32::from(step) / 12.;
            let (goal, lens) = pose;
            if step < 12 {
                let t = t * t * (3. - 2. * t);
                let (eye, target) = blend_orbit(from.eye, from.target, goal.eye, goal.target, t);
                let eye = obstruction(&w.stage, target, eye)
                    .map_or(eye, |hit| hit + (target - hit).normalize_or_zero() * 2.);
                let d = target - eye;
                let lens = focal + (lens - focal) * t;
                if d.x * d.x + d.z * d.z > 1. && lens > 0. {
                    pose = (
                        View {
                            eye,
                            target,
                            yaw: d.x.atan2(d.z),
                            ..goal
                        },
                        lens,
                    );
                    self.transition = Some(((from, focal), step));
                } else {
                    self.transition = None;
                }
            } else {
                self.transition = None;
            }
        }
        self.last = Some(Frame {
            tick,
            position,
            stealth,
            pose,
        });
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_cinematic_views() -> tenchu_assets::Result<()> {
    use super::{Disc, Players, Session, Storage, Store};
    use tenchu_kurenai::{
        input::{Pad, Port, SQUARE},
        player::Control,
    };

    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let disc = Disc::open(crate::source::open_disc(path.as_ref())?)?;
    let root = std::env::temp_dir().join(format!("tenchu-krn-camera-{}", std::process::id()));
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
    s.settings.graphics.stealth_camera = true;
    let w = s.campaign.world_mut().unwrap();
    w.story = None;
    w.mission.game.cutscene_status = 0;
    w.mission.game.cutscene_mode = 0;
    w.mission.game.hidden = false;
    let idle = Port::default();
    for _ in 0..12 {
        w.tick_coop([&idle; 2], [Control::default(); 2], &mut || 7)?;
    }
    let place = w
        .actor_templates()
        .find_map(|(i, d)| {
            ((1000..5100).contains(&d.category)
                && w.roster.get(i).is_some()
                && !w.roster.layout.placements[i].routes.is_empty())
            .then_some(i)
        })
        .unwrap();
    let pos = w.player.actor.position + Vec3::new(200., 0., -60.);
    w.mission.master.precaution = 1;
    for (i, x) in [-300., 0.].into_iter().enumerate() {
        let id = w.spawn_actor(place, pos + Vec3::new(x, 0., -60.), 0, &mut || 7)?;
        w.roster.get_mut(id - 0x100).unwrap().unit.actor.target = Some(1 - i);
        let p = if i == 0 {
            &mut w.player
        } else {
            &mut w.partner.as_mut().unwrap().player
        };
        p.actor.position = pos + Vec3::X * x;
        p.actor.stage_position = p.actor.position;
        p.actor.rotation.y = 0.;
        p.model.set_position(p.actor.position);
        p.model.set_direction(p.actor.rotation);
        p.actor.change_action(1);
        p.actor.update_contact(&mut w.mission.combat, true);
    }
    s.cinematic.advance(&s.campaign, &s.settings);
    let mut attack = Port::default();
    attack.update(Pad {
        buttons: SQUARE,
        ..Default::default()
    });
    let mut transitions = [[0; 2]; 2];
    for tick in 0..540 {
        let port = if tick == 0 { &attack } else { &idle };
        s.campaign
            .world_mut()
            .unwrap()
            .tick_coop([port; 2], [Control::default(); 2], &mut || 7)?;
        s.cinematic.advance(&s.campaign, &s.settings);
        let options = s.options();
        let w = s.campaign.world().unwrap();
        for (index, shots) in transitions.iter_mut().enumerate() {
            let source = w.projection_for(index);
            let visible = options.projection(w, index);
            if options.cinematic[index].is_some() {
                let camera = if index == 0 {
                    &w.camera
                } else {
                    &w.partner.as_ref().unwrap().camera
                };
                shots[usize::from(camera.scripted())] += 1;
                assert!(visible.matrix.is_finite());
                assert_eq!(visible.matrix, s.options().projection(w, index).matrix);
                assert!(options.camera.is_none() && options.hud);
                s.settings.retro = true;
                assert_eq!(s.options().projection(w, index).matrix, source.matrix);
                s.settings.retro = false;
            } else {
                assert_eq!(visible.matrix, source.matrix);
            }
        }
    }
    assert_eq!(transitions, [[11, 11]; 2]);
    Ok(())
}
