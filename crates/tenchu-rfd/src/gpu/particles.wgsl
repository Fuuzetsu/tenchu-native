@group(0) @binding(0) var image: texture_2d<f32>;
@group(0) @binding(1) var image_sampler: sampler;

RECEIVER_TEST

struct Particle {
    @builtin(position) @invariant clip: vec4f,
    @location(0) color: vec4f,
    @location(1) uv: vec2f,
    @location(2) @interpolate(flat) material: u32,
}

@vertex fn particle(
    @location(0) position: vec4f, @location(1) color: vec4f,
    @location(2) uv: vec2f, @location(3) material: u32,
    @location(4) x: vec4f, @location(5) y: vec4f,
    @location(6) z: vec4f, @location(7) w: vec4f,
) -> Particle {
    // Ground tracks use the same coordinates and multiplication as stage vertices.
    // Other transient effects already contain CPU-projected clip coordinates.
    let matrix = mat4x4f(x, y, z, w);
    var clip = select(matrix * position, position, (material & 0x80000000u) != 0u);
    if material == 7u {
        clip.z = uv.x * clip.w + uv.y;
    }
    return Particle(clip, color, uv, material & 0x7fffffffu);
}

@fragment fn opacity(p: Particle) -> @location(0) vec4f {
    var coverage = 1.;
    if MANUAL_DEPTH {
        // Match the slope and two-unit offset on the hardware depth test.
        let slope = max(abs(dpdx(p.clip.z)), abs(dpdy(p.clip.z)));
        if has_receiver(p.clip.xy, p.clip.z - slope - 2.0 / 16777215.0) { discard; }
    }
    if (p.material & 0x40000000u) != 0u {
        // Xbox collision also covers invisible walls and rooms that the
        // current camera does not submit. Require nearby opaque geometry.
        let limit = min(1.0, p.clip.z + max(0.00001, (1.0 - p.clip.z) * 0.12));
        if !has_receiver(p.clip.xy, limit) { discard; }
    }
    switch p.material & 0x3fffffffu {
        case 0u: { coverage = 1. - smoothstep(.1, 1., dot(p.uv, p.uv)); }
        case 1u: { coverage = textureSampleLevel(image, image_sampler, p.uv, 0.).a; }
        case 2u: { coverage = closeup(p.uv, vec2f(1.), vec2f(textureDimensions(image)), 2u).a; }
        case 3u: { coverage = blood_mask(p.uv); }
        case 5u: {
            let mask = weapon_blood(p.uv, p.color.r, p.color.b);
            return vec4f(weapon_color(p.color.b) * p.color.g, saturate(mask * p.color.a));
        }
        case 6u: { coverage = 1. - smoothstep(.72, .92, dot(p.uv, p.uv)); }
        default: {}
    }
    return vec4f(p.color.rgb, saturate(p.color.a * coverage));
}
