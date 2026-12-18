@group(0) @binding(0) var framebuffer: texture_2d<f32>;
@group(0) @binding(1) var filtering: sampler;
@group(1) @binding(0) var ramp: texture_2d<f32>;

struct Coord {
    @builtin(position) position: vec4f,
    @location(0) uv: vec2f,
}
@vertex fn display(@builtin(vertex_index) i: u32) -> Coord {
    let uv = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return Coord(vec4f(uv * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0), 0.0, 1.0), uv);
}
fn channel(v: f32) -> vec4f {
    return textureLoad(ramp, vec2i(i32(round(v * 255.0)), 0), 0);
}
@fragment fn finish(f: Coord) -> @location(0) vec4f {
    let rgb = textureSample(framebuffer, filtering, f.uv).rgb;
    let c = vec3f(channel(rgb.r).r, channel(rgb.g).g, channel(rgb.b).b);
    if srgb {
        return vec4f(select(pow((c + 0.055) / 1.055, vec3f(2.4)), c / 12.92, c <= vec3f(0.04045)), 1.0);
    }
    return vec4f(c, 1.0);
}
