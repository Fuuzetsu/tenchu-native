fn blood_mask(p: vec2<f32>) -> f32 {
    let ripple = sin(p.x * 11.0 + sin(p.y * 9.0)) * sin(p.y * 13.0 - p.x * 3.0);
    let radius = length(p) + ripple * 0.045;
    return 1.0 - smoothstep(0.52, 0.82, radius);
}


fn weapon_color(wet: f32) -> vec3<f32> {
    return mix(vec3(0.31, 0.006, 0.012), vec3(0.43, 0.009, 0.018), wet);
}

fn weapon_blood(uv: vec2<f32>, amount: f32, wet: f32) -> f32 {
    if amount <= 0.0 { return 0.0; }
    let broad = sin(uv.y * 3.7 + sin(uv.x * 2.1)) * 0.22;
    let streak = sin(uv.x * 8.0 + sin(uv.y * 0.9)) * 0.14;
    let speckle = sin(uv.x * 19.0 + uv.y * 13.0) * sin(uv.y * 21.0) * 0.06;
    let base = smoothstep(0.48 + broad + streak + speckle - 0.08,
                         0.48 + broad + streak + speckle + 0.08, amount) * 0.94;
    if wet <= 0.0 { return base; }
    let moving = uv;
    let strands = smoothstep(0.4, 0.9, sin(moving.x * 8.0 + sin(moving.y * 1.7) * 0.4))
        * smoothstep(-0.5, 0.8, sin(moving.y * 4.1 + sin(moving.x) * 0.5));
    return mix(base, max(base * 0.78, strands * min(amount * 1.4, 0.97)), wet);
}
