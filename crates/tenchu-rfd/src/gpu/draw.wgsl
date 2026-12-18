struct Draw {
    c: array<vec4f, 256>,
    projection: mat4x4f,
    transform: mat4x4f,
    viewport: vec4f,
    texel: vec4f,
    fog: vec4f,
    fog_color: vec4f,
    stage: vec4u,
    options: vec4u,
}
@group(0) @binding(0) var<uniform> draw: Draw;
@group(1) @binding(0) var image: texture_2d<f32>;
@group(1) @binding(1) var image_sampler: sampler;
@group(2) @binding(0) var overlay: texture_2d<f32>;
@group(2) @binding(1) var overlay_sampler: sampler;

struct Fragment {
    @builtin(position) position: vec4f,
    @location(0) diffuse: vec4f,
    @location(1) specular: vec4f,
    @location(2) uv: vec2f,
    @location(3) uv1: vec2f,
    @location(4) fog: f32,
}

fn lit(v: vec4f) -> vec4f {
    let spec = select(0.0, pow(max(0.0, v.y), clamp(v.w, -127.996, 127.996)), v.x > 0.0);
    return vec4f(1.0, max(0.0, v.x), spec, 1.0);
}

fn vertex(p: vec4f, diffuse: vec4f, specular: vec4f, uv: vec2f, uv1: vec2f) -> Fragment {
    var out: Fragment;
    out.position = p;
    out.diffuse = saturate(diffuse);
    out.specular = saturate(specular);
    out.uv = uv * draw.texel.xy;
    out.uv1 = uv1 * draw.texel.zw;
    out.fog = saturate((p.w - draw.fog.x) * draw.fog.y);
    return out;
}

fn screen(p: vec4f) -> vec4f {
    let xy = (p.xy - draw.viewport.xy) / draw.viewport.zw;
    let w = select(1.0, 1.0 / p.w, p.w != 0.0);
    return vec4f(xy * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0), saturate(p.z), 1.0) * w;
}

@vertex fn vs_color(@location(0) p: vec4f, @location(1) color: vec4f) -> Fragment {
    return vertex(screen(p), color.bgra, vec4f(0.0), vec2f(0.0), vec2f(0.0));
}

@vertex fn vs_texture(@location(0) p: vec4f, @location(1) color: vec4f, @location(2) uv: vec2f) -> Fragment {
    return vertex(screen(p), color.bgra, vec4f(0.0), uv, uv);
}

@vertex fn vs_world_color(@location(0) p: vec4f, @location(1) color: vec4f) -> Fragment {
    return vertex(draw.projection * p, color.bgra, vec4f(0.0), vec2f(0.0), vec2f(0.0));
}

@vertex fn vs_world_texture(@location(0) p: vec4f, @location(1) color: vec4f, @location(2) uv: vec2f) -> Fragment {
    let st = draw.transform * vec4f(uv, 1.0, 0.0);
    return vertex(draw.projection * p, color.bgra, vec4f(0.0), st.xy, uv);
}

@vertex fn vs_world_normal(@location(0) p: vec4f, @location(1) normal: vec4f, @location(2) uv: vec2f) -> Fragment {
    return vertex(draw.projection * p, vec4f(1.0), vec4f(0.0), uv, uv);
}

fn combine(op: u32, tex: vec4f, color: vec4f) -> vec4f {
    switch op {
        case 2u: { return tex; }
        case 4u: { return tex * color; }
        case 5u: { return saturate(2.0 * tex * color); }
        case 6u: { return saturate(4.0 * tex * color); }
        case 11u: { return tex + color * (vec4f(1.0) - tex); }
        default: { return color; }
    }
}

@fragment fn pixel(f: Fragment) -> @location(0) vec4f {
    let t = textureSample(image, image_sampler, f.uv);
    let t1 = textureSample(overlay, overlay_sampler, f.uv1);
    let color = combine(draw.stage.x, t, f.diffuse);
    let alpha = combine(draw.stage.y, t, f.diffuse).a;
    let one = vec4f(color.rgb, alpha);
    var rgb = combine(draw.stage.z, t1, one).rgb;
    let a = combine(draw.stage.w, t1, one).a;
    if round(a * 255.0) < f32(draw.options.x) { discard; }
    if draw.options.y != 0u { rgb += f.specular.rgb; }
    return vec4f(mix(saturate(rgb), draw.fog_color.rgb, f.fog), a);
}
