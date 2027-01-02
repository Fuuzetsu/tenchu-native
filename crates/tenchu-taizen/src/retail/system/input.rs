use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn initInput(&self) -> i32 {
        let mut i: i32 = 0;
        self.sceCtrlSetSamplingMode(1);
        self.resetPlayerInput();
        self.resetRepeatRates();
        self.memset(data::inputDevices, 0, 196);
        i = 0;
        'cycle1: while i < 1 {
            self.resetDevice(i);
            i = i.wrapping_add(1);
        }
        if ((self.u16(data::systemLanguage) as i32) == 0)
            || ((self.u16(data::systemLanguage) as i32) == 8)
        {
            self.put_u32(data::confirmButton, 8192);
            self.put_u32(data::cancelButton, 0x4000);
        } else {
            self.put_u32(data::confirmButton, 0x4000);
            self.put_u32(data::cancelButton, 4096);
        }
        1
    }
    pub(crate) fn clearController(&self, controller: i32) {
        let mut i: i32 = 0;
        self.put_u32(controller + field::Controller_held, 0);
        self.put_u32(controller + field::Controller_previous, 0);
        self.put_u32(controller + field::Controller_pressed, 0);
        self.put_u32(controller + field::Controller_released, 0);
        self.put_u32((controller + 16) + field::Controller_recent, 0);
        self.put_i16(
            (controller + field::Controller_stick) + field::StickPosition_value,
            0,
        );
        self.put_i8((controller + field::Controller_axis) + 0, 0);
        self.put_i8((controller + field::Controller_axis) + 1, 0);
        i = 0;
        'cycle1: while i < 4 {
            self.put_i8((controller + field::Controller_axis) + i, 0);
            i = i.wrapping_add(1);
        }
        i = 4;
        'cycle2: while i <= 7 {
            self.put_u8((controller + field::Controller_axisBytes) + i, 4);
            i = i.wrapping_add(1);
        }
        self.put_u32(controller + field::Controller_analogHeld, 0);
        self.put_u32(controller + field::Controller_analogPrevious, 0);
        self.put_u32(controller + field::Controller_analogRecent, 0);
        self.put_u32(controller + field::Controller_analogPressed, 0);
        self.put_f32(controller + field::Controller_yaw, 0.0f32);
        self.put_i16(controller + field::Controller_strength, 0);
        self.put_i16(controller + field::Controller_reserved32, 0);
    }
    pub(crate) fn resetDevice(&self, index: i32) {
        let device: i32 = data::inputDevices + index * 196;
        self.put_i16(device + field::InputDevice_id, -1);
        self.put_i16(device + field::InputDevice_flags, 0);
        self.clearController(device + field::InputDevice_state);
    }
    pub(crate) fn readInput(&self) -> i32 {
        let locals = self.locals(16);
        let mut i: i32 = 0;
        let mut index: i32 = 0;
        let input = locals.at(0);
        let mut device: i32 = 0;
        index = 0;
        device = data::inputDevices + index * 196;
        if self.sceCtrlReadBufferPositive(data::inputSample, 1) != 0 {
            self.put_u16(
                input + field::InputPacket_buttons,
                self.u32(data::inputSample + field::InputSample_buttons) as u16,
            );
            if (self.u32(data::inputSample + field::InputSample_buttons) & 0x20000) != 0 {
                self.put_u8(input + field::InputPacket_x, 128);
                self.put_u8(input + field::InputPacket_y, 128);
            } else {
                self.put_u8(
                    input + field::InputPacket_x,
                    self.u8(data::inputSample + field::InputSample_x),
                );
                self.put_u8(
                    input + field::InputPacket_y,
                    self.u8(data::inputSample + field::InputSample_y),
                );
            }
        } else {
            self.put_u32(input + field::InputPacket_word, 0);
        }
        self.put_u16(
            data::localInput + field::InputPacket_buttons,
            self.u16(input + field::InputPacket_buttons),
        );
        self.put_u8(
            data::localInput + field::InputPacket_x,
            self.u8(input + field::InputPacket_x),
        );
        self.put_u8(
            data::localInput + field::InputPacket_y,
            self.u8(input + field::InputPacket_y),
        );
        self.decodeController(device + field::InputDevice_state, input);
        i = 0;
        'cycle1: while i < 2 {
            self.updatePlayerInput(i);
            i = i.wrapping_add(1);
        }
        self.publishInput();
        1
    }
    pub(crate) fn updateRepeat(&self, controller: i32, delay: i16, interval: i16) -> u32 {
        let mut mask: u32 = 0;
        let mut held: u32 = self.u32(controller + field::Controller_held)
            | self.u32(controller + field::Controller_analogHeld);
        let mut pressed: u32 = self.u32(controller + field::Controller_pressed)
            | self.u32(controller + field::Controller_analogPressed);
        let mut i: i32 = 0;
        'cycle1: while i < 16 {
            if (held & ((1 as i32).wrapping_shl(i as u32) as u32)) != 0 {
                if (self.i16(
                    ((controller + field::Controller_combined) + field::RepeatState_timers) + i * 2,
                ) as i32)
                    <= 0
                {
                    self.put_i16(
                        ((controller + field::Controller_combined) + field::RepeatState_timers)
                            + i * 2,
                        interval,
                    );
                    mask = mask | ((1 as i32).wrapping_shl(i as u32) as u32);
                } else {
                    {
                        let place = ((controller + field::Controller_combined)
                            + field::RepeatState_timers)
                            + i * 2;
                        self.put_i16(place, self.i16(place).wrapping_sub(1));
                    };
                }
                if (pressed & ((1 as i32).wrapping_shl(i as u32) as u32)) != 0 {
                    self.put_i16(
                        ((controller + field::Controller_combined) + field::RepeatState_timers)
                            + i * 2,
                        delay,
                    );
                    mask = mask | ((1 as i32).wrapping_shl(i as u32) as u32);
                }
            }
            i = i.wrapping_add(1);
        }
        self.put_u32(
            (controller + field::Controller_combined) + field::RepeatState_mask,
            mask,
        );
        mask = 0;
        held = self.u32(controller + field::Controller_held);
        pressed = self.u32(controller + field::Controller_pressed);
        i = 0;
        'cycle2: while i < 16 {
            if (held & ((1 as i32).wrapping_shl(i as u32) as u32)) != 0 {
                if (self.i16(
                    ((controller + field::Controller_digital) + field::RepeatState_timers) + i * 2,
                ) as i32)
                    <= 0
                {
                    self.put_i16(
                        ((controller + field::Controller_digital) + field::RepeatState_timers)
                            + i * 2,
                        interval,
                    );
                    mask = mask | ((1 as i32).wrapping_shl(i as u32) as u32);
                } else {
                    {
                        let place = ((controller + field::Controller_digital)
                            + field::RepeatState_timers)
                            + i * 2;
                        self.put_i16(place, self.i16(place).wrapping_sub(1));
                    };
                }
                if (pressed & ((1 as i32).wrapping_shl(i as u32) as u32)) != 0 {
                    self.put_i16(
                        ((controller + field::Controller_digital) + field::RepeatState_timers)
                            + i * 2,
                        delay,
                    );
                    mask = mask | ((1 as i32).wrapping_shl(i as u32) as u32);
                }
            }
            i = i.wrapping_add(1);
        }
        self.put_u32(
            (controller + field::Controller_digital) + field::RepeatState_mask,
            mask,
        );
        mask = 0;
        held = self.u32(controller + field::Controller_analogHeld);
        pressed = self.u32(controller + field::Controller_analogPressed);
        i = 0;
        'cycle3: while i < 16 {
            if (held & ((1 as i32).wrapping_shl(i as u32) as u32)) != 0 {
                if (self.i16(
                    ((controller + field::Controller_analog) + field::RepeatState_timers) + i * 2,
                ) as i32)
                    <= 0
                {
                    self.put_i16(
                        ((controller + field::Controller_analog) + field::RepeatState_timers)
                            + i * 2,
                        interval,
                    );
                    mask = mask | ((1 as i32).wrapping_shl(i as u32) as u32);
                } else {
                    {
                        let place = ((controller + field::Controller_analog)
                            + field::RepeatState_timers)
                            + i * 2;
                        self.put_i16(place, self.i16(place).wrapping_sub(1));
                    };
                }
                if (pressed & ((1 as i32).wrapping_shl(i as u32) as u32)) != 0 {
                    self.put_i16(
                        ((controller + field::Controller_analog) + field::RepeatState_timers)
                            + i * 2,
                        delay,
                    );
                    mask = mask | ((1 as i32).wrapping_shl(i as u32) as u32);
                }
            }
            i = i.wrapping_add(1);
        }
        self.put_u32(
            (controller + field::Controller_analog) + field::RepeatState_mask,
            mask,
        );
        mask
    }
    pub(crate) fn setRepeatRate(&self, slot: i32, delay: i16, interval: i16) {
        self.put_i16(
            (data::playerInputs + slot * 200) + field::PlayerInput_interval,
            interval,
        );
        self.put_i16(
            (data::playerInputs + slot * 200) + field::PlayerInput_delay,
            delay,
        );
    }
    pub(crate) fn resetRepeatRate(&self, slot: i32) {
        self.put_i16(
            (data::playerInputs + slot * 200) + field::PlayerInput_interval,
            3,
        );
        self.put_i16(
            (data::playerInputs + slot * 200) + field::PlayerInput_delay,
            15,
        );
    }
    pub(crate) fn resetRepeatRates(&self) {
        let mut i: i32 = 0;
        'cycle1: while i < 2 {
            self.resetRepeatRate(i);
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn initPlayerInput(&self, slot: i32, device: i32) {
        let input: i32 = data::playerInputs + slot * 200;
        self.put_i32(input + field::PlayerInput_device, device);
        if device == 13 {
            self.memset(input + field::PlayerInput_state, 0, 192);
        }
    }
    pub(crate) fn updatePlayerInput(&self, slot: i32) {
        let locals = self.locals(16);
        let mut input: i32 = 0;
        let mut device: i32 = 0;
        let packet = locals.at(0);
        input = data::playerInputs + slot * 200;
        match self.i32(input + field::PlayerInput_device) {
            0 | 1 | 2 | 3 | 4 => {
                device = self.i32(input + field::PlayerInput_device);
                self.updateRepeat(
                    (data::inputDevices + device * 196) + field::InputDevice_state,
                    self.i16(input + field::PlayerInput_delay),
                    self.i16(input + field::PlayerInput_interval),
                );
                self.memcpy(
                    input + field::PlayerInput_state,
                    (data::inputDevices + device * 196) + field::InputDevice_state,
                    192,
                );
            }
            5 | 6 | 7 | 8 => {
                device = self.i32(input + field::PlayerInput_device) - 5;
                self.readNetworkInput(device, packet);
                self.decodeController(input + field::PlayerInput_state, packet);
                self.updateRepeat(
                    input + field::PlayerInput_state,
                    self.i16(input + field::PlayerInput_delay),
                    self.i16(input + field::PlayerInput_interval),
                );
                self.updateRepeat(
                    data::inputDevices + field::InputDevice_state,
                    self.i16(input + field::PlayerInput_delay),
                    self.i16(input + field::PlayerInput_interval),
                );
            }
            9 | 10 | 11 | 12 => {
                device = self.i32(input + field::PlayerInput_device) - 9;
                self.readNetworkInput(device, packet);
                self.decodeController(input + field::PlayerInput_state, packet);
                self.updateRepeat(
                    input + field::PlayerInput_state,
                    self.i16(input + field::PlayerInput_delay),
                    self.i16(input + field::PlayerInput_interval),
                );
            }
            _ => {}
        }
    }
    pub(crate) fn clearInputHistory(&self) {
        let mut input: i32 = 0;
        let mut j: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < 2 {
            input = data::playerInputs + i * 200;
            self.put_u16(
                (input + field::PlayerInput_state) + field::Controller_historyIndex,
                0,
            );
            self.put_u16(
                (input + field::PlayerInput_state) + field::Controller_analogIndex,
                0,
            );
            j = 0;
            'cycle2: while j < 2 {
                self.put_u32(
                    ((input + field::PlayerInput_state) + field::Controller_history) + i * 4,
                    0,
                );
                self.put_u32(
                    ((input + field::PlayerInput_state) + field::Controller_analogHistory) + i * 4,
                    0,
                );
                j = j.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn getController(&self, slot: u32) -> i32 {
        if slot >= 2 {
            return 0;
        }
        (data::playerInputs + (slot as i32) * 200) + field::PlayerInput_state
    }
    pub(crate) fn resetPlayerInput(&self) {
        self.initPlayerInput(0, 0);
        self.initPlayerInput(1, 13);
    }
    pub(crate) fn setAxis(&self, axis: i32, value: i32) {
        let mut step: i32 = (value - 127) / 32;
        if step == 4 {
            step = 3;
        }
        step = ((step + 4) as u8) as i32;
        self.put_i8(axis, step as i8);
    }
    pub(crate) fn decodeController(&self, controller: i32, input: i32) {
        let mut i: i32 = 0;
        let mut x: f32 = 0.0f32;
        let mut y: f32 = 0.0f32;
        let mut magnitude: f32 = 0.0f32;
        self.put_u32(
            controller + field::Controller_held,
            self.u16(input + field::InputPacket_buttons) as u32,
        );
        if self.u32(controller + field::Controller_previous)
            != self.u32(controller + field::Controller_held)
        {
            self.put_u16(controller + field::Controller_pulseTimer, 0);
        }
        if (self.u16(controller + field::Controller_pulseTimer) as i32) == 0 {
            self.put_u32(
                controller + field::Controller_pulse,
                self.u32(controller + field::Controller_held),
            );
            self.put_u16(controller + field::Controller_pulseTimer, 3);
        } else {
            self.put_u32(controller + field::Controller_pulse, 0);
            self.put_u16(
                controller + field::Controller_pulseTimer,
                self.u16(controller + field::Controller_pulseTimer)
                    .wrapping_sub(1),
            );
        }
        self.put_u32(
            controller + field::Controller_pressed,
            self.u32(controller + field::Controller_held)
                & !self.u32(controller + field::Controller_previous),
        );
        self.put_u32(
            controller + field::Controller_released,
            !self.u32(controller + field::Controller_held)
                & self.u32(controller + field::Controller_previous),
        );
        self.put_u32(
            controller + field::Controller_previous,
            self.u32(controller + field::Controller_held),
        );
        self.put_u32(
            (controller + field::Controller_history)
                + (self.u16(controller + field::Controller_historyIndex) as i32) * 4,
            self.u32(controller + field::Controller_pressed),
        );
        if ({
            let place = controller + field::Controller_historyIndex;
            let prior_value = self.u16(place);
            let changed = self.put_u16(place, prior_value.wrapping_add(1));
            changed
        } as i32)
            > 2
        {
            self.put_u16(controller + field::Controller_historyIndex, 0);
        }
        self.put_u32(
            (controller + 16) + field::Controller_recent,
            self.u32((controller + field::Controller_history) + 0),
        );
        i = 1;
        'cycle1: while i < 3 {
            {
                let place = (controller + 16) + field::Controller_recent;
                self.put_u32(
                    place,
                    self.u32(place) | self.u32((controller + field::Controller_history) + i * 4),
                );
            };
            i = i.wrapping_add(1);
        }
        self.setAxis(
            (controller + field::Controller_axis) + 0,
            self.u8(input + field::InputPacket_x) as i32,
        );
        self.setAxis(
            (controller + field::Controller_axis) + 1,
            self.u8(input + field::InputPacket_y) as i32,
        );
        x = (self.u8(input + field::InputPacket_x) as f32) - 127.0f32;
        y = (self.u8(input + field::InputPacket_y) as f32) - 127.0f32;
        magnitude = if (x as f32).abs() > (y as f32).abs() {
            (x as f32).abs()
        } else {
            (y as f32).abs()
        };
        self.put_f32(
            controller + field::Controller_yaw,
            if magnitude > 40.0f32 {
                self.bearing(x, y)
            } else {
                6.2831854820251465f32
            },
        );
        self.put_i16(
            controller + field::Controller_strength,
            (if magnitude > 75.0f32 {
                2
            } else if magnitude > 40.0f32 {
                1
            } else {
                0
            }) as i16,
        );
        self.put_u32(
            controller + field::Controller_analogHeld,
            self.u32(controller + field::Controller_held) & ((!240) as u32),
        );
        if (self.i8((controller + field::Controller_axis) + 0) as i32) < 2 {
            {
                let place = controller + field::Controller_analogHeld;
                self.put_u32(place, self.u32(place) | 128);
            };
        } else if (self.i8((controller + field::Controller_axis) + 0) as i32) > 6 {
            {
                let place = controller + field::Controller_analogHeld;
                self.put_u32(place, self.u32(place) | 32);
            };
        }
        if (self.i8((controller + field::Controller_axis) + 1) as i32) < 2 {
            {
                let place = controller + field::Controller_analogHeld;
                self.put_u32(place, self.u32(place) | 16);
            };
        } else if (self.i8((controller + field::Controller_axis) + 1) as i32) > 6 {
            {
                let place = controller + field::Controller_analogHeld;
                self.put_u32(place, self.u32(place) | 64);
            };
        }
        self.put_u32(
            controller + field::Controller_analogPressed,
            self.u32(controller + field::Controller_analogHeld)
                & !self.u32(controller + field::Controller_analogPrevious),
        );
        self.put_u32(
            controller + field::Controller_analogPrevious,
            self.u32(controller + field::Controller_analogHeld),
        );
        self.put_u32(
            (controller + field::Controller_analogHistory)
                + (self.u16(controller + field::Controller_analogIndex) as i32) * 4,
            self.u32(controller + field::Controller_analogPressed),
        );
        if ({
            let place = controller + field::Controller_analogIndex;
            let prior_value = self.u16(place);
            let changed = self.put_u16(place, prior_value.wrapping_add(1));
            changed
        } as i32)
            > 2
        {
            self.put_u16(controller + field::Controller_analogIndex, 0);
        }
        self.put_u32(
            controller + field::Controller_analogRecent,
            self.u32((controller + field::Controller_analogHistory) + 0),
        );
        i = 1;
        'cycle2: while i < 3 {
            {
                let place = controller + field::Controller_analogRecent;
                self.put_u32(
                    place,
                    self.u32(place)
                        | self.u32((controller + field::Controller_analogHistory) + i * 4),
                );
            };
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn publishInput(&self) {
        let i: i32 = 0;
        self.put_u32(
            data::buttonsHeld + i * 4,
            self.u32(
                ((data::inputDevices + i * 196) + field::InputDevice_state)
                    + field::Controller_held,
            ),
        );
        self.put_u32(
            data::previousButtons + i * 4,
            self.u32(
                ((data::inputDevices + i * 196) + field::InputDevice_state)
                    + field::Controller_previous,
            ),
        );
        self.put_u32(
            data::buttonsPressed + i * 4,
            self.u32(
                ((data::inputDevices + i * 196) + field::InputDevice_state)
                    + field::Controller_pressed,
            ),
        );
        self.put_u32(
            data::buttonsReleased + i * 4,
            self.u32(
                ((data::inputDevices + i * 196) + field::InputDevice_state)
                    + field::Controller_released,
            ),
        );
        self.put_u32(
            data::recentButtons + i * 4,
            self.u32(
                (((data::inputDevices + i * 196) + field::InputDevice_state) + 16)
                    + field::Controller_recent,
            ),
        );
        self.memcpy(
            data::stickPosition + i * 2,
            ((data::inputDevices + i * 196) + field::InputDevice_state) + field::Controller_stick,
            2,
        );
        self.put_i16(
            data::deviceId + i * 2,
            self.i16((data::inputDevices + i * 196) + field::InputDevice_id),
        );
        self.put_u32(
            data::buttonPulse + i * 4,
            self.u32(
                ((data::inputDevices + i * 196) + field::InputDevice_state)
                    + field::Controller_pulse,
            ),
        );
        self.put_i16(data::pulseFrames + i * 2, 3);
        self.put_u32(
            data::analogHeld + i * 4,
            self.u32(
                ((data::inputDevices + i * 196) + field::InputDevice_state)
                    + field::Controller_analogHeld,
            ),
        );
        self.put_u32(
            data::analogPrevious + i * 4,
            self.u32(
                ((data::inputDevices + i * 196) + field::InputDevice_state)
                    + field::Controller_analogPrevious,
            ),
        );
        self.put_u32(
            data::analogRecent + i * 4,
            self.u32(
                ((data::inputDevices + i * 196) + field::InputDevice_state)
                    + field::Controller_analogRecent,
            ),
        );
        self.put_u32(
            data::analogPressed + i * 4,
            self.u32(
                ((data::inputDevices + i * 196) + field::InputDevice_state)
                    + field::Controller_analogPressed,
            ),
        );
        self.put_f32(
            data::stickAngle + i * 4,
            self.f32(
                ((data::inputDevices + i * 196) + field::InputDevice_state) + field::Controller_yaw,
            ),
        );
        self.put_i16(
            data::stickStrength + i * 2,
            self.i16(
                ((data::inputDevices + i * 196) + field::InputDevice_state)
                    + field::Controller_strength,
            ),
        );
        self.put_i16(
            data::stickExtra + i * 2,
            self.i16(
                ((data::inputDevices + i * 196) + field::InputDevice_state)
                    + field::Controller_reserved32,
            ),
        );
        self.put_u32(
            data::buttonsRepeated + i * 4,
            self.u32(
                (((data::inputDevices + i * 196) + field::InputDevice_state)
                    + field::Controller_combined)
                    + field::RepeatState_mask,
            ),
        );
        self.put_u32(
            data::digitalRepeat + i * 4,
            self.u32(
                (((data::inputDevices + i * 196) + field::InputDevice_state)
                    + field::Controller_digital)
                    + field::RepeatState_mask,
            ),
        );
        self.put_u32(
            data::analogRepeat + i * 4,
            self.u32(
                (((data::inputDevices + i * 196) + field::InputDevice_state)
                    + field::Controller_analog)
                    + field::RepeatState_mask,
            ),
        );
    }
}
