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
    fires: array<vec4f, 32>,
}
@group(0) @binding(0) var<uniform> scene: Scene;
@group(0) @binding(1) var image: texture_2d<f32>;
@group(0) @binding(2) var depths: texture_2d<f32>;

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

@fragment fn environment(@builtin(position) pos: vec4f) -> @location(0) vec4f {
    let size = vec2f(textureDimensions(image));
    let pixel = vec2i(pos.xy);
    let mask = textureLoad(depths, pixel, 0);
    let z = depth(mask);
    var c = textureLoad(image, pixel, 0).rgb;
    let p = unproject(pos.xy, size, z);
    if z >= 0.999999 {
        if scene.horizon_sky.w > 0. {
            let dir = normalize(p - scene.eye_exposure.xyz);
            let sky = scene.horizon_sky.rgb;
            let sun = max(dot(dir, scene.direction_count.xyz),0.);
            c = mix(sky, sky * vec3f(0.35,0.6,0.92),max(-dir.y,0.))
              + scene.sunlight_radius.rgb * (pow(sun,2000.) + pow(sun,32.) * 0.24);
        }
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
        if mask.a > 0. && scene.water.w > 0. {
            let flow = scene.water.x;
            let wave = sin((p.x * 0.007 + flow) * scene.water.y) * cos(p.z * 0.008 - flow * 1.2) * scene.water.z;
            let offset = wave * size.x * 0.025;
            let at = vec2i(clamp(vec2f(f32(pixel.x), size.y - f32(pixel.y)) + offset,vec2f(0.),size-1.));
            c = mix(c + wave * 0.085,textureLoad(image,at,0).rgb,scene.ripple.x);
            c += max(wave - 0.4,0.) * scene.ripple.y;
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
