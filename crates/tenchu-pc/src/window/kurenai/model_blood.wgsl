// Use the skin packet's exact depth. Only fragments that passed the
// texture alpha test have a matching receiver. Delta.z travels in the
// spare depth varying so it interpolates with the bind-space stamp UV.
@vertex fn wound_vertex(in: Vertex) -> Output {
    var v = world_output(in);
    v.depth = in.cutoff;
    return v;
}

@fragment fn wound(in: Output) -> @location(0) vec4f {
    let depth = saturate((1. - abs(in.depth)) / .4);
    return vec4f(in.color.rgb * view.rate.y, in.color.a * depth * blood_mask(in.uv));
}
