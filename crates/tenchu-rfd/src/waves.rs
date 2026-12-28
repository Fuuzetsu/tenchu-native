//! Optional rules for the stage 21 objective. The retail path keeps its
//! character lookup and pair streaming when no mission is installed.
use crate::{Game, campaign};
pub use tenchu_assets::darkness::waves::*;
use tenchu_assets::{
    ReadAt, Result,
    darkness::{characters, motions},
};

#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) struct Active {
    pub mission: Mission,
    index: usize,
    pub intro: bool,
    effects: [Option<Damage>; 2],
    actors: Vec<u32>,
}

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub(crate) struct Damage {
    fixed: Option<u16>,
    multiplier: f32,
}

impl Damage {
    pub fn apply(self, roll: f32) -> f32 {
        self.fixed.map_or(roll, f32::from) * self.multiplier
    }
}

impl Active {
    pub fn begin(&mut self, index: usize) -> Result<usize> {
        let wave = self
            .mission
            .waves
            .get(index)
            .ok_or("Missing custom RFD wave")?;
        if index == 0 {
            self.effects = [None; 2];
        }
        self.index = index;
        self.intro = true;
        self.actors.clear();
        Ok(wave.enemies.len())
    }

    pub fn register(&mut self, ordinal: usize, actor: u32) -> Result<&'static Profile> {
        let enemy = self.mission.waves[self.index]
            .enemies
            .get(ordinal)
            .filter(|_| self.actors.len() == ordinal)
            .ok_or("Unexpected RFD wave placement")?;
        self.actors.push(actor);
        enemy.profile()
    }

    // Leave a gap for a retired body. The task allocator may reuse its
    // address and the remaining enemies still need their original ordinals.
    pub fn retire(&mut self, actor: u32) {
        if let Some(slot) = self.actors.iter_mut().find(|a| **a == actor) {
            *slot = 0;
        }
    }

    pub fn participants(&self) -> impl Iterator<Item = u32> + '_ {
        self.actors.iter().copied().filter(|&a| a != 0)
    }

    pub fn reserved(&self) -> usize {
        self.mission.waves[self.index..]
            .iter()
            .map(|w| w.enemies.len())
            .sum::<usize>()
            - self.actors.len()
    }

    fn member(&self, actor: u32) -> Option<(&Wave, &Enemy)> {
        if actor == 0 {
            return None;
        }
        let slot = self.actors.iter().position(|&a| a == actor)?;
        let wave = &self.mission.waves[self.index];
        Some((wave, &wave.enemies[slot]))
    }

    pub fn contains(&self, actor: u32) -> bool {
        self.member(actor).is_some()
    }

    pub fn health(&self, actor: u32, base: f32) -> f32 {
        let Some((wave, enemy)) = self.member(actor) else {
            return base;
        };
        let hp = enemy.hp.map_or(base, f32::from);
        (hp * factor(self.mission.scale.hp, wave.scale.hp, enemy.scale.hp))
            .round()
            .max(1.)
    }

    pub fn damage(&self, actor: u32) -> Option<Damage> {
        let (wave, enemy) = self.member(actor)?;
        Some(Damage {
            fixed: enemy.damage,
            multiplier: factor(
                self.mission.scale.damage,
                wave.scale.damage,
                enemy.scale.damage,
            ),
        })
    }

    // The Xbox clears poison credit for players. Keep only the damage rule
    // alongside the effect, so a later tick never refers to a retired task.
    pub fn poison(&mut self, slot: u8, source: u32) {
        let rule = self.damage(source);
        if let Some(effect) = self.effects.get_mut(usize::from(slot)) {
            *effect = rule;
        }
    }
    pub fn poison_damage(&self, slot: u8) -> Option<Damage> {
        self.effects.get(usize::from(slot)).copied().flatten()
    }
}

fn factor(mission: u16, wave: u16, enemy: u16) -> f32 {
    (u32::from(mission) * u32::from(wave) * u32::from(enemy)) as f32 / 1_000_000.
}

impl<S: ReadAt> Game<S> {
    pub fn wave_portrait(
        &self,
        kind: u8,
    ) -> Result<(characters::Character, motions::Rig, motions::Frame)> {
        let files = &self.host.files;
        motions::portrait(
            files.disc(),
            &files.profiles,
            &files.resources.catalog,
            kind,
        )
    }

    /// Start in a fresh session. Solo uses the supplied hero and difficulty,
    /// co-op uses the normal two-controller roster (also used by netplay).
    pub fn start_waves(
        &mut self,
        mission: Mission,
        solo: Option<(campaign::Hero, u8)>,
    ) -> Result<()> {
        mission.validate()?;
        if let Some((hero, difficulty)) = solo {
            self.advance_to_title()?;
            self.start_solo_multiplayer(campaign::Mission {
                hero,
                stage: STAGE,
                difficulty,
                ..Default::default()
            })?;
        } else {
            self.advance_to_coop(STAGE)?;
        }
        self.host.tools.waves = Some(Active {
            mission,
            index: 0,
            intro: false,
            effects: [None; 2],
            actors: Vec::new(),
        });
        Ok(())
    }

    pub fn wave_intro(&self) -> bool {
        self.host
            .tools
            .waves
            .as_ref()
            .is_some_and(|active| active.intro)
    }

    pub fn wave_progress(&self) -> Option<(&Mission, usize)> {
        let active = self.host.tools.waves.as_ref()?;
        Some((&active.mission, active.index + 1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplicate_attackers_keep_separate_rules() -> Result<()> {
        let mut mission = Mission::default();
        mission.scale.damage = 200;
        let wave = &mut mission.waves[0];
        wave.scale.damage = 75;
        wave.scale.hp = 150;
        let mut enemy = Enemy::new(33);
        enemy.hp = Some(70);
        enemy.damage = Some(8);
        enemy.scale.damage = 50;
        wave.enemies[1] = enemy;
        let mut active = Active {
            mission,
            index: 0,
            intro: false,
            effects: [None; 2],
            actors: Vec::new(),
        };
        active.begin(0)?;
        active.register(0, 15)?;
        active.register(1, 25)?;
        assert_eq!(active.health(15, 40.), 60.);
        assert_eq!(active.health(25, 40.), 105.);
        assert_eq!(active.damage(15).unwrap().apply(10.), 15.);
        active.poison(1, 25);
        assert_eq!(active.damage(25).unwrap().apply(10.), 6.);
        assert!(active.damage(99).is_none());
        active.retire(15);
        assert!(active.damage(15).is_none());
        assert!(active.damage(0).is_none());
        assert_eq!(active.damage(25).unwrap().apply(10.), 6.);
        active.begin(1)?;
        assert!(active.poison_damage(0).is_none());
        assert_eq!(active.poison_damage(1).unwrap().apply(10.), 6.);
        assert!(active.damage(25).is_none());
        Ok(())
    }
}
