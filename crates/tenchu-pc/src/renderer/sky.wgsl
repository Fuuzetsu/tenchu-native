// Shared by the PS1, RFD and Kurenai background passes. Y points down.
fn sky_radiance(ray: vec3f, day: f32, horizon: vec3f, linear: bool, options: vec4f,
                backdrop: vec4f, animation: vec4f, sun_direction: vec4f, sun_color: vec3f) -> vec3f {
    var color = sky_gradient(ray, day, horizon);
    if options.w == 0.0 {
        color = horizon;
        if !linear { color = pow(max(color, vec3(0.0)), vec3(2.2)); }
    }
    let angle = atan2(ray.x, ray.z) + backdrop.x;
    var overlay_stars = vec3f(0.0);
    if options.x > 0.0 {
        let coordinate = vec2(atan2(ray.x, ray.z) / 6.2831853 + 0.5, asin(clamp(-ray.y, -1.0, 1.0)) / 3.14159265 + 0.5) * vec2(720.0, 360.0);
        let cell = floor(coordinate);
        let hash = fract(sin(dot(cell, vec2(127.1, 311.7))) * 43758.5453);
        let center = vec2(0.25 + hash * 0.5, 0.25 + fract(hash * 17.7) * 0.5);
        let radius = 0.07 + fract(hash * 37.0) * 0.10;
        let distance = length(fract(coordinate) - center);
        let aa = max(length(fwidth(coordinate)) * 0.35, 0.015);
        let star = 1.0 - smoothstep(max(radius - aa, 0.0), radius + aa, distance);
        let night = 1.0 - day;
        let density = options.y * 0.22 * sqrt(max(0.0, 1.0 - ray.y * ray.y));
        let visibility = options.x * night * smoothstep(0.02, 0.15, -ray.y);
        let seed = fract(hash * 907.3);
        var sparkle = 1.0;
        if animation.y > 0.0 && seed < 0.34 {
            let wave = sin(animation.x * (2.0 + 3.0 * fract(hash * 81.0)) + seed * 97.0);
            sparkle += animation.y * (0.65 * wave + 0.35 * wave * wave);
        }
        var stars = vec3(0.65, 0.75, 1.0) * star * select(0.0, 1.0, hash < density) * visibility * sparkle;
        // One jittered opportunity per interval. The trail follows a great circle
        // so it keeps the same angular speed across the panorama seam.
        if animation.z > 0.0 {
            let slot = floor(animation.x / animation.z);
            let noise = fract(sin((slot + 1.0) * vec3(12.3, 51.7, 19.9)) * 4375.83);
            let age = animation.x - slot * animation.z - (animation.z - 0.9) * noise.x;
            if age >= 0.0 && age < 0.9 {
                let az = noise.y * 6.2831853;
                let el = 0.47 + 0.65 * noise.z;
                let origin = vec3(sin(az)*cos(el), -sin(el), cos(az)*cos(el));
                let travel = normalize(vec3(cos(az), 0.0, -sin(az)) + 0.5 * cross(origin, vec3(cos(az), 0.0, -sin(az))));
                let lead = atan2(dot(ray, travel), dot(ray, origin));
                let behind = age * 0.78 - lead;
                let width = abs(dot(ray, cross(origin, travel)));
                let trail = exp(-width * 480.0 - abs(behind) * select(14.0, 520.0, behind < 0.0));
                stars += vec3(1.1, 1.25, 1.5) * trail * visibility * sin(age * 3.49066);
            }
        }
        if options.z == 4.0 && (animation.y > 0.0 || animation.z > 0.0) {
            overlay_stars = stars;
        } else {
            color += stars;
        }
    }
    let kind = u32(options.z);
    if kind > 0u && kind < 4u {
        let h = backdrop.y;
        var ridge = 0.015 + h * (0.09 + 0.09 * sin(angle * 3.0 + 0.8) + 0.045 * sin(angle * 7.0) + 0.02 * sin(angle * 19.0));
        if kind == 2u { ridge += h * (0.028 * abs(sin(angle * 137.0)) + 0.02 * abs(sin(angle * 263.0))); }
        if kind == 3u { ridge = max(0.0, ridge - h * 0.07); }
        let haze = mix(vec3(0.008, 0.016, 0.028), vec3(0.075, 0.12, 0.14), day);
        let near = mix(vec3(0.003, 0.008, 0.012), vec3(0.025, 0.055, 0.052), day);
        let aa = max(fwidth(ray.y), 0.0003);
        color = mix(color, haze, 1.0 - smoothstep(ridge - aa, ridge + aa, -ray.y));
        let front = ridge * 0.65 + h * 0.025 * sin(angle * 11.0 + 2.0);
        color = mix(color, near, 1.0 - smoothstep(front - aa, front + aa, -ray.y));
        if kind == 3u && ray.y > 0.01 { color = mix(color, haze * vec3(0.65, 0.9, 1.1), smoothstep(0.01, 0.07, ray.y)); }
    }
    if kind == 4u && backdrop.z > 0.0 {
        let uv = vec2(fract(angle / 6.2831853 + 0.5), clamp(asin(clamp(ray.y, -1.0, 1.0)) / 3.14159265 * (0.4 / backdrop.y) + 0.5, 0.0, 1.0));
        let texel = panorama_texel(u32(backdrop.z), uv);
        color = mix(color, pow(max(texel.rgb, vec3(0.0)), vec3(2.2)), texel.a);
    }
    color += overlay_stars;
    let alignment = max(0.0, dot(ray, sun_direction.xyz));
    let disc = smoothstep(cos(0.007), cos(0.0045), alignment);
    let halo = pow(alignment, 500.0) * 0.12;
    color += sun_color * (disc * 2.0 + halo) * min(1.0, sun_direction.w * 12.0) * options.w;
    return color;
}
