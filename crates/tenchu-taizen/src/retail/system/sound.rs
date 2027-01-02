use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn playVoice(&self, id: u32, voice: u8, left: i32, right: i32) -> i32 {
        let locals = self.locals(16);
        let params = locals.at(0);
        if (voice as i32) > (24 - 1) {
            return 0;
        }
        self.put_u16(params + field::Local_pitch, 941);
        self.startSound(
            (id as u16) as i32,
            voice as i32,
            (left as u16) as u32,
            (right as u16) as u32,
            941,
        );
        voice as i32
    }
    pub(crate) fn playSound(&self, id: u32, left: i32, right: i32) -> i32 {
        let mut voice: u8 = 0;
        if !({
            voice = self.allocateVoice(id);
            voice
        } != 0)
        {
            return 0;
        }
        self.playVoice(id, voice, left, right)
    }
    pub(crate) fn stopAllVoices(&self) {
        let mut i: i32 = 0;
        'cycle1: while i < 24 {
            self.sceSasSetKeyOff(i);
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn waitForVoices(&self) {
        'cycle1: loop {
            if (self.sceSasGetEndFlag() & 0xffffff) == 0xffffff {
                break 'cycle1;
            }
            self.sceDisplayWaitVblank();
            self.sceDisplayWaitVblankCB();
        }
    }
    pub(crate) fn markSoundReady(&self) {
        self.put_i8(data::soundReady, 1);
    }
    pub(crate) fn isSoundReady(&self) -> i32 {
        self.i8(data::soundReady) as i32
    }
    pub(crate) fn updateVoiceMask(&self) {
        let mut i: i32 = 0;
        self.put_u32(data::endedVoices, self.sceSasGetEndFlag());
        self.put_u32(data::voiceMask, self.u32(data::endedVoices) ^ 0xffffff);
        i = 0;
        'cycle1: while i < 24 {
            if (self.i8(data::voiceState + i) as i32) > 0 {
                {
                    let place = data::voiceState + i;
                    self.put_i8(place, self.i8(place).wrapping_sub(1));
                };
            }
            if self.i8(data::voiceState + i) != 0 {
                {
                    let place = data::voiceMask;
                    self.put_u32(
                        place,
                        self.u32(place) | ((1 as i32).wrapping_shl(i as u32) as u32),
                    );
                };
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn setSoundLevel(&self, volume: u8) {
        self.put_u8(data::soundLevel, volume);
    }
    pub(crate) fn startActorLoop(&self, id: u32, actor: i32) -> u8 {
        let mut voice: u8 = 0;
        let mut loop_: i32 = 0;
        let mut position: i32 = 0;
        if !({
            voice = self.allocateVoice(id);
            voice
        } != 0)
        {
            return 0;
        }
        loop_ = self.createTask(
            data::startVoiceLoop,
            0x7d00,
            96,
            0,
            3,
            data::loopName,
            data::cleanupVoiceLoop,
            data::cleanupVoiceLoop,
            0,
        );
        position = loop_ + field::LoopSound_position;
        self.storeVector(position, (actor + 80) + field::Actor_collisionCenter);
        self.put_i32(loop_ + field::LoopSound_actor, actor);
        self.put_u16(loop_ + field::LoopSound_id, id as u16);
        self.put_u8(loop_ + field::LoopSound_voice, voice);
        self.put_i8(loop_ + field::LoopSound_stopping, 0);
        self.put_i32(data::voiceParams + (voice as i32) * 4, loop_);
        voice
    }
    pub(crate) fn stopActorLoop(&self, voice: u8) {
        if self.i32(data::voiceParams + (voice as i32) * 4) != 0 {
            self.put_i8(
                self.i32(data::voiceParams + (voice as i32) * 4) + field::LoopSound_stopping,
                1,
            );
        }
    }
    pub(crate) fn copyLoopPosition(&self, dst: i32, actor: i32) {
        let position: i32 = (actor + 80) + field::Actor_collisionCenter;
        self.storeVector(dst, position);
    }
    pub(crate) fn startVoiceLoop(&self, task: i32) {
        let locals = self.locals(16);
        let mut loop_: i32 = 0;
        let mut left: u16 = 0;
        let mut right: u16 = 0;
        let mut volume: f32 = 0.0f32;
        let mut angle: f32 = 0.0f32;
        let mut distance: f32 = 0.0f32;
        let position = locals.at(0);
        loop_ = task;
        self.loadTransform(data::viewMatrix);
        self.transformVector(position, loop_ + field::LoopSound_position);
        self.put_f32(
            loop_ + field::LoopSound_angle,
            self.wrapDoubleAngle(
                1.5707963705062866f32
                    + self
                        .f32(position + field::Vec4_x)
                        .atan2(self.f32(position + field::Vec4_z)),
            ),
        );
        angle = 0.5f32 * self.f32(loop_ + field::LoopSound_angle);
        if !(self.i32(data::primaryPlayer) != 0) {
            if (self.i8(data::voiceState + (self.u8(loop_ + field::LoopSound_voice) as i32) * 1)
                as i32)
                > 0
            {
                self.put_i8(
                    data::voiceState + (self.u8(loop_ + field::LoopSound_voice) as i32) * 1,
                    0,
                );
            }
            self.endTask(loop_ + field::LoopSound_task);
            return;
        }
        self.copyLoopPosition(position, self.i32(data::primaryPlayer));
        {
            let place = position + field::Vec4_y;
            self.put_f32(
                place,
                self.f32(place)
                    + self.f32((self.i32(data::primaryPlayer) + 80) + field::Actor_collisionOffset),
            );
        };
        distance = self
            .squareRoot(self.distanceSquaredXYZ(position, loop_ + field::LoopSound_position))
            - 150.0f32;
        if distance < 0.0f32 {
            distance = 0.0f32;
        }
        volume = 4095.0f32 - (8.0f32 * distance);
        left = (((2.0f32 * (volume * self.angleCos(angle))) as u16) as i32).wrapping_shr(1) as u16;
        right = (((2.0f32 * (volume * self.angleSin(angle))) as u16) as i32).wrapping_shr(1) as u16;
        self.playVoiceLoop(
            self.u16(loop_ + field::LoopSound_id),
            self.u8(loop_ + field::LoopSound_voice),
            left,
            right,
        );
        self.put_i32(
            (loop_ + field::LoopSound_task) + field::Task_update,
            data::updateVoiceLoop,
        );
    }
    pub(crate) fn setLoopVolume(&self, voice: u8, left: u16, right: u16) {
        if ((voice as i32) <= (24 - 1))
            && ((self.i8(data::voiceState + (voice as i32) * 1) as i32) != 0)
        {
            self.sceSasSetVolume(
                voice as i32,
                ((left as i32) * (self.u8(data::soundLevel) as i32)) / 100,
                ((right as i32) * (self.u8(data::soundLevel) as i32)) / 100,
                ((left as i32) * (self.u8(data::soundLevel) as i32)) / 100,
                ((right as i32) * (self.u8(data::soundLevel) as i32)) / 100,
            );
        }
    }
    pub(crate) fn updateVoiceLoop(&self, task: i32) {
        let locals = self.locals(16);
        let mut loop_: i32 = 0;
        let mut left: u16 = 0;
        let mut right: u16 = 0;
        let mut volume: f32 = 0.0f32;
        let mut angle: f32 = 0.0f32;
        let mut distance: f32 = 0.0f32;
        let position = locals.at(0);
        loop_ = task;
        if self.i8(loop_ + field::LoopSound_stopping) != 0 {
            self.cleanupVoiceLoop(loop_ + field::LoopSound_task);
            return;
        }
        if self.i32(loop_ + field::LoopSound_actor) != 0 {
            if ((self.u16(
                (self.i32(loop_ + field::LoopSound_actor) + field::Actor_task) + field::Task_state,
            ) as i32)
                & 0x8000)
                != 0
            {
                self.copyLoopPosition(
                    loop_ + field::LoopSound_position,
                    self.i32(loop_ + field::LoopSound_actor),
                );
            } else {
                self.put_i32(loop_ + field::LoopSound_actor, 0);
            }
        }
        self.loadTransform(data::viewMatrix);
        self.transformVector(position, loop_ + field::LoopSound_position);
        angle = self.wrapAngle(
            (1.5707963705062866f32
                + self
                    .f32(position + field::Vec4_x)
                    .atan2(self.f32(position + field::Vec4_z)))
                - self.f32(loop_ + field::LoopSound_angle),
        );
        if angle < (-5.0f32 * 0.01745329238474369f32) {
            angle = -5.0f32 * 0.01745329238474369f32;
        }
        if angle > (5.0f32 * 0.01745329238474369f32) {
            angle = 5.0f32 * 0.01745329238474369f32;
        }
        self.put_f32(
            loop_ + field::LoopSound_angle,
            self.wrapDoubleAngle(self.f32(loop_ + field::LoopSound_angle) + angle),
        );
        angle = 0.5f32 * self.f32(loop_ + field::LoopSound_angle);
        if !(self.i32(data::primaryPlayer) != 0) {
            if (self.i8(data::voiceState + (self.u8(loop_ + field::LoopSound_voice) as i32) * 1)
                as i32)
                > 0
            {
                self.put_i8(
                    data::voiceState + (self.u8(loop_ + field::LoopSound_voice) as i32) * 1,
                    0,
                );
            }
            self.endTask(loop_ + field::LoopSound_task);
            return;
        }
        self.copyLoopPosition(position, self.i32(data::primaryPlayer));
        {
            let place = position + field::Vec4_y;
            self.put_f32(
                place,
                self.f32(place)
                    + self.f32((self.i32(data::primaryPlayer) + 80) + field::Actor_collisionOffset),
            );
        };
        distance = self
            .squareRoot(self.distanceSquaredXYZ(position, loop_ + field::LoopSound_position))
            - 150.0f32;
        if distance < 0.0f32 {
            distance = 0.0f32;
        }
        volume = 4095.0f32 - (8.0f32 * distance);
        left = (((2.0f32 * (volume * self.angleCos(angle))) as u16) as i32).wrapping_shr(1) as u16;
        right = (((2.0f32 * (volume * self.angleSin(angle))) as u16) as i32).wrapping_shr(1) as u16;
        self.setLoopVolume(self.u8(loop_ + field::LoopSound_voice), left, right);
    }
    pub(crate) fn playVoiceLoop(&self, id: u16, voice: u8, left: u16, right: u16) -> i32 {
        let mut result: i32 = 0;
        if (voice as i32) <= (24 - 1) {
            self.put_i8(data::voiceState + (voice as i32) * 1, -1);
        }
        if (voice as i32) <= (24 - 1) {
            self.startLoopingSound(id as i32, voice as i32, left as u32, right as u32, 941);
            result = voice as i32;
        } else {
            result = 0
        }
        result
    }
    pub(crate) fn releaseVoice(&self, voice: u8) {
        if (voice as i32) <= (24 - 1) {
            self.put_i8(data::voiceState + (voice as i32) * 1, 0);
        }
    }
    pub(crate) fn cleanupVoiceLoop(&self, task: i32) -> i32 {
        let loop_: i32 = task;
        let voice: u8 = self.u8(loop_ + field::LoopSound_voice);
        if (voice as i32) <= (24 - 1) {
            self.releaseVoice(voice);
            self.sceSasSetKeyOff(voice as i32);
        }
        self.endTask(task);
        1
    }
    pub(crate) fn soundVolumes(&self, position: i32, left: i32, right: i32) -> f32 {
        let locals = self.locals(32);
        let mut distance: f32 = 0.0f32;
        let mut angle: f32 = 0.0f32;
        let pan = locals.at(0);
        let mut volume: f32 = 0.0f32;
        let mut behind: i32 = 0;
        let mut rightVolume: u16 = 0;
        let delta = locals.at(16);
        let mut direction: i32 = 0;
        distance = self.squareRoot(self.distanceSquaredXYZ(
            position + field::SoundPosition_listener,
            position + field::SoundPosition_source,
        ));
        direction = delta;
        self.subtractXYZ(
            direction,
            position + field::SoundPosition_listener,
            position + field::SoundPosition_source,
        );
        if distance < 150.0f32 {
            self.put_u16(left, 4095);
            self.put_u16(right, 4095);
            return distance;
        }
        angle = self
            .f32(delta + field::Vec4_x)
            .atan2(self.f32(delta + field::Vec4_z))
            - self.f32(position + field::SoundPosition_yaw);
        angle = self.wrapAngle(angle);
        behind = 0;
        if angle > 1.5707963705062866f32 {
            behind = 1;
        } else if angle < -1.5707963705062866f32 {
            behind = 1;
        }
        self.shortestTurn(pan, angle, 1.5707963705062866f32);
        if behind != 0 {
            volume = (1.0f32 / 3.1415927410125732f32) * self.f32(pan);
            volume = volume * -16383.0f32;
            volume = volume + 16383.0f32;
        } else if self.f32(pan) > 1.5707963705062866f32 {
            {
                let place = pan;
                self.put_f32(place, self.f32(place) - 1.5707963705062866f32);
            };
            volume = (1.0f32 / 1.5707963705062866f32) * self.f32(pan);
            volume = volume * -16383.0f32;
            volume = volume + 16383.0f32;
        } else {
            volume = 16383.0f32
        }
        if distance > 150.0f32 {
            volume = volume - (6.0f32 * distance);
            if volume < 0.0f32 {
                volume = 0.0f32;
            }
        }
        rightVolume = volume as u16;
        self.shortestTurn(pan, angle, -1.5707963705062866f32);
        if behind != 0 {
            volume = (1.0f32 / 3.1415927410125732f32) * self.f32(pan);
            volume = volume * -16383.0f32;
            volume = volume + 16383.0f32;
        } else if self.f32(pan) > 1.5707963705062866f32 {
            {
                let place = pan;
                self.put_f32(place, self.f32(place) - 1.5707963705062866f32);
            };
            volume = (1.0f32 / 1.5707963705062866f32) * self.f32(pan);
            volume = volume * -16383.0f32;
            volume = volume + 16383.0f32;
        } else {
            volume = 16383.0f32
        }
        if distance > 150.0f32 {
            volume = volume - (6.0f32 * distance);
            if volume < 0.0f32 {
                volume = 0.0f32;
            }
        }
        self.put_u16(left, volume as u16);
        self.put_u16(right, rightVolume);
        {
            let place = left;
            self.put_u16(place, self.u16(place).wrapping_shr(2));
        };
        {
            let place = right;
            self.put_u16(place, self.u16(place).wrapping_shr(2));
        };
        distance
    }
    pub(crate) fn playSoundAtActor(&self, sound: u32, actor: i32) {
        let locals = self.locals(160);
        let left = locals.at(0);
        let right = locals.at(16);
        let mut listener: i32 = 0;
        let mut mask: u16 = 0;
        let mut mode: i32 = 0;
        let position = locals.at(32);
        let mut point: i32 = 0;
        let mut source: i32 = 0;
        let delta = locals.at(80);
        let rotation = locals.at(96);
        let mut angle: f32 = 0.0f32;
        let mut ear: i32 = 0;
        let mut src: i32 = 0;
        mask = 0;
        mode = 0;
        listener = self.i32(data::primaryPlayer);
        match mode {
            0 => {
                mask = 0;
                {
                    let place = data::soundCounter;
                    self.put_u16(place, ((self.u16(place) as i32) & !3) as u16);
                };
            }
            1 => mask = 1,
            _ => {}
        }
        if !(listener != 0) {
            return;
        }
        ear = position + field::SoundPosition_listener;
        self.storeVector(ear, (listener + 80) + field::Actor_collisionCenter);
        self.put_f32(
            position + field::SoundPosition_yaw,
            self.f32((listener + field::Actor_collisionRotation) + field::Vec4_y),
        );
        src = position + field::SoundPosition_source;
        self.storeVector(src, (actor + 80) + field::Actor_collisionCenter);
        if (self.i16(actor + field::Actor_id) as i32) < 10 {
            if ((self.u16(data::soundCounter) as i32) & (mask as i32)) != 0 {
                self.defaultVector(delta);
                self.put_f32(delta + field::Vec4_z, -300.0f32);
                angle = 0.9599311351776123f32;
                if self.i32(data::echoSide) != 0 {
                    angle = angle * -1.0f32;
                }
                self.put_i32(data::echoSide, self.i32(data::echoSide).wrapping_add(1));
                {
                    let place = data::echoSide;
                    self.put_i32(place, self.i32(place) & 1);
                };
                self.rotateMatrixY(
                    rotation,
                    data::identityMatrix,
                    self.wrapAngle(self.f32(position + field::SoundPosition_yaw) + angle),
                );
                self.loadTransform(rotation);
                self.transformInPlace(delta);
                point = position + field::SoundPosition_source;
                source = position + field::SoundPosition_source;
                self.addXYZ(point, source, delta);
                self.playSoundWithEcho(sound, position);
            } else {
                self.soundVolumes(position, left, right);
                if ((self.u16(left) as i32) <= 63) && ((self.u16(right) as i32) < 64) {
                    return;
                }
                self.playSound(sound, self.u16(left) as i32, self.u16(right) as i32);
            }
            return;
        }
        if ((self.u16(data::soundCounter) as i32) & (mask as i32)) != 0 {
            self.playSoundWithEcho(sound, position);
        } else {
            self.soundVolumes(position, left, right);
            if ((self.u16(left) as i32) <= 63) && ((self.u16(right) as i32) < 64) {
                return;
            }
            self.playSound(sound, self.u16(left) as i32, self.u16(right) as i32);
        }
    }
    pub(crate) fn playSoundWithEcho(&self, id: u32, position: i32) {
        let locals = self.locals(48);
        let left = locals.at(0);
        let right = locals.at(16);
        let echo = locals.at(32);
        let distance: f32 = self.soundVolumes(position, left, right);
        if (self.u16(left) as i32) != (self.u16(right) as i32) {
            if (self.u16(left) as i32) < (self.u16(right) as i32) {
                if (self.u16(right) as i32) > 768 {
                    self.playSound(id, self.u16(left) as i32, self.u16(right) as i32);
                    self.put_u16(echo + field::Echo_left, 2047);
                    self.put_u16(echo + field::Echo_right, 0);
                    self.put_u16(echo + field::Echo_id, id as u16);
                    self.put_u16(echo + field::Echo_delay, 9);
                    self.queueEcho(echo);
                }
            } else if (self.u16(left) as i32) > 768 {
                self.playSound(id, self.u16(left) as i32, self.u16(right) as i32);
                self.put_u16(echo + field::Echo_right, 2047);
                self.put_u16(echo + field::Echo_left, 0);
                self.put_u16(echo + field::Echo_id, id as u16);
                self.put_u16(echo + field::Echo_delay, 9);
                self.queueEcho(echo);
            }
        } else if (self.u16(right) as i32) > 768 {
            self.playSound(id, self.u16(left) as i32, self.u16(right) as i32);
            {
                let place = right;
                self.put_u16(place, self.u16(place).wrapping_shr(2));
            };
            {
                let place = left;
                self.put_u16(place, self.u16(place).wrapping_shr(2));
            };
            self.put_u16(echo + field::Echo_right, self.u16(right));
            if (self.u16(echo + field::Echo_right) as i32) < 768 {
                self.put_u16(echo + field::Echo_right, 768);
            }
            self.put_u16(echo + field::Echo_left, self.u16(left));
            if (self.u16(echo + field::Echo_left) as i32) < 768 {
                self.put_u16(echo + field::Echo_left, 768);
            }
            self.put_u16(echo + field::Echo_id, id as u16);
            self.put_u16(
                echo + field::Echo_delay,
                (0.019999999552965164f32 * distance) as u16,
            );
            if (self.u16(echo + field::Echo_delay) as i32) < 5 {
                self.put_u16(echo + field::Echo_delay, 5);
            }
            self.queueEcho(echo);
        }
    }
    pub(crate) fn queueEcho(&self, echo: i32) {
        let mut i: i32 = 0;
        if (self.u16(data::echoCount) as i32) >= 64 {
            return;
        }
        if !(self.u16(echo + field::Echo_id) != 0) {
            return;
        }
        i = 0;
        'cycle1: while i < 64 {
            if !(self.u16((data::echoes + i * 8) + field::Echo_id) != 0) {
                self.memcpy(data::echoes + i * 8, echo, 8);
                self.put_u16(data::echoCount, self.u16(data::echoCount).wrapping_add(1));
                break 'cycle1;
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn allocateVoice(&self, id: u32) -> u8 {
        let mut i: i32 = 1;
        'cycle1: while i <= (24 - 1) {
            if (self.u8(data::nextVoice) as i32) > (24 - 1) {
                self.put_u8(data::nextVoice, 1);
            }
            if !((self.u32(data::voiceMask)
                & ((1 as i32).wrapping_shl((self.u8(data::nextVoice) as i32) as u32) as u32))
                != 0)
            {
                {
                    let place = data::voiceMask;
                    self.put_u32(
                        place,
                        self.u32(place)
                            & ((1 as i32).wrapping_shl((self.u8(data::nextVoice) as i32) as u32)
                                as u32),
                    );
                };
                if (self.i8(data::voiceState + (self.u8(data::nextVoice) as i32) * 1) as i32) >= 0 {
                    self.put_i8(data::voiceState + (self.u8(data::nextVoice) as i32) * 1, 2);
                }
                self.put_u8(
                    data::voiceSound + (self.u8(data::nextVoice) as i32) * 1,
                    id as u8,
                );
                return {
                    let place = data::nextVoice;
                    let prior_value = self.u8(place);
                    self.put_u8(place, prior_value.wrapping_add(1));
                    prior_value
                };
            }
            {
                i = i.wrapping_add(1);
                {
                    let place = data::nextVoice;
                    self.put_u8(place, self.u8(place).wrapping_add(1));
                }
            };
        }
        0
    }
    pub(crate) fn updateEchoes(&self, task: i32) {
        let mut i: i32 = 0;
        let mut seen: i32 = 0;
        let mut played: u16 = 0;
        let now: u32 = self.u32(data::frameCounter);
        let elapsed: u32 = (now as u32).wrapping_sub(self.u32(data::echoFrame));
        if self.u16(data::echoCount) != 0 {
            seen = 0;
            i = 0;
            'cycle1: while i < 64 {
                if !(self.u16((data::echoes + i * 8) + field::Echo_id) != 0) {
                    i = i.wrapping_add(1);
                    continue 'cycle1;
                }
                if (self.u16((data::echoes + i * 8) + field::Echo_delay) as u32) < elapsed {
                    self.playSound(
                        self.u16((data::echoes + i * 8) + field::Echo_id) as u32,
                        self.u16((data::echoes + i * 8) + field::Echo_left) as i32,
                        self.u16((data::echoes + i * 8) + field::Echo_right) as i32,
                    );
                    self.put_u16((data::echoes + i * 8) + field::Echo_id, 0);
                    played = played.wrapping_add(1);
                } else {
                    {
                        let place = (data::echoes + i * 8) + field::Echo_delay;
                        self.put_u16(
                            place,
                            ((self.u16(place) as i32) - ((elapsed as u16) as i32)) as u16,
                        );
                    };
                }
                if {
                    let prior_value = seen;
                    seen = prior_value.wrapping_add(1);
                    seen
                } >= (self.u16(data::echoCount) as i32)
                {
                    break 'cycle1;
                }
                i = i.wrapping_add(1);
            }
            {
                let place = data::echoCount;
                self.put_u16(place, ((self.u16(place) as i32) - (played as i32)) as u16);
            };
        }
        self.put_u32(data::echoFrame, now);
    }
    pub(crate) fn startEchoes(&self) {
        let mut i: i32 = 0;
        self.put_u16(data::echoCount, 0);
        i = 0;
        'cycle1: while i < 64 {
            self.put_u16((data::echoes + i * 8) + field::Echo_id, 0);
            i = i.wrapping_add(1);
        }
        self.put_u32(data::echoFrame, self.u32(data::frameCounter));
        self.put_i32(
            data::echoTask,
            self.createTask(data::updateEchoes, 0, 64, 0, 2, data::echoName, 0, 0, 0),
        );
        self.put_i32(
            self.i32(data::echoTask) + field::Task_alternate,
            data::updateEchoes,
        );
    }
}
