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
    var base: vec4f;
    if detail {
        let material = detailed(in);
        base = material.color;
        normal = normalize(surface - material.slope);
    } else {
        base = sample_color(Output(in.clip, in.uv, in.color, in.cutoff, 1.));
        if base.a < in.cutoff { discard; }
    }
    let baked = select(in.color.rgb, vec3f(1.), view.rate.w != 0.) * view.rate.y;
    let color = weather_surface(base.rgb, normal, surface, world, max(length(dx),length(dy)),
        false, baked, true, true, lighting.rain.z > 0., false);
    return vec4f(color, base.a);
}

@fragment fn weather_plain(in: Surface) -> @location(0) vec4f {
    return weather_material(in, false);
}

@fragment fn weather_detail(in: Surface) -> @location(0) vec4f {
    return weather_material(in, true);
}
