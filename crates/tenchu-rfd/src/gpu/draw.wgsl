struct Draw {
    c: array<vec4f, 256>,
    projection: mat4x4f,
    depth_projection: vec4f,
    capture_projection: mat4x4f,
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
    metal: vec4f,
    relief: vec4f,
    breeze: vec4f,
    coating: vec4f,
    coating_flow: vec4f,
    stain: vec4f,
}
@group(0) @binding(0) var<uniform> draw: Draw;
@group(1) @binding(0) var image: texture_2d<f32>;
@group(1) @binding(1) var image_sampler: sampler;
@group(1) @binding(2) var material: texture_2d<f32>;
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
    @location(7) local: vec3f,
}

fn lit(v: vec4f) -> vec4f {
    let spec = select(0.0, pow(max(0.0, v.y), clamp(v.w, -127.996, 127.996)), v.x > 0.0);
    return vec4f(1.0, max(0.0, v.x), spec, 1.0);
}

fn vertex(p: vec4f, diffuse: vec4f, specular: vec4f, uv: vec2f, uv1: vec2f) -> Fragment {
    var out: Fragment;
    out.flags = draw.options.z;
    out.local = vec3f(0.);
    out.world = (draw.world_from_clip * vec4f(p.xy, p.w, 1.0)).xyz;
    // The original far plane makes the Z and W rows nearly parallel.
    // Reconstruct stage depth from W so separately clipped ground
    // marks do not amplify independent world-matrix rounding into Z fighting.
    let z = select(p.z, draw.depth_projection.x * p.w + draw.depth_projection.y,
        draw.depth_projection.z != 0.);
    out.position = project(vec4f(p.xy, z, p.w), out.world);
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
    if (out.flags & 256u) != 0u {
        let source = draw.capture_projection * p;
        let screen = source.xy / select(1., source.w, source.w != 0.) * vec2f(.5, -.5) + .5;
        let original = (screen * draw.viewport.zw + draw.viewport.xy) / vec2f(640., 480.);
        // Keep the authored jitter, without stretching a clamped corner over
        // the whole screen when a fire crosses the edge of the camera.
        out.uv = clamp(out.uv - clamp(original, vec2f(0.), vec2f(1.)), vec2f(-.02), vec2f(.02));
        out.uv1 = vec2f(f32(index & 1u), f32((index >> 1u) & 1u)) * 2. - 1.;
        out.world = out.position.xyw;
    }
    if (out.flags & 64u) != 0u {
        out.uv1 = vec2f(f32(index & 1u), f32((index >> 1u) & 1u)) * 2.0 - 1.0;
    }
    if (out.flags & 8u) != 0u && draw.waves.w >= 0.0 && f32(index) >= draw.waves.w {
        out.flags = 16u;
    }
    return out;
}

@vertex fn vs_foliage(@location(0) p: vec4f, @location(1) color: vec4f, @location(2) uv: vec2f, @location(3) flags: u32) -> Fragment {
    var world = p;
    if draw.breeze.y > 0.0 {
        let scale = vec3f(1.0, -1.0, 1.0) * draw.breeze.z;
        world = vec4f(foliage_position(p.xyz * scale, flags, draw.breeze.x, draw.breeze.y) / scale, 1.0);
    }
    return vertex(draw.projection * world, color.bgra, vec4f(0.0), uv, uv);
}

@vertex fn vs_world_normal(@location(0) p: vec4f, @location(1) normal: vec4f, @location(2) uv: vec2f) -> Fragment {
    return vertex(draw.projection * p, vec4f(1.0), vec4f(0.0), uv, uv);
}

fn weapon_coverage(f: Fragment) -> f32 {
    if draw.coating.x <= 0. { return 0.; }
    let p = f.local * vec3f(1., -1., 1.) * draw.coating.w;
    let cross_normal = cross(dpdx(p), dpdy(p));
    let n = cross_normal * inverseSqrt(max(dot(cross_normal, cross_normal), 1e-20));
    let flow = draw.coating_flow.xyz;
    let local = p - (flow - n * dot(flow, n)) * draw.coating.y;
    let uv = vec2f(local.x * .008 + local.z * .003, local.y * .006 + local.z * .007);
    return saturate(weapon_blood(uv, draw.coating.x * .78, draw.coating.y) * draw.coating.z);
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
    if (f.flags & 256u) != 0u {
        let screen = f.world.xy / f.world.z * vec2f(.5, -.5) + .5;
        let uv = (screen * draw.viewport.zw + draw.viewport.xy) / vec2f(640., 480.);
        let edge = 1. - smoothstep(.25, 1., dot(f.uv1, f.uv1));
        let color = textureSampleLevel(image, image_sampler, uv + f.uv * edge, 0.);
        return vec4f(color.rgb * f.diffuse.rgb, f.diffuse.a * edge);
    }
    let du = dpdx(f.uv);
    let dv = dpdy(f.uv);
    let depth = relief(f.uv, f.world, du, dv, draw.relief.xyz, draw.world_from_clip[3].xyz, overlay, overlay_sampler);
    var t = textureSample(image, image_sampler, f.uv);
    var t1 = textureSample(overlay, overlay_sampler, f.uv1);
    if draw.relief.x > 0.0 {
        t1 = vec4f(1.0);
        if draw.relief.x == 2.0 && any(depth.uv != f.uv) {
            t = textureSampleGrad(image, image_sampler, depth.uv, du, dv);
        }
    }
    if draw.options.w != 0u {
        let size = vec2f(textureDimensions(image, 0));
        let dx = du * size;
        let dy = dv * size;
        let major = max(length(dx), length(dy));
        if draw.options.w == 4u {
            // Reconstruct the disc glyph before applying the game's shadow or fade.
            // Ease the coverage ramp back to the sampler as strokes get smaller.
            let glyph = closeup(f.uv, abs(dx) + abs(dy), size, 2u);
            let sharp = vec4f(glyph.rgb, smoothstep(0.12, 0.88, glyph.a));
            t = mix(sharp, t, smoothstep(1.0, 2.0, major));
        } else if major < 1.0 {
            let detail = closeup(depth.uv, abs(dx) + abs(dy), size, draw.options.w);
            t = mix(detail, t, smoothstep(0.5, 1.0, major));
        }
    }
    if (draw.options.z & 129u) == 128u {
        var uv = depth.uv;
        var dx = du;
        var dy = dv;
        if draw.relief.w > 0.0 {
            // Project just the fine grain onto the closest plane of a static surface.
            let p = f.world * draw.relief.w;
            let u = dpdx(p);
            let v = dpdy(p);
            let axis = abs(cross(u, v));
            if axis.y >= max(axis.x, axis.z) {
                uv = fract(p.xz); dx = u.xz; dy = v.xz;
            } else if axis.x > axis.z {
                uv = fract(p.zy); dx = u.zy; dy = v.zy;
            } else {
                uv = fract(p.xy); dx = u.xy; dy = v.xy;
            }
            // Planks and their cross-beams can share a single grain texture.
            let along_v = abs(dx * dv.x - dy * du.x);
            if along_v.x > along_v.y {
                uv = uv.yx; dx = dx.yx; dy = dy.yx;
            }
        }
        // Fade at distance even when filtering is set to nearest.
        let size = vec2f(textureDimensions(material, 0));
        let footprint = max(length(dx * size), length(dy * size));
        let weight = 1.0 - smoothstep(1.0, 4.0, footprint);
        let grain = textureSampleGrad(material, image_sampler, uv, dx, dy).rgb - vec3f(128.0 / 255.0);
        t = vec4f(saturate(t.rgb + t.rgb * (1.0 - t.rgb) * (3.0 * weight * grain)), t.a);
    }
    if (draw.options.z & 1u) != 0u {
        t = vec4f(1.0, 1.0, 1.0, t.a);
        t1 = vec4f(1.0, 1.0, 1.0, t1.a);
    }
    let unlit = (draw.options.z & 2u) != 0u;
    let outdoors = sky_exposure(f.world);
    let baked = mix(f.diffuse.rgb, vec3f(1.0), draw.fog_color.a * outdoors);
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
    let coating = weapon_coverage(f);
    let pigment = weapon_color(draw.coating.y) * (.65 + .35 * dot(t.rgb, vec3f(.2126, .7152, .0722)));
    rgb = mix(rgb, pigment * diffuse.rgb, coating);
    rgb = shade_surface(f, rgb * depth.cavity, depth.slope, outdoors);
    if f.flags == 16u {
        let fade = 1.0 - smoothstep(0.0, 1.0, dot(f.uv1, f.uv1));
        return vec4f(f.diffuse.rgb * draw.fog.w, f.diffuse.a * fade * (1.0 - f.fog));
    }
    if round(a * 255.0) < f32(draw.options.x) { discard; }
    if draw.options.y != 0u && !unlit { rgb += f.specular.rgb * (1. - .85 * coating); }
    return vec4f(mix(saturate(rgb * draw.fog.w), draw.fog_color.rgb, f.fog), a);
}
