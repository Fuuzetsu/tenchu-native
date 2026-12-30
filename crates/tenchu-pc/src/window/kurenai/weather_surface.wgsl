// Stage strips and clipped fans both carry an eye-relative point in cm.
// The shared weather receiver (including its noise scale) expects mm.
fn weather_eye() -> vec3f { return view.eye.xyz * 10.; }
fn weather_day() -> f32 { return lighting.source.y; }
fn blizzard_enabled() -> bool { return lighting.rain.y > 0. && lighting.rain.z == 0.; }
fn cached_rain_haze(position: vec3f) -> f32 { return -1.; }

fn weather_material(in: Surface, detail: bool) -> vec4f {
    let point = in.point * 10.;
    let world = point + weather_eye();
    let dx = dpdx(point);
    let dy = dpdy(point);
    let n = cross(dy, dx);
    var surface = n * inverseSqrt(max(dot(n,n), 1e-7));
    if dot(surface, point) > 0. { surface = -surface; }
    var normal = surface;
    let outdoors = sky_exposure(world);
    var adjusted = in;
    // Several SMP materials use grayscale textures and keep the leaf
    // or timber hue entirely in RGB. Lift the baked shade, retain hue,
    // and cap the gain in the deepest shadows.
    let peak = max(max(in.color.r, in.color.g), in.color.b);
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
    let baked = select(adjusted.color.rgb, vec3f(1.), view.rate.w != 0.) * view.rate.y;
    // GS texture modulation uses display RGB. Convert the additional
    // linear light before applying it to both the stage and snow.
    let light = lit_surface(world, normal, surface, false, outdoors);
    let display = pow(max(light, vec3f(0.)), vec3f(1. / 2.2));
    let color = weather_surface(base.rgb * display, normal, surface, world, max(length(dx),length(dy)),
        false, baked * display, true, true, lighting.rain.z > 0., false);
    return vec4f(color, base.a);
}

@fragment fn weather_plain(in: Surface) -> @location(0) vec4f {
    return weather_material(in, false);
}

@fragment fn weather_detail(in: Surface) -> @location(0) vec4f {
    return weather_material(in, true);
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
