// Convert the resolved Xbox color buffer to the shared renderer's linear
// space. The source viewport already uses the WebGPU [0, 1] depth range.
@group(0) @binding(0) var scene: texture_2d<f32>;
@group(0) @binding(1) var depth: DEPTH_TYPE;
struct Inputs {
    @location(0) color: vec4f,
    @location(1) distance: f32,
}

@vertex fn vertex(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    let uv = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4f(uv * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0), 0.0, 1.0);
}

@fragment fn fragment(@builtin(position) p: vec4f) -> Inputs {
    let xy = vec2i(p.xy);
    var z = 1.0;
    for (var sample = 0; sample < COUNT; sample++) {
        z = min(z, textureLoad(depth, xy, sample));
    }
    let color = textureLoad(scene, xy, 0);
    return Inputs(vec4f(pow(color.rgb, vec3f(2.2)), color.a), z);
}
