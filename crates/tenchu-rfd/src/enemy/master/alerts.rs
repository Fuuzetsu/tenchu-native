use super::*;
use crate::effects::transitions;

fn noise(ram: &mut Memory<'_>, stage: u32) -> Result<()> {
    ram.write(stage + 0x29c, &[0; 4])?;
    let mut time = ram.read::<[i16; 4]>(stage + 0x2a0)?;
    let mut count = ram.read::<i8>(stage + 0x2d8)?;
    for (i, t) in time.iter_mut().enumerate() {
        if *t > 0 {
            *t -= 1;
        } else if *t == 0 {
            ram.write(stage + 0x2a8 + 2 * i as u32, &[0; 2])?;
            *t = -1;
            if count > 0 {
                count -= 1;
            }
        }
    }
    ram.write(stage + 0x2a0, bytes_of(&time))?;
    ram.write(stage + 0x2d8, bytes_of(&count))
}

fn spread(level: &mut [i32; 3], state: u16, side: usize, shared: bool, split: bool) {
    if shared {
        let next = match state {
            8 => 8,
            4 if level[0] <= 1 || level[1] <= 1 => 4,
            2 if level[0] != 8 || level[1] != 8 => 2,
            0 | 1 if level[0] == 0 || level[1] == 0 => 1,
            _ => return,
        };
        level[..2].fill(next);
    } else {
        match state {
            8 => level[side] = 8,
            4 if level[side] <= 1 => level[side] = 4,
            2 => {
                for alert in &mut level[..=usize::from(split)] {
                    if *alert != 8 {
                        *alert = 2;
                    }
                }
            }
            0 | 1 if level[side] == 0 => level[side] = 1,
            _ => {}
        }
    }
}

fn compare(best: &mut f32, value: f32) {
    if value < *best {
        *best = value;
    }
}

impl<S> Host<S> {
    fn puppet(
        &mut self,
        ram: &mut Memory<'_>,
        s: &Scene,
        a: u32,
        dog: bool,
        state: u32,
    ) -> Result<()> {
        if dog {
            let timer = ram.read::<i16>(s.actors + 0x2d0)?.wrapping_sub(1);
            ram.write(s.actors + 0x2d0, bytes_of(&timer))?;
            if timer < 0 {
                ram.write(a + 1347, &[1])?;
                transitions::cloud(self, ram, ram.read(a + 32)?)?;
            }
            flags(ram, a + 1228, 0, 0x80000000)?;
        } else {
            let mut timer = ram.read::<i16>(a + 1362)?.wrapping_add(1);
            let limit = if s.pal != 0 { 400 } else { 480 };
            if timer > limit || ram.read::<f32>(a + 1304)? >= 1000. || state & 0x8080 != 0 {
                ram.write(a + 156, &[0])?;
                ram.write(s.actors + 0x2ce, &[0; 2])?;
                timer = 0;
            }
            ram.write(a + 1362, bytes_of(&timer))?;
        }
        Ok(())
    }
    pub(super) fn alerts(&mut self, ram: &mut Memory<'_>, s: &Scene) -> Result<()> {
        noise(ram, s.actors)?;
        let [first, second] = s.players;
        let mut distance = ram.read::<[f32; 2]>(s.distance)?;
        let split = s.split != 0;
        if split && s.stage < 20 && first != 0 && second != 0 {
            let p = ram.read::<[f32; 3]>(first + 32)?;
            let q = ram.read::<[f32; 3]>(second + 32)?;
            let d = glam::Vec3::from(p).distance(q.into());
            for best in &mut distance {
                compare(best, d);
            }
        }
        // The third entry accepts non-player targets but has no HUD.
        let mut level = [1, 1, 0];
        for i in 0..s.count(ram)? {
            let Some(actor) = s.ready(ram, i)? else {
                continue;
            };
            let state = ram.read::<u32>(actor + 800)?;
            let dog = ram.read::<u16>(actor + 376)? == 71;
            if ram.read::<u8>(actor + 156)? != 0 {
                self.puppet(ram, s, actor, dog, state)?;
            }
            let profile = ram.read::<u32>(actor + 816)?;
            if ram.read::<u8>(profile)? != 3
                && state & 0x8000 == 0
                && ram.read::<f32>(actor + 72)? >= 1.
            {
                compare(&mut distance[0], ram.read(actor + 1304)?);
                if split {
                    compare(&mut distance[1], ram.read(actor + 1308)?);
                }
            }
            let alert = ram.read::<u16>(actor + ALERT)?;
            if ram.read::<u32>(actor + 1228)? & 0x2000 != 0 || alert == 16 {
                continue;
            }
            if !split && dog {
                if level[0] != 8 {
                    level[..2].fill(2);
                }
                continue;
            }
            let target = ram.read::<u32>(actor + 1268)?;
            let player = ram.read::<u8>(target + 915)?;
            let side = if self
                .tools
                .arena
                .as_ref()
                .is_some_and(|a| a.config.mission.is_some())
                && crate::arena::is_player(player)
            {
                0
            } else {
                player.min(2)
            };
            spread(&mut level, alert, side.into(), s.stage == 24, split);
        }
        ram.write(s.actors + 0x29a, bytes_of(&(level[0].max(level[1]) as u16)))?;
        if s.record != 0 {
            ram.write(s.record, bytes_of(&distance[1]))?;
            ram.write(s.record + 4, &[level[1] as u8])?;
        } else if s.playback != 0 {
            distance[1] = ram.read(s.playback)?;
            level[1] = ram.read::<i8>(s.playback + 4)?.into();
        }
        ram.write(s.distance, bytes_of(&distance))?;
        ram.write(s.alert, bytemuck::cast_slice(&level[..2]))?;
        let mut voices = ram.read::<[i16; 8]>(s.actors + 0x2b0)?;
        for cooldown in &mut voices {
            if *cooldown > 0 {
                *cooldown -= 1;
            }
        }
        ram.write(s.actors + 0x2b0, bytes_of(&voices))
    }
}

#[cfg(test)]
mod tests {
    use super::spread;

    #[test]
    fn noise_replaces_investigation_on_both_sides_but_cannot_lower_combat() {
        let mut level = [1, 1, 0];
        spread(&mut level, 4, 0, false, true);
        spread(&mut level, 8, 1, false, true);
        spread(&mut level, 2, 2, false, true);
        assert_eq!(level, [2, 8, 0]);
    }

    #[test]
    fn stage_24_shares_a_non_player_targets_alert() {
        let mut level = [1, 1, 0];
        spread(&mut level, 8, 2, true, true);
        spread(&mut level, 2, 0, true, true);
        assert_eq!(level, [8, 8, 0]);
    }
}
