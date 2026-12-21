struct Sky {
    rays: array<mat4x4f, 2>,
    horizon: vec4f,
    options: vec4f,
    backdrop: vec4f,
    sun: vec4f,
    color: vec4f,
    weather: vec4f,
    star_animation: vec4f,
}
@group(0) @binding(0) var<uniform> sky: Sky;
@group(1) @binding(0) var panorama: texture_2d<f32>;
@group(1) @binding(1) var image_sampler: sampler;

fn panorama_texel(slot: u32, uv: vec2f) -> vec4f {
    return textureSampleLevel(panorama, image_sampler, uv, 0.0);
}

struct Background {
    @builtin(position) position: vec4f,
    @location(0) ray: vec3f,
}

@vertex fn vertex(@builtin(vertex_index) index: u32, @builtin(instance_index) view: u32) -> Background {
    let x = select(-1.0, 1.0, index == 1u || index == 3u || index == 5u);
    let y = select(-1.0, 1.0, index == 2u || index >= 4u);
    let ray = sky.rays[view] * vec4f(x, y, 1.0, 0.0);
    let screen_x = select(x, x * 0.5 + f32(view) - 0.5, sky.backdrop.w != 0.0);
    return Background(vec4f(screen_x, y, 1.0, 1.0), ray.xyz);
}

@fragment fn pixel(input: Background) -> @location(0) vec4f {
    let ray = normalize(input.ray);
    let light = sky_radiance(ray, sky.horizon.w, sky.horizon.xyz, true,
                           sky.options, sky.backdrop, sky.star_animation, sky.sun, sky.color.rgb);
    let rgb = sky_weather(light, ray, sky.horizon.w, sky.weather.x, sky.weather.y, sky.weather.z != 0.0);
    return vec4f(pow(max(rgb * sky.color.w, vec3f(0.0)), vec3f(1.0 / 2.2)), 1.0);
}
