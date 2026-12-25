const WATER_ENABLED = true;
const WATER = 4u;
const WATERFALL = 8u;

fn weather_eye() -> vec3f { return draw.world_from_clip[3].xyz; }
fn weather_day() -> f32 { return lighting.source.y; }
fn blizzard_enabled() -> bool { return lighting.rain.y > 0.0 && lighting.rain.z == 0.0; }
fn cached_rain_haze(position: vec3f) -> f32 { return -1.0; }

fn water_view() -> WaterView {
    let eye = vec4f(draw.world_from_clip[3].xyz, draw.waves.x);
    return WaterView(eye, draw.water, draw.fog_color, draw.waves.z, draw.waves.y);
}

fn water_sky(input: vec3f) -> vec3f {
    return input;
}

fn project(p: vec4f, world: vec3f) -> vec4f { return p; }

// Keep the baked color of sheltered surfaces. Direct lighting is still
// tested along the sun ray so light through a window can reach the room.
fn sky_exposure(position: vec3f) -> f32 {
    if lighting.source.w == 0.0 { return 1.0; }
    let receiver = position - weather_direction(true) * 100.0;
    for (var layer = 0; layer < 2; layer++) {
        let p = lighting.weather_matrix[layer] * vec4f(receiver, 1.0);
        if any(abs(p.xy) >= vec2f(0.99)) || p.z < 0.0 || p.z > 1.0 { continue; }
        let uv = p.xy * vec2f(0.5, -0.5) + vec2f(0.5);
        return weather_compare(uv, p.z, vec2f(0.0), layer);
    }
    return 1.0;
}

fn shade_surface(f: Fragment, rgb: vec3f, slope: vec3f, outdoors: f32) -> vec3f {
    let dx = dpdx(f.world);
    let dy = dpdy(f.world);
    let n = cross(dy, dx);
    var surface = n * inverseSqrt(max(dot(n, n), 0.0000001));
    let water = (f.flags & WATER) != 0u;
    let weather = lighting.weather.x + lighting.weather.y + lighting.weather.w + lighting.rain.y + lighting.source.z > 0.0;
    let blade = draw.metal.w > 0.0;
    if (water || weather || blade || draw.relief.x > 0.0) && dot(surface, weather_eye() - f.world) < 0.0 {
        surface = -surface;
    }
    var normal = water_normal(f, surface, dx, dy);
    if draw.relief.x > 0.0 && dot(slope, slope) > 0.0 {
        normal = normalize(surface - slope);
    }
    // RFD combines textures and baked vertex colors in display space.
    let light = lit_surface(f.world, normal, surface, false, outdoors) + storm_light(f.world, normal, surface, true);
    let display = pow(max(light, vec3f(0.0)), vec3f(1.0 / 2.2));
    var shaded = water_color(f, rgb * display, normal, surface, display, false);
    if blade {
        let view = normalize(weather_eye() - f.world);
        let ray = reflect(-view, normal);
        let sky = sky_gradient(ray, weather_day(), draw.metal.rgb);
        let radiance = sky_weather(sky, ray, weather_day(), lighting.rain.y, lighting.source.z, blizzard_enabled());
        let strength = draw.metal.w * (1. - .85 * weapon_coverage(f));
        shaded = metal_finish(f.world, shaded, normal, surface, view, radiance, strength, false);
    }
    if weather {
        let rain = lighting.rain.z > 0.0;
        if !water && (f.flags & 32u) != 0u {
            let baked = mix(f.diffuse.rgb, vec3f(1.0), draw.fog_color.a * outdoors);
            let snow_light = select(baked, vec3f(1.0), (f.flags & 2u) != 0u) * display;
            shaded = weather_surface(shaded, normal, surface, f.world, max(length(dx), length(dy)), false, snow_light, true, true, rain, false);
        }
        shaded = rain_atmosphere(shaded, f.world, false, true, rain);
    }
    return shaded;
}
