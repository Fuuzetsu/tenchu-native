struct Fragment {
    @builtin(position) pos: vec4f,
    @location(0) color: vec4f,
    @location(1) tex: vec4f,
    @location(2) @interpolate(flat) fog_test: vec4f,
    @location(3) @interpolate(flat) material: vec4f,
    @location(4) @interpolate(flat) dye: vec4f,
    @location(5) @interpolate(flat) mode: f32,
}

@vertex fn vs(@location(0) pos: vec4f, @location(1) color: vec4f,
              @location(2) tex: vec4f, @location(3) fog_test: vec4f,
              @location(4) material: vec4f, @location(5) dye: vec4f) -> Fragment {
    // The PSP interpolates color and fog in screen space. Only UV needs
    // perspective correction. The decoder has already multiplied it by 1/w.
    return Fragment(vec4f(pos.xyz, 1.), color, vec4f(tex.xyz, pos.w), fog_test, material, dye, tex.w);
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

struct Surface {
    @location(0) color: vec4f,
    @location(1) depth_water: vec4f,
}

fn height(uv: vec2f, size: vec2f, level: f32) -> f32 {
    let center = (floor(uv * size) + 0.5) / size;
    return dot(textureSampleLevel(surface, filtering, center, level).rgb, vec3f(0.299, 0.587, 0.114));
}

@fragment fn fs(in: Fragment) -> Surface {
    var uv = in.tex.xy / in.tex.w;
    let size = vec2f(textureDimensions(surface));
    let dx = dpdx(uv);
    let dy = dpdy(uv);
    let m = in.material;
    let mode = u32(in.mode);
    let mag = mode & 3u;
    let footprint = max(length(dx * size), length(dy * size));
    var shade = 1.;
    if in.dye.w == 4. && (mag != 3u || footprint > 1.) {
        let level = clamp(round(log2(max(1., footprint))), 0., f32(textureNumLevels(surface) - 1u));
        let extent = vec2f(textureDimensions(surface, u32(level)));
        let h = height(uv, extent, level);
        let gradient = h - vec2f(height(uv - vec2f(m.x, 0.), extent, level),
                                  height(uv - vec2f(0., m.y), extent, level));
        shade += dot(gradient, m.zw);
        let ray = (in.pos.xy - 0.5) * in.dye.xy - 0.5;
        uv += ray * (h - 0.5) * in.dye.z * m.xy;
    }
    let pixel = uv * size;
    var sample_at = uv;
    if mag != 0u && footprint <= 1. {
        let f = fract(pixel - 0.5);
        var t = clamp((f - 0.5) * 2. + 0.5, vec2f(0.), vec2f(1.));
        if mag == 2u { t = smoothstep(vec2f(0.), vec2f(1.), f); }
        if mag == 3u { t = step(vec2f(0.5), f); }
        sample_at += (t - f) / size;
    }
    let c = textureSampleGrad(surface, filtering, sample_at, dx, dy) * in.color;
    if ((mode & 8u) != 0u && c.a < 0.1) || !alpha_pass(c.a, u32(in.fog_test.a)) { discard; }
    var rgb = c.rgb * shade;
    let high = max(max(c.r, c.g), c.b);
    if in.dye.w == 1. {
        rgb = in.dye.rgb * high;
    } else if in.dye.w == 2. && (m.z == 0. || high - min(min(c.r,c.g),c.b) < 0.16) {
        let gloss = pow(max(sin(pixel.y * 0.2 + m.w), 0.), 12.);
        rgb = mix(rgb + gloss * m.x * high, in.dye.rgb * (high + 0.2), m.y);
    } else if in.dye.w == 3. {
        let d = distance(in.pos.xy - 0.5, m.xy);
        let noise = sin(dot(pixel, vec2f(2.7,1.7))) * 0.18;
        rgb = mix(rgb, in.dye.rgb, clamp(1. - d / m.z + noise, 0., 0.78));
    }
    // The environment pass needs the last written depth and the water mask
    // even on devices without sampleable combined depth/stencil attachments.
    let bits = u32(round(in.pos.z * 16777215.));
    let packed = vec3f(vec3u(bits, bits >> 8u, bits >> 16u) & vec3u(255u)) / 255.;
    let flags = ((mode >> 2u) & 1u) | ((mode >> 3u) & 2u);
    return Surface(vec4f(mix(rgb, in.fog_test.rgb, in.tex.z), c.a),
                   vec4f(packed, f32(flags) / 255.));
}
