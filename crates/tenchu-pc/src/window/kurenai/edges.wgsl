// The PS2 uses the shadow count and destination alpha as discrete tests.
// Resolving these bits before the test could drop thin shadows or spread a
// water or camouflage sprite over samples where its model failed depth.
@group(2) @binding(1) var coverage: texture_multisampled_2d<f32>;

struct Covered {
    @location(0) color: vec4f,
    @builtin(sample_mask) mask: u32,
}

fn covered(pixel: vec4f, color: vec4f) -> Covered {
    var mask = 0u;
    for (var i = 0u; i < textureNumSamples(coverage); i++) {
        if textureLoad(coverage, vec2i(pixel.xy), i32(i)).r != 0. {
            mask |= 1u << i;
        }
    }
    return Covered(color, mask);
}

@fragment fn shadow_ms(in: Output) -> Covered {
    return covered(in.clip, vec4(0.,0.,0.,48./128.));
}

@fragment fn water_composite_ms(in: Output) -> Covered {
    return covered(in.clip, water_composite_color(in));
}

@fragment fn camouflage_ms(in: Output) -> Covered {
    return covered(in.clip, camouflage_color(in));
}
