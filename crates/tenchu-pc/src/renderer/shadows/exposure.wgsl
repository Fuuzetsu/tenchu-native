// Keep the baked color of sheltered surfaces. Direct lighting is still
// tested along the sun ray so light through a window can reach the room.
fn sky_exposure(position: vec3f) -> f32 {
    if lighting.source.w == 0.0 { return 1.0; }
    let receiver = position - weather_direction(true) * 100.0;
    for (var layer = 0; layer < 2; layer++) {
        let p = lighting.weather_matrix[layer] * vec4f(receiver, 1.0);
        if any(abs(p.xy) >= vec2f(0.99)) || p.z < 0.0 || p.z > 1.0 { continue; }
        let uv = p.xy * vec2f(0.5, -0.5) + vec2f(0.5);
        return weather_compare(uv, p.z, vec2f(0.0), layer);
    }
    return 1.0;
}
