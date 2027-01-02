const TEXTURED: u32 = 1u;
const SCREEN: u32 = 2u;
const TRANSLUCENT: u32 = 4u;
const SCREEN_WIDE: u32 = 8u;
const DOUBLE_SIDED: u32 = 16u;
const FOG: u32 = 32u;
const BAKED_FOG: u32 = 268435456u;
const BLEND_ALL: u32 = 536870912u;
const AMBIENT_SHADING: u32 = 1073741824u;
const TEXTURE_ALPHA: u32 = 2147483648u;
const DEBUG: u32 = 64u;
const XRAY: u32 = 128u;
const UI: u32 = 256u;
const EMITTER: u32 = 512u;
const SCENERY: u32 = 1024u;
const ALPHA: u32 = 2048u;
const STAIN: u32 = 4096u;
const SKY: u32 = 8192u;
const SOFT: u32 = 16384u;
const WATER: u32 = 65536u;
const WATERFALL: u32 = 131072u;
const FOOTPRINT: u32 = 1048576u;
const WET_CONTACT: u32 = 2097152u;
const UNLIT: u32 = 8388608u;
const BLOOD_HD: u32 = 16777216u;
const SNOW: u32 = 33554432u;
const WEAPON_METAL: u32 = 67108864u;
const WEAPON_COAT: u32 = 134217728u;

fn original_hd_blood(flags: u32) -> bool {
    return (flags & (STAIN | SOFT | FOLIAGE | BLOOD_HD)) == (STAIN | BLOOD_HD);
}

const WALL_SLOTS: u32 = 40u;
struct Camera { matrix: mat4x4<f32>, viewport: vec4<f32>, fog: vec4<f32>, options: vec4<f32>, fog_color: vec4<f32>, detail: vec4<f32>, eye: vec4<f32>, water: vec4<f32>, motion: vec4<f32>, rays: mat4x4<f32>, sky_options: vec4<f32>, backdrop: vec4<f32>, star_animation: vec4<f32>, blood: vec4<f32>, depth_delta: vec4<f32>, walls: array<vec4<f32>, WALL_SLOTS> }

fn distance_fog(depth: f32) -> f32 {
    if camera.fog.w > 0.0 {
        return clamp((depth - camera.fog.z) * camera.fog.w, 0.0, 1.0);
    }
    return clamp(camera.fog.x / max(depth, 1.0) + camera.fog.y, 0.0, 1.0);
}

fn baked_fog(flags: u32) -> bool {
    return (flags & (FOG | BAKED_FOG | FOLIAGE)) == (FOG | BAKED_FOG);
}

fn fog_color(color: vec3<f32>, depth: f32, baked: bool, hdr: bool) -> vec3<f32> {
    let fog = distance_fog(depth);
    let haze = select(0.0, 1.0 - exp(-max(depth, 0.0) * camera.fog_color.w / 50000.0), hdr);
    if baked && camera.fog.w > 0.0 {
        return mix(color + camera.fog_color.rgb * fog, camera.fog_color.rgb, haze);
    }
    return mix(color, camera.fog_color.rgb, 1.0 - (1.0 - fog) * (1.0 - haze));
}
@group(0) @binding(0) var<uniform> camera: Camera;
@group(0) @binding(1) var vram: texture_2d<u32>;

struct Vertex {
    @location(0) position: vec3<f32>,
    @location(1) color: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) page: u32,
    @location(4) palette: u32,
    @location(5) flags: u32,
    @location(6) material: u32,
    @location(7) normal: vec3<f32>,
    @location(8) opacity: f32,
}
struct Fragment {
    @builtin(position) @invariant position: vec4<f32>,
    @location(0) color: vec3<f32>,
    @location(1) @interpolate(perspective, centroid) uv: vec2<f32>,
    @location(2) @interpolate(flat) page: u32,
    @location(3) @interpolate(flat) palette: u32,
    @location(4) @interpolate(flat) flags: u32,
    @location(5) depth: f32,
    @location(6) world: vec3<f32>,
    @location(7) @interpolate(flat) material: u32,
    @location(8) normal: vec3<f32>,
    @location(9) opacity: f32,
    @location(10) @interpolate(flat) identity: u32,
    @location(11) @interpolate(flat) source: u32,
}

// A near construction wall sorts 55 slots behind models on PS1. Compress the
// last slot in front and the next 55 behind it into one slot. Only clip Z
// changes. World coordinates and camera distance still drive lights and fog.
fn wall_depth(position: vec3<f32>, clip: vec4<f32>, wall: vec4<f32>) -> f32 {
    let eye = vec4(camera.eye.xyz, 1.0);
    let distance = dot(wall, eye);
    let side = dot(wall, vec4(position, 1.0));
    if distance <= 0.0 || side >= distance || clip.w <= 0.0 { return clip.z; }
    // The ray meets the plane at W * distance / (distance - side).
    let behind = -clip.w * side / (distance - side);
    let shift = clamp((behind + 16.0) * (55.0 / 56.0), 0.0, 55.0 * 16.0);
    // For projected depth A + B/W, B is the clip Z of the eye.
    return clip.z + (camera.matrix * eye).z * shift / max(clip.w - shift, 1.0);
}

fn project_vertex(v: Vertex) -> Fragment {
    var out: Fragment;
    let position = foliage_position(v.position, v.flags, camera.eye.w, camera.motion.x);
    if (v.flags & SCREEN) != 0u {
        let half_width = select(120.0 * camera.viewport.x, 160.0, (v.flags & SCREEN_WIDE) != 0u);
        out.position = vec4(v.position.x / half_width, -v.position.y / 120.0, v.position.z, 1.0);
        out.depth = 0.0;
    } else {
        out.position = camera.matrix * vec4(position, 1.0);
        // At the checkpoint gate, world positions exceed 150,000. Independent
        // Z and W dot products can round past the gap between a decal and its floor.
        // Project the small difference first so both depths share the same W.
        if camera.matrix[0].w != 0.0 || camera.matrix[1].w != 0.0 || camera.matrix[2].w != 0.0 {
            out.position.z = out.position.w + dot(camera.depth_delta, vec4(position, 1.0));
        }
        out.depth = out.position.w;
        let slot = v.page >> 16u;
        if slot > 0u && slot <= WALL_SLOTS {
            out.position.z = wall_depth(position, out.position, camera.walls[slot - 1u]);
        }
        if (v.flags & XRAY) != 0u { out.position.z = 0.0; }
        if (v.flags & SKY) != 0u { out.position.z = out.position.w * 0.99999994; }
    }
    out.world = position;
    out.color = v.color;
    out.uv = v.uv;
    out.page = v.page & 65535u;
    out.palette = v.palette;
    out.flags = v.flags;
    out.material = v.material;
    out.normal = v.normal;
    out.opacity = v.opacity;
    return out;
}

@vertex fn vertex(v: Vertex) -> Fragment {
    return project_vertex(v);
}

struct SurfaceMaterial {
    color: vec3<f32>,
    emission: vec4<f32>,
    normal: vec3<f32>,
    surface_normal: vec3<f32>,
    footprint: f32,
    cavity: f32,
    uv: vec2<f32>,
    coverage: f32,
    screen: bool,
    hdr: bool,
    linear_lighting: bool,
}

fn prepare_material(input: Fragment, front_facing: bool, translucent_pass: bool, depth_only: bool) -> SurfaceMaterial {
    var empty: SurfaceMaterial;
    var v = input;
    let weapon_coat = (v.flags & (WEAPON_COAT | STAIN | FOLIAGE)) == (WEAPON_COAT | STAIN);
    let original_stain = (v.flags & (STAIN | SOFT)) == STAIN && !weapon_coat;
    let blood_hd = original_hd_blood(v.flags);
    var coverage = 1.0;
    if !original_stain && (v.flags & (SCREEN | DEBUG | UNLIT)) == 0u {
        v.uv = material_coordinate(v.material, v.world, v.uv);
    }
    let world_dx = dpdx(v.world);
    let world_dy = dpdy(v.world);
    let surface_normal = normalize(cross(world_dy, world_dx));
    var normal = surface_normal;
    if dot(v.normal, v.normal) > 0.0001 {
        normal = normalize(v.normal);
        if dot(normal, surface_normal) < 0.0 { normal = -normal; }
    }
    let du = dpdx(v.uv);
    let dv = dpdy(v.uv);
    if (v.flags & (SKY | SCREEN)) == (SKY | SCREEN) { return empty; }
    if !front_facing && (v.flags & (SCREEN | DOUBLE_SIDED)) == 0u { discard; }
    if depth_only {
        if (v.flags & (TEXTURED | TRANSLUCENT)) == 0u { return empty; }
        if (v.flags & (SCENERY | TEXTURED | STAIN | EMITTER | SCREEN | DEBUG | UI)) == (SCENERY | TEXTURED)
            && material_replaced(v.material) && (material_info(v.material).w & 128u) != 0u {
            return empty;
        }
    }
    let detail = surface_detail(v, normal, world_dx, world_dy, du, dv);
    normal = water_normal(v, detail.normal, world_dx, world_dy);
    let coordinate = detail.coordinate;
    let screen = (v.flags & (SCREEN | DEBUG)) != 0u;
    let hdr = HDR_ENABLED && camera.viewport.z != 0.0 && (v.flags & (UI | DEBUG)) == 0u;
    let linear_lighting = hdr || (LIGHTING_ENABLED && !screen && lighting.options.w != 0.0);
    var color = v.color;
    if weapon_coat { color = vec3(1.0); }
    if (v.flags & (STAIN | SOFT)) == (STAIN | SOFT) { color = vec3(v.color.z); }
    var emission = vec4(0.0);
    if !screen && camera.options.z == 0.0 { color = vec3(1.0); }
    if (v.flags & (SCENERY | TEXTURED)) == (SCENERY | TEXTURED) {
        color = mix(color, vec3(1.0), camera.detail.z);
    }
    var semi = (v.flags & TRANSLUCENT) != 0u;
    let blend_all = (v.flags & (BLEND_ALL | FOLIAGE)) == BLEND_ALL;
    if (v.flags & TEXTURED) != 0u {
        let nearest = vec2<i32>(floor(coordinate + vec2(0.001)));
        var pixel = 0u;
        let replaced = !original_stain && (v.flags & DEBUG) == 0u && select(material_replaced(v.material), material_authored(v.material), (v.flags & UI) != 0u);
        let filtered_material = !original_stain && FILTER_MATERIALS && (!screen || replaced) && (MATERIAL_FILTERING >= 2.0 || ((replaced || MATERIAL_MAGNIFICATION != 0.0) && MATERIAL_FILTERING != 0.0));
        var base = vec3(0.0);
        if blood_hd && material_replaced(v.material) {
            // Retail UVs address texel boundaries; material sampling addresses centers.
            let centered = coordinate - vec2(0.5);
            let decoded = material_texel(v.material, centered);
            semi = semi && decoded.a < 0.75;
            let sample = blood_material(v.material, centered, du, dv, semi, (v.flags & TRANSLUCENT) != 0u);
            coverage = sample.a;
            if coverage < select(0.5, 0.001, (v.flags & ALPHA) != 0u) { discard; }
            base = sample.rgb / max(coverage, 0.001);
        } else if replaced {
            if filtered_material && (v.flags & EMITTER) == 0u && (material_info(v.material).w & 128u) != 0u {
                semi = semi && blend_all;
            } else {
                let decoded = material_texel(v.material, coordinate);
                if decoded.a == 0.0 { discard; }
                semi = semi && (blend_all || decoded.a < 0.75);
                base = decoded.rgb;
            }
        } else {
            pixel = texel(nearest, v.page, v.palette);
            if pixel == 0u { discard; }
            base = rgb(pixel);
            semi = semi && (blend_all || (pixel & 32768u) != 0u);
        }
        if semi != translucent_pass { discard; }
        if !depth_only && (screen || camera.options.y != 0.0) {
            if blood_hd {
                color *= base;
            } else if filtered_material {
                color *= material_color(v.material, coordinate, du, dv, camera.viewport.y, MATERIAL_FILTERING, MATERIAL_MAGNIFICATION, semi, (v.flags & TRANSLUCENT) != 0u && !blend_all, base);
            } else if !original_stain && FILTER_MATERIALS && !screen && MATERIAL_FILTERING != 0.0 {
                color *= filtered(coordinate, v.page, v.palette, pixel);
            } else {
                color *= base;
            }
        }
        if !depth_only && LIGHTING_ENABLED && !screen && (v.flags & EMITTER) != 0u && lighting.options.w != 0.0 && lighting.lamps.x != 0.0 {
            emission = material_emission(v.material, base);
            if linear_lighting { emission = vec4(emission.rgb * pow(max(base, vec3(0.0)), vec3(1.2)), emission.a); }
        }
    }
    if semi != translucent_pass { discard; }
    if depth_only { return empty; }
    if weapon_coat {
        color = weapon_color(v.color.z)
            * (0.65 + 0.35 * dot(color, vec3(0.2126, 0.7152, 0.0722)));
    } else if !original_stain && (v.flags & (STAIN | SCENERY)) == STAIN {
        color = vec3(0.34, 0.012, 0.018) * (0.4 + 0.6 * dot(color, vec3(0.2126, 0.7152, 0.0722)));
    }
    if !original_stain && (v.flags & (SCENERY | STAIN)) == (SCENERY | STAIN) && camera.blood.w > 0.0 {
        color = camera.blood.rgb;
    }
    if linear_lighting { color = pow(max(color, vec3(0.0)), vec3(2.2)); }
    return SurfaceMaterial(color, emission, normal, surface_normal, max(length(world_dx), length(world_dy)), detail.cavity, v.uv, coverage, screen, hdr, linear_lighting);
}

fn shade(input: Fragment, front_facing: bool, translucent_pass: bool, depth_only: bool, precomputed_weather: bool, rain_enabled: bool, use_bounds: bool) -> vec4<f32> {
    let material = prepare_material(input, front_facing, translucent_pass, depth_only);
    if (input.flags & (SKY | SCREEN)) == (SKY | SCREEN) { return sky_color(input.normal); }
    if depth_only { return vec4(0.0); }
    var v = input;
    v.uv = material.uv;
    let weapon_coat = (v.flags & (WEAPON_COAT | STAIN | FOLIAGE)) == (WEAPON_COAT | STAIN);
    let original_stain = (v.flags & (STAIN | SOFT)) == STAIN && !weapon_coat;
    let blood_hd = original_hd_blood(v.flags);
    var color = material.color;
    let normal = material.normal;
    let surface_normal = material.surface_normal;
    let linear_lighting = material.linear_lighting;
    let screen = material.screen;
    let matched_blood = !original_stain && (v.flags & (SCENERY | STAIN)) == (SCENERY | STAIN) && camera.blood.w > 0.0;
    let unlit = (v.flags & UNLIT) != 0u || (v.flags & (ALPHA | EMITTER | TEXTURED)) == (ALPHA | EMITTER) || (matched_blood && camera.blood.w == 1.0);
    var light = vec3(1.0);
    if !screen {
        if !unlit {
            light = illumination(v.world, normal, surface_normal, WEATHER_ENABLED && (v.flags & ALPHA) == 0u) + storm_light(v.world, normal, surface_normal, precomputed_weather);
            if LIGHTING_ENABLED && lighting.options.w != 0.0 && (v.flags & (AMBIENT_SHADING | FOLIAGE)) == AMBIENT_SHADING {
                // Authored surfaces can use sky/ground ambient instead of baked shading.
                let ambient = lighting.options.x * mix(vec3(1.0), vec3(0.6, 0.75, 1.0), lighting.lamps.z);
                let sky = clamp(0.5 - 0.5 * normal.y, 0.0, 1.0);
                light -= ambient * (1.0 - mix(0.25, 1.0, sky));
            }
        }
        color = mix(color * material.cavity * light, material.emission.rgb, material.emission.a);
        color = water_color(v, color, normal, surface_normal, light, linear_lighting);
        color = weapon_finish(v, color, normal, surface_normal, linear_lighting);
    }
    let surface_decal = (v.flags & (STAIN | FOOTPRINT | WET_CONTACT)) != 0u;
    if WEATHER_ENABLED && (v.flags & (SCENERY | TRANSLUCENT | WATER)) == SCENERY
        && ((v.flags & ALPHA) == 0u || surface_decal) {
        color = weather_surface(color, normal, surface_normal, v.world, material.footprint, linear_lighting, light, !screen && !unlit, precomputed_weather, rain_enabled, use_bounds);
    }
    if !original_stain && !matched_blood && (v.flags & (SCENERY | STAIN)) == (SCENERY | STAIN) {
        var absorption = vec3(0.52, 0.025, 0.045);
        if linear_lighting { absorption = pow(absorption, vec3(2.2)); }
        color *= absorption;
    }
    if (v.flags & FOOTPRINT) != 0u {
        color *= vec3(0.55, 0.62, 0.73);
    }
    if (v.flags & WET_CONTACT) != 0u { color = color * 0.62 + surface_reflection(v.world, normal, surface_normal, 0.15) * 0.45; }
    if (v.flags & (FOG | SCREEN)) == FOG {
        color = fog_color(color, v.depth, baked_fog(v.flags), HDR_ENABLED);
    }
    if !screen {
        color = rain_atmosphere(color, v.world, linear_lighting, precomputed_weather, rain_enabled);
        color *= camera.options.x;
    }
    // prepare_material discards texels that do not match this pass. Returning its
    // redundant per-texel flag through those discard paths crashes Mali's compiler.
    let alpha = select(select(0.0, 1.0, translucent_pass), material.coverage, blood_hd);
    if material.hdr { return vec4(max(color, vec3(0.0)), alpha); }
    if linear_lighting {
        // Preserve hue and texture contrast instead of clipping bright lamp pools to white.
        let peak = max(color.r, max(color.g, color.b));
        if peak > 0.5 { color *= (0.5 + (peak - 0.5) / (1.0 + (peak - 0.5) * 2.0)) / peak; }
        color = pow(max(color, vec3(0.0)), vec3(1.0 / 2.2));
    }
    return vec4(clamp(color, vec3(0.0), vec3(1.0)), alpha);
}

@fragment fn depth_only(v: Fragment, @builtin(front_facing) front_facing: bool) {
    if (v.flags & ALPHA) != 0u { discard; }
    _ = shade(v, front_facing, false, true, true, true, false);
}

@fragment fn opaque(v: Fragment, @builtin(front_facing) front_facing: bool) -> @location(0) vec4<f32> {
    if (v.flags & ALPHA) != 0u { discard; }
    let color = shade(v, front_facing, false, false, true, true, false);
    return vec4(color.rgb, 1.0);
}

@fragment fn scenery(input: Fragment, @builtin(front_facing) front_facing: bool) -> @location(0) vec4<f32> {
    var v = input;
    v.flags = (v.flags & (TEXTURED | TRANSLUCENT | DOUBLE_SIDED | FOG | BAKED_FOG | EMITTER | WATER | WATERFALL | FOLIAGE | UNLIT)) | SCENERY;
    let color = shade(v, front_facing, false, false, true, true, false);
    return vec4(color.rgb, 1.0);
}

@fragment fn translucent(v: Fragment, @builtin(front_facing) front_facing: bool) -> @location(0) vec4<f32> {
    if (v.flags & ALPHA) != 0u { discard; }
    let color = shade(v, front_facing, true, false, false, true, false);
    return vec4(color.rgb, 1.0);
}

fn alpha_color(v: Fragment, front_facing: bool, precomputed_weather: bool, use_bounds: bool) -> vec4<f32> {
    var opacity = v.opacity;
    if (v.flags & (WEAPON_COAT | STAIN | FOLIAGE)) == (WEAPON_COAT | STAIN) { opacity = weapon_blood(v.color.xy, v.opacity, v.color.z); }
    if original_hd_blood(v.flags) && (v.flags & TEXTURED) == 0u {
        opacity *= 1.0 - smoothstep(0.72, 0.92, dot(v.uv, v.uv));
    }
    if (v.flags & FOOTPRINT) != 0u {
        var snow = 0.0;
        if WEATHER_ENABLED { snow = weather_snow(normalize(v.normal), v.world, precomputed_weather); }
        if (v.flags & SNOW) != 0u {
            var original = filtered(v.uv, v.page, v.palette, texel(vec2<i32>(floor(v.uv)), v.page, v.palette));
            if material_external(v.material) {
                let coordinate = material_coordinate(v.material, v.world, v.uv);
                original = material_texel(v.material, coordinate).rgb;
                if FILTER_MATERIALS && MATERIAL_FILTERING != 0.0 {
                    original = material_color(v.material, coordinate, dpdx(coordinate), dpdy(coordinate), camera.viewport.y, MATERIAL_FILTERING, MATERIAL_MAGNIFICATION, false, false, original);
                }
            }
            snow = max(snow, smoothstep(0.5, 0.78, min(original.r, min(original.g, original.b))));
        }
        opacity *= snow;
    }
    if (v.flags & (STAIN | SOFT)) == (STAIN | SOFT) {
        opacity *= blood_mask(v.color.xy);
    } else if (v.flags & SOFT) != 0u {
        opacity *= 1.0 - smoothstep(0.1, 1.0, dot(v.uv, v.uv));
    }
    if opacity <= 0.0 { discard; }
    // Specialising rain benefits projected blood; other paths keep their combined shader.
    var sample = v;
    if (v.flags & (TEXTURE_ALPHA | FOLIAGE)) == TEXTURE_ALPHA {
        sample.flags &= ~TRANSLUCENT;
        opacity *= material_opacity(v.material, material_coordinate(v.material, v.world, v.uv), FILTER_MATERIALS && MATERIAL_FILTERING != 0.0);
    }
    let color = shade(sample, front_facing, false, false, precomputed_weather, RAIN_ENABLED || !precomputed_weather, use_bounds);
    if original_hd_blood(v.flags) && (v.flags & TEXTURED) != 0u { opacity *= color.a; }
    return vec4(color.rgb, clamp(opacity, 0.0, 1.0));
}

@fragment fn alpha(v: Fragment, @builtin(front_facing) front_facing: bool) -> @location(0) vec4<f32> {
    return alpha_color(v, front_facing, false, false);
}

fn ground_blood_color(input: Fragment, front_facing: bool, use_bounds: bool) -> vec4<f32> {
    var v = input;
    v.flags = (v.flags & (TEXTURED | TRANSLUCENT | DOUBLE_SIDED | FOG | FOLIAGE)) | SCENERY | STAIN | SOFT | ALPHA;
    return alpha_color(v, front_facing, true, use_bounds);
}

@fragment fn ground_blood(input: Fragment, @builtin(front_facing) front_facing: bool) -> @location(0) vec4<f32> {
    return ground_blood_color(input, front_facing, false);
}

@fragment fn snow_blood(input: Fragment, @builtin(front_facing) front_facing: bool) -> @location(0) vec4<f32> {
    return ground_blood_color(input, front_facing, true);
}

fn panorama_texel(slot: u32, uv: vec2f) -> vec4f {
    let coord = uv - vec2(0.5);
    return vec4f(material_texel(slot, coord).rgb, material_coverage_at(slot, coord));
}

fn sky_color(direction: vec3<f32>) -> vec4<f32> {
    let ray = normalize(direction);
    var color = sky_radiance(ray, camera.detail.w, camera.fog_color.rgb, camera.viewport.z != 0.0,
                             camera.sky_options, camera.backdrop, camera.star_animation, lighting.sun_direction, lighting.sun_color.rgb);
    if WEATHER_ENABLED {
        color = sky_weather(color, ray, camera.detail.w, lighting.rain.y, lighting.source.z, blizzard_enabled());
    }
    color *= camera.options.x;
    if camera.viewport.z == 0.0 { color = pow(max(color, vec3(0.0)), vec3(1.0 / 2.2)); }
    return vec4(color, 1.0);
}


fn weather_eye() -> vec3f { return camera.eye.xyz; }
fn weather_day() -> f32 { return camera.detail.w; }
fn blizzard_enabled() -> bool { return BLIZZARD_ENABLED && camera.star_animation.w != 0.0; }
fn cached_rain_haze(position: vec3f) -> f32 {
    var haze = -1.0;
    if CACHED_RAIN && camera.motion.z != 0.0 {
        let clip = camera.matrix * vec4(position, 1.0);
        if clip.w > 0.0 && clip.w < RAIN_VOLUME_FAR {
            let uv = clip.xy / clip.w * vec2(0.5, -0.5) + vec2(0.5);
            let layers = f32(textureDimensions(rain_haze).z);
            let depth = (rain_view_coordinate(clip.w) * (layers - 1.0) + 0.5) / layers;
            haze = textureSampleLevel(rain_haze, rain_sampler, vec3(uv, depth), 0.0).r;
        }
    }
    return haze;
}

fn water_view() -> WaterView {
    return WaterView(camera.eye, camera.water, camera.fog_color, camera.detail.w, camera.motion.w);
}

fn water_sky(input: vec3f) -> vec3f {
    var sky = input;
    if WEATHER_ENABLED {
        sky = mix(sky, rain_color(), lighting.rain.y * 0.6);
        sky += vec3(0.18, 0.22, 0.3) * lighting.source.z;
    }
    return sky;
}
