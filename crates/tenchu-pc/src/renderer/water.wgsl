
fn water_color(v: Fragment, input: vec3<f32>, normal: vec3<f32>, surface: vec3<f32>, light: vec3<f32>, linear: bool) -> vec3<f32> {
    if !WATER_ENABLED || (v.flags & WATER) == 0u { return input; }
    let view = normalize(water_view().eye.xyz - v.world);
    let water = prepare_water(view, normal);
    var reflected = water.sky;
    if lighting.sun_direction.w > 0.0 && lighting.options.w != 0.0 {
        let halfway = normalize(view + lighting.sun_direction.xyz);
        reflected += lighting.sun_color.rgb * lighting.sun_direction.w * abs(water.specular)
            * pow(max(0.0, dot(normal, halfway)), water.power) * sun_visibility(v.world, surface);
    }
    if water.specular > 0.0 && LIGHTING_ENABLED && lighting.options.w != 0.0 {
        var nearby = local_lights(v.world);
        loop {
            let index = next_light(&nearby);
            if index == 0u { break; }
            let source = lighting.lights[index - 1u];
            let delta = source.position.xyz - v.world;
            let distance = length(delta);
            if distance < 1.0 || distance >= source.position.w || dot(normal, delta) <= 0.0 { continue; }
            let halfway = normalize(view + delta / distance);
            let glint = pow(max(0.0, dot(normal, halfway)), water.power);
            if glint < 0.001 { continue; }
            let falloff = 1.0 - smoothstep(0.0, 1.0, distance / source.position.w);
            reflected += source.color.rgb * lighting.options.y * falloff * falloff * glint * water.specular
                * point_visibility(source, v.world, surface) * local_exposure(v.world, surface);
        }
    }
    let foam = water_foam(v);
    reflected *= water_reflection(v);
    if !linear { reflected = pow(max(reflected, vec3(0.0)), vec3(1.0 / 2.2)) * 0.5; }
    return input * water.transmission + reflected + light * foam;
}
