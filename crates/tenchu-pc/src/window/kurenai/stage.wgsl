struct Camera {
    projection: mat4x4<f32>,
    fog: vec4<f32>,
    rate: vec4<f32>,
    display: vec4<f32>,
    gs: mat4x4<f32>,
    detail: vec4f,
    eye: vec4f,
    key_light: vec4f,
    from_gs: mat3x3f,
    weapon_reflections: f32,
    sky_cycle: f32,
    static_key: f32,
    viewport: vec4<f32>,
    effect: vec4<f32>,
    defocus: vec4<f32>,
    blur: vec4<f32>,
    flags: vec4<f32>,
}
@group(0) @binding(0) var<uniform> view: Camera;
@group(0) @binding(1) var image_sampler: sampler;
@group(1) @binding(0) var image: texture_2d<f32>;
@group(2) @binding(0) var previous: texture_2d<f32>;

struct Vertex {
    @location(0) position: vec4<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) color: vec4<f32>,
    @location(3) cutoff: f32,
}
struct Output {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) @interpolate(linear) color: vec4<f32>,
    @location(2) @interpolate(flat) cutoff: f32,
    @location(3) depth: f32,
}

// Vertex clip.w and fragment position.w are reciprocals. Apply the
// correction to GS colors only. UVs retain perspective interpolation.
fn gs_color(color: vec4f, w: f32) -> vec4f {
    if WEIGHT_COLOR { return color * w; }
    return color;
}

fn shaded_vertex(clip: vec4f, uv: vec2f, color: vec4f, cutoff: f32, depth: f32) -> Output {
    return Output(clip, uv, gs_color(color, clip.w), cutoff, depth);
}

fn tint(in: Output) -> vec4f {
    return gs_color(in.color, in.clip.w);
}

fn gs_position(xyzq: vec4f) -> vec4f {
    let p = (xyzq.xy - vec2(2048.)) * vec2(view.display.x/256., -1./112.);
    return vec4(p, xyzq.z / 230000000., 1.) / xyzq.w;
}

fn world_output(in: Vertex) -> Output {
    if in.position.w < 0. {
        let fan = gs_position(vec4f(in.position.xyz,-in.position.w));
        return shaded_vertex(fan, in.uv, in.color, in.cutoff, fan.w);
    }
    if in.position.w == 0. {
        // Background strips use absolute GS coordinates. Converting
        // through the host clip matrix first can move a FTOI4 boundary.
        let screen = view.gs * vec4f(in.position.xyz, 1.);
        let q = 1. / screen.w;
        let fixed = trunc(screen.xyz * q * 16.) / 16.;
        return shaded_vertex(gs_position(vec4f(fixed, q)), in.uv, in.color, in.cutoff, screen.w);
    }
    let p = view.projection * vec4(in.position.xyz, 1.);
    return shaded_vertex(p * in.position.w, in.uv, in.color, in.cutoff, p.w);
}

@vertex fn world(in: Vertex) -> Output {
    return world_output(in);
}

struct Surface {
    @builtin(position) clip: vec4f,
    @location(0) uv: vec2f,
    @location(1) @interpolate(linear) color: vec4f,
    @location(2) @interpolate(flat) cutoff: f32,
    @location(3) point: vec3f,
}

@vertex fn surface_vertex(in: Vertex) -> Surface {
    let v = world_output(in);
    var point = in.position.xyz - view.eye.xyz;
    if in.position.w < 0. {
        point = (view.from_gs * vec3f(in.position.xy, 1.)) / -in.position.w;
    }
    return Surface(v.clip, in.uv, v.color, in.cutoff, point);
}

// Shared soft particles in the scene's depth buffer.
@fragment fn weather(in: Output) -> @location(0) vec4f {
    let coverage = 1. - smoothstep(.1, 1., dot(in.uv, in.uv));
    return vec4f(tint(in).rgb * view.rate.y, saturate(tint(in).a * coverage));
}

@vertex fn projected(in: Vertex) -> Output {
    // Projected particles have no world depth. Negative cutoffs tag
    // blood treatments, all with the ordinary effect alpha test.
    let cutoff = select(in.cutoff, 0.5 / 255., in.cutoff < 0.);
    return shaded_vertex(gs_position(in.position), in.uv, in.color, cutoff, min(in.cutoff, 0.));
}

fn screen_vertex(in: Vertex, z: f32) -> Output {
    let p = in.position.xy * vec2(1./256., -1./112.) + vec2(-1., 1.);
    // Whole-screen fills cover the wide viewport. Authored UI and sky
    // coordinates retain their original pixel aspect ratio.
    let x = select(p.x, p.x * view.display.x, in.position.w != 0.);
    // Screen sprites have no world depth. Negative Z tags lettering.
    // The title strips supply reciprocal W from the VU projection.
    // Dividing all clip coordinates keeps the truncated GS position
    // while the rasterizer interpolates S, T and Q across the strip.
    let q = select(in.position.w, 1., in.position.w == 0.);
    return shaded_vertex(vec4(x, p.y, z, 1.) / q, in.uv, in.color, in.cutoff, in.position.z);
}

@vertex fn screen(in: Vertex) -> Output {
    return screen_vertex(in, 1.);
}

@vertex fn depth_overlay(in: Vertex) -> Output {
    return screen_vertex(in, in.position.z);
}

@vertex fn result_mask(in: Vertex) -> Output {
    // Both primitives have constant alpha encoded with 0x80 as unity.
    return screen_vertex(in, select(0., 1., in.color.a >= 1.));
}

fn ui_texel(in: Output) -> vec4f {
    var texel = textureSample(image, image_sampler, in.uv);
    // Match RFD's coverage filter. Fade to ordinary sampling as strokes
    // shrink, before applying the game's per-vertex opacity.
    let size = vec2f(textureDimensions(image));
    let dx = dpdx(in.uv) * size;
    let dy = dpdy(in.uv) * size;
    if view.display.y > 0. && in.depth < 0. {
        let glyph = closeup(in.uv, abs(dx) + abs(dy), size, 2u);
        let sharp = vec4f(glyph.rgb, smoothstep(0.12, 0.88, glyph.a));
        let major = max(length(dx), length(dy));
        texel = mix(sharp, texel, smoothstep(1., 2., major));
    }
    return texel;
}

@fragment fn ui(in: Output) -> @location(0) vec4<f32> {
    let c = ui_texel(in) * tint(in);
    if c.a < in.cutoff { discard; }
    return c;
}

@vertex fn material_sprite(in: Vertex) -> Output {
    return Output(vec4(in.position.xy, 1., 1.), in.uv, in.color, 0., 0.);
}

// SkyDomePause uses PSMCT32 and TEST GEQUAL 1 for each pass. Page
// alpha is expanded to 0..255 on upload. Undo that for GS arithmetic.
fn cloud_sample(uv: vec2f) -> vec4i {
    let texel = textureSampleLevel(image, image_sampler, uv, 0.);
    return vec4i(round(texel * vec4f(255.,255.,255.,128.)));
}

@fragment fn compose_clouds(in: Output) -> @location(0) vec4f {
    var color = cloud_sample(in.uv);
    if color.a == 0 {
        color = vec4i(0,0,0,1);
    }
    // The second UV transform is constant across the accumulation plane.
    if in.color.x != 0. {
        let source = cloud_sample(in.clip.xy / 256. * in.color.xy + in.color.zw);
        if source.a != 0 {
            // ALPHA=4 computes ((Cs-Cd)*As >> 7) + Cs, then writes As.
            let delta = ((source.rgb - color.rgb) * source.a) >> vec3u(7);
            color = vec4i(delta + source.rgb, source.a);
        }
    }
    return vec4f(vec4i(color.rgb, color.a * 2)) / 255.;
}

// _make_bgtexanim selects TEX1 nearest on a repeating power-of-two atlas.
fn material_pixel(uv: vec2f) -> vec4f {
    let size = vec2i(textureDimensions(image));
    let point = vec2i(floor(uv * vec2f(size)));
    // Local replacements may have non-power-of-two dimensions.
    let wrapped = ((point % size) + size) % size;
    return textureLoad(image, wrapped, 0);
}

@fragment fn material_copy(in: Output) -> @location(0) vec4f {
    return material_pixel(in.uv) * in.color;
}

@fragment fn material_add(in: Output) -> @location(0) vec4f {
    // PSMCT24 keeps the existing alpha. Both the source modulation and
    // the GS addition use 0x80 as unity and drop fractional bits.
    let bytes = vec4u(round(material_pixel(in.uv) * 255.));
    let alpha = u32(f32((bytes.a + 1u) >> 1u) * in.color.a);
    let rgb = (bytes.rgb * alpha) >> vec3u(7);
    return vec4f(vec3f(rgb) / 255., 0.);
}

@fragment fn water_mask(in: Output) -> @location(0) vec4f {
    let alpha = textureSample(image, image_sampler, in.uv).a * tint(in).a;
    if alpha < in.cutoff { discard; }
    return vec4f(f32(u32(round(alpha * 128.)) | 128u) / 255.);
}

@fragment fn camouflage_mask(in: Output) -> @location(0) vec4f {
    // AlphaIsZero preserves destination RGB. GEQUAL 4 writes Z and
    // alpha, but only a set destination high bit passes the later DATE.
    let alpha = textureSample(image, image_sampler, in.uv).a * tint(in).a;
    if alpha < in.cutoff { discard; }
    return vec4f(select(0., 1., alpha >= 254.5/255.));
}

@fragment fn camouflage(in: Output) -> @location(0) vec4f {
    if textureLoad(previous, vec2i(in.clip.xy), 0).r == 0. { discard; }
    return camouflage_color(in);
}

fn camouflage_color(in: Output) -> vec4f {
    // __set_tspriten takes the offsets in sixteenths of a pixel and
    // truncates both strip steps before repeating them ten times.
    let logical = (in.uv - 0.5) / vec2(view.display.x, 1.) + 0.5;
    let delta = logical * vec2(512., 224.) - vec2(5., 2.5);
    if any(delta < vec2(0.)) || any(delta >= vec2(510., 222.)) { discard; }
    let uv = (0.5 + delta * vec2(25./51., 223./222.)) / 256.;
    let rgb = textureSampleLevel(image, image_sampler, uv, 0.).rgb;
    return vec4f(floor(rgb * (255. * 112./128.)) / 255., 112./128.);
}

fn water_sample(uv: vec2f) -> vec4f {
    let size = view.viewport.zw;
    let pixel = view.viewport.xy + clamp(uv * size, vec2(0.5), size - 0.5);
    let at = pixel / vec2f(textureDimensions(image));
    let color = textureSampleLevel(image, image_sampler, at, 0.);
    let alpha = textureSampleLevel(previous, image_sampler, at, 0.).r;
    return vec4f(color.rgb, alpha);
}

@fragment fn ripples(in: Output) -> @location(0) vec4f {
    // The horizontal line's ALPHA FIX=128 overwrites the original
    // sprite where sampled framebuffer alpha passes GEQUAL 128.
    var color = water_sample(in.uv);
    if color.a < 0.5 {
        let ratio = (in.clip.xy - 0.5) / (in.color.xy - 0.5);
        let pixel = vec2(0., 0.5) + ratio * vec2(511.5, 223.);
        color = water_sample(pixel / vec2(512., 224.));
        // The explicit accumulation clear uses RGBA zero. Carry
        // untouched alpha through filtering for the final sprite.
        if color.a < 0.5 { return vec4f(0.); }
    }
    return color;
}

@fragment fn water_composite(in: Output) -> @location(0) vec4f {
    if textureLoad(previous, vec2i(in.clip.xy), 0).r == 0. { discard; }
    return water_composite_color(in);
}

fn water_composite_color(in: Output) -> vec4f {
    // The final sprite runs between the centers of the two outer texels.
    let size = vec2f(textureDimensions(image));
    let uv = (in.uv * (size - 1.) + 0.5) / size;
    // TEST=0x3c80b also tests the filtered source alpha (GEQUAL 128),
    // independently of the destination high bit at the covered samples.
    let color = textureSampleLevel(image, image_sampler, uv, 0.);
    if color.a < 0.5 { discard; }
    return vec4f(color.rgb, 1.);
}

fn full_vertex(index: u32, depth: f32) -> Output {
    let points = array(vec2(-1.,-1.), vec2(3.,-1.), vec2(-1.,3.));
    let position = points[index];
    let uv = position * vec2(0.5,-0.5) + 0.5;
    return Output(vec4(position,depth,1.),uv,vec4(1.),0.,0.);
}

@vertex fn full_screen(@builtin(vertex_index) index:u32) -> Output {
    return full_vertex(index, 0.);
}

@vertex fn capture_plane(@builtin(vertex_index) index:u32, @builtin(instance_index) i:u32) -> Output {
    var plane = full_vertex(index, 0.);
    if i == 2u {
        // The camouflage sprite goes from (-64,-16) to (320,240)
        // against the 256x256 accumulation-buffer scissor.
        plane.uv = (plane.uv * 256. + vec2(64., 16.)) / vec2(384., 256.);
    }
    plane.uv.x = (plane.uv.x - 0.5) * view.display.x + 0.5;
    plane.cutoff = f32(i);
    return plane;
}

@fragment fn capture_frame(in: Output) -> @location(0) vec4f {
    // Restrict filtering to this camera's pixel centers, including odd
    // splits and letterboxing. TEXA supplies 0x70 on PSMCT24 reads.
    let start = view.viewport.xy;
    let size = view.viewport.zw;
    let first = ceil(start - 0.5) + 0.5;
    let last = ceil(start + size - 0.5) - 0.5;
    let at = clamp(start + in.uv * size, first, last);
    let rgb = textureSampleLevel(image, image_sampler, at / vec2f(textureDimensions(image)), 0.).rgb;
    // ALPHA=0x88 multiplies accumulation copies by source alpha.
    let alpha = 112. / 128.;
    let reduced = floor(rgb * (255. * alpha)) / 255.;
    return vec4f(select(rgb, reduced, in.cutoff > 0.5), alpha);
}

@vertex fn defocus_band(@builtin(vertex_index) index:u32, @builtin(instance_index) i:u32) -> Output {
    var vertex = full_vertex(index, view.defocus[i / 2u]);
    vertex.cutoff = f32(i);
    return vertex;
}

@fragment fn defocus_shift(in: Output) -> @location(0) vec4<f32> {
    // __set_tsprite10 uses offsets in sixteenths of a GS pixel.
    let offsets = array(vec2(-32.,0.),vec2(32.,0.),vec2(-24.,0.),vec2(24.,0.),
                        vec2(-12.,0.),vec2(12.,0.),vec2(0.,-20.),vec2(32.,-8.));
    let i = u32(in.cutoff);
    let point = in.uv * vec2(512.,224.) - offsets[i] / 16.;
    let height = select(223., 223.125, i == 1u);
    let uv = point / vec2(512.,height);
    if any(uv < vec2(0.)) || any(uv >= vec2(1.)) {discard;}
    let at = view.viewport.xy + uv * view.viewport.zw * vec2(1.,223.5/224.);
    let rgb = textureLoad(image, vec2<i32>(at), 0).rgb;
    return vec4(rgb, 24./128.);
}

@vertex fn near_focus(@builtin(vertex_index) index:u32) -> Output {
    return full_vertex(index, view.effect.z);
}

@vertex fn far_focus(@builtin(vertex_index) index:u32) -> Output {
    return full_vertex(index, view.effect.w);
}

@fragment fn reduce_frame(in: Output) -> @location(0) vec4<f32> {
    let pos = clamp(in.uv * view.viewport.zw, vec2(0.5), view.viewport.zw - 0.5);
    let at = view.viewport.xy + pos;
    return textureSampleLevel(image, image_sampler, at / vec2<f32>(textureDimensions(image)), 0.);
}

@fragment fn apply_focus(in: Output) -> @location(0) vec4<f32> {
    let edge = 0.5 / vec2<f32>(textureDimensions(image));
    return textureSampleLevel(image, image_sampler, clamp(in.uv, edge, 1. - edge), 0.);
}

// The final mask pass clears bit 15 of PSMCT16S. TEXA 0x8030 then
// supplies alpha 48 for nonzero pixels and zero for black.
@fragment fn shadow(in:Output) -> @location(0) vec4<f32> {
    if textureLoad(image,vec2<i32>(in.clip.xy),0).r==0. {discard;}
    return vec4(0.,0.,0.,48./128.);
}

fn negate(color: vec3<f32>) -> vec3<f32> {
    return select(color, max(vec3(128./255.) - color, vec3(0.)), view.effect.y > 0.);
}

// scFogSet writes the high byte of the low depth halfword to alpha.
// Two GREATER rectangles enforce the rate minimum and preserve clear
// pixels. A third blends the fog only at depths below 0x8000.
fn depth_fog(z: f32) -> vec4f {
    let depth = u32(z * view.fog.w);
    if depth < 2u || depth >= 32768u { discard; }
    let keep = max(f32(depth >> 8u), view.rate.x);
    let alpha = 1. - keep / 128.;
    let haze = max(0., view.display.w);
    return vec4f(view.fog.rgb, alpha + haze * alpha * (1. - alpha));
}

@fragment fn fog(in: Output) -> @location(0) vec4f {
    return depth_fog(textureLoad(image, vec2i(in.clip.xy), 0).r);
}

@fragment fn opaque_output() -> @location(0) vec4f {
    return vec4f(1.);
}

@fragment fn copy_frame(in: Output) -> @location(0) vec4<f32> {
    if view.display.w >= 0. {
        let size = vec2i(textureDimensions(image));
        return textureLoad(image, clamp(vec2i(in.uv * vec2f(size)), vec2i(0), size - 1), 0);
    }
    return textureLoad(image, vec2<i32>(in.clip.xy), 0);
}

@fragment fn screen_effect(in: Output) -> @location(0) vec4<f32> {
    let pixel = in.clip.xy;
    let original = textureLoad(image, vec2<i32>(pixel), 0);
    var color = negate(original.rgb);
    let size = view.viewport.zw;
    let pos = (pixel - view.viewport.xy) / size * vec2(512.,224.);
    // Both framebuffer sprites end half a line before the lower edge.
    let height = 223.5;
    if pos.y < height {
        if view.flags.x > 0. {
            var source = color;
            if view.flags.y == 0. {
                source = textureLoad(previous, vec2<i32>(pixel), 0).rgb;
            }
            // GS modulation truncates before the signed FIX blend.
            let modulated = min(vec3(255.), floor(round(source * 255.) * view.blur.rgb));
            let dst = round(color * 255.);
            let base = select(dst, vec3(0.), view.flags.z > 0.);
            color = clamp(dst + floor((modulated - base) * view.blur.a), vec3(0.), vec3(255.)) / 255.;
        }
        if view.effect.x > 0. {
            // effectBlurSet(1, alpha, 3) samples the opposite buffer.
            let inset = vec2(3.,1.5);
            let source = pos + inset * (1. - 2. * pos / vec2(512.,height));
            let at = view.viewport.xy + clamp(source * size / vec2(512.,224.), vec2(0.5), size - 0.5);
            let zoom = textureSampleLevel(previous, image_sampler, at / vec2<f32>(textureDimensions(previous)), 0.);
            color = mix(color, select(negate(zoom.rgb), zoom.rgb, view.flags.w > 0.), view.effect.x);
        }
    }
    return vec4(color,original.a);
}

fn scene_texel(in: Output) -> vec4f {
    let texel = textureSample(image, image_sampler, in.uv);
    let du = dpdx(in.uv);
    let dv = dpdy(in.uv);
    if in.depth < 0. {
        let size = vec2f(textureDimensions(image, 0));
        let dx = du * size;
        let dy = dv * size;
        let detail = closeup(in.uv, abs(dx) + abs(dy), size, 2u);
        let filtered = mix(detail, texel, smoothstep(0.5, 1.5, max(length(dx), length(dy))));
        if in.depth < -1.5 {
            let value = max(filtered.r, max(filtered.g, filtered.b));
            return vec4f(vec3f(mix(0.7, 1.1, value)), filtered.a);
        }
        return filtered;
    }
    return magnify_scene(in.uv, in.depth, texel, du, dv);
}

fn magnify_scene(uv: vec2f, depth: f32, base: vec4f, du: vec2f, dv: vec2f) -> vec4f {
    var texel = base;
    // Only world textures have extra levels. Render targets, GS masks,
    // particles and UI retain the source sampling at all settings.
    if view.display.z > 0. && textureNumLevels(image) > 1u {
        let size = vec2f(textureDimensions(image, 0));
        let dx = du * size;
        let dy = dv * size;
        let major = max(length(dx), length(dy));
        if depth > 0. && major < 1. {
            let detail = closeup(uv, abs(dx) + abs(dy), size, u32(view.display.z));
            texel = mix(detail, texel, smoothstep(0.5, 1., major));
        }
    }
    return texel;
}

fn modulate(in: Output, texel: vec4f, white: f32) -> vec4f {
    var c = texel * tint(in);
    if in.depth > 0. {
        let albedo = select(texel.rgb, vec3(white), view.rate.z != 0.);
        let lighting = select(tint(in).rgb, vec3(1.), view.rate.w != 0.);
        c = vec4(albedo * lighting * view.rate.y, c.a);
    }
    return c;
}

fn sample_color(in: Output) -> vec4f {
    return modulate(in, scene_texel(in), 1.);
}

// ALPHA=0x48/0x42 adds (Cs*As)>>7 or ((0-Cs)*As)>>7 to Cd.
// SrcAlpha on a UNORM target would clamp As to 128 before the multiply.
// Decode uploaded alpha, truncate the texture function to bytes and form
// the signed increment here. The attachment still clamps the final sum.
fn gs_bytes(texel: vec4f) -> vec4f {
    let bytes = vec4u(round(texel * 255.));
    return vec4f(vec3f(bytes.rgb), f32((bytes.a + 1u) >> 1u));
}

fn scene_bytes(in: Output) -> vec4f {
    return modulate(in, gs_bytes(scene_texel(in)), 255.);
}

fn blend_amount(in: Output, modulated: vec4f, subtract: bool, failed: bool) -> vec4f {
    let source = vec4u(clamp(modulated, vec4f(0.), vec4f(255.)));
    if (f32(source.a) * (2./255.) < in.cutoff) != failed { discard; }
    // A negative product rounds toward minus infinity under the GS shift.
    let bias = select(0u, 127u, subtract);
    let amount = (source.rgb * source.a + vec3u(bias)) >> vec3u(7u);
    return vec4f(vec3f(amount) / 255., f32(source.a) / 128.);
}

@fragment fn add(in: Output) -> @location(0) vec4f {
    return blend_amount(in, scene_bytes(in), false, false);
}

@fragment fn rgb_add(in: Output) -> @location(0) vec4f {
    return blend_amount(in, scene_bytes(in), false, true);
}

@fragment fn subtract(in: Output) -> @location(0) vec4f {
    return blend_amount(in, scene_bytes(in), true, false);
}

@fragment fn ui_add(in: Output) -> @location(0) vec4f {
    return blend_amount(in, gs_bytes(ui_texel(in)) * tint(in), false, false);
}

@fragment fn ui_subtract(in: Output) -> @location(0) vec4f {
    return blend_amount(in, gs_bytes(ui_texel(in)) * tint(in), true, false);
}

// In ALPHA=0x44 the destination coefficient changes sign above
// As=128. Keep the ordinary path for the lower part of a mixed batch.
@fragment fn alpha_range(in: Output) -> @location(0) vec4f {
    let texel = scene_texel(in);
    let c = texel * tint(in);
    if c.a < in.cutoff || trunc(gs_bytes(texel).a * tint(in).a) > 128. { discard; }
    return c;
}

fn alpha_product(in: Output) -> vec4f {
    let source = trunc(clamp(scene_bytes(in), vec4f(0.), vec4f(255.)));
    if source.a <= 128. { discard; }
    let a = source.a / 128.;
    return vec4f(source.rgb * a / 255., a - 1.);
}

// Cs*A - Cd*(A-1) can exceed one before subtraction. Subtract
// from min(Cs*A, 1) first. Where there is excess to add back,
// 0 <= Cd*(A-1) < 1, so this subtraction never clips below zero.
@fragment fn extrapolate(in: Output) -> @location(0) vec4f {
    return min(alpha_product(in), vec4f(1.));
}

@fragment fn excess(in: Output) -> @location(0) vec4f {
    let amount = max(alpha_product(in).rgb - 1., vec3f(0.));
    return vec4f(amount, 0.);
}

// Opaque SMP strips use the free second image binding for a height map.
// Keep the baked vertex lighting and vary only the local surface response.
struct Detailed {
    color: vec4f,
    slope: vec3f,
}
fn detailed(in: Surface) -> Detailed {
    let du = dpdx(in.uv);
    let dv = dpdy(in.uv);
    let bump = relief(in.uv, in.point, du, dv, view.detail.xyz, vec3f(0.), previous, image_sampler);
    let base = textureSampleGrad(image, image_sampler, bump.uv, du, dv);
    let texel = magnify_scene(bump.uv, 1., base, du, dv);
    let color = texel * gs_color(in.color, in.clip.w);
    if color.a < in.cutoff { discard; }

    let delta = view.key_light.xyz - in.point;
    let distance = max(length(delta), 0.001);
    let reach = select(1., min(1., view.key_light.w / distance), view.key_light.w >= 0.);
    let diffuse = dot(bump.slope, delta / distance) * reach * reach * view.detail.w;
    let facing = inverseSqrt(1. + dot(bump.slope, bump.slope));
    let shading = bump.cavity * clamp(0.5 + (0.5 - diffuse) * facing, 0.5, 1.5);
    return Detailed(vec4f(color.rgb * shading * view.rate.y, color.a), bump.slope);
}
@fragment fn surface_detail(in: Surface) -> @location(0) vec4f {
    return detailed(in).color;
}

@fragment fn main(in: Output) -> @location(0) vec4<f32> {
    let c = sample_color(in);
    if c.a < in.cutoff { discard; }
    return c;
}

// GS AFAIL=RGB_ONLY draws the remaining texels without touching Z.
@fragment fn fringe(in: Output) -> @location(0) vec4<f32> {
    let c = sample_color(in);
    if c.a <= 0. || c.a >= in.cutoff { discard; }
    return c;
}

// The SMP can disable PRIM.ABE independently of TEST.AFAIL. In that
// case even a texel with zero alpha can replace the destination RGB.
@fragment fn rgb_only(in: Output) -> @location(0) vec4<f32> {
    let c = sample_color(in);
    if c.a >= in.cutoff { discard; }
    return c;
}

@fragment fn brighten(in: Output) -> @location(0) vec4<f32> {
    let c = sample_color(in);
    if c.a < in.cutoff { discard; }
    return vec4(1.,1.,1.,c.a);
}
