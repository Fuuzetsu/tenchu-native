//! Hit animation changes the model before health, sound and contact
//! effects. The attacker's camera starts after both expression channels.
use super::*;

const TIMED: u32 = 39;
const HEALTH: u32 = 40;
const NOISE: u32 = 41;
const IMPACT: u32 = 42;
const ATTACKER: u32 = 43;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(in crate::actors::player) struct Reaction {
    source: u32,
    clip: u32,
    voice: i32,
    joint: u32,
    blend: u32,
    next: u32,
}

pub(in crate::actors::player) fn in_reaction(resume: u32) -> bool {
    matches!(resume, TIMED..=ATTACKER)
}

impl Player<'_, '_> {
    pub(super) fn react(
        &mut self,
        next: u32,
        clip: u32,
        voice: i32,
        joint: u32,
        blend: u32,
    ) -> Result<u32> {
        self.react_from(self.read(SOURCE)?, next, clip, voice, joint, blend)
    }

    pub(super) fn react_from(
        &mut self,
        source: u32,
        next: u32,
        clip: u32,
        voice: i32,
        joint: u32,
        blend: u32,
    ) -> Result<u32> {
        self.scene.reaction = Reaction {
            source,
            clip,
            voice,
            joint,
            blend,
            next,
        };
        self.ram.write(
            self.world + std::mem::offset_of!(Scene, reaction) as u32,
            bytes_of(&self.scene.reaction),
        )?;
        self.resume_hit(0)
    }

    pub(in crate::actors::player) fn resume_hit(&mut self, resume: u32) -> Result<u32> {
        let hit = self.scene.reaction;
        match resume {
            0 | TIMED => {
                if resume == 0
                    && !(3000..5100).contains(&self.read::<i16>(132)?)
                    && self.ram.read::<u32>(hit.source + 148)? & 0x100 != 0
                {
                    return Ok(TIMED);
                }
                self.play(hit.clip, hit.blend)?;
                self.write(MODEL + 96, 0i32)?;
                if !crate::arena::is_player(self.read::<u8>(915)?) {
                    return Ok(HEALTH);
                }
                let last = self.read::<u32>(1168)?;
                if self.scene.online != 0
                    && last != 0
                    && crate::arena::is_player(self.ram.read::<u8>(last + 915)?)
                {
                    return Ok(HEALTH);
                }
                return Ok(NOISE);
            }
            HEALTH if crate::arena::is_player(self.read::<u8>(915)?) => return Ok(NOISE),
            HEALTH | NOISE => return Ok(IMPACT),
            IMPACT => {
                self.channel(0, 3, 1)?;
                self.channel(1, 5, 1)?;
                if self.ram.read::<u32>(hit.source + 148)? & 0x800000 == 0 {
                    return Ok(ATTACKER);
                }
            }
            ATTACKER => {}
            _ => unreachable!(),
        }
        hit_shot(self.ram, self.actor, hit.source)?;
        Ok(hit.next)
    }
}
