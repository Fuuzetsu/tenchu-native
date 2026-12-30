@group(0) @binding(1) var image_sampler: sampler;
@group(1) @binding(0) var image: texture_2d<f32>;
@group(2) @binding(0) var<uniform> projection: mat4x4f;

struct Caster {
    @builtin(position) p: vec4f,
    @location(0) uv: vec2f,
    @location(1) @interpolate(flat) cutoff: f32,
}

@vertex fn project(@location(0) position: vec4f, @location(1) uv: vec2f,
                   @location(3) cutoff: f32) -> Caster {
    return Caster(projection * vec4f(position.xyz, 1.), uv, cutoff);
}

fn cutout(in: Caster) {
    // SMP vertex alpha is always one. Do not interpolate it across
    // triangles that straddle the eye of a point-light face.
    if textureSampleLevel(image, image_sampler, in.uv, 0.).a < in.cutoff { discard; }
}

@fragment fn occlude(in: Caster) {
    cutout(in);
}

// Match the shared packed shelter copy for GLES.
@fragment fn readable(in: Caster) -> @location(0) vec4f {
    cutout(in);
    let depth = u32(clamp(in.p.z, 0., 1.) * 16777215.);
    let bytes = vec3u(depth >> 16u, depth >> 8u, depth) & vec3u(255u);
    return vec4f(vec3f(bytes) / 255., 1.);
}
