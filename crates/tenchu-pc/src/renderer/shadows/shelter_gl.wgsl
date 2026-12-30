// Packed-depth copy of the static shelter pass for GLES.
@group(1) @binding(6) var shelter_depths: texture_2d_array<f32>;
fn unpack_depth(rgb: vec3f) -> f32 {
    return dot(rgb, vec3f(65536., 256., 1.) / 65793.);
}
fn shelter_depth(pixel: vec2<i32>, layer: i32) -> f32 {
    return unpack_depth(textureLoad(shelter_depths, pixel, layer, 0).rgb);
}
@group(1) @binding(5) var point_depths: texture_2d_array<f32>;
fn point_depth(pixel: vec2<i32>, layer: i32, radius: f32) -> f32 {
    return unpack_depth(textureLoad(point_depths, pixel, layer, 0).rgb);
}
