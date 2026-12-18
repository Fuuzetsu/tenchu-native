fn cubic_weights(t: f32) -> vec4<f32> {
    let t2 = t * t;
    let t3 = t2 * t;
    return vec4(-0.5 * t + t2 - 0.5 * t3, 1.0 - 2.5 * t2 + 1.5 * t3,
                0.5 * t + 2.0 * t2 - 1.5 * t3, -0.5 * t2 + 0.5 * t3);
}

fn closeup(uv: vec2f, footprint: vec2f, size: vec2f, mode: u32) -> vec4f {
    let pixel = uv * size - 0.5;
    let origin = floor(pixel);
    let t = fract(pixel);
    if mode == 1u {
        let edge = saturate((t - 0.5) / max(footprint, vec2f(0.0001)) + 0.5);
        return textureSampleLevel(image, image_sampler, (origin + edge + 0.5) / size, 0.0);
    }
    if mode == 3u {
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
