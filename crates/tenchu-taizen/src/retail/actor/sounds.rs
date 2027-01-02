use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn chooseActorSound(&self, actor: i32, group: i32) -> i32 {
        self.i16(self.i32(data::actorSounds + group * 4) + (self.nextRandom() & 3) * 2) as i32
    }
    pub(crate) fn playProfileSound(&self, actor: i32, index: i32) {
        self.playProfileSoundMode(actor, index, 0);
    }
    pub(crate) fn playProfileSoundMode(&self, actor: i32, index: i32, mode: i32) {
        let mut sound: i32 = 0;
        let mut entry: i32 =
            self.i32(self.i32(actor + field::Actor_profile) + field::ActorProfile_sounds);
        if !(entry != 0) {
            return;
        }
        if (index as u32) < 12 {
            if (self.i16((data::roster + field::ActorRoster_soundCooldowns) + index * 2) as i32) > 0
            {
                return;
            }
            self.put_i16(
                (data::roster + field::ActorRoster_soundCooldowns) + index * 2,
                (self.randomBelow(90) + 90) as i16,
            );
        }
        match index {
            21 | 22 => {
                if (self.u64(actor + field::Actor_statusFlags) & 0x400000) != 0 {
                    return;
                }
            }
            _ => {}
        }
        entry = entry + (index * 4) * 2;
        if (self.u16(entry + 0) as i32) != 0xffff {
            sound = self.u16(entry + 0) as i32;
            self.playSoundAtActor(
                ((sound
                    + ((((self.i8(actor + field::Actor_soundBank) as i32) * 1000) as u16) as i32))
                    as u16) as u32,
                actor,
            );
        }
    }
    pub(crate) fn playTerrainSound(&self, actor: i32, mut index: i32) {
        let mut sounds: i32 = 0;
        let mut sound: u32 = 0;
        let mut audible: i32 = 0;
        let mut choice1 = index;
        'cases1: loop {
            match choice1 {
                4 | 5 => {
                    audible = 1;
                    choice1 = 2;
                    continue 'cases1;
                }
                2 | 3 => {
                    if (self.u16(actor + field::Actor_reaction) as i32) == 1 {
                        self.put_i8(
                            actor + field::Actor_stepCount,
                            self.i8(actor + field::Actor_stepCount).wrapping_add(1),
                        );
                    }
                    break 'cases1;
                }
                0 | 1 | 10 => {
                    break 'cases1;
                }
                _ => {
                    audible = 1;
                    break 'cases1;
                }
            }
            break;
        }
        if (audible != 0) && ((self.playerTerrainActions(actor) & 2) != 0) {
            self.emitNoise(actor + field::Actor_position, 6250000.0f32, 2, 7);
        }
        sounds = self.i32(data::terrainSounds);
        index = index + ((self.u8(actor + field::Actor_terrainIndex) as i32) * 13);
        sound = self.u16(sounds + index * 2) as u32;
        if (((sound as u16) as i32) & 8192) != 0 {
            sound = sound & 255;
        }
        self.playSoundAtActor(sound, actor);
    }
}
