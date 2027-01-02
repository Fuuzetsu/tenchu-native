// Stage strips and clipped fans both carry an eye-relative point in cm.
// The shared weather receiver (including its noise scale) expects mm.
fn weather_eye() -> vec3f { return view.eye.xyz * 10.; }
fn weather_day() -> f32 { return lighting.source.y; }
fn blizzard_enabled() -> bool { return lighting.rain.y > 0. && lighting.rain.z == 0.; }
fn cached_rain_haze(position: vec3f) -> f32 { return -1.; }

fn weather_material(in: Surface, detail: bool, dry: bool) -> vec4f {
    let point = in.point * 10.;
    let world = point + weather_eye();
    let dx = dpdx(point);
    let dy = dpdy(point);
    let n = cross(dy, dx);
    var surface = n * inverseSqrt(max(dot(n,n), 1e-7));
    if dot(surface, point) > 0. { surface = -surface; }
    var normal = surface;
    // A blade-only shelter map must leave baked stage colors alone.
    var outdoors = 1.;
    if view.sky_cycle > 0. { outdoors = sky_exposure(world); }
    var adjusted = in;
    // Several SMP materials use grayscale textures and keep the leaf
    // or timber hue entirely in RGB. Lift the baked shade, retain hue,
    // and cap the gain in the deepest shadows.
    let shade = gs_color(in.color, in.clip.w);
    let peak = max(max(shade.r, shade.g), shade.b);
    let unlit = in.color.rgb / clamp(peak, .25, 1.);
    adjusted.color = vec4f(mix(in.color.rgb, unlit, view.eye.w * outdoors), in.color.a);
    var base: vec4f;
    if detail {
        let material = detailed(adjusted);
        base = material.color;
        normal = normalize(surface - material.slope);
    } else {
        base = sample_color(Output(in.clip, in.uv, adjusted.color, in.cutoff, 1.));
        if base.a < in.cutoff { discard; }
    }
    let baked = select(gs_color(adjusted.color, in.clip.w).rgb, vec3f(1.), view.rate.w != 0.) * view.rate.y;
    // GS texture modulation uses display RGB. Convert the additional
    // linear light before applying it to both the stage and snow.
    let light = lit_surface(world, normal, surface, dry, outdoors);
    let display = pow(max(light, vec3f(0.)), vec3f(1. / 2.2));
    if dry { return vec4f(base.rgb * display, base.a); }
    let color = weather_surface(base.rgb * display, normal, surface, world, max(length(dx),length(dy)),
        false, baked * display, true, true, lighting.rain.z > 0., false);
    return vec4f(color, base.a);
}

@fragment fn weather_plain(in: Surface) -> @location(0) vec4f {
    return weather_material(in, false, false);
}

@fragment fn weather_detail(in: Surface) -> @location(0) vec4f {
    return weather_material(in, true, false);
}

// Separate entry points let the driver drop precipitation and reflection
// code, including its register cost, when the entire stage is dry.
@fragment fn dry_plain(in: Surface) -> @location(0) vec4f {
    return weather_material(in, false, true);
}

@fragment fn dry_detail(in: Surface) -> @location(0) vec4f {
    return weather_material(in, true, true);
}

struct Coat {
    from_world: mat4x4f,
    flow: vec4f,
    tint: vec4f,
    options: vec4f,
}
@group(2) @binding(1) var<uniform> coat: Coat;

// Apply gravity in the weapon's own coordinates, tangent to each
// facet. Follow the RFD coating projection and millimetre scale.
fn stained(world: vec3f) -> f32 {
    if coat.options.x == 0. { return 0.; }
    let p = (coat.from_world * vec4f(world * .1, 1.)).xyz * 10.;
    let cross_normal = cross(dpdx(p), dpdy(p));
    let n = cross_normal * inverseSqrt(max(dot(cross_normal, cross_normal), 1e-20));
    let flow = coat.flow.xyz;
    let local = p - (flow - n * dot(flow, n)) * coat.flow.w;
    let uv = vec2f(local.x * .008 + local.z * .003, local.y * .006 + local.z * .007);
    return weapon_blood(uv, coat.options.x * .78, coat.flow.w);
}

// Keep the GS packet's original texture, moving highlight, alpha test
// and silhouette. Derivatives recover the two sides of each blade
// after the mounted pose, legacy clipping and GS projection.
@fragment fn blade(in: Surface) -> @location(0) vec4f {
    let point = in.point * 10.;
    let world = point + weather_eye();
    let n = cross(dpdy(point), dpdx(point));
    let face = n * inverseSqrt(max(dot(n,n), 1e-7));
    let eye = normalize(-point);
    let normal = select(-face, face, dot(face, eye) > 0.);
    let out = Output(in.clip, in.uv, in.color, in.cutoff, 1.);
    let texel = scene_texel(out);
    let base = modulate(out, texel, 1.);
    let coverage = stained(world);
    if base.a < in.cutoff { discard; }
    let dye = select(weapon_color(coat.flow.w), coat.tint.rgb, coat.tint.a != 0.);
    let pigment = dye * (.65 + .35 * dot(texel.rgb, vec3f(.2126, .7152, .0722)));
    let lit = select(tint(out).rgb, vec3f(1.), view.rate.w != 0.) * view.rate.y;
    let shaded = mix(base.rgb, pigment * lit, coverage);
    if coat.options.y != 0. || view.weapon_reflections == 0. {
        return vec4f(shaded, base.a);
    }

    let ray = reflect(-eye, normal);
    let sky = sky_gradient(ray, weather_day(), pow(view.fog.rgb, vec3f(2.2)));
    var radiance = sky_weather(sky, ray, weather_day(), lighting.rain.y, lighting.source.z, blizzard_enabled());
    // With neither a manual sun nor the cycle, use the disc's model
    // light. Its position and point attenuation match surface relief.
    if view.static_key > 0. {
        let delta = view.key_light.xyz - in.point;
        let distance = max(length(delta), .001);
        let reach = select(1., min(1., view.key_light.w / distance), view.key_light.w >= 0.);
        let shine = pow(max(0., dot(ray, delta / distance)), 48.);
        radiance += vec3f(shine * view.static_key * reach * reach);
    }
    let rgb = exposed_metal(world, shaded, normal, normal, eye, radiance,
        view.weapon_reflections * (1. - .85 * coverage), false, sky_exposure(world));
    return vec4f(rgb, base.a);
}

// Undo the GS XYW mapping with the current camera, including any
// widescreen margin, shifted principal point and camera roll. In this
// direction the projected W per cm is 1. The PS2 lens adds a constant
// near-plane term to Z, so solve z_ndc = slope + intercept / w.
fn weather_mist(uv: vec2f, z: f32) -> vec4f {
    let xy = vec2f(2048.) + (uv - .5) * vec2f(512. / view.display.x, 224.);
    let ray = view.from_gs * vec3f(xy, 1.);
    var haze: f32;
    if z > 0. {
        let slope = (view.projection * vec4f(ray, 0.)).z;
        let intercept = (view.projection * vec4f(view.eye.xyz, 1.)).z;
        let delta = ray * (10. * intercept / max(z - slope, 1e-8));
        haze = rain_opacity(weather_eye() + delta, true);
    } else {
        haze = sky_opacity(normalize(ray), lighting.rain.y, blizzard_enabled());
    }
    let color = pow(weather_haze_color(), vec3f(1. / 2.2)) * view.rate.y;
    return vec4f(color, haze);
}

@fragment fn mist(in: Output) -> @location(0) vec4f {
    return weather_mist(in.uv, textureLoad(image, vec2i(in.clip.xy), 0).r);
}
