// Packed-depth copy of the static shelter pass for GLES.
@group(1) @binding(6) var shelter_depths: texture_2d_array<f32>;
fn shelter_depth(pixel: vec2<i32>, layer: i32) -> f32 {
    let rgb = textureLoad(shelter_depths, pixel, layer, 0).rgb;
    return dot(rgb, vec3f(65536., 256., 1.) / 65793.);
}
@group(1) @binding(5) var point_depths: texture_2d_array<f32>;
fn point_depth(pixel: vec2<i32>, layer: i32, radius: f32) -> f32 {
    return textureLoad(point_depths, pixel, layer, 0).r;
}
