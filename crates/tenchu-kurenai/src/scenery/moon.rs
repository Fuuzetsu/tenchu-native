//! The sky and landscape share the active eye and roll. The moon task
//! separately projects one point at a fixed 500-unit focal length.
use crate::{
    particles::render::{Primitive, quad},
    player::View,
    projection::Projection,
    world::World,
};
use glam::{Vec2, Vec3, Vec4};
use tenchu_assets::kurenai::scenery::Moon;

impl World {
    pub fn sky_camera(&self, index: usize, free: Option<View>) -> (View, Vec2, f32) {
        if let Some(v) = free {
            return (v, Vec2::splat(2048.), 0.);
        }
        if let Some((camera, quake)) = self.split_camera(index) {
            let (center, roll) = quake.display();
            return (camera.view(), center, roll);
        }
        self.primary_camera()
    }

    pub(crate) fn primary_camera(&self) -> (View, Vec2, f32) {
        if let Some(story) = self.story.as_ref().filter(|s| s.projection().is_some()) {
            let play = &story.director.playback;
            let dir = play.target - play.eye;
            return (
                View {
                    eye: play.eye,
                    target: play.target,
                    yaw: crate::math::atan2(dir.x, dir.z),
                    direct: false,
                },
                Vec2::splat(2048.),
                play.roll,
            );
        }
        let quake = &self.mission.quake;
        (self.camera.view(), quake.center, quake.roll)
    }

    pub fn moons(&self, index: usize, free: Option<View>, emit: impl FnMut(usize, Primitive)) {
        self.moons_from(index, self.sky_camera(index, free), emit);
    }

    pub fn moons_from(
        &self,
        index: usize,
        (view, center, roll): (View, Vec2, f32),
        mut emit: impl FnMut(usize, Primitive),
    ) {
        let game = &self.mission.game;
        let moons = &self.display.environment.moons;
        if moons.is_empty() || game.shutdown() || game.event_active {
            return;
        }
        let areas = self.objects.moon_areas[index];
        let projection = Projection::camera(view, 500., center, roll);
        // Inserting before equal-priority tasks reverses the creation order.
        for moon in moons.iter().rev() {
            if areas & moon.visibility != 0
                && let Some(sprite) = project(moon, &projection)
            {
                emit(moon.page, sprite);
            }
        }
    }
}

fn project(moon: &Moon, view: &Projection) -> Option<Primitive> {
    let mut position = Vec3::from(moon.position);
    if !moon.fixed {
        position += view.eye;
    }
    let point = view.project(position)?;
    let x = (point.x * 16.) as i32;
    let y = (point.y * 16.) as i32;
    let width = (500. * moon.size * point.w * 16.) as i32;
    let corners = std::array::from_fn(|i| {
        let u = x + if i & 1 == 0 {
            -(width >> 1)
        } else {
            width >> 1
        };
        let v = y + if i < 2 { -(width >> 2) } else { width >> 2 };
        Vec4::new(u as f32 / 16., v as f32 / 16., point.z.trunc(), point.w)
    });
    Some(quad(corners, [0.; 2], [moon.uv_end; 2], [128; 4]))
}
