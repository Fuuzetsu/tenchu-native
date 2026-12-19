//! The crystal caves suspend an entire emitter outside the active area.
//! Temple wind always advances, testing its first particle only at draw time.
use super::{Material, Random, Vec3, Vertex, View};
use tenchu_assets::darkness::ambient::Draft;

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Wisp {
    position: Vec3,
    size: f32,
    tile: u8,
    timer: Option<u8>,
}

impl Wisp {
    fn tick(&mut self, site: &Draft, crystal: bool, rng: &mut Random) {
        if let Some(timer) = self.timer {
            self.position += Vec3::from_array(site.motion);
            self.timer = timer.checked_sub(1);
            return;
        }
        self.position = Vec3::from_array(site.origin);
        if site.motion[0] == 0. {
            self.position.x += (rng.unit() - 0.5) * site.width;
        }
        if site.motion[2] == 0. {
            self.position.z += (rng.unit() - 0.5) * site.width;
        }
        self.position.y += (rng.unit() - 0.5) * site.height;
        self.size = rng.unit() * 40. + 100.;
        if crystal {
            self.tile = rng.below(4) as u8;
        }
        self.timer = Some(rng.below(30) as u8);
    }

    fn draw(&self, view: &mut View, color: u32, tiled: bool) {
        if self.timer.is_none() {
            return;
        }
        let uv = if tiled {
            let left = f32::from(self.tile) * 48.5;
            [left, 160.5, left + 47., 207.5]
        } else {
            [0.5, 192.5, 63.5, 255.5]
        };
        let mut v = Vertex::square(self.size, uv.map(|x| x / 256.));
        v[0].y = 0.;
        v[1].x = 0.;
        v[2].x = 0.;
        v[3].y = 0.;
        view.billboard(self.position, v, color, Material::Add(4));
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Wind([Wisp; 16]);

impl Wind {
    pub(super) fn temple(
        &mut self,
        site: &Draft,
        view: &mut View,
        advance: bool,
        rng: &mut Random,
        visible: impl Fn(Vec3) -> bool,
    ) {
        if advance {
            for wisp in &mut self.0 {
                wisp.tick(site, false, rng);
            }
        }
        if visible(self.0[0].position) {
            for wisp in &self.0 {
                wisp.draw(view, 0x10808080, false);
            }
        }
    }

    pub(super) fn crystals(
        &mut self,
        site: &Draft,
        view: &mut View,
        advance: bool,
        rng: &mut Random,
        visible: impl Fn(Vec3) -> bool,
    ) {
        if !visible(Vec3::from_array(site.origin)) {
            return;
        }
        for (i, wisp) in self.0.iter_mut().enumerate() {
            if advance {
                wisp.tick(site, true, rng);
            }
            wisp.draw(view, 0x20808080, i >= 12);
        }
    }
}

#[test]
fn hidden_wind_consumes_randomness_only_at_the_temple() {
    use crate::math::IDENTITY;
    let mut wind = Wind::default();
    let mut rng = Random(7);
    let mut view = View::new(IDENTITY, IDENTITY);
    let site = Draft {
        motion: [0., 1., 2.],
        ..Draft::default()
    };
    wind.crystals(&site, &mut view, true, &mut rng, |_| false);
    assert_eq!(rng.0, 7);
    wind.temple(&site, &mut view, true, &mut rng, |_| false);
    let mut expected = Random(7);
    for _ in 0..16 * 4 {
        expected.unit();
    }
    assert_eq!(rng.0, expected.0);
    assert!(view.offsets.is_empty());
    wind.0[0].timer = Some(0);
    wind.temple(&site, &mut view, true, &mut rng, |p| {
        assert_eq!(p, Vec3::new(0., 1., 2.));
        false
    });
    assert!(wind.0[0].timer.is_none());
}
