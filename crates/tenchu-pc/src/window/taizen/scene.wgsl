struct Fragment {
    @builtin(position) pos: vec4f,
    @location(0) color: vec4f,
    @location(1) tex: vec4f,
    @location(2) @interpolate(flat) fog_test: vec4f,
}

@vertex fn vs(@location(0) pos: vec4f, @location(1) color: vec4f,
              @location(2) tex: vec4f, @location(3) fog_test: vec4f) -> Fragment {
    // The PSP interpolates color and fog in screen space. Only UV needs
    // perspective correction. The decoder has already multiplied it by 1/w.
    return Fragment(vec4f(pos.xyz, 1.), color, vec4f(tex.xyz, pos.w), fog_test);
}

@group(0) @binding(0) var surface: texture_2d<f32>;
@group(0) @binding(1) var filtering: sampler;

fn alpha_pass(alpha: f32, test: u32) -> bool {
    let mask = test >> 16u;
    let a = u32(round(alpha * 255.)) & mask;
    let b = (test >> 8u) & mask;
    switch test & 7u {
        case 0u: { return false; }
        case 1u: { return true; }
        case 2u: { return a == b; }
        case 3u: { return a != b; }
        case 4u: { return a < b; }
        case 5u: { return a <= b; }
        case 6u: { return a > b; }
        default: { return a >= b; }
    }
}

@fragment fn fs(in: Fragment) -> @location(0) vec4f {
    let uv = in.tex.xy / in.tex.w;
    let c = textureSample(surface, filtering, uv) * in.color;
    if !alpha_pass(c.a, u32(in.fog_test.a)) { discard; }
    return vec4f(mix(c.rgb, in.fog_test.rgb, in.tex.z), c.a);
}
