//! Presentation state advances at nominal game ticks. Sampling a frame
//! never consumes gameplay randomness.
use tenchu_assets::kurenai::scenery::{Environment, Fog, Light};

mod animation;
mod clip;
pub use animation::{Animation, Animations, WaterRow, frame_water};
pub use clip::{BackgroundClip, FanVertex, StripDraw};
mod moon;
mod sky;
pub use sky::{SkyLayers, SkyState, project_sky};

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Flicker {
    #[serde(with = "serde_big_array::BigArray")]
    slots: [Flame; 102],
}

#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
struct Flame {
    time: u8,
    intensity: u8,
}

impl Default for Flicker {
    fn default() -> Self {
        Self {
            slots: [Flame::default(); 102],
        }
    }
}

impl Flicker {
    /// Supply freshly selected stage lights on unpaused MapManDispTask ticks.
    /// The state belongs to candidate slots and survives changes of light ID.
    pub fn tick(&mut self, lights: &mut [Light], mut random: impl FnMut(i32) -> i32) {
        for (slot, light) in self.slots.iter_mut().zip(lights) {
            if light.flags & 0x8500 != 0 {
                if slot.time == 0 {
                    slot.time = random(30) as u8;
                    slot.intensity = slot.time << 3;
                } else {
                    slot.time -= 1;
                    slot.intensity = slot.intensity.saturating_sub(8);
                }
            } else if light.flags & 0x200 != 0 {
                if slot.time == 0 {
                    slot.time = random(10) as u8;
                    slot.intensity = 0;
                } else {
                    slot.intensity = slot.time + 10;
                    if random(2) != 0 {
                        if slot.time < 9 {
                            slot.time += 1;
                        }
                    } else {
                        slot.time -= 1;
                    }
                }
            } else {
                continue;
            }
            slot.scale(light);
        }
    }

    // Restore colors from the saved slots without consuming a new field.
    pub(crate) fn apply(&self, lights: &mut [Light]) {
        for (slot, light) in self.slots.iter().zip(lights) {
            if light.flags & 0x8700 != 0 {
                slot.scale(light);
            }
        }
    }
}

impl Flame {
    fn scale(&self, light: &mut Light) {
        let strength = 0.64 + (1. / 256.) * f32::from(self.intensity);
        light.color = light.color.map(|v| v * strength);
    }
}

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct FogState {
    pub current: Fog,
    index: u16,
    remaining: u8,
    values: [f32; 12],
    end: [f32; 12],
    delta: [f32; 12],
}

fn channels(fog: Fog) -> [f32; 12] {
    let [r, g, b] = fog.color.map(f32::from);
    let [br, bg, bb, ba] = fog.blur.map(f32::from);
    [
        r,
        g,
        b,
        br,
        bg,
        bb,
        ba,
        fog.depth,
        fog.rate as f32,
        f32::from(fog.crtc_alpha),
        fog.far_defocus,
        fog.near_defocus,
    ]
}

impl FogState {
    pub fn new(environment: &Environment) -> Self {
        let current = environment.fog_color(0);
        let values = channels(current);
        Self {
            current,
            index: 0,
            remaining: 0,
            values,
            end: values,
            delta: [0.; 12],
        }
    }

    pub fn tick(
        &mut self,
        environment: &Environment,
        eye: [f32; 3],
        cutscene_background: Option<u16>,
    ) {
        self.select(environment, eye, cutscene_background);
        self.advance();
    }

    /// scEffectSetBlurColorGame ignores region changes while a blend runs.
    pub fn select(
        &mut self,
        environment: &Environment,
        eye: [f32; 3],
        cutscene_background: Option<u16>,
    ) {
        if self.remaining != 0 {
            return;
        }
        let index = environment.fog_index(eye, cutscene_background);
        if index != self.index {
            self.index = index;
            self.blend(environment.fog_color(index));
        }
    }

    fn blend(&mut self, target: Fog) {
        self.current.effects = target.effects;
        self.remaining = 60;
        self.values = channels(self.current);
        self.end = channels(target);
        self.delta = std::array::from_fn(|i| (1. / 60.) * (self.end[i] - self.values[i]));
    }

    pub fn advance(&mut self) {
        if self.remaining == 0 {
            return;
        }
        self.remaining -= 1;
        if self.remaining == 0 {
            self.values = self.end;
        } else {
            for (v, d) in self.values.iter_mut().zip(self.delta) {
                *v += d;
            }
        }
        let [r, g, b, br, bg, bb, ba, depth, rate, alpha, far, near] = self.values;
        self.current = Fog {
            color: [r, g, b].map(|v| v as i32 as u8),
            blur: [br, bg, bb, ba].map(|v| v as i32 as u8),
            depth,
            rate: rate as i32,
            crtc_alpha: alpha as u8,
            far_defocus: far,
            near_defocus: near,
            effects: self.current.effects,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changing_flame_type_keeps_slot_timer() {
        let mut flicker = Flicker::default();
        let light = Light {
            position: [0.; 3],
            color: [1.; 3],
            radius: 100.,
            enabled: true,
            mode: 0,
            flags: 0x8000,
        };
        let mut lights = [light];
        flicker.tick(&mut lights, |n| n - 1);
        assert_eq!(lights[0].color, [0.64 + 232. / 256.; 3]);
        lights[0] = Light {
            flags: 0x200,
            ..light
        };
        flicker.tick(&mut lights, |n| {
            assert_eq!(n, 2);
            1
        });
        assert_eq!(lights[0].color, [0.64 + 39. / 256.; 3]);
        lights[0] = light;
        flicker.tick(&mut lights, |_| panic!("no new timer yet"));
        assert_eq!(lights[0].color, [0.64 + 31. / 256.; 3]);
    }
}
