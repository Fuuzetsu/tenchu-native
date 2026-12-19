use super::*;

const ACTIVE: u16 = 1;
const CHANGE_KEY: u16 = 0x8000;
const RESET: u16 = 16;
const RETURNING: u16 = 32;

fn due(frame: i16, previous: i32, pal: bool) -> bool {
    frame == -1
        || i32::from(frame) == previous
        || (pal && previous != 0 && previous % 6 == 0 && i32::from(frame) == previous - 1)
}

impl<S: ReadAt> Performer<'_, '_, S> {
    pub(super) fn voice(&mut self, index: u16) {
        let id = index.wrapping_add(if self.bindings.bank == 1 { 3001 } else { 4001 });
        self.host
            .audio
            .stereo(id, Some(self.t.group as u8 as u16), false, [0x3fff; 2]);
    }
    pub(super) fn channel(&mut self, channel: u32, key: u32, option: u32) -> Result<()> {
        let (service, option) = if channel < 2 {
            (op::PlayChannel, option)
        } else {
            (op::BlendChannel, (option as f32).to_bits())
        };
        self.host
            .request(self.ram, service, [self.model, channel, key, option])?;
        Ok(())
    }
    fn mouth(&self) -> Result<u32> {
        self.ram.read(self.model + 180)
    }
    fn reset_mouth(&mut self) -> Result<()> {
        let mouth = self.mouth()?;
        if mouth != 0 {
            let flags = self.ram.read::<u16>(mouth + 26)?;
            self.ram.write(mouth + 26, bytes_of(&(flags | RESET)))?;
        }
        Ok(())
    }
    fn pose_mouth(&mut self) -> Result<()> {
        let mouth = self.mouth()?;
        let flags = self.ram.read::<u16>(mouth + 26)?;
        self.ram
            .write(mouth + 26, bytes_of(&(flags & !(RESET | RETURNING))))?;
        self.channel(1, self.t.keyframe.into(), 10)
    }
    pub(super) fn dialogue(&mut self, opcode: u32, len: u32) -> Result<()> {
        match opcode {
            0x79 => {
                let p = self.t.script;
                self.voice(self.ram.read::<u32>(p)? as u16);
                self.t.speech = u16::from(self.mouth()? != 0);
                self.t.keyframe = 0;
                self.t.frame = -1;
                self.t.speech_cut = self.t.cut;
                self.t.voice = p + 4;
                self.t.script += len.checked_sub(4).ok_or("Invalid RFD speech track")? & !3;
            }
            0x7a | 0x7b => {
                self.t.keyframe = (opcode & 1) as u16;
                self.t.speech |= CHANGE_KEY;
            }
            0x7c if self.mouth()? != 0 => {
                self.t.speech = 0;
                self.reset_mouth()?;
            }
            _ => {}
        }
        Ok(())
    }
    pub(super) fn speak(&mut self) -> Result<()> {
        if self.t.speech & ACTIVE == 0 {
            return Ok(());
        }
        if self.t.speech & CHANGE_KEY != 0 {
            self.t.speech &= !CHANGE_KEY;
            if self.t.keyframe < 2 {
                self.pose_mouth()?;
            }
        }
        if self.t.speech_cut != self.t.cut
            || !due(self.t.frame, self.bindings.frame, self.bindings.pal != 0)
        {
            return Ok(());
        }
        let [action, frame, cut] = self.ram.read::<[i16; 3]>(self.t.voice)?;
        match action as u8 {
            0 => self.reset_mouth()?,
            1 => self.pose_mouth()?,
            _ => {}
        }
        self.t.voice += 6;
        self.t.frame = frame;
        self.t.speech_cut = cut;
        if frame == -1 {
            self.t.speech &= !ACTIVE;
            self.reset_mouth()?;
        }
        Ok(())
    }
}

#[test]
fn pal_speech_reaches_a_key_in_the_skipped_frame_once() {
    let updates = [3, 4, 6, 7, 8, 9, 10, 12];
    let reached = |key, pal| {
        updates
            .into_iter()
            .filter(|&f| due(key, f, pal))
            .collect::<Vec<_>>()
    };
    assert_eq!(reached(5, true), [6]);
    assert_eq!(reached(11, true), [12]);
    assert!(reached(5, false).is_empty());
    assert_eq!(reached(4, true), [4]);
}
