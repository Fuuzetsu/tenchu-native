struct Draw {
    c: array<vec4f, 256>,
    projection: mat4x4f,
    world_from_clip: mat4x4f,
    transform: mat4x4f,
    viewport: vec4f,
    texel: vec4f,
    fog: vec4f,
    fog_color: vec4f,
    stage: vec4u,
    options: vec4u,
    water: vec4f,
    waves: vec4f,
    blood: vec4f,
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
    @location(5) world: vec3f,
    @location(6) @interpolate(flat) flags: u32,
}

fn lit(v: vec4f) -> vec4f {
    let spec = select(0.0, pow(max(0.0, v.y), clamp(v.w, -127.996, 127.996)), v.x > 0.0);
    return vec4f(1.0, max(0.0, v.x), spec, 1.0);
}

fn vertex(p: vec4f, diffuse: vec4f, specular: vec4f, uv: vec2f, uv1: vec2f) -> Fragment {
    var out: Fragment;
    out.flags = draw.options.z;
    out.world = (draw.world_from_clip * vec4f(p.xy, p.w, 1.0)).xyz;
    out.position = project(p, out.world);
    out.diffuse = saturate(diffuse);
    out.specular = saturate(specular);
    out.uv = uv * draw.texel.xy;
    out.uv1 = uv1 * draw.texel.zw;
    let distance = saturate((p.w - draw.fog.x) * draw.fog.y);
    out.fog = distance + draw.fog.z * distance * (1.0 - distance);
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

@vertex fn vs_world_texture(@builtin(vertex_index) index: u32, @location(0) p: vec4f, @location(1) color: vec4f, @location(2) uv: vec2f) -> Fragment {
    let st = draw.transform * vec4f(uv, 1.0, 0.0);
    var out = vertex(draw.projection * p, color.bgra, vec4f(0.0), st.xy, uv);
    if (out.flags & 64u) != 0u {
        out.uv1 = vec2f(f32(index & 1u), f32((index >> 1u) & 1u)) * 2.0 - 1.0;
    }
    if (out.flags & 8u) != 0u && draw.waves.w >= 0.0 && f32(index) >= draw.waves.w {
        out.flags = 16u;
    }
    return out;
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

fn cubic_weights(t: f32) -> vec4<f32> {
    let t2 = t * t;
    let t3 = t2 * t;
    return vec4(-0.5 * t + t2 - 0.5 * t3, 1.0 - 2.5 * t2 + 1.5 * t3,
                0.5 * t + 2.0 * t2 - 1.5 * t3, -0.5 * t2 + 0.5 * t3);
}

fn closeup(uv: vec2f, footprint: vec2f, size: vec2f) -> vec4f {
    let pixel = uv * size - 0.5;
    let origin = floor(pixel);
    let t = fract(pixel);
    if draw.options.w == 1u {
        let edge = saturate((t - 0.5) / max(footprint, vec2f(0.0001)) + 0.5);
        return textureSampleLevel(image, image_sampler, (origin + edge + 0.5) / size, 0.0);
    }
    if draw.options.w == 3u {
        return textureSampleLevel(image, image_sampler, (floor(uv * size) + 0.5) / size, 0.0);
    }
    let wx = cubic_weights(t.x);
    let wy = cubic_weights(t.y);
    var sum = vec4f(0.0);
    var low = vec4f(1.0);
    var high = vec4f(0.0);
    for (var j = 0; j < 4; j++) {
        for (var i = 0; i < 4; i++) {
            let coord = (origin + vec2f(f32(i), f32(j)) - 0.5) / size;
            let c = textureSampleLevel(image, image_sampler, coord, 0.0);
            sum += c * wx[i] * wy[j];
            if i > 0 && i < 3 && j > 0 && j < 3 {
                low = min(low, c);
                high = max(high, c);
            }
        }
    }
    return clamp(sum, low, high);
}

@fragment fn pixel(f: Fragment) -> @location(0) vec4f {
    var t = textureSample(image, image_sampler, f.uv);
    var t1 = textureSample(overlay, overlay_sampler, f.uv1);
    if draw.options.w != 0u {
        let size = vec2f(textureDimensions(image, 0));
        let dx = dpdx(f.uv) * size;
        let dy = dpdy(f.uv) * size;
        let major = max(length(dx), length(dy));
        if major < 1.0 {
            let detail = closeup(f.uv, abs(dx) + abs(dy), size);
            t = mix(detail, t, smoothstep(0.5, 1.0, major));
        }
    }
    if (draw.options.z & 1u) != 0u {
        t = vec4f(1.0, 1.0, 1.0, t.a);
        t1 = vec4f(1.0, 1.0, 1.0, t1.a);
    }
    let unlit = (draw.options.z & 2u) != 0u;
    let baked = mix(f.diffuse.rgb, vec3f(1.0), draw.fog_color.a);
    let diffuse = vec4f(select(baked, vec3f(1.0), unlit), f.diffuse.a);
    let color = combine(draw.stage.x, t, diffuse);
    let alpha = combine(draw.stage.y, t, f.diffuse).a;
    let one = vec4f(color.rgb, alpha);
    var rgb = combine(draw.stage.z, t1, one).rgb;
    var a = combine(draw.stage.w, t1, one).a;
    if (draw.options.z & 64u) != 0u {
        let edge = 1.0 - smoothstep(0.35, 1.0, dot(f.uv1, f.uv1));
        rgb = draw.blood.rgb * (0.78 + 0.22 * t.r + 0.15 * edge);
        a = mix(a, edge * f.diffuse.a, 0.42);
    }
    if draw.blood.a > 0.0 { a = saturate(a * draw.blood.a); }
    rgb = shade_surface(f, rgb);
    if f.flags == 16u {
        let fade = 1.0 - smoothstep(0.0, 1.0, dot(f.uv1, f.uv1));
        return vec4f(f.diffuse.rgb * draw.fog.w, f.diffuse.a * fade * (1.0 - f.fog));
    }
    if round(a * 255.0) < f32(draw.options.x) { discard; }
    if draw.options.y != 0u && !unlit { rgb += f.specular.rgb; }
    return vec4f(mix(saturate(rgb * draw.fog.w), draw.fog_color.rgb, f.fog), a);
}
