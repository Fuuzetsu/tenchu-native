use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn particles_randomRange(&self, min: f32, max: f32) -> f32 {
        let r: f32 = (1.0f32 / 2147483648.0f32) * (self.rand() as f32);
        min + (r * (max - min))
    }
    pub(crate) fn randomBetween(&self, dst: i32, min: i32, max: i32) {
        let out: i32 = dst;
        let low: i32 = min;
        let high: i32 = max;
        self.write4(
            out,
            self.vec4(low) + self.random_vector() * (self.vec4(high) - self.vec4(low)),
        );
    }
    pub(crate) fn initParticle(&self, emitter: i32, index: i32) {
        let locals = self.locals(400);
        let mut effect: i32 = 0;
        let mut particle: i32 = 0;
        let mut settings: i32 = 0;
        let low = locals.at(0);
        let high = locals.at(16);
        let mut azimuth: f32 = 0.0f32;
        let mut angle: f32 = 0.0f32;
        let mut speed: f32 = 0.0f32;
        let mut start: f32 = 0.0f32;
        let mut parent: i32 = 0;
        let mut result: i32 = 0;
        let mut source: i32 = 0;
        let rotation = locals.at(32);
        let mut result2: i32 = 0;
        let mut first: i32 = 0;
        let mut second: i32 = 0;
        let mut result3: i32 = 0;
        let mut first2: i32 = 0;
        let mut second2: i32 = 0;
        let mut actor: i32 = 0;
        let mut result4: i32 = 0;
        let mut first3: i32 = 0;
        let mut second3: i32 = 0;
        let mut box_: i32 = 0;
        let mut result5: i32 = 0;
        let mut source2: i32 = 0;
        let mut result6: i32 = 0;
        let mut first4: i32 = 0;
        let mut second4: i32 = 0;
        let mut actor2: i32 = 0;
        let mut result7: i32 = 0;
        let mut source3: i32 = 0;
        let mut result8: i32 = 0;
        let mut first5: i32 = 0;
        let mut second5: i32 = 0;
        let mut actor3: i32 = 0;
        let axes = locals.at(96);
        let matrix = locals.at(160);
        let mut out: i32 = 0;
        let mut result9: i32 = 0;
        let mut first6: i32 = 0;
        let mut second6: i32 = 0;
        let mut actor4: i32 = 0;
        let axes2 = locals.at(224);
        let matrix2 = locals.at(288);
        let mut out2: i32 = 0;
        let mut result10: i32 = 0;
        let mut first7: i32 = 0;
        let mut second7: i32 = 0;
        let direction = locals.at(352);
        let mut actor5: i32 = 0;
        let mut result11: i32 = 0;
        let mut first8: i32 = 0;
        let mut second8: i32 = 0;
        let mut result12: i32 = 0;
        let mut first9: i32 = 0;
        let mut second9: i32 = 0;
        let mut result13: i32 = 0;
        let mut source4: i32 = 0;
        let mut v: i32 = 0;
        let mut v2: i32 = 0;
        let mut result14: i32 = 0;
        let mut first10: i32 = 0;
        let mut second10: i32 = 0;
        let mut parent2: i32 = 0;
        let mut result15: i32 = 0;
        let mut first11: i32 = 0;
        let mut second11: i32 = 0;
        let point = locals.at(368);
        let mut result16: i32 = 0;
        let mut source5: i32 = 0;
        let point2 = locals.at(384);
        let mut result17: i32 = 0;
        let mut source6: i32 = 0;
        effect = emitter;
        particle = (effect + field::Effect_particles) + index * 128;
        settings = data::effectTypes + (self.u16(effect + field::Effect_type) as i32) * 184;
        self.zeroVector(low);
        self.zeroVector(high);
        match self.u8(settings + field::EffectType_positionMode) as i32 {
            1 => {
                self.put_f32(
                    low + field::Vec4_x,
                    self.f32((settings + field::EffectType_positionMin) + field::EffectPoint_x),
                );
                self.put_f32(
                    low + field::Vec4_y,
                    self.f32((settings + field::EffectType_positionMin) + field::EffectPoint_y),
                );
                self.put_f32(
                    low + field::Vec4_z,
                    self.f32((settings + field::EffectType_positionMin) + field::EffectPoint_z),
                );
                self.put_f32(
                    high + field::Vec4_x,
                    self.f32((settings + field::EffectType_positionMax) + field::EffectPoint_x),
                );
                self.put_f32(
                    high + field::Vec4_y,
                    self.f32((settings + field::EffectType_positionMax) + field::EffectPoint_y),
                );
                self.put_f32(
                    high + field::Vec4_z,
                    self.f32((settings + field::EffectType_positionMax) + field::EffectPoint_z),
                );
                self.randomBetween(particle + field::Particle_position, low, high);
            }
            2 => {
                azimuth = self.particles_randomRange(0.0f32, 6.2831854820251465f32);
                self.put_f32(
                    (particle + field::Particle_position) + field::Vec4_x,
                    (azimuth as f32).cos()
                        * self.particles_randomRange(
                            self.f32(
                                (settings + field::EffectType_positionMin) + field::EffectPoint_x,
                            ),
                            self.f32(
                                (settings + field::EffectType_positionMax) + field::EffectPoint_x,
                            ),
                        ),
                );
                self.put_f32(
                    (particle + field::Particle_position) + field::Vec4_y,
                    self.particles_randomRange(
                        self.f32((settings + field::EffectType_positionMin) + field::EffectPoint_y),
                        self.f32((settings + field::EffectType_positionMax) + field::EffectPoint_y),
                    ),
                );
                self.put_f32(
                    (particle + field::Particle_position) + field::Vec4_z,
                    (azimuth as f32).sin()
                        * self.particles_randomRange(
                            self.f32(
                                (settings + field::EffectType_positionMin) + field::EffectPoint_z,
                            ),
                            self.f32(
                                (settings + field::EffectType_positionMax) + field::EffectPoint_z,
                            ),
                        ),
                );
                self.put_f32(
                    (particle + field::Particle_position) + field::Vec4_w,
                    0.0f32,
                );
            }
            3 => {
                self.put_f32(
                    (particle + field::Particle_position) + field::Vec4_x,
                    self.particles_randomRange(-1.0f32, 1.0f32),
                );
                self.put_f32(
                    (particle + field::Particle_position) + field::Vec4_y,
                    self.particles_randomRange(-1.0f32, 1.0f32),
                );
                self.put_f32(
                    (particle + field::Particle_position) + field::Vec4_z,
                    self.particles_randomRange(-1.0f32, 1.0f32),
                );
                self.put_f32(
                    (particle + field::Particle_position) + field::Vec4_w,
                    0.0f32,
                );
                self.normalizeInPlace(particle + field::Particle_position);
                {
                    let place = (particle + field::Particle_position) + field::Vec4_x;
                    self.put_f32(
                        place,
                        self.f32(place)
                            * self.particles_randomRange(
                                self.f32(
                                    (settings + field::EffectType_positionMin)
                                        + field::EffectPoint_x,
                                ),
                                self.f32(
                                    (settings + field::EffectType_positionMax)
                                        + field::EffectPoint_x,
                                ),
                            ),
                    );
                };
                {
                    let place = (particle + field::Particle_position) + field::Vec4_y;
                    self.put_f32(
                        place,
                        self.f32(place)
                            * self.particles_randomRange(
                                self.f32(
                                    (settings + field::EffectType_positionMin)
                                        + field::EffectPoint_y,
                                ),
                                self.f32(
                                    (settings + field::EffectType_positionMax)
                                        + field::EffectPoint_y,
                                ),
                            ),
                    );
                };
                {
                    let place = (particle + field::Particle_position) + field::Vec4_z;
                    self.put_f32(
                        place,
                        self.f32(place)
                            * self.particles_randomRange(
                                self.f32(
                                    (settings + field::EffectType_positionMin)
                                        + field::EffectPoint_z,
                                ),
                                self.f32(
                                    (settings + field::EffectType_positionMax)
                                        + field::EffectPoint_z,
                                ),
                            ),
                    );
                };
            }
            _ => {
                self.zeroVector(particle + field::Particle_position);
            }
        }
        let mut choice2 = self.u8(settings + field::EffectType_velocityMode) as i32;
        'cases2: loop {
            match choice2 {
                1 => {
                    self.put_f32(
                        low + field::Vec4_x,
                        self.f32((settings + field::EffectType_velocityMin) + field::EffectPoint_x),
                    );
                    self.put_f32(
                        low + field::Vec4_y,
                        self.f32((settings + field::EffectType_velocityMin) + field::EffectPoint_y),
                    );
                    self.put_f32(
                        low + field::Vec4_z,
                        self.f32((settings + field::EffectType_velocityMin) + field::EffectPoint_z),
                    );
                    self.put_f32(
                        high + field::Vec4_x,
                        self.f32((settings + field::EffectType_velocityMax) + field::EffectPoint_x),
                    );
                    self.put_f32(
                        high + field::Vec4_y,
                        self.f32((settings + field::EffectType_velocityMax) + field::EffectPoint_y),
                    );
                    self.put_f32(
                        high + field::Vec4_z,
                        self.f32((settings + field::EffectType_velocityMax) + field::EffectPoint_z),
                    );
                    self.randomBetween(particle + field::Particle_velocity, low, high);
                    break 'cases2;
                }
                2 => {
                    start = 0.0f32;
                    angle = self.effectRandom(start, 6.2831854820251465f32);
                    speed = self.effectRandom(
                        self.f32((settings + field::EffectType_velocityMin) + field::EffectPoint_x),
                        self.f32((settings + field::EffectType_velocityMax) + field::EffectPoint_x),
                    );
                    self.put_f32(
                        (particle + field::Particle_velocity) + field::Vec4_x,
                        speed * self.angleCos(angle),
                    );
                    self.put_f32(
                        (particle + field::Particle_velocity) + field::Vec4_y,
                        self.effectRandom(
                            self.f32(
                                (settings + field::EffectType_velocityMin) + field::EffectPoint_y,
                            ),
                            self.f32(
                                (settings + field::EffectType_velocityMax) + field::EffectPoint_y,
                            ),
                        ),
                    );
                    self.put_f32(
                        (particle + field::Particle_velocity) + field::Vec4_z,
                        speed * self.angleSin(angle),
                    );
                    self.put_f32(
                        (particle + field::Particle_velocity) + field::Vec4_w,
                        0.0f32,
                    );
                    break 'cases2;
                    choice2 = 4;
                    continue 'cases2;
                }
                4 => {
                    if (self.i32(effect + field::Effect_owner) != 0)
                        && ((self.i8(effect + field::Effect_attachment) as i32) == 4)
                    {
                        parent = self.i32(effect + field::Effect_owner);
                        'cycle3: loop {
                            result = particle + field::Particle_velocity;
                            source = ((parent + field::Effect_particles) + index * 128)
                                + field::Particle_velocity;
                            self.storeVector(result, source);
                            if !(0 != 0) {
                                break 'cycle3;
                            }
                        }
                    }
                    break 'cases2;
                }
                _ => {
                    self.zeroVector(particle + field::Particle_velocity);
                    break 'cases2;
                }
            }
            break;
        }
        match self.u8(settings + field::EffectType_accelerationMode) as i32 {
            1 => {
                self.put_f32(
                    low + field::Vec4_x,
                    self.f32((settings + field::EffectType_accelerationMin) + field::EffectPoint_x),
                );
                self.put_f32(
                    low + field::Vec4_y,
                    self.f32((settings + field::EffectType_accelerationMin) + field::EffectPoint_y),
                );
                self.put_f32(
                    low + field::Vec4_z,
                    self.f32((settings + field::EffectType_accelerationMin) + field::EffectPoint_z),
                );
                self.put_f32(
                    high + field::Vec4_x,
                    self.f32((settings + field::EffectType_accelerationMax) + field::EffectPoint_x),
                );
                self.put_f32(
                    high + field::Vec4_y,
                    self.f32((settings + field::EffectType_accelerationMax) + field::EffectPoint_y),
                );
                self.put_f32(
                    high + field::Vec4_z,
                    self.f32((settings + field::EffectType_accelerationMax) + field::EffectPoint_z),
                );
                self.randomBetween(particle + field::Particle_acceleration, low, high);
            }
            _ => {
                self.zeroVector(particle + field::Particle_acceleration);
            }
        }
        let mut choice5 = self.u8(settings + field::EffectType_transform) as i32;
        'cases5: loop {
            match choice5 {
                0 => {
                    break 'cases5;
                }
                1 => {
                    if ((((self.f32((effect + field::Effect_rotation) + field::Vec4_x) != 0.0f32)
                        as i32)
                        | ((self.f32((effect + field::Effect_rotation) + field::Vec4_y) != 0.0f32)
                            as i32))
                        | ((self.f32((effect + field::Effect_rotation) + field::Vec4_z) != 0.0f32)
                            as i32))
                        != 0
                    {
                        self.memset(rotation, 0, 64);
                        self.put_f32(rotation + 0, 1.0f32);
                        self.put_f32(rotation + 4, 0.0f32);
                        self.put_f32(rotation + 8, 0.0f32);
                        self.put_f32(rotation + 12, 0.0f32);
                        self.put_f32(rotation + 16, 0.0f32);
                        self.put_f32(rotation + 20, 1.0f32);
                        self.put_f32(rotation + 24, 0.0f32);
                        self.put_f32(rotation + 28, 0.0f32);
                        self.put_f32(rotation + 32, 0.0f32);
                        self.put_f32(rotation + 36, 0.0f32);
                        self.put_f32(rotation + 40, 1.0f32);
                        self.put_f32(rotation + 44, 0.0f32);
                        self.put_f32(rotation + 48, 0.0f32);
                        self.put_f32(rotation + 52, 0.0f32);
                        self.put_f32(rotation + 56, 0.0f32);
                        self.put_f32(rotation + 60, 1.0f32);
                        self.rotateMatrix(rotation, rotation, effect + field::Effect_rotation);
                        self.loadTransform(rotation);
                        self.transformInPlace(particle + field::Particle_position);
                        self.transformInPlace(particle + field::Particle_velocity);
                        self.transformInPlace(particle + field::Particle_acceleration);
                    }
                    'cycle6: loop {
                        result2 = particle + field::Particle_position;
                        first = particle + field::Particle_position;
                        second = effect + field::Effect_position;
                        self.addXYZ(result2, first, second);
                        if !(0 != 0) {
                            break 'cycle6;
                        }
                    }
                    break 'cases5;
                }
                2 => {
                    self.loadTransform(data::billboard);
                    self.transformInPlace(particle + field::Particle_position);
                    self.transformInPlace(particle + field::Particle_velocity);
                    self.transformInPlace(particle + field::Particle_acceleration);
                    'cycle7: loop {
                        result3 = particle + field::Particle_position;
                        first2 = particle + field::Particle_position;
                        second2 = data::effectEye;
                        self.addXYZ(result3, first2, second2);
                        if !(0 != 0) {
                            break 'cycle7;
                        }
                    }
                    break 'cases5;
                }
                3 => {
                    if (self.i32(effect + field::Effect_owner) != 0)
                        && ((self.i8(effect + field::Effect_attachment) as i32) == 1)
                    {
                        actor = self.i32(effect + field::Effect_owner);
                        self.jointPosition(
                            effect + field::Effect_position,
                            actor + field::Actor_model,
                            self.i8(effect + field::Effect_joint) as i32,
                        );
                        self.put_f32(
                            (effect + field::Effect_position) + field::Vec4_y,
                            -self.f32((effect + field::Effect_position) + field::Vec4_y),
                        );
                        self.put_f32(
                            (effect + field::Effect_position) + field::Vec4_z,
                            -self.f32((effect + field::Effect_position) + field::Vec4_z),
                        );
                        'cycle8: loop {
                            result4 = particle + field::Particle_position;
                            first3 = particle + field::Particle_position;
                            second3 = effect + field::Effect_position;
                            self.addXYZ(result4, first3, second3);
                            if !(0 != 0) {
                                break 'cycle8;
                            }
                        }
                    } else if (self.i32(effect + field::Effect_owner) != 0)
                        && ((self.i8(effect + field::Effect_attachment) as i32) == 2)
                    {
                        box_ = self.i32(effect + field::Effect_owner);
                        'cycle9: loop {
                            result5 = effect + field::Effect_position;
                            source2 = (box_ + 80) + field::Hitbox_position;
                            self.storeVector(result5, source2);
                            if !(0 != 0) {
                                break 'cycle9;
                            }
                        }
                        self.put_f32(
                            (effect + field::Effect_position) + field::Vec4_y,
                            -self.f32((effect + field::Effect_position) + field::Vec4_y),
                        );
                        self.put_f32(
                            (effect + field::Effect_position) + field::Vec4_z,
                            -self.f32((effect + field::Effect_position) + field::Vec4_z),
                        );
                        'cycle10: loop {
                            result6 = particle + field::Particle_position;
                            first4 = particle + field::Particle_position;
                            second4 = effect + field::Effect_position;
                            self.addXYZ(result6, first4, second4);
                            if !(0 != 0) {
                                break 'cycle10;
                            }
                        }
                    } else if (self.i32(effect + field::Effect_owner) != 0)
                        && ((self.i8(effect + field::Effect_attachment) as i32) == 3)
                    {
                        actor2 = self.i32(effect + field::Effect_owner);
                        'cycle11: loop {
                            result7 = effect + field::Effect_position;
                            source3 = (actor2 + 80) + field::Actor_collisionCenter;
                            self.storeVector(result7, source3);
                            if !(0 != 0) {
                                break 'cycle11;
                            }
                        }
                        self.put_f32(
                            (effect + field::Effect_position) + field::Vec4_y,
                            -self.f32((effect + field::Effect_position) + field::Vec4_y),
                        );
                        self.put_f32(
                            (effect + field::Effect_position) + field::Vec4_z,
                            -self.f32((effect + field::Effect_position) + field::Vec4_z),
                        );
                        'cycle12: loop {
                            result8 = particle + field::Particle_position;
                            first5 = particle + field::Particle_position;
                            second5 = effect + field::Effect_position;
                            self.addXYZ(result8, first5, second5);
                            if !(0 != 0) {
                                break 'cycle12;
                            }
                        }
                    }
                    break 'cases5;
                }
                4 => {
                    actor3 = self.i32(effect + field::Effect_owner);
                    if (actor3 != 0) && ((self.i8(effect + field::Effect_attachment) as i32) == 1) {
                        self.memset(axes, 0, 64);
                        self.put_f32(axes + 0, 1.0f32);
                        self.put_f32(axes + 4, 0.0f32);
                        self.put_f32(axes + 8, 0.0f32);
                        self.put_f32(axes + 12, 0.0f32);
                        self.put_f32(axes + 16, 0.0f32);
                        self.put_f32(axes + 20, -1.0f32);
                        self.put_f32(axes + 24, 0.0f32);
                        self.put_f32(axes + 28, 0.0f32);
                        self.put_f32(axes + 32, 0.0f32);
                        self.put_f32(axes + 36, 0.0f32);
                        self.put_f32(axes + 40, -1.0f32);
                        self.put_f32(axes + 44, 0.0f32);
                        self.put_f32(axes + 48, 0.0f32);
                        self.put_f32(axes + 52, 0.0f32);
                        self.put_f32(axes + 56, 0.0f32);
                        self.put_f32(axes + 60, 1.0f32);
                        self.jointPosition(
                            effect + field::Effect_position,
                            actor3 + field::Actor_model,
                            self.i8(effect + field::Effect_joint) as i32,
                        );
                        self.put_f32(
                            (effect + field::Effect_position) + field::Vec4_y,
                            -self.f32((effect + field::Effect_position) + field::Vec4_y),
                        );
                        self.put_f32(
                            (effect + field::Effect_position) + field::Vec4_z,
                            -self.f32((effect + field::Effect_position) + field::Vec4_z),
                        );
                        self.jointMatrix(
                            matrix,
                            actor3 + field::Actor_model,
                            self.i8(effect + field::Effect_joint) as i32,
                            0,
                        );
                        out = matrix;
                        self.multiplyMatrices(out, axes, matrix);
                        self.loadTransform(matrix);
                        self.transformInPlace(particle + field::Particle_position);
                        self.transformInPlace(particle + field::Particle_velocity);
                        self.transformInPlace(particle + field::Particle_acceleration);
                        'cycle13: loop {
                            result9 = particle + field::Particle_position;
                            first6 = particle + field::Particle_position;
                            second6 = effect + field::Effect_position;
                            self.addXYZ(result9, first6, second6);
                            if !(0 != 0) {
                                break 'cycle13;
                            }
                        }
                        {
                            let place = ((matrix + field::Matrix_column) + 48) + field::Vec4_x;
                            self.put_f32(
                                place,
                                self.f32(place)
                                    + self.f32((effect + field::Effect_position) + field::Vec4_x),
                            );
                        };
                        {
                            let place = ((matrix + field::Matrix_column) + 48) + field::Vec4_y;
                            self.put_f32(
                                place,
                                self.f32(place)
                                    + self.f32((effect + field::Effect_position) + field::Vec4_y),
                            );
                        };
                        {
                            let place = ((matrix + field::Matrix_column) + 48) + field::Vec4_z;
                            self.put_f32(
                                place,
                                self.f32(place)
                                    + self.f32((effect + field::Effect_position) + field::Vec4_z),
                            );
                        };
                    }
                    break 'cases5;
                    choice5 = 5;
                    continue 'cases5;
                }
                5 => {
                    actor4 = self.i32(effect + field::Effect_owner);
                    if (actor4 != 0) && ((self.i8(effect + field::Effect_attachment) as i32) == 1) {
                        self.memset(axes2, 0, 64);
                        self.put_f32(axes2 + 0, 1.0f32);
                        self.put_f32(axes2 + 4, 0.0f32);
                        self.put_f32(axes2 + 8, 0.0f32);
                        self.put_f32(axes2 + 12, 0.0f32);
                        self.put_f32(axes2 + 16, 0.0f32);
                        self.put_f32(axes2 + 20, -1.0f32);
                        self.put_f32(axes2 + 24, 0.0f32);
                        self.put_f32(axes2 + 28, 0.0f32);
                        self.put_f32(axes2 + 32, 0.0f32);
                        self.put_f32(axes2 + 36, 0.0f32);
                        self.put_f32(axes2 + 40, -1.0f32);
                        self.put_f32(axes2 + 44, 0.0f32);
                        self.put_f32(axes2 + 48, 0.0f32);
                        self.put_f32(axes2 + 52, 0.0f32);
                        self.put_f32(axes2 + 56, 0.0f32);
                        self.put_f32(axes2 + 60, 1.0f32);
                        self.jointMatrix(
                            matrix2,
                            actor4 + field::Actor_model,
                            self.i8(effect + field::Effect_joint) as i32,
                            0,
                        );
                        out2 = matrix2;
                        self.multiplyMatrices(out2, axes2, matrix2);
                        self.loadTransform(matrix2);
                        self.transformInPlace(particle + field::Particle_position);
                        self.transformInPlace(particle + field::Particle_velocity);
                        self.transformInPlace(particle + field::Particle_acceleration);
                        'cycle14: loop {
                            result10 = particle + field::Particle_position;
                            first7 = particle + field::Particle_position;
                            second7 = effect + field::Effect_position;
                            self.addXYZ(result10, first7, second7);
                            if !(0 != 0) {
                                break 'cycle14;
                            }
                        }
                        {
                            let place = ((matrix2 + field::Matrix_column) + 48) + field::Vec4_x;
                            self.put_f32(
                                place,
                                self.f32(place)
                                    + self.f32((effect + field::Effect_position) + field::Vec4_x),
                            );
                        };
                        {
                            let place = ((matrix2 + field::Matrix_column) + 48) + field::Vec4_y;
                            self.put_f32(
                                place,
                                self.f32(place)
                                    + self.f32((effect + field::Effect_position) + field::Vec4_y),
                            );
                        };
                        {
                            let place = ((matrix2 + field::Matrix_column) + 48) + field::Vec4_z;
                            self.put_f32(
                                place,
                                self.f32(place)
                                    + self.f32((effect + field::Effect_position) + field::Vec4_z),
                            );
                        };
                    }
                    break 'cases5;
                    choice5 = 6;
                    continue 'cases5;
                }
                6 => {
                    if (self.i32(effect + field::Effect_owner) != 0)
                        && ((self.i8(effect + field::Effect_attachment) as i32) == 1)
                    {
                        actor5 = self.i32(effect + field::Effect_owner);
                        self.jointPosition(
                            direction,
                            actor5 + field::Actor_model,
                            self.i8(effect + field::Effect_joint) as i32,
                        );
                        self.put_f32(
                            direction + field::Vec4_y,
                            -self.f32(direction + field::Vec4_y),
                        );
                        self.put_f32(
                            direction + field::Vec4_z,
                            -self.f32(direction + field::Vec4_z),
                        );
                        'cycle15: loop {
                            result11 = particle + field::Particle_position;
                            first8 = particle + field::Particle_position;
                            second8 = direction;
                            self.addXYZ(result11, first8, second8);
                            if !(0 != 0) {
                                break 'cycle15;
                            }
                        }
                        'cycle16: loop {
                            result12 = direction;
                            first9 = effect + field::Effect_position;
                            second9 = direction;
                            self.subtractXYZ(result12, first9, second9);
                            if !(0 != 0) {
                                break 'cycle16;
                            }
                        }
                        'cycle17: loop {
                            result13 = direction;
                            source4 = direction;
                            self.normalizeXYZ(result13, source4);
                            if !(0 != 0) {
                                break 'cycle17;
                            }
                        }
                        if ((self.u16(effect + field::Effect_type) as i32) == 48)
                            || ((self.u16(effect + field::Effect_type) as i32) == 49)
                        {
                            v = direction;
                            self.scaleVectorXYZ(v, 0.10000000149011612f32);
                        } else {
                            v2 = direction;
                            self.scaleVectorXYZ(v2, 4.0f32);
                        }
                        'cycle18: loop {
                            result14 = particle + field::Particle_velocity;
                            first10 = particle + field::Particle_velocity;
                            second10 = direction;
                            self.addXYZ(result14, first10, second10);
                            if !(0 != 0) {
                                break 'cycle18;
                            }
                        }
                    }
                    break 'cases5;
                }
                7 => {
                    if (self.i32(effect + field::Effect_owner) != 0)
                        && ((self.i8(effect + field::Effect_attachment) as i32) == 4)
                    {
                        parent2 = self.i32(effect + field::Effect_owner);
                        'cycle19: loop {
                            result15 = particle + field::Particle_position;
                            first11 = particle + field::Particle_position;
                            second11 = ((parent2 + field::Effect_particles) + index * 128)
                                + field::Particle_position;
                            self.addXYZ(result15, first11, second11);
                            if !(0 != 0) {
                                break 'cycle19;
                            }
                        }
                    }
                    break 'cases5;
                }
                _ => {}
            }
            break;
        }
        self.put_f32(
            low + field::Vec4_x,
            self.f32((settings + field::EffectType_sizeMin) + field::EffectSize_x),
        );
        self.put_f32(
            low + field::Vec4_y,
            self.f32((settings + field::EffectType_sizeMin) + field::EffectSize_y),
        );
        self.put_f32(low + field::Vec4_z, 0.0f32);
        self.put_f32(
            high + field::Vec4_x,
            self.f32((settings + field::EffectType_sizeMax) + field::EffectSize_x),
        );
        self.put_f32(
            high + field::Vec4_y,
            self.f32((settings + field::EffectType_sizeMax) + field::EffectSize_y),
        );
        self.put_f32(high + field::Vec4_z, 0.0f32);
        self.randomBetween(particle + field::Particle_size, low, high);
        self.put_f32(
            low + field::Vec4_x,
            self.f32((settings + field::EffectType_finalSizeMin) + field::EffectSize_x),
        );
        self.put_f32(
            low + field::Vec4_y,
            self.f32((settings + field::EffectType_finalSizeMin) + field::EffectSize_y),
        );
        self.put_f32(
            high + field::Vec4_x,
            self.f32((settings + field::EffectType_finalSizeMax) + field::EffectSize_x),
        );
        self.put_f32(
            high + field::Vec4_y,
            self.f32((settings + field::EffectType_finalSizeMax) + field::EffectSize_y),
        );
        self.randomBetween(particle + field::Particle_sizeStep, low, high);
        {
            let place = (particle + field::Particle_sizeStep) + field::Vec4_x;
            self.put_f32(
                place,
                self.f32(place) - self.f32((particle + field::Particle_size) + field::Vec4_x),
            );
        };
        {
            let place = (particle + field::Particle_sizeStep) + field::Vec4_y;
            self.put_f32(
                place,
                self.f32(place) - self.f32((particle + field::Particle_size) + field::Vec4_y),
            );
        };
        if self.u8(settings + field::EffectType_square) != 0 {
            self.put_f32(
                (particle + field::Particle_size) + field::Vec4_y,
                self.f32((particle + field::Particle_size) + field::Vec4_x),
            );
            self.put_f32(
                (particle + field::Particle_sizeStep) + field::Vec4_y,
                self.f32((particle + field::Particle_sizeStep) + field::Vec4_x),
            );
        }
        self.zeroVector(particle + field::Particle_rotation);
        self.zeroVector(particle + field::Particle_spin);
        match self.u8(settings + field::EffectType_spinMode) as i32 {
            1 => {
                self.put_f32(
                    (particle + field::Particle_spin) + field::Vec4_z,
                    self.effectRandom(
                        self.f32(settings + field::EffectType_spinMin),
                        self.f32(settings + field::EffectType_spinMax),
                    ),
                );
            }
            2 => {
                self.put_f32(
                    (particle + field::Particle_rotation) + field::Vec4_z,
                    self.effectRandom(
                        self.f32(settings + field::EffectType_spinMin),
                        self.f32(settings + field::EffectType_spinMax),
                    ),
                );
            }
            3 => {
                self.put_f32(
                    low + field::Vec4_x,
                    self.f32(settings + field::EffectType_spinMin),
                );
                self.put_f32(
                    low + field::Vec4_y,
                    self.f32(settings + field::EffectType_spinMin),
                );
                self.put_f32(
                    low + field::Vec4_z,
                    self.f32(settings + field::EffectType_spinMin),
                );
                self.put_f32(
                    high + field::Vec4_x,
                    self.f32(settings + field::EffectType_spinMax),
                );
                self.put_f32(
                    high + field::Vec4_y,
                    self.f32(settings + field::EffectType_spinMax),
                );
                self.put_f32(
                    high + field::Vec4_z,
                    self.f32(settings + field::EffectType_spinMax),
                );
                self.randomBetween(particle + field::Particle_spin, low, high);
            }
            _ => {}
        }
        self.put_i16(particle + field::Particle_age, 0);
        self.put_i16(
            particle + field::Particle_life,
            self.effectRandom(
                self.i16(settings + field::EffectType_minLife) as f32,
                self.i16(settings + field::EffectType_maxLife) as f32,
            ) as i16,
        );
        self.put_u16(
            particle + field::Particle_u0,
            ((((self.u8(settings + field::EffectType_u) as u32) as f32) / 256.0f32) * 32768.0f32)
                as u16,
        );
        self.put_u16(
            particle + field::Particle_v0,
            ((((self.u8(settings + field::EffectType_v) as u32) as f32) / 256.0f32) * 32768.0f32)
                as u16,
        );
        self.put_u16(
            particle + field::Particle_u1,
            (((((self.u8(settings + field::EffectType_u) as i32)
                + (self.u8(settings + field::EffectType_width) as i32)) as f32)
                / 256.0f32)
                * 32768.0f32) as u16,
        );
        self.put_u16(
            particle + field::Particle_v1,
            (((((self.u8(settings + field::EffectType_v) as i32)
                + (self.u8(settings + field::EffectType_height) as i32)) as f32)
                / 256.0f32)
                * 32768.0f32) as u16,
        );
        self.put_u8(
            particle + field::Particle_alpha,
            self.u8((settings + field::EffectType_start) + field::EffectColor_alpha),
        );
        self.put_u8(
            particle + field::Particle_blue,
            self.u8((settings + field::EffectType_start) + field::EffectColor_blue),
        );
        self.put_u8(
            particle + field::Particle_green,
            self.u8((settings + field::EffectType_start) + field::EffectColor_green),
        );
        self.put_u8(
            particle + field::Particle_red,
            self.u8((settings + field::EffectType_start) + field::EffectColor_red),
        );
        if !(self.i16(settings + field::EffectType_resizeFrames) != 0) {
            {
                let place = (particle + field::Particle_sizeStep) + field::Vec4_x;
                self.put_f32(
                    place,
                    self.f32(place) / ((self.i16(particle + field::Particle_life) as i32) as f32),
                );
            };
            {
                let place = (particle + field::Particle_sizeStep) + field::Vec4_y;
                self.put_f32(
                    place,
                    self.f32(place) / ((self.i16(particle + field::Particle_life) as i32) as f32),
                );
            };
        } else {
            {
                let place = (particle + field::Particle_sizeStep) + field::Vec4_x;
                self.put_f32(
                    place,
                    self.f32(place)
                        / ((self.i16(settings + field::EffectType_resizeFrames) as i32) as f32),
                );
            };
            {
                let place = (particle + field::Particle_sizeStep) + field::Vec4_y;
                self.put_f32(
                    place,
                    self.f32(place)
                        / ((self.i16(settings + field::EffectType_resizeFrames) as i32) as f32),
                );
            };
        }
        let mut choice21 = self.u8(settings + field::EffectType_ground) as i32;
        'cases21: loop {
            match choice21 {
                1 => {
                    'cycle22: loop {
                        result16 = point;
                        source5 = particle + field::Particle_position;
                        self.storeVector(result16, source5);
                        if !(0 != 0) {
                            break 'cycle22;
                        }
                    }
                    self.put_f32(
                        point + field::Vec4_y,
                        -self.f32(point + field::Vec4_y) - 50.0f32,
                    );
                    self.put_f32(point + field::Vec4_z, -self.f32(point + field::Vec4_z));
                    self.put_f32(
                        (particle + field::Particle_position) + field::Vec4_y,
                        1.5f32 - self.terrainHeight(point, 0, 0xfffffff, 0),
                    );
                    break 'cases21;
                    choice21 = 2;
                    continue 'cases21;
                }
                2 => {
                    'cycle23: loop {
                        result17 = point2;
                        source6 = particle + field::Particle_position;
                        self.storeVector(result17, source6);
                        if !(0 != 0) {
                            break 'cycle23;
                        }
                    }
                    self.put_f32(
                        point2 + field::Vec4_y,
                        -self.f32(point2 + field::Vec4_y) - 50.0f32,
                    );
                    self.put_f32(point2 + field::Vec4_z, -self.f32(point2 + field::Vec4_z));
                    self.put_f32(
                        (particle + field::Particle_position) + field::Vec4_y,
                        10.0f32 - self.terrainHeight(point2, 0, 0xfffffff, 0),
                    );
                    break 'cases21;
                }
                _ => {}
            }
            break;
        }
    }
}
