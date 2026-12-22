//! Facial animation runs on the model's draw task. An ended sequence
//! keeps its last blend moving until the weight saturates.
use super::*;
use crate::{host::op, pool::Pool};
use tenchu_assets::darkness::expressions::{Action, Expressions};

const PLAYING: u16 = 1;
const ENDED: u16 = 2;
const OPTION: u16 = 4;
const TIMED: u16 = 8;
const RESET: u16 = 16;
const RETURNING: u16 = 32;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Channel {
    data: u32,
    resource: u32,
    weight: f32,
    speed: f32,
    model_id: i16,
    index: i16,
    reserved: i16,
    from: i16,
    to: i16,
    flags: u16,
    value: u32,
    sequence: u32,
    time_left: i32,
    command: i32,
    delay: i32,
}

const NAMES: [&[u8]; 4] = [b"Eyes", b"Mouth", b"RHand", b"LHand"];

pub(crate) fn held_hurt_eyes(ram: &Memory<'_>, address: u32) -> Result<bool> {
    if address == 0 {
        return Ok(false);
    }
    let channel = ram.read::<Channel>(address)?;
    Ok(channel.index == 0
        && channel.sequence == 3
        && channel.to == 3
        && channel.flags & ENDED != 0
        && channel.weight >= 1.)
}

pub(super) fn detect(ram: &Memory<'_>, instance: u32) -> Result<u32> {
    let mut flags = 0;
    for (index, name) in NAMES.into_iter().enumerate() {
        if material::has(ram, instance, name, -1, -1)? {
            flags |= 1 << index;
        }
    }
    Ok(flags)
}

pub(super) fn bind(
    ram: &mut Memory<'_>,
    pool: &mut Pool,
    id: u32,
    mesh: u32,
    flags: u32,
) -> Result<[u32; 4]> {
    let mut channels = [0; 4];
    for (index, name) in NAMES.into_iter().enumerate() {
        if flags & (1 << index) == 0 {
            continue;
        }
        let mut channel = Channel {
            model_id: id as i16,
            index: index as i16,
            ..Channel::zeroed()
        };
        if material::has(ram, mesh, name, 0, 0)? {
            channel.data = mesh;
            channel.resource = mesh;
        }
        let address = pool.buffer(ram, size_of::<Channel>() as u32)?;
        ram.write(address, bytes_of(&channel))?;
        channels[index] = address;
    }
    Ok(channels)
}

impl Channel {
    fn name(&self) -> Result<&'static [u8]> {
        NAMES
            .get(self.index as usize)
            .copied()
            .ok_or_else(|| "Invalid RFD model channel".into())
    }

    fn blend(&mut self, from: i16, to: i16, duration: f32) {
        if duration != 0. {
            self.weight = 0.;
            self.speed = 1. / duration;
        } else {
            self.weight = 1.;
            self.speed = 0.;
        }
        self.from = from;
        self.to = to;
    }

    fn play(&mut self, sequence: u32, option: bool) {
        self.sequence = sequence;
        self.command = 0;
        self.flags &= !(OPTION | ENDED);
        self.flags |= PLAYING;
        if option {
            self.flags |= OPTION;
        }
        self.delay = 0;
    }

    fn end(&mut self) {
        self.flags = (self.flags & !(PLAYING | OPTION | TIMED)) | ENDED;
    }

    fn advance(&mut self, expressions: &Expressions) -> Result<()> {
        if self.flags & ENDED != 0 {
            return Ok(());
        }
        if self.flags & TIMED != 0 {
            let expired = self.time_left < 0;
            self.time_left = self.time_left.wrapping_sub(1);
            if expired {
                self.end();
                self.blend(self.to, if self.to > 3 { 6 } else { 0 }, 4.);
                self.delay = 0;
                return Ok(());
            }
        }
        let waiting = self.delay > 0;
        self.delay = self.delay.wrapping_sub(1);
        if waiting {
            return Ok(());
        }
        if self.flags & RESET != 0 {
            if self.flags & RETURNING != 0 {
                self.flags &= !(RESET | RETURNING);
                self.end();
            } else {
                self.flags |= RETURNING;
                self.blend(self.to, 0, 10.);
                self.delay = 10;
            }
            return Ok(());
        }
        let cmd = expressions.command(self.index, self.sequence, self.command)?;
        self.command += 1;
        self.delay = cmd.delay.into();
        match cmd.action {
            Action::Blend { from, to, duration } => {
                self.blend(if from == -1 { self.to } else { from }, to, duration)
            }
            Action::Stop => {
                self.flags |= ENDED;
                self.command -= 1;
            }
            Action::Jump => {
                self.command = self.delay;
                self.delay = 0;
            }
            Action::Wait => {}
        }
        Ok(())
    }

    fn update(&mut self, expressions: &Expressions) -> Result<bool> {
        if self.flags & PLAYING != 0 {
            self.advance(expressions)?;
        }
        self.weight += self.speed;
        let finished = self.weight > 1.;
        if finished {
            self.weight = 1.;
        }
        Ok(finished)
    }
}

pub(super) fn apply(
    ram: &mut Memory<'_>,
    expressions: &Expressions,
    address: u32,
    mesh: u32,
    paused: bool,
) -> Result<()> {
    let mut channel = ram.read::<Channel>(address)?;
    if !paused {
        channel.update(expressions)?;
    }
    channel.value = 0;
    material::blend(
        ram,
        mesh,
        channel.name()?,
        channel.from.into(),
        channel.to.into(),
        channel.weight,
    )?;
    ram.write(address, bytes_of(&channel))
}

pub(crate) fn request(ram: &mut Memory<'_>, service: u32, [a, b, c, d]: [u32; 4]) -> Result<u32> {
    let address = ram.read::<u32>(a + 176 + 4 * b)?;
    if address == 0 {
        return Ok(0);
    }
    let mut channel = ram.read::<Channel>(address)?;
    let mut result = 0;
    match service {
        op::BlendChannel => {
            channel.flags &= !PLAYING;
            channel.blend(channel.to, c as i16, f32::from_bits(d));
            result = 1;
        }
        op::PlayChannel => channel.play(c, d != 0),
        _ => return Err("Invalid RFD expression operation".into()),
    }
    ram.write(address, bytes_of(&channel))?;
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timed_channel_with_zero_left_still_gets_a_tick_before_returning() -> Result<()> {
        let mut channel = Channel {
            flags: PLAYING | OPTION | TIMED,
            delay: 5,
            to: 4,
            ..Channel::zeroed()
        };
        let expressions = Expressions::default();
        channel.update(&expressions)?;
        assert_eq!((channel.time_left, channel.delay), (-1, 4));
        channel.update(&expressions)?;
        assert_eq!((channel.flags, channel.from, channel.to), (ENDED, 4, 6));
        assert_eq!(channel.weight, 0.25);
        for _ in 0..3 {
            assert!(!channel.update(&expressions)?);
        }
        assert_eq!(channel.weight, 1.);
        assert!(channel.update(&expressions)?);
        Ok(())
    }

    #[test]
    fn reset_waits_for_existing_delay_and_return_blend() -> Result<()> {
        let expressions = Expressions::default();
        let mut channel = Channel {
            flags: PLAYING | RESET,
            delay: 1,
            to: 2,
            ..Channel::zeroed()
        };
        channel.update(&expressions)?;
        assert_eq!(channel.to, 2);
        channel.update(&expressions)?;
        assert_eq!((channel.from, channel.to, channel.delay), (2, 0, 10));
        for _ in 0..10 {
            channel.update(&expressions)?;
        }
        assert_ne!(channel.flags & RETURNING, 0);
        channel.update(&expressions)?;
        assert_eq!((channel.flags, channel.delay), (ENDED, -1));
        Ok(())
    }
}
