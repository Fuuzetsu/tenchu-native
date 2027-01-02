//! Use the PSP depth buffer for distance, surface normals and precipitation cover.
use super::*;
use crate::visuals::sky::Daylight;
use std::f32::consts::TAU;
fn ratio(n: u16) -> f32 {
    f32::from(n) * 0.01
}

impl gpu::Grade {
    fn new(g: &Graphics) -> Self {
        let s = g.post;
        let warmth = f32::from(s.temperature) * 0.003;
        let exposure = Vec3::new(1. + warmth, 1., 1. - warmth) * ratio(g.exposure);
        let gamma = (2.2 * ratio(s.gamma)).recip();
        let fog = if g.fog {
            Vec3::from(s.fog_color())
        } else {
            Vec3::ZERO
        };
        Self {
            exposure_gamma: exposure.extend(gamma).to_array(),
            fog_haze: fog.extend(ratio(s.haze)).to_array(),
            sharpen: ratio(s.sharpen),
            bloom: ratio(s.bloom),
            threshold: ratio(s.bloom_threshold),
            vignette: ratio(s.vignette),
            occlusion: ratio(s.occlusion),
            radius: i32::from(s.occlusion_radius),
            contrast: ratio(s.contrast),
            saturation: ratio(s.saturation),
            filmic: u32::from(s.filmic),
            enabled: u32::from(s.enabled),
            padding: [0; 2],
        }
    }
}
fn fire_intensity(lighting: &settings::Lighting, tick: u64, index: usize) -> f32 {
    let t = tick as f32 * 0.53 + index as f32;
    let flicker = 1. + (t.sin() + (1.7 * t).cos()) * 0.10 * ratio(lighting.flame_motion);
    ratio(lighting.intensity) * flicker
}
fn pixel(p: Vec2, width: usize, height: usize) -> Vec2 {
    (p + Vec2::splat(0.5)) * Vec2::new(2. / width as f32, -2. / height as f32) + Vec2::new(-1., 1.)
}
fn panorama(s: &settings::Sky) -> Option<std::sync::Arc<tenchu_assets::pixels::Image>> {
    s.image.as_ref().filter(|_| s.backdrop == 4)?.image().ok()
}
struct Sky<'a> {
    sky: &'a settings::Sky,
    skybox: Option<std::sync::Arc<tenchu_assets::pixels::Image>>,
    light: Option<Daylight>,
    time: f32,
}
impl Sky<'_> {
    fn color(&self, dir: Vec3, mut c: Vec3) -> Vec3 {
        let s = self.sky;
        let azimuth = dir.x.atan2(dir.z) + f32::from(s.backdrop_heading).to_radians();
        let elevation = -dir.y;
        let night = self.light.map_or(1., |l| 1. - l.day);
        if let Some(day) = self.light {
            let sky = day.horizon.powf(0.45);
            let sun = day.direction.dot(dir).max(0.);
            c = sky.lerp(sky * Vec3::new(0.35, 0.6, 0.92), elevation.max(0.))
                + day.color * day.strength * (sun.powi(2000) + sun.powi(32) * 0.24);
        }
        if s.stars != 0 && elevation > 0. && night > 0. {
            let p = Vec2::new(azimuth * 75., elevation * 110.);
            let hash = (p.floor().dot(Vec2::new(89.14, 63.23)).sin() * 16823.)
                .fract()
                .abs();
            if hash < ratio(s.star_density) * 0.05 {
                c += Vec3::splat(
                    night
                        * ratio(s.stars)
                        * (1.
                            - ratio(s.twinkle)
                                * (0.5 + 0.5 * (self.time * 3. + hash * 880.).cos())),
                );
            }
            if s.meteor_interval > 0 {
                let t = self.time % f32::from(s.meteor_interval);
                let shift = (self.time / f32::from(s.meteor_interval)).floor() * 2.4;
                let x = (azimuth + shift).rem_euclid(TAU);
                if t < 1.
                    && (elevation - 0.85 + x * 0.8).abs() < 0.004
                    && (0.0..0.25).contains(&(t - x))
                {
                    c += Vec3::splat(night * (1. - t));
                }
            }
        }
        let h = ratio(s.horizon);
        if let Some(img) = &self.skybox {
            let [w, height] = img.size.map(|v| v as usize);
            let x = ((azimuth / TAU).rem_euclid(1.) * w as f32) as usize % w;
            let y = ((0.5 - elevation.asin() / std::f32::consts::PI + h - 0.5).clamp(0., 1.)
                * height as f32) as usize;
            let i = 4 * (x + w * y.min(height - 1));
            let source = Vec3::from_array(std::array::from_fn(|j| img.rgba[i + j] as f32 / 255.));
            c = c.lerp(source, img.rgba[i + 3] as f32 / 255.);
        } else if (1..4).contains(&s.backdrop) {
            let ridge = 0.11 * (azimuth * 5.).sin()
                + 0.055 * (azimuth * 13.).sin()
                + 0.02 * (azimuth * 41.).cos();
            let (edge, color) = match s.backdrop {
                1 => (ridge + 0.15, Vec3::new(0.24, 0.32, 0.45)),
                2 => (
                    ridge * 0.5 + 0.11 + 0.03 * (azimuth * 430.).cos(),
                    Vec3::new(0.075, 0.22, 0.17),
                ),
                _ => (ridge.max(0.) * 0.7, Vec3::new(0.14, 0.31, 0.42)),
            };
            if elevation < edge * h * 2. {
                c = color * (1. - night * 0.82);
            }
        }
        c
    }
}
impl Layer<'_, '_> {
    pub(super) fn environment(
        &mut self,
        lens: Lens,
        g: &Graphics,
        w: &World,
        day: Option<Daylight>,
        lights: &[Vec3],
    ) {
        let weather = w.weather.sample(&g.weather, w.alpha());
        let rain = g.weather.resolved(weather.conditions);
        let wet = weather.wet + weather.snow + weather.puddles > 0.;
        let water = &g.water;
        let sky = &g.sky;
        let skybox = panorama(sky);
        let sky = Sky {
            sky,
            light: day,
            time: w.seconds(),
            skybox,
        };
        let haze = rain.haze_strength();
        if day.is_none()
            && lights.is_empty()
            && !sky.sky.scenery()
            && !wet
            && !water.enabled
            && weather.flash == 0.
            && haze == 0.
        {
            return;
        }
        let f = &mut self.frame;
        let (width, height) = (f.width, f.height);
        let inverse = self.clip.inverse();
        let lighting = &g.lighting;
        let radius = (f32::from(lighting.radius) * 1000.).max(1.);
        let emitters: Vec<_> = lights
            .iter()
            .enumerate()
            .map(|(i, p)| {
                (
                    *p * 10.,
                    Vec3::new(1., 0.71, 0.37) * fire_intensity(lighting, w.tick, i),
                )
            })
            .collect();
        let eye = lens.eye * 10.;
        let position = |x: usize, y: usize, z| {
            inverse.project_point3(pixel(Vec2::new(x as f32, y as f32), width, height).extend(z))
        };
        let source = (water.enabled || wet).then(|| f.image.to_vec());
        let mut cover = std::collections::HashMap::new();
        for y in 0..height {
            for x in 0..width {
                let i = y * width + x;
                let z = f.depth[i];
                let p = position(x, y, z);
                let mut c = rgb(f.image[i]);
                if z >= 0.999999 {
                    c = sky.color((p - eye).normalize_or_zero(), c);
                } else {
                    if let Some(light) = day {
                        let tint = Vec3::splat(light.ambient) + light.color * light.strength * 0.65;
                        c = c.lerp(c * tint, light.relighting);
                    }
                    for (index, &(source, color)) in emitters.iter().enumerate() {
                        let distance = p.distance(source);
                        if distance >= radius {
                            continue;
                        }
                        let mut strength = (1. - distance / radius).powi(2);
                        if lighting.shadows && index < usize::from(lighting.shadow_count) {
                            for step in 1..=10 {
                                let ray = p.lerp(source, step as f32 / 11.);
                                let v = self.clip * ray.extend(1.);
                                if v.w <= 0. || v.x.abs() >= v.w || v.y.abs() >= v.w {
                                    break;
                                }
                                let sx = (((1. + v.x / v.w) * 0.5 * width as f32) as usize)
                                    .min(width - 1);
                                let sy = (((1. - v.y / v.w) * 0.5 * height as f32) as usize)
                                    .min(height - 1);
                                let depth = f.depth[sy * width + sx];
                                if depth < v.z / v.w
                                    && (60.0..1100.0)
                                        .contains(&ray.distance(position(sx, sy, depth)))
                                {
                                    strength *= 0.16;
                                    break;
                                }
                            }
                        }
                        c += (c + Vec3::splat(0.09)) * color * strength;
                    }
                    if wet && f.scenery[i] || water.enabled && f.water[i] {
                        let mut surface = 0.;
                        if x + 1 < width
                            && y + 1 < height
                            && f.scenery[i + 1]
                            && f.scenery[i + width]
                        {
                            let dx = position(x + 1, y, f.depth[i + 1]) - p;
                            let dy = position(x, y + 1, f.depth[i + width]) - p;
                            surface = dx.cross(dy).normalize_or_zero().y.abs();
                        }
                        let wave = |time: f32, detail: f32| {
                            ((p.x * 0.007 + time) * detail).sin() * (p.z * 0.008 - time * 1.2).cos()
                        };
                        let reflect = |wave: f32| {
                            let offset = wave * width as f32 * 0.025;
                            let u = (x as f32 + offset).clamp(0., (width - 1) as f32) as usize;
                            let v = (height as f32 - y as f32 + offset)
                                .clamp(0., (height - 1) as f32)
                                as usize;
                            rgb(source.as_ref().unwrap()[v * width + u])
                        };
                        if f.water[i] && water.enabled {
                            let flow = sky.time * ratio(water.flow);
                            let ripple =
                                wave(flow, 1. + water.detail as f32 * 0.4) * ratio(water.ripples);
                            c += Vec3::splat(ripple * 0.085);
                            if water.reflective {
                                c = c.lerp(reflect(ripple), ratio(water.reflections).min(1.));
                            }
                            c += Vec3::splat((ripple - 0.4).max(0.) * ratio(water.foam));
                        } else if surface > 0.35 && wet {
                            let key = (p / 450.).floor().as_ivec3();
                            let exposed = *cover.entry(key).or_insert_with(|| {
                                w.floor.as_ref().is_none_or(|ground| {
                                    ground.exposed(p - Vec3::Y * 40., rain.direction())
                                })
                            });
                            if exposed {
                                c *= 1. - weather.wet * 0.14;
                                let shine = (weather.puddles + wave(0., 0.25) * 0.28).clamp(0., 1.)
                                    * surface;
                                c = c.lerp(
                                    reflect(wave(weather.time * 3., 1.)),
                                    shine * ratio(rain.reflections).min(1.) * 0.55,
                                );
                                c = c.lerp(
                                    Vec3::new(0.68, 0.72, 0.83) * (c.max_element() * 0.7 + 0.5),
                                    weather.snow.min(1.) * surface,
                                );
                            }
                        }
                    }
                    c = c.lerp(
                        Vec3::splat(0.67),
                        (haze * p.distance(eye) / 52000.).min(0.85),
                    );
                }
                f.image[i] = pack(c + Vec3::splat(weather.flash * 0.55));
            }
        }
    }
    pub(super) fn post(&mut self, g: &Graphics) {
        let s = g.post;
        if !s.enabled && g.exposure == 100 {
            return;
        }
        let f = &mut self.frame;
        let (width, height) = (f.width, f.height);
        // The PSP image is already display encoded. Match renderer/post.wgsl:
        // apply exposure, bloom and the filmic curve in linear light, then
        // encode once before grading saturation and contrast.
        if !s.enabled {
            for pixel in f.image.iter_mut() {
                *pixel = pack(rgb(*pixel) * ratio(g.exposure));
            }
            return;
        }
        let linear: [f32; 256] = std::array::from_fn(|i| (i as f32 / 255.).powf(2.2));
        let input: Vec<_> = f
            .image
            .iter()
            .map(|v| {
                let [r, g, b, _] = v.to_le_bytes();
                Vec3::new(linear[r as usize], linear[g as usize], linear[b as usize])
            })
            .collect();
        let grade = gpu::Grade::new(g);
        let [r, g, b, gamma] = grade.exposure_gamma;
        let exposure = Vec3::new(r, g, b);
        let [r, g, b, haze] = grade.fog_haze;
        let fog = Vec3::new(r, g, b);
        for y in 0..height {
            for x in 0..width {
                let i = y * width + x;
                let value = input[i];
                let mut c = value;
                let taps = |r: usize| {
                    [
                        y * width + x.saturating_sub(r),
                        y * width + (x + r).min(width - 1),
                        y.saturating_sub(r) * width + x,
                        (y + r).min(height - 1) * width + x,
                    ]
                };
                let avg = |r| taps(r).into_iter().map(|i| input[i]).sum::<Vec3>() * 0.25;
                if s.sharpen > 0 {
                    c += (value - avg(1)) * grade.sharpen;
                }
                if s.bloom > 0 {
                    let light = avg(3);
                    c += light * (light.max_element() - grade.threshold).max(0.) * grade.bloom;
                }
                if s.occlusion > 0 {
                    let near = f.depth[i];
                    let count = taps(usize::from(s.occlusion_radius))
                        .into_iter()
                        .filter(|&j| (0.0003..0.025).contains(&(near - f.depth[j])))
                        .count();
                    c *= 1. - grade.occlusion * count as f32 * 0.18;
                }
                if fog != Vec3::ZERO || s.haze > 0 {
                    let far = f.depth[i].clamp(0., 1.).powi(48);
                    c = c.lerp(fog * 12., far * haze) + fog * far;
                }
                c = c.max(Vec3::ZERO) * exposure;
                if s.filmic {
                    c = ((c * (c * 2.51 + 0.03)) / (c * (c * 2.43 + 0.59) + 0.14)).min(Vec3::ONE);
                }
                c = c.powf(gamma);
                let luma = c.dot(Vec3::new(0.2126, 0.7152, 0.0722));
                c = Vec3::splat(luma).lerp(c, grade.saturation);
                c = ((c - 0.5) * grade.contrast + 0.5).max(Vec3::ZERO);
                if s.vignette != 0 {
                    let offset = pixel(Vec2::new(x as f32, y as f32), width, height);
                    let t = ((offset.length() * 0.5 - 0.15) / 0.55).clamp(0., 1.);
                    c *= 1. - t * t * (3. - 2. * t) * grade.vignette;
                }
                f.image[i] = pack(c);
            }
        }
    }
}

pub(super) fn gpu_environment(
    game: &Game,
    lens: Lens,
    g: &Graphics,
    w: &World,
    movable: Option<Vec3>,
    size: [u32; 2],
) -> Option<gpu::Environment> {
    let clip = lens.world() * Mat4::from_scale(Vec3::splat(0.1));
    let weather = w.weather.sample(&g.weather, w.alpha());
    let lights = scene_lights(game, lens, g, movable);
    if lights.len() > 32 {
        return None;
    }
    let lighting = &g.lighting;
    let mut fires = [[0.; 4]; 32];
    for (i, source) in lights.iter().enumerate() {
        fires[i] = (*source * 10.)
            .extend(fire_intensity(lighting, w.tick, i))
            .to_array();
    }
    let water = &g.water;
    let light = w.clock.sample(&g.sky, w.alpha());
    let horizon = light.map_or(Vec3::ZERO, |day| day.horizon.powf(0.45));
    let direction = light.map_or(Vec3::ZERO, |day| day.direction);
    let sun = light.map_or(Vec3::ZERO, |day| day.color * day.strength);
    let tint = light.map_or(Vec3::ONE, |day| {
        Vec3::ONE.lerp(Vec3::splat(day.ambient) + sun * 0.65, day.relighting)
    });
    let sky = &g.sky;
    let panorama = panorama(sky);
    let rain = g.weather.resolved(weather.conditions);
    let wet = weather.wet + weather.snow + weather.puddles > 0.;
    let uniforms = gpu::Uniforms {
        sky: [
            w.seconds(),
            f32::from(sky.backdrop_heading).to_radians(),
            ratio(sky.horizon),
            f32::from(sky.backdrop),
        ],
        stars: [
            ratio(sky.stars),
            ratio(sky.star_density) * 0.05,
            ratio(sky.twinkle),
            f32::from(sky.meteor_interval),
        ],
        weather: [
            weather.wet,
            weather.puddles,
            weather.snow,
            weather.time * 3.,
        ],
        atmosphere: [
            ratio(rain.reflections).min(1.),
            light.map_or(1., |l| 1. - l.day),
            f32::from(panorama.is_some()),
            0.,
        ],
        cover: [[[0.; 4]; 4]; 2],
        clip: clip.to_cols_array_2d(),
        inverse: clip.inverse().to_cols_array_2d(),
        eye_exposure: (lens.eye * 10.)
            .extend(if g.post.enabled {
                1.
            } else {
                ratio(g.exposure)
            })
            .to_array(),
        horizon_sky: horizon.extend(f32::from(light.is_some())).to_array(),
        direction_count: direction.extend(lights.len() as f32).to_array(),
        sunlight_radius: sun
            .extend((f32::from(lighting.radius) * 1000.).max(1.))
            .to_array(),
        tint_shadows: tint
            .extend(if lighting.shadows {
                f32::from(lighting.shadow_count)
            } else {
                0.
            })
            .to_array(),
        water: [
            w.seconds() * ratio(water.flow),
            1. + water.detail as f32 * 0.4,
            ratio(water.ripples),
            f32::from(water.enabled),
        ],
        ripple: [
            if water.reflective {
                ratio(water.reflections).min(1.)
            } else {
                0.
            },
            ratio(water.foam),
            rain.haze_strength(),
            weather.flash * 0.55,
        ],
        fires,
        grade: gpu::Grade::new(g),
    };
    let mut particles = Particles {
        clip,
        width: size[0] as f32,
        height: size[1] as f32,
        vertices: Vec::new(),
    };
    particles.effects(g, w, game.blood_enabled(), clip);
    Some(gpu::Environment {
        uniforms,
        particles: particles.vertices,
        panorama,
        shelter: w
            .floor
            .as_ref()
            .filter(|_| wet)
            .map(|floor| (floor.clone(), weather, g.weather.clone())),
    })
}

#[test]
fn taizen_color_grade_keeps_shadows_and_matches_the_linear_filmic_curve() {
    let mut graphics = Graphics {
        fog: false,
        exposure: 125,
        ..Default::default()
    };
    graphics.post.enabled = true;
    graphics.post.bloom = 0;
    graphics.post.gamma = 130;
    let mut image = [0xff000000, 0xff202020, 0xff808080, 0xffffffff];
    let mut frame = Frame {
        width: 4,
        height: 1,
        image: &mut image,
        depth: &[1.; 4],
        water: &[false; 4],
        scenery: &[true; 4],
    };
    Layer {
        frame: &mut frame,
        clip: Mat4::IDENTITY,
    }
    .post(&graphics);
    // Reference values from the shared renderer/post.wgsl transfer at 125% exposure.
    assert_eq!(image.map(|c| c as u8), [0, 41, 186, 241]);
}
