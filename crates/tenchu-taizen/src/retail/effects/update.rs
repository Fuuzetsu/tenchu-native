use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn updateEffect(&self, effect: i32) {
        let locals = self.locals(112);
        let mut settings: i32 = 0;
        let mut i: i32 = 0;
        let mut p: i32 = 0;
        let delta = locals.at(0);
        let mut to: f32 = 0.0f32;
        let mut from: f32 = 0.0f32;
        let mut opacity: f32 = 0.0f32;
        let mut distance: f32 = 0.0f32;
        let mut limit: f32 = 0.0f32;
        let mut fade: f32 = 0.0f32;
        let mut result: i32 = 0;
        let mut first: i32 = 0;
        let mut second: i32 = 0;
        let mut result2: i32 = 0;
        let mut first2: i32 = 0;
        let mut second2: i32 = 0;
        let mut drag: f32 = 0.0f32;
        let mut result3: i32 = 0;
        let mut source: i32 = 0;
        let mut j: i32 = 0;
        let mut item: i32 = 0;
        let mut result4: i32 = 0;
        let mut source2: i32 = 0;
        let mut result5: i32 = 0;
        let mut source3: i32 = 0;
        let mut sine: f32 = 0.0f32;
        let mut cosine: f32 = 0.0f32;
        let mut x: f32 = 0.0f32;
        let mut result6: i32 = 0;
        let mut first3: i32 = 0;
        let mut second3: i32 = 0;
        let mut result7: i32 = 0;
        let mut first4: i32 = 0;
        let mut second4: i32 = 0;
        let mut result8: i32 = 0;
        let mut first5: i32 = 0;
        let mut second5: i32 = 0;
        let mut result9: i32 = 0;
        let mut first6: i32 = 0;
        let mut second6: i32 = 0;
        let mut drag2: f32 = 0.0f32;
        let mut result10: i32 = 0;
        let mut source4: i32 = 0;
        let mut result11: i32 = 0;
        let mut first7: i32 = 0;
        let mut second7: i32 = 0;
        let mut result12: i32 = 0;
        let mut first8: i32 = 0;
        let mut second8: i32 = 0;
        let mut decay: f32 = 0.0f32;
        let mut result13: i32 = 0;
        let mut first9: i32 = 0;
        let mut second9: i32 = 0;
        let mut result14: i32 = 0;
        let mut source5: i32 = 0;
        let mut remaining: f32 = 0.0f32;
        let mut result15: i32 = 0;
        let mut first10: i32 = 0;
        let mut second10: i32 = 0;
        let mut frame: i32 = 0;
        let start = locals.at(16);
        let middle = locals.at(32);
        let end = locals.at(48);
        let mut progress: f32 = 0.0f32;
        let mut lastWeight: f32 = 0.0f32;
        let mut firstWeight: f32 = 0.0f32;
        let mut lastWeight2: f32 = 0.0f32;
        let mut firstWeight2: f32 = 0.0f32;
        let start2 = locals.at(64);
        let middle2 = locals.at(80);
        let end2 = locals.at(96);
        let mut progress2: f32 = 0.0f32;
        let mut lastWeight3: f32 = 0.0f32;
        let mut firstWeight3: f32 = 0.0f32;
        let mut lastWeight4: f32 = 0.0f32;
        let mut firstWeight4: f32 = 0.0f32;
        let mut frame2: u8 = 0;
        let mut u: u16 = 0;
        let mut v: u16 = 0;
        let mut frames: f32 = 0.0f32;
        let mut frame3: u8 = 0;
        let mut u2: u16 = 0;
        let mut v2: u16 = 0;
        let mut frames2: f32 = 0.0f32;
        let mut frame4: u8 = 0;
        let mut u3: u16 = 0;
        let mut v3: u16 = 0;
        let mut frame5: u8 = 0;
        let mut u4: u16 = 0;
        let mut v4: u16 = 0;
        let mut done: i32 = 0;
        let mut particle: i32 = 0;
        settings = data::effectTypes + (self.u16(effect + field::Effect_type) as i32) * 184;
        opacity = 1.0f32;
        if (self.u32(data::stageExitFlags) & 1) != 0 {
            self.releaseEffect(effect);
            return;
        }
        match self.i8(effect + field::Effect_attachment) as i32 {
            1 => {
                if (self.i32(effect + field::Effect_owner) != 0)
                    && ((self.actionChanges(effect + field::Effect_action) & 48) != 0)
                {
                    self.releaseEffect(effect);
                    return;
                }
            }
            2 => {
                if (self.i32(effect + field::Effect_owner) != 0)
                    && (self.itemFinished(self.i32(effect + field::Effect_owner)) != 0)
                {
                    self.releaseEffect(effect);
                    return;
                }
            }
            3 => {
                if (self.i32(effect + field::Effect_owner) != 0)
                    && (self.flyingHitStopping(self.i32(effect + field::Effect_owner)) != 0)
                {
                    self.releaseEffect(effect);
                    return;
                }
            }
            _ => {}
        }
        match self.u16(effect + field::Effect_type) as i32 {
            83 => {
                if !(self.actorAilments(self.i32(effect + field::Effect_owner)) != 0) {
                    self.releaseEffect(effect);
                    return;
                }
            }
            86 | 87 => {
                if self.actorEffectInactive(self.i32(effect + field::Effect_owner)) != 0 {
                    self.releaseEffect(effect);
                    return;
                }
            }
            _ => {}
        }
        match self.u16(effect + field::Effect_id) as i32 {
            76 | 77 | 78 | 79 | 80 | 81 | 82 | 83 | 84 | 85 | 86 | 87 | 88 | 89 | 90 => {
                if (self.i32(effect + field::Effect_owner) != 0)
                    && ((self.u32(self.i32(effect + field::Effect_owner) + field::Actor_pressed)
                        & 0x20000)
                        != 0)
                {
                    self.releaseEffect(effect);
                    return;
                }
            }
            _ => {}
        }
        if self.f32(settings + field::EffectType_range) != 0.0f32 {
            distance =
                self.distanceSquaredXZ(effect + field::Effect_position, data::effectPlayerPosition);
            limit = self.f32(settings + field::EffectType_range)
                * self.f32(settings + field::EffectType_range);
            if distance > limit {
                return;
            }
            fade = 0.699999988079071f32 * limit;
            if distance > fade {
                opacity = (limit - distance) / (limit - fade);
            }
        }
        i = 0;
        'cycle4: while i < (self.u8(settings + field::EffectType_count) as i32) {
            p = (effect + field::Effect_particles) + i * 128;
            self.put_i16(
                p + field::Particle_age,
                self.i16(p + field::Particle_age).wrapping_add(1),
            );
            if (self.i16(p + field::Particle_age) as i32) <= 0 {
                if !(self.i16(p + field::Particle_age) != 0) {
                    self.initParticle(effect, i);
                }
                i = i.wrapping_add(1);
                continue 'cycle4;
            }
            if (self.i16(p + field::Particle_age) as i32)
                > (self.i16(p + field::Particle_life) as i32)
            {
                if !(self.i16(effect + field::Effect_duration) != 0) {
                    i = i.wrapping_add(1);
                    continue 'cycle4;
                }
                self.initParticle(effect, i);
                self.put_i16(p + field::Particle_age, 1);
            }
            match self.u8(settings + field::EffectType_motionMode) as i32 {
                0 => {
                    'cycle6: loop {
                        result = p + field::Particle_position;
                        first = p + field::Particle_position;
                        second = p + field::Particle_velocity;
                        self.addXYZ(result, first, second);
                        if !(0 != 0) {
                            break 'cycle6;
                        }
                    }
                    'cycle7: loop {
                        result2 = p + field::Particle_velocity;
                        first2 = p + field::Particle_velocity;
                        second2 = p + field::Particle_acceleration;
                        self.addXYZ(result2, first2, second2);
                        if !(0 != 0) {
                            break 'cycle7;
                        }
                    }
                    drag = self.f32(settings + field::EffectType_drag);
                    'cycle8: loop {
                        result3 = p + field::Particle_velocity;
                        source = p + field::Particle_velocity;
                        self.scaleXYZ(result3, drag, source);
                        if !(0 != 0) {
                            break 'cycle8;
                        }
                    }
                    {
                        let place = (p + field::Particle_velocity) + field::Vec4_y;
                        self.put_f32(
                            place,
                            self.f32(place) - self.f32(settings + field::EffectType_gravity),
                        );
                    };
                }
                1 => {
                    if ((i == 0) && (self.i32(effect + field::Effect_owner) != 0))
                        && ((self.i8(effect + field::Effect_attachment) as i32) == 2)
                    {
                        item = self.i32(effect + field::Effect_owner);
                        j = (self.u8(settings + field::EffectType_count) as i32) - 1;
                        'cycle9: while j > 0 {
                            'cycle10: loop {
                                result4 = ((effect + field::Effect_particles) + j * 128)
                                    + field::Particle_position;
                                source2 = ((effect + field::Effect_particles) + (j - 1) * 128)
                                    + field::Particle_position;
                                self.storeVector(result4, source2);
                                if !(0 != 0) {
                                    break 'cycle10;
                                }
                            }
                            j = j.wrapping_sub(1);
                        }
                        'cycle11: loop {
                            result5 =
                                ((effect + field::Effect_particles) + 0) + field::Particle_position;
                            source3 =
                                ((item + field::HeldObject_hit) + 80) + field::Hitbox_position;
                            self.storeVector(result5, source3);
                            if !(0 != 0) {
                                break 'cycle11;
                            }
                        }
                        self.put_f32(
                            (((effect + field::Effect_particles) + 0) + field::Particle_position)
                                + field::Vec4_y,
                            -self.f32(
                                (((effect + field::Effect_particles) + 0)
                                    + field::Particle_position)
                                    + field::Vec4_y,
                            ),
                        );
                        self.put_f32(
                            (((effect + field::Effect_particles) + 0) + field::Particle_position)
                                + field::Vec4_z,
                            -self.f32(
                                (((effect + field::Effect_particles) + 0)
                                    + field::Particle_position)
                                    + field::Vec4_z,
                            ),
                        );
                    }
                }
                2 => {
                    sine = self.angleSin(self.f32((p + field::Particle_spin) + field::Vec4_z));
                    cosine = self.angleCos(self.f32((p + field::Particle_spin) + field::Vec4_z));
                    'cycle12: loop {
                        result6 = delta;
                        first3 = p + field::Particle_position;
                        second3 = effect + field::Effect_position;
                        self.subtractXYZ(result6, first3, second3);
                        if !(0 != 0) {
                            break 'cycle12;
                        }
                    }
                    x = (cosine * self.f32(delta + field::Vec4_x))
                        - (sine * self.f32(delta + field::Vec4_z));
                    self.put_f32(
                        delta + field::Vec4_z,
                        (sine * self.f32(delta + field::Vec4_x))
                            + (cosine * self.f32(delta + field::Vec4_z)),
                    );
                    self.put_f32(delta + field::Vec4_x, x);
                    'cycle13: loop {
                        result7 = p + field::Particle_position;
                        first4 = delta;
                        second4 = effect + field::Effect_position;
                        self.addXYZ(result7, first4, second4);
                        if !(0 != 0) {
                            break 'cycle13;
                        }
                    }
                    'cycle14: loop {
                        result8 = p + field::Particle_position;
                        first5 = p + field::Particle_position;
                        second5 = p + field::Particle_velocity;
                        self.addXYZ(result8, first5, second5);
                        if !(0 != 0) {
                            break 'cycle14;
                        }
                    }
                    'cycle15: loop {
                        result9 = p + field::Particle_velocity;
                        first6 = p + field::Particle_velocity;
                        second6 = p + field::Particle_acceleration;
                        self.addXYZ(result9, first6, second6);
                        if !(0 != 0) {
                            break 'cycle15;
                        }
                    }
                    drag2 = self.f32(settings + field::EffectType_drag);
                    'cycle16: loop {
                        result10 = p + field::Particle_velocity;
                        source4 = p + field::Particle_velocity;
                        self.scaleXYZ(result10, drag2, source4);
                        if !(0 != 0) {
                            break 'cycle16;
                        }
                    }
                    {
                        let place = (p + field::Particle_velocity) + field::Vec4_y;
                        self.put_f32(
                            place,
                            self.f32(place) - self.f32(settings + field::EffectType_gravity),
                        );
                    };
                }
                _ => {}
            }
            if self.f32(settings + field::EffectType_wind) != 0.0f32 {
                self.sampleWind(delta, p + field::Particle_position);
                self.scaleVectorXYZ(delta, self.f32(settings + field::EffectType_wind));
                self.put_f32(delta + field::Vec4_y, -self.f32(delta + field::Vec4_y));
                self.put_f32(delta + field::Vec4_z, -self.f32(delta + field::Vec4_z));
                'cycle17: loop {
                    result11 = p + field::Particle_position;
                    first7 = p + field::Particle_position;
                    second7 = delta;
                    self.addXYZ(result11, first7, second7);
                    if !(0 != 0) {
                        break 'cycle17;
                    }
                }
            }
            match self.u8(settings + field::EffectType_spinMode) as i32 {
                1 => {
                    self.put_f32(
                        (p + field::Particle_rotation) + field::Vec4_z,
                        self.wrapDoubleAngle(
                            self.f32((p + field::Particle_rotation) + field::Vec4_z)
                                + self.f32((p + field::Particle_spin) + field::Vec4_z),
                        ),
                    );
                }
                2 => {}
                3 => {
                    self.put_f32(
                        (p + field::Particle_rotation) + field::Vec4_x,
                        self.wrapDoubleAngle(
                            self.f32((p + field::Particle_rotation) + field::Vec4_x)
                                + self.f32((p + field::Particle_spin) + field::Vec4_x),
                        ),
                    );
                    self.put_f32(
                        (p + field::Particle_rotation) + field::Vec4_y,
                        self.wrapDoubleAngle(
                            self.f32((p + field::Particle_rotation) + field::Vec4_y)
                                + self.f32((p + field::Particle_spin) + field::Vec4_y),
                        ),
                    );
                    self.put_f32(
                        (p + field::Particle_rotation) + field::Vec4_z,
                        self.wrapDoubleAngle(
                            self.f32((p + field::Particle_rotation) + field::Vec4_z)
                                + self.f32((p + field::Particle_spin) + field::Vec4_z),
                        ),
                    );
                }
                _ => {}
            }
            let mut choice19 = self.u8(settings + field::EffectType_sizeMode) as i32;
            'cases19: loop {
                match choice19 {
                    1 => {
                        'cycle20: loop {
                            result12 = p + field::Particle_size;
                            first8 = p + field::Particle_size;
                            second8 = p + field::Particle_sizeStep;
                            self.addXYZ(result12, first8, second8);
                            if !(0 != 0) {
                                break 'cycle20;
                            }
                        }
                        break 'cases19;
                    }
                    2 => {
                        'cycle21: loop {
                            result13 = p + field::Particle_size;
                            first9 = p + field::Particle_size;
                            second9 = p + field::Particle_sizeStep;
                            self.addXYZ(result13, first9, second9);
                            if !(0 != 0) {
                                break 'cycle21;
                            }
                        }
                        decay = self.f32(settings + field::EffectType_sizeDecay);
                        'cycle22: loop {
                            result14 = p + field::Particle_sizeStep;
                            source5 = p + field::Particle_sizeStep;
                            self.scaleXYZ(result14, decay, source5);
                            if !(0 != 0) {
                                break 'cycle22;
                            }
                        }
                        break 'cases19;
                        choice19 = 3;
                        continue 'cases19;
                    }
                    3 => {
                        if (self.i16(p + field::Particle_age) as i32)
                            == (self.i16(settings + field::EffectType_resizeFrames) as i32)
                        {
                            remaining = ((self.i16(p + field::Particle_life) as i32)
                                - (self.i16(p + field::Particle_age) as i32))
                                as f32;
                            self.put_f32(
                                (p + field::Particle_sizeStep) + field::Vec4_x,
                                -self.f32((p + field::Particle_size) + field::Vec4_x) / remaining,
                            );
                            self.put_f32(
                                (p + field::Particle_sizeStep) + field::Vec4_y,
                                -self.f32((p + field::Particle_size) + field::Vec4_y) / remaining,
                            );
                        }
                        'cycle23: loop {
                            result15 = p + field::Particle_size;
                            first10 = p + field::Particle_size;
                            second10 = p + field::Particle_sizeStep;
                            self.addXYZ(result15, first10, second10);
                            if !(0 != 0) {
                                break 'cycle23;
                            }
                        }
                        break 'cases19;
                    }
                    _ => {}
                }
                break;
            }
            let mut choice24 = self.u8(settings + field::EffectType_colorMode) as i32;
            'cases24: loop {
                match choice24 {
                    1 => {
                        to = (self.i16(p + field::Particle_age) as f32)
                            / ((self.i16(p + field::Particle_life) as i32) as f32);
                        from = 1.0f32 - to;
                        self.put_u8(
                            p + field::Particle_red,
                            ((((self
                                .u8((settings + field::EffectType_start) + field::EffectColor_red)
                                as i32) as f32)
                                * from)
                                + (((self
                                    .u8((settings + field::EffectType_end) + field::EffectColor_red)
                                    as i32) as f32)
                                    * to)) as u8,
                        );
                        self.put_u8(
                            p + field::Particle_green,
                            ((((self
                                .u8((settings + field::EffectType_start) + field::EffectColor_green)
                                as i32) as f32)
                                * from)
                                + (((self
                                    .u8((settings + field::EffectType_end)
                                        + field::EffectColor_green)
                                    as i32) as f32)
                                    * to)) as u8,
                        );
                        self.put_u8(
                            p + field::Particle_blue,
                            ((((self
                                .u8((settings + field::EffectType_start) + field::EffectColor_blue)
                                as i32) as f32)
                                * from)
                                + (((self
                                    .u8((settings + field::EffectType_end)
                                        + field::EffectColor_blue)
                                    as i32) as f32)
                                    * to)) as u8,
                        );
                        self.put_u8(
                            p + field::Particle_alpha,
                            ((((self
                                .u8((settings + field::EffectType_start) + field::EffectColor_alpha)
                                as i32) as f32)
                                * from)
                                + (((self
                                    .u8((settings + field::EffectType_end)
                                        + field::EffectColor_alpha)
                                    as i32) as f32)
                                    * to)) as u8,
                        );
                        break 'cases24;
                    }
                    2 => {
                        if (self.i16(p + field::Particle_age) as i32)
                            <= (self.i16(settings + field::EffectType_colorFrames) as i32)
                        {
                            to = (self.i16(p + field::Particle_age) as f32)
                                / ((self.i16(settings + field::EffectType_colorFrames) as i32)
                                    as f32);
                            from = 1.0f32 - to;
                        } else {
                            from = (((self.i16(p + field::Particle_age) as i32)
                                - (self.i16(settings + field::EffectType_colorFrames) as i32))
                                as f32)
                                / (((self.i16(p + field::Particle_life) as i32)
                                    - (self.i16(settings + field::EffectType_colorFrames) as i32))
                                    as f32);
                            to = 1.0f32 - from;
                        }
                        self.put_u8(
                            p + field::Particle_red,
                            ((((self
                                .u8((settings + field::EffectType_start) + field::EffectColor_red)
                                as i32) as f32)
                                * from)
                                + (((self
                                    .u8((settings + field::EffectType_end) + field::EffectColor_red)
                                    as i32) as f32)
                                    * to)) as u8,
                        );
                        self.put_u8(
                            p + field::Particle_green,
                            ((((self
                                .u8((settings + field::EffectType_start) + field::EffectColor_green)
                                as i32) as f32)
                                * from)
                                + (((self
                                    .u8((settings + field::EffectType_end)
                                        + field::EffectColor_green)
                                    as i32) as f32)
                                    * to)) as u8,
                        );
                        self.put_u8(
                            p + field::Particle_blue,
                            ((((self
                                .u8((settings + field::EffectType_start) + field::EffectColor_blue)
                                as i32) as f32)
                                * from)
                                + (((self
                                    .u8((settings + field::EffectType_end)
                                        + field::EffectColor_blue)
                                    as i32) as f32)
                                    * to)) as u8,
                        );
                        self.put_u8(
                            p + field::Particle_alpha,
                            ((((self
                                .u8((settings + field::EffectType_start) + field::EffectColor_alpha)
                                as i32) as f32)
                                * from)
                                + (((self
                                    .u8((settings + field::EffectType_end)
                                        + field::EffectColor_alpha)
                                    as i32) as f32)
                                    * to)) as u8,
                        );
                        break 'cases24;
                    }
                    3 => {
                        to = (((self.i16(p + field::Particle_age) as i32)
                            % ((self.i16(settings + field::EffectType_colorFrames) as i32) + 1))
                            as f32)
                            / ((self.i16(settings + field::EffectType_colorFrames) as i32) as f32);
                        from = 1.0f32 - to;
                        self.put_u8(
                            p + field::Particle_red,
                            ((((self
                                .u8((settings + field::EffectType_start) + field::EffectColor_red)
                                as i32) as f32)
                                * from)
                                + (((self
                                    .u8((settings + field::EffectType_end) + field::EffectColor_red)
                                    as i32) as f32)
                                    * to)) as u8,
                        );
                        self.put_u8(
                            p + field::Particle_green,
                            ((((self
                                .u8((settings + field::EffectType_start) + field::EffectColor_green)
                                as i32) as f32)
                                * from)
                                + (((self
                                    .u8((settings + field::EffectType_end)
                                        + field::EffectColor_green)
                                    as i32) as f32)
                                    * to)) as u8,
                        );
                        self.put_u8(
                            p + field::Particle_blue,
                            ((((self
                                .u8((settings + field::EffectType_start) + field::EffectColor_blue)
                                as i32) as f32)
                                * from)
                                + (((self
                                    .u8((settings + field::EffectType_end)
                                        + field::EffectColor_blue)
                                    as i32) as f32)
                                    * to)) as u8,
                        );
                        self.put_u8(
                            p + field::Particle_alpha,
                            ((((self
                                .u8((settings + field::EffectType_start) + field::EffectColor_alpha)
                                as i32) as f32)
                                * from)
                                + (((self
                                    .u8((settings + field::EffectType_end)
                                        + field::EffectColor_alpha)
                                    as i32) as f32)
                                    * to)) as u8,
                        );
                        break 'cases24;
                    }
                    4 => {
                        frame = (self.i16(p + field::Particle_age) as i32)
                            % ((self.i16(settings + field::EffectType_colorFrames) as i32) * 2);
                        if frame >= (self.i16(settings + field::EffectType_colorFrames) as i32) {
                            frame = ((self.i16(settings + field::EffectType_colorFrames) as i32)
                                * 2)
                                - frame;
                        }
                        to = (frame as f32)
                            / ((self.i16(settings + field::EffectType_colorFrames) as i32) as f32);
                        from = 1.0f32 - to;
                        self.put_u8(
                            p + field::Particle_red,
                            ((((self
                                .u8((settings + field::EffectType_start) + field::EffectColor_red)
                                as i32) as f32)
                                * from)
                                + (((self
                                    .u8((settings + field::EffectType_end) + field::EffectColor_red)
                                    as i32) as f32)
                                    * to)) as u8,
                        );
                        self.put_u8(
                            p + field::Particle_green,
                            ((((self
                                .u8((settings + field::EffectType_start) + field::EffectColor_green)
                                as i32) as f32)
                                * from)
                                + (((self
                                    .u8((settings + field::EffectType_end)
                                        + field::EffectColor_green)
                                    as i32) as f32)
                                    * to)) as u8,
                        );
                        self.put_u8(
                            p + field::Particle_blue,
                            ((((self
                                .u8((settings + field::EffectType_start) + field::EffectColor_blue)
                                as i32) as f32)
                                * from)
                                + (((self
                                    .u8((settings + field::EffectType_end)
                                        + field::EffectColor_blue)
                                    as i32) as f32)
                                    * to)) as u8,
                        );
                        self.put_u8(
                            p + field::Particle_alpha,
                            ((((self
                                .u8((settings + field::EffectType_start) + field::EffectColor_alpha)
                                as i32) as f32)
                                * from)
                                + (((self
                                    .u8((settings + field::EffectType_end)
                                        + field::EffectColor_alpha)
                                    as i32) as f32)
                                    * to)) as u8,
                        );
                        break 'cases24;
                        choice24 = 5;
                        continue 'cases24;
                    }
                    5 => {
                        self.memset(start, 0, 16);
                        self.put_f32(start + 0, 128.0f32);
                        self.put_f32(start + 4, 0.0f32);
                        self.put_f32(start + 8, 0.0f32);
                        self.put_f32(start + 12, 255.0f32);
                        self.memset(middle, 0, 16);
                        self.put_f32(middle + 0, 0.0f32);
                        self.put_f32(middle + 4, 128.0f32);
                        self.put_f32(middle + 8, 0.0f32);
                        self.put_f32(middle + 12, 255.0f32);
                        self.memset(end, 0, 16);
                        self.put_f32(end + 0, 16.0f32);
                        self.put_f32(end + 4, 32.0f32);
                        self.put_f32(end + 8, 64.0f32);
                        self.put_f32(end + 12, 0.0f32);
                        progress = (self.i16(p + field::Particle_age) as f32)
                            / ((self.i16(p + field::Particle_life) as i32) as f32);
                        if progress < 0.5f32 {
                            lastWeight = progress * 2.0f32;
                            firstWeight = 1.0f32 - lastWeight;
                            self.put_u8(
                                p + field::Particle_red,
                                ((self.f32(start + field::Vec4_x) * firstWeight)
                                    + (self.f32(middle + field::Vec4_x) * lastWeight))
                                    as u8,
                            );
                            self.put_u8(
                                p + field::Particle_green,
                                ((self.f32(start + field::Vec4_y) * firstWeight)
                                    + (self.f32(middle + field::Vec4_y) * lastWeight))
                                    as u8,
                            );
                            self.put_u8(
                                p + field::Particle_blue,
                                ((self.f32(start + field::Vec4_z) * firstWeight)
                                    + (self.f32(middle + field::Vec4_z) * lastWeight))
                                    as u8,
                            );
                            self.put_u8(
                                p + field::Particle_alpha,
                                ((self.f32(start + field::Vec4_w) * firstWeight)
                                    + (self.f32(middle + field::Vec4_w) * lastWeight))
                                    as u8,
                            );
                        } else {
                            lastWeight2 = (progress - 0.5f32) * 2.0f32;
                            firstWeight2 = 1.0f32 - lastWeight2;
                            self.put_u8(
                                p + field::Particle_red,
                                ((self.f32(middle + field::Vec4_x) * firstWeight2)
                                    + (self.f32(end + field::Vec4_x) * lastWeight2))
                                    as u8,
                            );
                            self.put_u8(
                                p + field::Particle_green,
                                ((self.f32(middle + field::Vec4_y) * firstWeight2)
                                    + (self.f32(end + field::Vec4_y) * lastWeight2))
                                    as u8,
                            );
                            self.put_u8(
                                p + field::Particle_blue,
                                ((self.f32(middle + field::Vec4_z) * firstWeight2)
                                    + (self.f32(end + field::Vec4_z) * lastWeight2))
                                    as u8,
                            );
                            self.put_u8(
                                p + field::Particle_alpha,
                                ((self.f32(middle + field::Vec4_w) * firstWeight2)
                                    + (self.f32(end + field::Vec4_w) * lastWeight2))
                                    as u8,
                            );
                        }
                        break 'cases24;
                        choice24 = 6;
                        continue 'cases24;
                    }
                    6 => {
                        self.memset(start2, 0, 16);
                        self.put_f32(start2 + 0, 32.0f32);
                        self.put_f32(start2 + 4, 32.0f32);
                        self.put_f32(start2 + 8, 148.0f32);
                        self.put_f32(start2 + 12, 0.0f32);
                        self.memset(middle2, 0, 16);
                        self.put_f32(middle2 + 0, 148.0f32);
                        self.put_f32(middle2 + 4, 16.0f32);
                        self.put_f32(middle2 + 8, 148.0f32);
                        self.put_f32(middle2 + 12, 255.0f32);
                        self.memset(end2, 0, 16);
                        self.put_f32(end2 + 0, 64.0f32);
                        self.put_f32(end2 + 4, 120.0f32);
                        self.put_f32(end2 + 8, 16.0f32);
                        self.put_f32(end2 + 12, 0.0f32);
                        progress2 = (self.i16(p + field::Particle_age) as f32)
                            / ((self.i16(p + field::Particle_life) as i32) as f32);
                        if progress2 < 0.5f32 {
                            lastWeight3 = progress2 * 2.0f32;
                            firstWeight3 = 1.0f32 - lastWeight3;
                            self.put_u8(
                                p + field::Particle_red,
                                ((self.f32(start2 + field::Vec4_x) * firstWeight3)
                                    + (self.f32(middle2 + field::Vec4_x) * lastWeight3))
                                    as u8,
                            );
                            self.put_u8(
                                p + field::Particle_green,
                                ((self.f32(start2 + field::Vec4_y) * firstWeight3)
                                    + (self.f32(middle2 + field::Vec4_y) * lastWeight3))
                                    as u8,
                            );
                            self.put_u8(
                                p + field::Particle_blue,
                                ((self.f32(start2 + field::Vec4_z) * firstWeight3)
                                    + (self.f32(middle2 + field::Vec4_z) * lastWeight3))
                                    as u8,
                            );
                            self.put_u8(
                                p + field::Particle_alpha,
                                ((self.f32(start2 + field::Vec4_w) * firstWeight3)
                                    + (self.f32(middle2 + field::Vec4_w) * lastWeight3))
                                    as u8,
                            );
                        } else {
                            lastWeight4 = (progress2 - 0.5f32) * 2.0f32;
                            firstWeight4 = 1.0f32 - lastWeight4;
                            self.put_u8(
                                p + field::Particle_red,
                                ((self.f32(middle2 + field::Vec4_x) * firstWeight4)
                                    + (self.f32(end2 + field::Vec4_x) * lastWeight4))
                                    as u8,
                            );
                            self.put_u8(
                                p + field::Particle_green,
                                ((self.f32(middle2 + field::Vec4_y) * firstWeight4)
                                    + (self.f32(end2 + field::Vec4_y) * lastWeight4))
                                    as u8,
                            );
                            self.put_u8(
                                p + field::Particle_blue,
                                ((self.f32(middle2 + field::Vec4_z) * firstWeight4)
                                    + (self.f32(end2 + field::Vec4_z) * lastWeight4))
                                    as u8,
                            );
                            self.put_u8(
                                p + field::Particle_alpha,
                                ((self.f32(middle2 + field::Vec4_w) * firstWeight4)
                                    + (self.f32(end2 + field::Vec4_w) * lastWeight4))
                                    as u8,
                            );
                        }
                        break 'cases24;
                    }
                    _ => {
                        self.put_u8(
                            p + field::Particle_alpha,
                            self
                                .u8(
                                    (settings + field::EffectType_start)
                                        + field::EffectColor_alpha,
                                ),
                        );
                        break 'cases24;
                    }
                }
                break;
            }
            if (self.i16(p + field::Particle_age) as i32)
                < (self.i16(settings + field::EffectType_fadeIn) as i32)
            {
                {
                    let place = p + field::Particle_alpha;
                    self.put_u8(
                        place,
                        ((self.u8(place) as f32)
                            * ((self.i16(p + field::Particle_age) as f32)
                                / ((self.i16(settings + field::EffectType_fadeIn) as i32) as f32)))
                            as u8,
                    );
                };
            }
            if ((self.i16(p + field::Particle_life) as i32)
                - (self.i16(p + field::Particle_age) as i32))
                < (self.i16(settings + field::EffectType_fadeOut) as i32)
            {
                {
                    let place = p + field::Particle_alpha;
                    self.put_u8(
                        place,
                        ((self.u8(place) as f32)
                            * ((((self.i16(p + field::Particle_life) as i32)
                                - (self.i16(p + field::Particle_age) as i32))
                                as f32)
                                / ((self.i16(settings + field::EffectType_fadeOut) as i32) as f32)))
                            as u8,
                    );
                };
            }
            {
                let place = p + field::Particle_alpha;
                self.put_u8(place, ((self.u8(place) as f32) * opacity) as u8);
            };
            match self.u8(settings + field::EffectType_animation) as i32 {
                1 => {
                    if ((self.i16(p + field::Particle_age) as i32)
                        % (self.u8(settings + field::EffectType_frameTime) as i32))
                        == 0
                    {
                        frame2 = (if ((self.i16(p + field::Particle_age) as i32)
                            / (self.u8(settings + field::EffectType_frameTime) as i32))
                            < (((self.u8(settings + field::EffectType_columns) as i32)
                                * (self.u8(settings + field::EffectType_rows) as i32))
                                - 1)
                        {
                            (self.i16(p + field::Particle_age) as i32)
                                / (self.u8(settings + field::EffectType_frameTime) as i32)
                        } else {
                            ((self.u8(settings + field::EffectType_columns) as i32)
                                * (self.u8(settings + field::EffectType_rows) as i32))
                                - 1
                        }) as u8;
                        u = ((self.u8(settings + field::EffectType_u) as i32)
                            + ((self.u8(settings + field::EffectType_width) as i32)
                                * ((frame2 as i32)
                                    % (self.u8(settings + field::EffectType_columns) as i32))))
                            as u16;
                        v = ((self.u8(settings + field::EffectType_v) as i32)
                            + ((self.u8(settings + field::EffectType_height) as i32)
                                * (((frame2 as i32)
                                    / (self.u8(settings + field::EffectType_columns) as i32))
                                    % (self.u8(settings + field::EffectType_rows) as i32))))
                            as u16;
                        self.put_u16(
                            p + field::Particle_u0,
                            ((((u as i32) as f32) / 256.0f32) * 32768.0f32) as u16,
                        );
                        self.put_u16(
                            p + field::Particle_v0,
                            ((((v as i32) as f32) / 256.0f32) * 32768.0f32) as u16,
                        );
                        self.put_u16(
                            p + field::Particle_u1,
                            (((((u as i32) + (self.u8(settings + field::EffectType_width) as i32))
                                as f32)
                                / 256.0f32)
                                * 32768.0f32) as u16,
                        );
                        self.put_u16(
                            p + field::Particle_v1,
                            (((((v as i32) + (self.u8(settings + field::EffectType_height) as i32))
                                as f32)
                                / 256.0f32)
                                * 32768.0f32) as u16,
                        );
                    }
                }
                2 => {
                    if ((self.i16(p + field::Particle_age) as i32)
                        % (self.u8(settings + field::EffectType_frameTime) as i32))
                        == 0
                    {
                        frames = ((self.u8(settings + field::EffectType_columns) as i32)
                            * (self.u8(settings + field::EffectType_rows) as i32))
                            as f32;
                        frame3 = self.effectRandom(0.0f32, frames) as u8;
                        u2 = ((self.u8(settings + field::EffectType_u) as i32)
                            + ((self.u8(settings + field::EffectType_width) as i32)
                                * ((frame3 as i32)
                                    % (self.u8(settings + field::EffectType_columns) as i32))))
                            as u16;
                        v2 = ((self.u8(settings + field::EffectType_v) as i32)
                            + ((self.u8(settings + field::EffectType_height) as i32)
                                * (((frame3 as i32)
                                    / (self.u8(settings + field::EffectType_columns) as i32))
                                    % (self.u8(settings + field::EffectType_rows) as i32))))
                            as u16;
                        self.put_u16(
                            p + field::Particle_u0,
                            ((((u2 as i32) as f32) / 256.0f32) * 32768.0f32) as u16,
                        );
                        self.put_u16(
                            p + field::Particle_v0,
                            ((((v2 as i32) as f32) / 256.0f32) * 32768.0f32) as u16,
                        );
                        self.put_u16(
                            p + field::Particle_u1,
                            (((((u2 as i32) + (self.u8(settings + field::EffectType_width) as i32))
                                as f32)
                                / 256.0f32)
                                * 32768.0f32) as u16,
                        );
                        self.put_u16(
                            p + field::Particle_v1,
                            (((((v2 as i32) + (self.u8(settings + field::EffectType_height) as i32))
                                as f32)
                                / 256.0f32)
                                * 32768.0f32) as u16,
                        );
                    }
                }
                3 => {
                    if (self.i16(p + field::Particle_age) as i32) == 1 {
                        frames2 = ((self.u8(settings + field::EffectType_columns) as i32)
                            * (self.u8(settings + field::EffectType_rows) as i32))
                            as f32;
                        frame4 = self.effectRandom(0.0f32, frames2) as u8;
                        u3 = ((self.u8(settings + field::EffectType_u) as i32)
                            + ((self.u8(settings + field::EffectType_width) as i32)
                                * ((frame4 as i32)
                                    % (self.u8(settings + field::EffectType_columns) as i32))))
                            as u16;
                        v3 = ((self.u8(settings + field::EffectType_v) as i32)
                            + ((self.u8(settings + field::EffectType_height) as i32)
                                * (((frame4 as i32)
                                    / (self.u8(settings + field::EffectType_columns) as i32))
                                    % (self.u8(settings + field::EffectType_rows) as i32))))
                            as u16;
                        self.put_u16(
                            p + field::Particle_u0,
                            ((((u3 as i32) as f32) / 256.0f32) * 32768.0f32) as u16,
                        );
                        self.put_u16(
                            p + field::Particle_v0,
                            ((((v3 as i32) as f32) / 256.0f32) * 32768.0f32) as u16,
                        );
                        self.put_u16(
                            p + field::Particle_u1,
                            (((((u3 as i32) + (self.u8(settings + field::EffectType_width) as i32))
                                as f32)
                                / 256.0f32)
                                * 32768.0f32) as u16,
                        );
                        self.put_u16(
                            p + field::Particle_v1,
                            (((((v3 as i32) + (self.u8(settings + field::EffectType_height) as i32))
                                as f32)
                                / 256.0f32)
                                * 32768.0f32) as u16,
                        );
                    }
                }
                4 => {
                    if ((self.i16(p + field::Particle_age) as i32)
                        % (self.u8(settings + field::EffectType_frameTime) as i32))
                        == 0
                    {
                        frame5 = (((self.i16(p + field::Particle_age) as i32)
                            / (self.u8(settings + field::EffectType_frameTime) as i32))
                            % ((self.u8(settings + field::EffectType_columns) as i32)
                                * (self.u8(settings + field::EffectType_rows) as i32)))
                            as u8;
                        u4 = ((self.u8(settings + field::EffectType_u) as i32)
                            + ((self.u8(settings + field::EffectType_width) as i32)
                                * ((frame5 as i32)
                                    % (self.u8(settings + field::EffectType_columns) as i32))))
                            as u16;
                        v4 = ((self.u8(settings + field::EffectType_v) as i32)
                            + ((self.u8(settings + field::EffectType_height) as i32)
                                * (((frame5 as i32)
                                    / (self.u8(settings + field::EffectType_columns) as i32))
                                    % (self.u8(settings + field::EffectType_rows) as i32))))
                            as u16;
                        self.put_u16(
                            p + field::Particle_u0,
                            ((((u4 as i32) as f32) / 256.0f32) * 32768.0f32) as u16,
                        );
                        self.put_u16(
                            p + field::Particle_v0,
                            ((((v4 as i32) as f32) / 256.0f32) * 32768.0f32) as u16,
                        );
                        self.put_u16(
                            p + field::Particle_u1,
                            (((((u4 as i32) + (self.u8(settings + field::EffectType_width) as i32))
                                as f32)
                                / 256.0f32)
                                * 32768.0f32) as u16,
                        );
                        self.put_u16(
                            p + field::Particle_v1,
                            (((((v4 as i32) + (self.u8(settings + field::EffectType_height) as i32))
                                as f32)
                                / 256.0f32)
                                * 32768.0f32) as u16,
                        );
                    }
                }
                _ => {}
            }
            i = i.wrapping_add(1);
        }
        match self.u8(settings + field::EffectType_soundMode) as i32 {
            1 => {
                if (self.i16(((effect + field::Effect_particles) + 0) + field::Particle_age) as i32)
                    == (self.u8(settings + field::EffectType_soundFrame) as i32)
                {
                    match self.u8(settings + field::EffectType_sound) as i32 {
                        0 => {
                            self.playSound(30, 4095, 4095);
                        }
                        1 => {
                            self.playSound(17, 4095, 4095);
                        }
                        2 => {
                            self.playSound(16, 4095, 4095);
                        }
                        3 => {
                            self.playSound(32, 4095, 4095);
                        }
                        4 => {
                            self.playSound(31, 4095, 4095);
                        }
                        5 => {
                            self.playSound(31, 4095, 4095);
                        }
                        6 => {
                            self.playSound(36, 4095, 4095);
                        }
                        7 => {
                            self.playSound(17, 4095, 4095);
                        }
                        8 => {
                            self.playSound(21, 4095, 4095);
                        }
                        9 => {
                            self.playSound(77, 4095, 4095);
                        }
                        10 => {
                            self.playSound(9, 4095, 4095);
                        }
                        11 => {
                            self.playSound(62, 4095, 4095);
                        }
                        12 => {
                            self.playSound(18, 4095, 4095);
                        }
                        _ => {}
                    }
                }
            }
            2 => {}
            _ => {}
        }
        self.drawEffect(effect);
        if (self.i16(effect + field::Effect_duration) as i32) < 0 {
            return;
        }
        if (self.i16(effect + field::Effect_duration) as i32) > 0 {
            self.put_i16(
                effect + field::Effect_duration,
                self.i16(effect + field::Effect_duration).wrapping_sub(1),
            );
        } else {
            done = 1;
            i = 0;
            'cycle28: while i < (self.u8(settings + field::EffectType_count) as i32) {
                particle = (effect + field::Effect_particles) + i * 128;
                if (self.i16(particle + field::Particle_age) as i32)
                    <= (self.i16(particle + field::Particle_life) as i32)
                {
                    done = 0;
                    break 'cycle28;
                }
                i = i.wrapping_add(1);
            }
            if done != 0 {
                self.releaseEffect(effect);
            }
        }
    }
}
