struct Mesh {
    @builtin(position) clip: vec4f,
    @location(0) @interpolate(flat) color: vec4f,
    @location(1) bary: vec3f,
}

@vertex fn surface(@builtin(vertex_index) id: u32, @location(0) clip: vec4f, @location(1) color: vec4f) -> Mesh {
    var bary = vec3f(0.);
    bary[id % 3u] = 1.;
    return Mesh(clip, color, bary);
}

@fragment fn outline(v: Mesh) -> @location(0) vec4f {
    let width = max(fwidth(v.bary), vec3f(.000001));
    let side = smoothstep(vec3f(0.), width * .85, v.bary);
    let density = max(width.x, max(width.y, width.z));
    let edge = (1. - min(side.x, min(side.y, side.z))) / (1. + 2. * density);
    let fill = select(v.color.rgb, v.color.rgb * .25, v.color.a == 1.);
    let opacity = select(.74, .38, v.color.a < .1);
    return vec4f(mix(fill, v.color.rgb, edge), mix(v.color.a, max(opacity, v.color.a), edge));
}

struct Particle {
    @builtin(position) clip: vec4f,
    @location(0) color: vec4f,
    @location(1) uv: vec2f,
}

@vertex fn particle(@location(0) clip: vec4f, @location(1) color: vec4f, @location(2) uv: vec2f) -> Particle {
    return Particle(clip, color, uv);
}

@fragment fn opacity(p: Particle) -> @location(0) vec4f {
    let coverage = 1. - smoothstep(.1, 1., dot(p.uv, p.uv));
    return vec4f(p.color.rgb, p.color.a * coverage);
}
