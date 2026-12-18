const WATER_ENABLED = true;
const WATER = 4u;
const WATERFALL = 8u;

fn water_view() -> WaterView {
    let eye = vec4f(draw.world_from_clip[3].xyz, draw.waves.x);
    return WaterView(eye, draw.water, draw.fog_color, draw.waves.z, draw.waves.y);
}

fn water_sky(input: vec3f) -> vec3f {
    return input;
}

fn project(p: vec4f, world: vec3f) -> vec4f { return p; }

fn shade_surface(f: Fragment, rgb: vec3f) -> vec3f {
    let dx = dpdx(f.world);
    let dy = dpdy(f.world);
    let n = cross(dy, dx);
    var surface = n * inverseSqrt(max(dot(n, n), 0.0000001));
    if (f.flags & WATER) != 0u && dot(surface, water_view().eye.xyz - f.world) < 0.0 {
        surface = -surface;
    }
    let normal = water_normal(f, surface, dx, dy);
    // RFD combines textures and baked vertex colors in display space.
    let light = illumination(f.world, normal, surface, false);
    let display = pow(max(light, vec3f(0.0)), vec3f(1.0 / 2.2));
    return water_color(f, rgb * display, normal, surface, display, false);
}
