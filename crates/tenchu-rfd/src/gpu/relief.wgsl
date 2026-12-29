// As in the PS1 renderer, estimate a bounded height from local texture
// contrast. Stage textures use the full UV range, including repeated tiles.
struct Relief {
    uv: vec2f,
    slope: vec3f,
    cavity: f32,
}

fn relief(uv: vec2f, world: vec3f, du: vec2f, dv: vec2f, settings: vec3f,
          eye_position: vec3f, heights: texture_2d<f32>, height_sampler: sampler) -> Relief {
    var result = Relief(uv, vec3f(0.0), 1.0);
    if settings.x == 0.0 { return result; }
    let dx = dpdx(world);
    let dy = dpdy(world);
    let size = vec2f(textureDimensions(heights, 0));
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
    let strength = settings.y * (1.0 - smoothstep(1.0, 8.0, footprint));
    let height = min(length(tangent), length(bitangent)) * 0.06 * strength;
    let eye = normalize(eye_position - world);
    let facing = abs(dot(eye, axis));
    let lod = log2(max(footprint, 1.0));
    if settings.x == 2.0 && facing > 0.1 && footprint < 2.0 {
        let ray = clamp(vec2f(dot(eye, u), dot(eye, v)) * height / max(facing, 0.25),
            vec2f(-0.06), vec2f(0.06)) * smoothstep(0.1, 0.35, facing)
            * (1.0 - smoothstep(0.75, 2.0, footprint));
        let start = uv + 0.5 * ray;
        var prev = start;
        var gap = 1.0 - textureSampleLevel(heights, height_sampler, start, lod).b;
        for (var i = 1u; i <= 8u; i++) {
            let depth = f32(i) / 8.0;
            let sample_uv = start - ray * depth;
            let next = 1.0 - depth - textureSampleLevel(heights, height_sampler, sample_uv, lod).b;
            if next <= 0.0 {
                result.uv = mix(prev, sample_uv, gap / max(gap - next, 1e-5));
                break;
            }
            prev = sample_uv;
            gap = next;
        }
    }
    let detail = textureSampleLevel(heights, height_sampler, result.uv, lod).rgb;
    let grad = (detail.rg * 255.0 - vec2f(128.0)) * (settings.z / 127.0);
    result.slope = height * (u * grad.x + v * grad.y);
    result.cavity = 1.0 - max(0.0, 0.5 - detail.b) * 0.2 * strength;
    return result;
}
