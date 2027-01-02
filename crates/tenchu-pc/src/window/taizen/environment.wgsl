struct Grade {
    exposure_gamma: vec4f,
    fog_haze: vec4f,
    sharpen: f32,
    bloom: f32,
    threshold: f32,
    vignette: f32,
    occlusion: f32,
    radius: i32,
    contrast: f32,
    saturation: f32,
    filmic: u32,
    enabled: u32,
}

struct Scene {
    clip: mat4x4f,
    inverse: mat4x4f,
    eye_exposure: vec4f,
    horizon_sky: vec4f,
    direction_count: vec4f,
    sunlight_radius: vec4f,
    tint_shadows: vec4f,
    water: vec4f,
    ripple: vec4f,
    sky: vec4f,
    stars: vec4f,
    weather: vec4f,
    atmosphere: vec4f,
    cover: array<mat4x4f, 2>,
    fires: array<vec4f, 32>,
    grade: Grade,
}
@group(0) @binding(0) var<uniform> scene: Scene;
@group(0) @binding(1) var image: texture_2d<f32>;
@group(0) @binding(2) var depths: texture_2d<f32>;

@group(0) @binding(3) var panorama: texture_2d<f32>;
@group(0) @binding(4) var cover_near: texture_2d<f32>;
@group(0) @binding(5) var cover_far: texture_2d<f32>;

@vertex fn full_screen(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    let v = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4f(v * 2. - 1., 0., 1.);
}

fn depth(mask: vec4f) -> f32 {
    return dot(mask.rgb, vec3f(1.,256.,65536.)) * (510. / 16777215.) - 1.;
}
fn unproject(pixel: vec2f, size: vec2f, z: f32) -> vec3f {
    let xy = (pixel / size * 2. - 1.) * vec2f(1.,-1.);
    let point = scene.inverse * vec4f(xy, z, 1.);
    return point.xyz / point.w;
}
fn shadow(p: vec3f, light: vec3f, size: vec2f) -> f32 {
    for (var i = 1; i <= 10; i++) {
        let ray = mix(p, light, f32(i) / 11.);
        let v = scene.clip * vec4f(ray, 1.);
        if v.w <= 0. || any(abs(v.xy) >= vec2f(v.w)) { break; }
        let pixel = floor((v.xy / v.w * vec2f(0.5,-0.5) + 0.5) * size);
        let z = depth(textureLoad(depths, vec2i(pixel), 0));
        if z < v.z / v.w {
            let dist = distance(ray, unproject(pixel+0.5, size, z));
            if dist >= 60. && dist < 1100. { return 0.16; }
        }
    }
    return 1.;
}

fn scenery(dir: vec3f, original: vec3f) -> vec3f {
    var c = original;
    let time = scene.sky.x;
    let a = atan2(dir.x,dir.z) + scene.sky.y;
    let elevation = -dir.y;
    let h = scene.sky.z;
    let backdrop = u32(scene.sky.w);
    let night = scene.atmosphere.y;
    let stars = scene.stars;
    if stars.x > 0. && elevation > 0. && night > 0. {
        let cell = floor(vec2f(a * 75., elevation * 110.));
        let hash = fract(abs(sin(dot(cell, vec2f(89.14,63.23))) * 16823.));
        if hash < stars.y {
            c += night * stars.x * (1. - stars.z * (0.5 + 0.5 * cos(time * 3. + hash * 880.)));
        }
        if stars.w > 0. {
            let t = time % stars.w;
            let x = fract((a + floor(time / stars.w) * 2.4) / 6.2831853) * 6.2831853;
            if t < 1. && abs(elevation - 0.85 + x * 0.8) < 0.004 && t >= x && t - x < 0.25 {
                c += night * (1. - t);
            }
        }
    }
    if scene.atmosphere.z > 0. {
        let size = vec2f(textureDimensions(panorama));
        let uv = vec2f(fract(a / 6.2831853), clamp(h - asin(elevation) / 3.14159265, 0., 1.));
        let texel = textureLoad(panorama, vec2i(min(uv * size, size - 1.)), 0);
        c = mix(c, texel.rgb, texel.a);
    } else if backdrop > 0u && backdrop < 4u {
        let ridge = 0.11 * sin(a * 5.) + 0.055 * sin(a * 13.) + 0.02 * cos(a * 41.);
        var edge = ridge + 0.15;
        var color = vec3f(0.24,0.32,0.45);
        if backdrop == 2u {
            edge = ridge * 0.5 + 0.11 + 0.03 * cos(a * 430.);
            color = vec3f(0.075,0.22,0.17);
        } else if backdrop == 3u {
            edge = max(ridge,0.) * 0.7;
            color = vec3f(0.14,0.31,0.42);
        }
        if elevation < edge * h * 2. { c = color * (1. - night * 0.82); }
    }
    return c;
}

fn exposed(p: vec3f) -> bool {
    for (var i = 0u; i < 2u; i++) {
        let q = scene.cover[i] * vec4f(p - vec3f(0.,40.,0.), 1.);
        if q.w <= 0. || any(abs(q.xy) >= vec2f(q.w)) { continue; }
        let uv = q.xy / q.w * vec2f(0.5, -0.5) + 0.5;
        var packed: vec3f;
        if i == 0u {
            packed = textureLoad(cover_near, vec2i(uv * vec2f(textureDimensions(cover_near))), 0).rgb;
        } else {
            packed = textureLoad(cover_far, vec2i(uv * vec2f(textureDimensions(cover_far))), 0).rgb;
        }
        return q.z / q.w <= dot(packed, vec3f(65536.,256.,1.) / 65793.);
    }
    return true;
}

fn ground(pixel: vec2i, p: vec3f, size: vec2f) -> f32 {
    if any(pixel + 1 >= vec2i(size)) { return 0.; }
    let right = textureLoad(depths,pixel+vec2i(1,0),0);
    let bottom = textureLoad(depths,pixel+vec2i(0,1),0);
    if (u32(round(right.a*255.)) & u32(round(bottom.a*255.)) & 2u) == 0u { return 0.; }
    let dx = unproject(vec2f(pixel) + vec2f(1.5,0.5), size, depth(right)) - p;
    let dy = unproject(vec2f(pixel) + vec2f(0.5,1.5), size, depth(bottom)) - p;
    let n = cross(dx, dy);
    return abs(n.y) / max(length(n), 0.000001);
}

fn wave(p: vec3f, time: f32, detail: f32) -> f32 {
    return sin((p.x * 0.007 + time) * detail) * cos(p.z * 0.008 - time * 1.2);
}

fn reflection(pixel: vec2i, size: vec2f, ripple: f32) -> vec3f {
    let offset = ripple * size.x * 0.025;
    let at = vec2f(f32(pixel.x), size.y - f32(pixel.y)) + offset;
    return textureLoad(image,vec2i(clamp(at,vec2f(0.),size-1.)),0).rgb;
}

@fragment fn environment(@builtin(position) pos: vec4f) -> @location(0) vec4f {
    let size = vec2f(textureDimensions(image));
    let pixel = vec2i(pos.xy);
    let mask = textureLoad(depths, pixel, 0);
    let z = depth(mask);
    var c = textureLoad(image, pixel, 0).rgb;
    let p = unproject(pos.xy, size, z);
    if z >= 0.999999 {
        let dir = normalize(p - scene.eye_exposure.xyz);
        if scene.horizon_sky.w > 0. {
            let sky = scene.horizon_sky.rgb;
            let sun = max(dot(dir, scene.direction_count.xyz),0.);
            c = mix(sky, sky * vec3f(0.35,0.6,0.92),max(-dir.y,0.))
              + scene.sunlight_radius.rgb * (pow(sun,2000.) + pow(sun,32.) * 0.24);
        }
        if scene.sky.w > 0. || scene.stars.x > 0. { c = scenery(dir, c); }
    } else {
        c *= scene.tint_shadows.rgb;
        for (var i = 0u; i < u32(scene.direction_count.w); i++) {
            let light = scene.fires[i];
            let dist = distance(p,light.xyz);
            if dist < scene.sunlight_radius.w {
                var strength = 1. - dist / scene.sunlight_radius.w;
                strength *= strength;
                if i < u32(scene.tint_shadows.w) { strength *= shadow(p, light.xyz, size); }
                c += (c + 0.09) * vec3f(1.,0.71,0.37) * light.w * strength;
            }
        }
        let flags = u32(round(mask.a * 255.));
        if (flags & 1u) != 0u && scene.water.w > 0. {
            let ripple = wave(p, scene.water.x, scene.water.y) * scene.water.z;
            c = mix(c + ripple * 0.085,reflection(pixel,size,ripple),scene.ripple.x);
            c += max(ripple - 0.4,0.) * scene.ripple.y;
        } else if (flags & 2u) != 0u && any(scene.weather.xyz > vec3f(0.)) {
            let surface = ground(pixel, p, size);
            if surface > 0.35 && exposed(p) {
                c *= 1. - scene.weather.x * 0.14;
                let shine = clamp(scene.weather.y + wave(p, 0., 0.25) * 0.28, 0., 1.) * surface;
                c = mix(c, reflection(pixel,size,wave(p,scene.weather.w,1.)),shine * scene.atmosphere.x * 0.55);
                let snow = vec3f(0.68,0.72,0.83) * (max(c.x,max(c.y,c.z)) * 0.7 + 0.5);
                c = mix(c, snow, min(1.,scene.weather.z) * surface);
            }
        }
        c = mix(c, vec3f(0.67), min(0.85,scene.ripple.z * distance(p,scene.eye_exposure.xyz) / 52000.));
    }
    return vec4f((c + scene.ripple.w) * scene.eye_exposure.w, 1.);
}

struct Particle {
    @builtin(position) pos: vec4f,
    @location(0) color: vec4f,
    @location(1) uv: vec2f,
}
@vertex fn particle(@location(0) pos: vec4f, @location(1) color: vec4f,
                    @location(2) uv: vec2f) -> Particle {
    let p = pos.xy / vec2f(textureDimensions(depths)) * vec2f(2.,-2.) + vec2f(-1.,1.);
    return Particle(vec4f(p, pos.z * 0.5 + 0.5, 1.), color,uv);
}
@fragment fn paint(in: Particle) -> @location(0) vec4f {
    let z = depth(textureLoad(depths, vec2i(in.pos.xy), 0));
    if in.pos.z * 2. - 1. > z + 0.0004 { discard; }
    return vec4f(in.color.rgb * scene.eye_exposure.w, in.color.a * max(0.,1. - dot(in.uv,in.uv)));
}

fn linear_rgb(p: vec2i) -> vec3f {
    return pow(textureLoad(image, p, 0).rgb, vec3f(2.2));
}

fn average(p: vec2i, end: vec2i, r: i32) -> vec3f {
    let lo = max(p - r, vec2i(0));
    let hi = min(p + r, end);
    return (linear_rgb(vec2i(lo.x, p.y)) + linear_rgb(vec2i(hi.x, p.y))
          + linear_rgb(vec2i(p.x, lo.y)) + linear_rgb(vec2i(p.x, hi.y))) * 0.25;
}

fn occluder(p: vec2i, z: f32) -> f32 {
    let dz = z - depth(textureLoad(depths, p, 0));
    return select(0., 1., dz >= 0.0003 && dz < 0.025);
}

// Match Layer::post on the lit, display-encoded scene. The HUD follows this pass.
@fragment fn grade(@builtin(position) pos: vec4f) -> @location(0) vec4f {
    let s = scene.grade;
    let p = vec2i(pos.xy);
    let end = vec2i(textureDimensions(image)) - 1;
    let z = depth(textureLoad(depths, p, 0));
    var c = linear_rgb(p);
    if s.sharpen > 0. {
        c += (c - average(p, end, 1)) * s.sharpen;
    }
    if s.bloom > 0. {
        let light = average(p, end, 3);
        c += light * max(max(max(light.x, light.y), light.z) - s.threshold, 0.) * s.bloom;
    }
    if s.occlusion > 0. {
        let lo = max(p - s.radius, vec2i(0));
        let hi = min(p + s.radius, end);
        let count = occluder(vec2i(lo.x, p.y), z) + occluder(vec2i(hi.x, p.y), z)
                  + occluder(vec2i(p.x, lo.y), z) + occluder(vec2i(p.x, hi.y), z);
        c *= 1. - s.occlusion * count * 0.18;
    }
    let far = pow(clamp(z, 0., 1.), 48.);
    c = mix(c, s.fog_haze.rgb * 12., far * s.fog_haze.a) + s.fog_haze.rgb * far;
    c = max(c, vec3f(0.)) * s.exposure_gamma.rgb;
    if s.filmic != 0u {
        c = min(c * (c * 2.51 + 0.03) / (c * (c * 2.43 + 0.59) + 0.14), vec3f(1.));
    }
    c = pow(c, vec3f(s.exposure_gamma.w));
    let luma = dot(c, vec3f(0.2126, 0.7152, 0.0722));
    c = mix(vec3f(luma), c, s.saturation);
    c = max((c - 0.5) * s.contrast + 0.5, vec3f(0.));
    if s.vignette > 0. {
        let offset = pos.xy / vec2f(textureDimensions(image)) * 2. - 1.;
        c *= 1. - smoothstep(0.15, 0.7, length(offset) * 0.5) * s.vignette;
    }
    return vec4f(c, 1.);
}
