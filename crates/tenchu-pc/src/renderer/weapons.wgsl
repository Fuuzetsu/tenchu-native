fn weapon_finish(v: Fragment, input: vec3<f32>, normal: vec3<f32>, surface: vec3<f32>, linear: bool) -> vec3<f32> {
    if (v.flags & (WEAPON_METAL | FOLIAGE | SCENERY)) != WEAPON_METAL || camera.motion.y <= 0.0 { return input; }
    let view = normalize(camera.eye.xyz - v.world);
    let ray = reflect(-view, normal);
    var sky = sky_color(ray).rgb / max(camera.options.x, 0.001);
    if camera.viewport.z == 0.0 { sky = pow(max(sky, vec3(0.0)), vec3(2.2)); }
    let strength = camera.motion.y * select(1.0, 0.18, (v.flags & WEAPON_COAT) != 0u);
    return metal_finish(v.world, input, normal, surface, view, sky, strength, linear);
}
