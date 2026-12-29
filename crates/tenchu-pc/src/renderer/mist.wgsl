fn sky_mist(day: f32, flash: f32, blizzard: bool) -> vec3f {
    if blizzard {
        return mix(vec3(0.035, 0.05, 0.075), vec3(0.42, 0.48, 0.56), day);
    }
    return mix(vec3(0.025, 0.04, 0.065), vec3(0.22, 0.28, 0.34), day)
        + vec3(0.3, 0.34, 0.4) * flash;
}

fn sky_opacity(ray: vec3f, mist: f32, blizzard: bool) -> f32 {
    let height = clamp(-ray.y, 0.0, 1.0);
    var haze = mist * (0.5 + 0.4 * (1.0 - height));
    if blizzard { haze = min(1.0, haze); }
    return haze;
}

fn sky_weather(input: vec3f, ray: vec3f, day: f32, mist: f32, flash: f32, blizzard: bool) -> vec3f {
    let haze = sky_opacity(ray, mist, blizzard);
    return mix(input, sky_mist(day, flash, blizzard), haze) + vec3(0.18, 0.22, 0.3) * flash;
}
