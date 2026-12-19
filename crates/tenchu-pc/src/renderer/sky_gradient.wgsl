fn sky_gradient(ray: vec3f, day: f32, horizon: vec3f) -> vec3f {
    let height = clamp(-ray.y, 0.0, 1.0);
    let top = mix(vec3(0.00015, 0.0004, 0.0015), vec3(0.018, 0.08, 0.23), day);
    return mix(horizon, top, pow(height, 0.45));
}
