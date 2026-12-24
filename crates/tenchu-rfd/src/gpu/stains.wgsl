struct Stamp {
    @builtin(position) clip: vec4f,
    @location(0) uv: vec2f,
    @location(1) opacity: f32,
}

@vertex fn stamp(@location(0) position: vec2f, @location(1) uv: vec2f, @location(2) opacity: f32) -> Stamp {
    return Stamp(vec4f(position, 0., 1.), uv, opacity);
}

// Source-over with a white source accumulates 1 - product(1 - alpha)
// in the red channel. All hits share a pigment, chosen at display time.
@fragment fn coverage(p: Stamp) -> @location(0) vec4f {
    return vec4f(1., 0., 0., saturate(p.opacity * blood_mask(p.uv)));
}
