// The model programs receive positions in model space and two offsets
// into the constant palette. Each joint occupies three consecutive rows.
struct ModelVertex {
    @location(0) position: vec4f,
    @location(1) normal: vec4f,
    @location(2) uv: vec4f,
    @location(3) joints: vec4i,
    @location(4) weight: vec4f,
}

struct MeshPoint {
    position: vec3f,
    normal: vec3f,
}

fn model_projection(p: vec4f) -> vec4f {
    return vec4f(dot(p, draw.c[0]), dot(p, draw.c[1]), dot(p, draw.c[2]), dot(p, draw.c[3]));
}

fn model_point(p: vec4f, n: vec3f, x: vec4f, y: vec4f, z: vec4f) -> MeshPoint {
    return MeshPoint(
        vec3f(dot(p, x), dot(p, y), dot(p, z)),
        vec3f(dot(n, x.xyz), dot(n, y.xyz), dot(n, z.xyz)),
    );
}

fn joint_row(base: u32, component: u32) -> vec4f {
    var row = draw.c[base + component];
    if GL_PALETTE {
        // GLES translators can return the wrong row when adjacent vertices
        // index different uniforms. Read the same rows for every vertex.
        // Model::open starts at c18, with c15 for a missing second joint.
        for (var i = 15u; i <= 87u; i += 3u) {
            row = select(row, draw.c[i + component], i == base);
        }
    }
    return row;
}

fn weighted_point(v: ModelVertex, first: u32, weight: vec2f) -> MeshPoint {
    let second = u32(v.joints.y);
    return model_point(
        v.position, v.normal.xyz,
        weight.y * joint_row(second, 0u) + weight.x * joint_row(first, 0u),
        weight.y * joint_row(second, 1u) + weight.x * joint_row(first, 1u),
        weight.y * joint_row(second, 2u) + weight.x * joint_row(first, 2u),
    );
}

fn skin_point(v: ModelVertex) -> MeshPoint {
    return weighted_point(v, u32(v.joints.x), v.weight.xy);
}

fn model_inverse_length(d: f32) -> f32 {
    return inverseSqrt(max(1e-30, abs(d)));
}

fn model_direction(v: vec3f) -> vec3f {
    return v * model_inverse_length(dot(v, v));
}

struct ModelLight {
    diffuse: vec3f,
    specular: f32,
}

fn model_light(v: MeshPoint, eye: vec3f, light: vec4f, color: vec3f, glossy: bool) -> ModelLight {
    let delta = light.xyz - v.position;
    let squared = dot(delta, delta);
    let inv = model_inverse_length(squared);
    let ray = delta * inv;
    let remaining = light.w - min(squared * inv, light.w);
    let fraction = remaining * (1.0 / light.w);
    let attenuation = fraction * fraction;
    let facing = dot(ray, v.normal);
    let diffuse = (facing * select(0.0, 1.0, facing >= draw.c[4].x)) * color;
    var specular = 0.0;
    if glossy {
        let halfway = model_direction(eye + ray);
        let shine = lit(vec4f(dot(v.normal, ray), dot(v.normal, halfway), 0.0, draw.c[4].z));
        specular = shine.z * draw.c[6].w * attenuation;
    }
    return ModelLight(diffuse * attenuation, specular);
}

fn model_lighting(v: MeshPoint, uv: vec2f, uv1: vec2f, third_light: bool) -> Fragment {
    let eye = model_direction(draw.c[6].xyz - v.position);
    let a = model_light(v, eye, draw.c[8], draw.c[7].xyz, true);
    let b = model_light(v, eye, draw.c[10], draw.c[9].xyz, true);
    var color = a.diffuse + b.diffuse;
    if third_light {
        color += model_light(v, eye, draw.c[12], draw.c[11].xyz, false).diffuse;
    }
    let ambient = draw.c[5];
    var out = vertex(
        model_projection(vec4f(v.position, 1.0)),
        vec4f(ambient.xyz + color, ambient.w),
        vec4f(vec3f(a.specular + b.specular), ambient.w + ambient.w),
        uv, uv1,
    );
    out.local = v.position;
    return out;
}

@vertex fn vs_actor(v: ModelVertex) -> Fragment {
    return model_lighting(skin_point(v), v.uv.xy, vec2f(0.0), true);
}

fn pose_point(v: ModelVertex) -> MeshPoint {
    // When any of the three offsets is in [c16.x, c16.y), the fourth
    // component selects the only contributing joint.
    let ids = vec3f(v.joints.xwy);
    let outside = select(vec3f(0.0), vec3f(1.0), ids >= vec3f(draw.c[16].y))
        + select(vec3f(0.0), vec3f(1.0), ids < vec3f(draw.c[16].x));
    let in_range = select(vec3f(0.0), vec3f(1.0), outside < vec3f(draw.c[4].z));
    let regular = select(0.0, 1.0, in_range.x + in_range.y + in_range.z < draw.c[4].z);
    let alternate = select(0.0, 1.0, regular < draw.c[4].z);
    let first = f32(v.joints.w) * alternate + f32(v.joints.x) * regular;
    let weight = vec2f(draw.c[4].z * alternate + v.weight.x * regular, v.weight.y * regular);
    return weighted_point(v, u32(floor(first)), weight);
}

@vertex fn vs_pose(v: ModelVertex) -> Fragment {
    return model_lighting(pose_point(v), v.uv.xy, vec2f(0.0), true);
}

fn key_point(v: ModelVertex, position: vec4f, normal: vec4f) -> MeshPoint {
    let blend_weight = draw.c[17].xy;
    let base = u32(v.joints.x);
    let weight = draw.c[4].z;
    return model_point(
        blend_weight.y * position + blend_weight.x * v.position,
        blend_weight.y * normal.xyz + blend_weight.x * v.normal.xyz,
        weight * joint_row(base, 0u), weight * joint_row(base, 1u), weight * joint_row(base, 2u),
    );
}

@vertex fn vs_key_blend(
    v: ModelVertex, @location(5) position: vec4f, @location(6) normal: vec4f, @location(7) uv: vec4f
) -> Fragment {
    let point = key_point(v, position, normal);
    let blend_weight = draw.c[17].xy;
    return model_lighting(point, blend_weight.y * uv.xy + blend_weight.x * v.uv.xy, vec2f(0.0), true);
}

@vertex fn vs_legacy(
    @location(0) position: vec4f, @location(1) normal: vec4f, @location(2) uv: vec4f
) -> Fragment {
    return model_lighting(MeshPoint(position.xyz, normal.xyz), uv.xy, vec2f(0.0), false);
}

@vertex fn vs_highlight(
    @location(0) position: vec4f, @location(1) normal: vec4f, @location(2) uv: vec4f
) -> Fragment {
    return model_lighting(MeshPoint(position.xyz, normal.xyz), uv.xy, uv.xy + draw.c[17].xy, true);
}

@vertex fn vs_vertex_color(
    @location(0) position: vec4f, @location(1) color: vec4f, @location(2) uv: vec4f
) -> Fragment {
    var out = vertex(model_projection(vec4f(position.xyz, 1.0)), color.bgra * draw.c[17], vec4f(0.0), uv.xy, vec2f(0.0));
    out.local = position.xyz;
    return out;
}

@vertex fn vs_distant(v: ModelVertex) -> Fragment {
    let p = skin_point(v).position;
    return vertex(model_projection(vec4f(p, 1.0)), draw.c[5], vec4f(0.0), v.uv.xy, vec2f(0.0));
}

@vertex fn vs_shadow(v: ModelVertex) -> Fragment {
    let point = skin_point(v);
    let direction = draw.c[5].xyz;
    let facing = dot(point.normal, -direction);
    let extrusion = facing * select(0.0, 1.0, facing >= draw.c[6].x);
    let p = point.position + extrusion * direction * draw.c[4].w;
    return vertex(model_projection(vec4f(p, 1.0)), vec4f(0.0), vec4f(0.0), vec2f(0.0), vec2f(0.0));
}

@vertex fn vs_camouflage(v: ModelVertex) -> Fragment {
    let point = skin_point(v);
    let clip = model_projection(vec4f(point.position, draw.c[11].x));
    let ndc = clip.xy * (1.0 / clip.w);
    let center = vec2f(ndc.x, -ndc.y) * draw.c[11].y + draw.c[11].yy;
    let normal = vec3f(
        dot(point.normal, draw.c[4].xyz),
        dot(-point.normal, draw.c[5].xyz),
        dot(point.normal, draw.c[6].xyz),
    );
    // The capture offset divides by squared length here, even for non-unit normals.
    let offset = normal.xy * (1.0 / dot(normal, normal));
    let uv = -offset * draw.c[12].xy + center * draw.c[13].xy;
    return vertex(clip, draw.c[14], vec4f(0.0), uv, vec2f(0.0));
}

struct Stained {
    @builtin(position) @invariant clip: vec4f,
    // At an MSAA edge the pixel center can lie outside the triangle's tile.
    @location(0) @interpolate(perspective, centroid) uv: vec2f,
}

@vertex fn vs_stained(
    @location(0) position: vec3f, @location(1) joints: vec4i, @location(2) weight: vec2f,
    @location(3) alternate: vec3f, @location(4) uv: vec2f,
) -> Stained {
    let v = ModelVertex(vec4f(position, 1.), vec4f(0.), vec4f(0.), joints, vec4f(weight, 0., 0.));
    var point: MeshPoint;
    switch u32(draw.stain.w) {
        case 0x1003u: { point = key_point(v, vec4f(alternate, 1.), vec4f(0.)); }
        case 0x1004u: { point = pose_point(v); }
        default: { point = skin_point(v); }
    }
    return Stained(model_projection(vec4f(point.position, 1.)), uv);
}

@fragment fn fs_stained(v: Stained) -> @location(0) vec4f {
    return vec4f(draw.stain.rgb, textureSampleLevel(image, image_sampler, v.uv, 0.).r);
}
