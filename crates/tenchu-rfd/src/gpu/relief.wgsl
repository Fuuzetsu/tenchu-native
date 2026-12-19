// As in the PS1 renderer, estimate a bounded height from local texture
// contrast. Stage textures use the full UV range, including repeated tiles.
struct Relief {
    uv: vec2f,
    slope: vec3f,
    cavity: f32,
}

fn relief(f: Fragment, du: vec2f, dv: vec2f) -> Relief {
    var result = Relief(f.uv, vec3f(0.0), 1.0);
    if draw.relief.x == 0.0 { return result; }
    let dx = dpdx(f.world);
    let dy = dpdy(f.world);
    let size = vec2f(textureDimensions(overlay, 0));
    let footprint = max(length(du * size), length(dv * size));
    let det = du.x * dv.y - du.y * dv.x;
    if footprint >= 8.0 || abs(det) < 1e-10 { return result; }
    let tangent = (dx * dv.y - dy * du.y) / det;
    let bitangent = (dy * du.x - dx * dv.x) / det;
    let cross_uv = cross(tangent, bitangent);
    let area = length(cross_uv);
    if area < 1e-6 { return result; }
    let axis = cross_uv / area;
    let u = cross(bitangent, axis) / area;
    let v = cross(axis, tangent) / area;
    let strength = draw.relief.y * (1.0 - smoothstep(1.0, 8.0, footprint));
    let height = min(length(tangent), length(bitangent)) * 0.06 * strength;
    let eye = normalize(draw.world_from_clip[3].xyz - f.world);
    let facing = abs(dot(eye, axis));
    let lod = log2(max(footprint, 1.0));
    if draw.relief.x == 2.0 && facing > 0.1 && footprint < 2.0 {
        let ray = clamp(vec2f(dot(eye, u), dot(eye, v)) * height / max(facing, 0.25),
            vec2f(-0.06), vec2f(0.06)) * smoothstep(0.1, 0.35, facing)
            * (1.0 - smoothstep(0.75, 2.0, footprint));
        let start = f.uv + 0.5 * ray;
        var prev = start;
        var gap = 1.0 - textureSampleLevel(overlay, overlay_sampler, start, lod).b;
        for (var i = 1u; i <= 8u; i++) {
            let depth = f32(i) / 8.0;
            let sample_uv = start - ray * depth;
            let next = 1.0 - depth - textureSampleLevel(overlay, overlay_sampler, sample_uv, lod).b;
            if next <= 0.0 {
                result.uv = mix(prev, sample_uv, gap / max(gap - next, 1e-5));
                break;
            }
            prev = sample_uv;
            gap = next;
        }
    }
    let detail = textureSampleLevel(overlay, overlay_sampler, result.uv, lod).rgb;
    let grad = (detail.rg * 255.0 - vec2f(128.0)) * (draw.relief.z / 127.0);
    result.slope = height * (u * grad.x + v * grad.y);
    result.cavity = 1.0 - max(0.0, 0.5 - detail.b) * 0.2 * strength;
    return result;
}
