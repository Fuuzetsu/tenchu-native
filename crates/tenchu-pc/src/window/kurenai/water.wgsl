// Share the world-space wave normal and Fresnel response with the
// other ports. Kurenai offers a key light and a list of point lamps.
const WATER_ENABLED = true;
const WATER = 1u;
const WATERFALL = 2u;
struct Fragment {
    flags: u32,
    world: vec3f,
}
struct WaveLight {
    position: vec4f,
    color: vec4f,
}
struct WaveSettings {
    controls: vec4f,
    state: vec4f,
    key: WaveLight,
    lights: array<WaveLight, 128>,
}
@group(2) @binding(1) var<uniform> waves: WaveSettings;

fn water_view() -> WaterView {
    let eye = vec4f(view.eye.xyz * 10., waves.state.x);
    let fog = select(view.fog, vec4f(pow(view.fog.rgb, vec3f(2.2)), view.fog.a), waves.key.position.w < 0.);
    return WaterView(eye, waves.controls, fog, waves.key.color.w, waves.state.y);
}

fn water_sky(sky: vec3f) -> vec3f { return sky; }

fn wave_color(input: vec3f, point: vec3f) -> vec3f {
    let delta = point * 10.;
    let direction = normalize(-delta);
    let dx = dpdx(delta);
    let dy = dpdy(delta);
    let n = cross(dy, dx);
    var surface = n * inverseSqrt(max(dot(n,n), 1e-7));
    if dot(surface, direction) < 0. { surface = -surface; }
    let steep = abs(surface.y) < 0.5;
    // Pool walls share zzwater with flat water in episodes 9 and 10.
    // Their steep faces carry only the moving caustic texture.
    if steep && waves.state.w == 0. { return input; }
    let flags = select(WATER, WATER | WATERFALL, steep);
    let fragment = Fragment(flags, water_view().eye.xyz + delta);
    let normal = water_normal(fragment, surface, dx, dy);
    let water = prepare_water(direction, normal);
    var reflected = water.sky;
    let key = select(waves.key.position.xyz - fragment.world, waves.key.position.xyz, waves.key.position.w < 0.);
    if waves.key.position.w != 0. && dot(normal, key) > 0. {
        let halfway = normalize(direction + normalize(key));
        reflected += waves.key.color.rgb * abs(water.specular)
            * pow(max(0., dot(normal, halfway)), water.power);
    }
    for (var i = 0u; i < u32(waves.state.z); i++) {
        let source = waves.lights[i];
        let offset = source.position.xyz - fragment.world;
        let radius = source.position.w;
        let d2 = dot(offset, offset);
        if d2 < 1. || d2 >= radius * radius || dot(normal, offset) <= 0. { continue; }
        let distance = sqrt(d2);
        let half_ray = normalize(direction + offset / distance);
        let glint = pow(max(0., dot(normal, half_ray)), water.power);
        let falloff = 1. - smoothstep(0., 1., distance / radius);
        reflected += source.color.rgb * falloff * falloff * glint * water.specular;
    }
    reflected *= water_reflection(fragment);
    let highlight = pow(max(reflected, vec3f(0.)), vec3f(1. / 2.2)) * 0.5;
    return input * water.transmission + (highlight + water_foam(fragment)) * view.rate.y;
}

@fragment fn wave_alpha(in: Surface) -> @location(0) vec4f {
    let c = sample_color(Output(in.clip, in.uv, in.color, in.cutoff, 1.));
    if c.a < in.cutoff { discard; }
    return vec4f(wave_color(c.rgb, in.point), c.a);
}

@fragment fn wave_add(in: Surface) -> @location(0) vec4f {
    let pixel = Output(in.clip, in.uv, in.color, in.cutoff, 1.);
    let source = scene_bytes(pixel);
    let color = wave_color(source.rgb / 255., in.point) * 255.;
    return blend_amount(pixel, vec4f(color, source.a), false, false);
}
