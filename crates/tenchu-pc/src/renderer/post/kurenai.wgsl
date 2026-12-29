// Read just this camera's rectangle, excluding pillarboxes and the other player.
@group(0) @binding(0) var scene: texture_2d<f32>;
@group(0) @binding(1) var depth: DEPTH_TYPE;
@group(0) @binding(2) var<uniform> viewport: vec4f;

struct Input {
    @location(0) color: vec4f,
    @location(1) depth: f32,
}

@vertex fn vertex(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    let uv = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4f(uv * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0), 0.0, 1.0);
}

@fragment fn fragment(@builtin(position) p: vec4f) -> Input {
    let origin = ceil(viewport.xy - 0.5);
    let last = max(origin, ceil(viewport.xy + viewport.zw - 0.5) - 1.);
    let uv = p.xy / max(round(viewport.zw), vec2f(1.));
    let pixel = vec2i(clamp(viewport.xy + uv * viewport.zw, origin, last));
    var z = 0.0;
    for (var sample = 0; sample < COUNT; sample++) {
        z = max(z, textureLoad(depth, pixel, sample).r);
    }
    let color = textureLoad(scene, pixel, 0);
    return Input(vec4f(pow(color.rgb, vec3f(2.2)), color.a), 1.0 - z);
}
