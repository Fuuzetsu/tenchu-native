// One of the shared renderer's point or directional views.
struct Shadow {
    projection: mat4x4f,
    emission: vec4f,
    source: vec4f,
}
@group(3) @binding(0) var<uniform> shadow: Shadow;

fn project(p: vec4f, world: vec3f) -> vec4f {
    return shadow.projection * vec4f(world, 1.0);
}

fn sky_exposure(position: vec3f) -> f32 { return 1.0; }
fn shade_surface(f: Fragment, rgb: vec3f, slope: vec3f, outdoors: f32) -> vec3f {
    return rgb;
}

fn check_cutout(f: Fragment) {
    let t = textureSample(image, image_sampler, f.uv);
    let t1 = textureSample(overlay, overlay_sampler, f.uv1);
    let alpha = combine(draw.stage.y, t, f.diffuse).a;
    let a = combine(draw.stage.w, t1, vec4f(alpha)).a;
    if round(a * 255.0) < f32(draw.options.x) { discard; }
    if distance(f.world, shadow.emission.xyz) < shadow.emission.w { discard; }
    // Paper lanterns transmit their own point light. Keep other nearby
    // receivers, and the lantern's directional shadow, in the depth pass.
    if (f.flags & 512u) != 0u && shadow.source.x > 0.0
        && distance(f.world, shadow.emission.xyz) < shadow.source.x * 4.0 { discard; }
}

@fragment fn depth(f: Fragment) {
    check_cutout(f);
}

@fragment fn readable_depth(f: Fragment) -> @location(0) f32 {
    check_cutout(f);
    return f.position.z;
}
