use super::Layer;
use glam::{Vec2, Vec3};

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Shift {
    start: [Option<Vec3>; 2],
    shift: Vec2,
    duration: i32,
    frame: i16,
    eased: bool,
}

impl Shift {
    pub(super) fn new(flags: u32, words: &[u32]) -> Self {
        Self {
            start: [None; 2],
            shift: Vec2::new(f32::from_bits(words[0]), f32::from_bits(words[1])),
            duration: ((words[2] as i32 as f32 * 1000. + 5.) * 0.001) as i32,
            frame: 0,
            eased: flags & 0x1000 != 0,
        }
    }

    pub(super) fn tick(&mut self, layers: &mut [Layer; 2]) -> bool {
        if self.frame == 0 {
            self.start = layers
                .each_ref()
                .map(|layer| layer.active.then_some(layer.position));
        }
        let frame = f32::from(self.frame);
        let displacement = if self.eased {
            let step = std::f32::consts::FRAC_PI_2 / self.duration as i16 as f32;
            self.shift * crate::math::trig::sin(step * frame)
        } else {
            let step = |value: f32| value / self.duration as f32 * (frame + 1.);
            Vec2::new(step(self.shift.x), step(self.shift.y))
        };
        for (layer, start) in layers.iter_mut().zip(self.start) {
            if let Some(point) = start {
                layer.position.x = point.x + displacement.x;
                layer.position.z = point.z + displacement.y;
            }
        }
        self.frame = self.frame.wrapping_add(1);
        if self.eased {
            self.frame <= self.duration as i16
        } else {
            i32::from(self.frame) < self.duration
        }
    }
}

#[test]
fn linear_starts_one_frame_ahead_and_skip_tears_down_both_tasks() {
    use super::Screen;
    let mut screen = Screen::default();
    screen.layers[0].active = true;
    screen.layers[0].position = Vec3::new(5., 10., 15.);
    let words = [30f32.to_bits(), (-90f32).to_bits(), 3];
    screen.command(0, 0x84, 0, &words).unwrap();
    screen.tick_layers(0, 1);
    assert_eq!(screen.layers[0].position, Vec3::new(15., 10., -15.));
    screen.layers[1].active = true;
    screen.command(0, 0x84, 0x1000, &words).unwrap();
    screen.tick_layers(0, 1);
    assert_eq!(screen.layers[1].position, Vec3::ZERO);
    screen.tick_layers(0, 1);
    assert!((screen.layers[1].position.z + 45.).abs() < 1e-4);
    assert_eq!(screen.shifts.len(), 1);
    screen.tick_layers(0, 9);
    assert!(screen.shifts.is_empty());
}
