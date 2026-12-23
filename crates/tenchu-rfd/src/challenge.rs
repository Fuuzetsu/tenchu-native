//! Optional direct mission rules. All rolls are supplied by the caller.
//! Do not consume the simulation RNG while choosing replacements.
use crate::{EQUIPMENT, Game, campaign::Mission, enemy::Placement, host::Memory, items};
#[cfg(all(test, not(target_arch = "wasm32")))]
use bytemuck::Zeroable;
use bytemuck::bytes_of;
use tenchu_assets::{ReadAt, Result};

/// Placement type, model and response table. Several combat styles share
/// an appearance. Other actors borrow a guard body for a scripted action.
#[rustfmt::skip]
pub const GUARDS:&[(u8,u8,u8)]=&[
    (46,32,23), (47,32,24), (48,32,25), (49,35,26), (50,35,27),
    (51,35,28), (52,36,29), (53,36,30), (54,37,31), (55,39,32),
    (56,39,33), (57,40,34), (58,40,35), (60,41,36), (61,42,37),
    (62,43,38), (63,44,39), (64,45,40), (65,46,41), (66,46,42),
    (71,52,46), (72,53,47), (73,54,48), (74,54,49), (75,54,50),
    (76,55,36), (77,56,36), (78,57,36), (80,59,52), (81,61,53),
    (82,62,54), (108,104,73), (109,104,74), (110,104,75), (111,105,76),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Patrol {
    pub choice: u32,
    pub facing: Option<u16>,
    pub health_percent: u16,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Challenge {
    pub seed: u32,
    pub health: Option<u16>,
    /// Counts in EQUIPMENT order. A stack of 255 has unlimited uses.
    pub items: [u8; EQUIPMENT.len()],
    /// Zero keeps the original pickup at this placement index.
    #[serde(with = "serde_big_array::BigArray")]
    pub pickups: [u8; 64],
    pub profiles: Vec<u8>,
    #[serde(with = "serde_big_array::BigArray")]
    pub patrols: [Patrol; 128],
}

pub fn ground_item(id: usize) -> bool {
    EQUIPMENT.iter().any(|&(code, _)| code == id)
        && items::placements::placed_action(10000 + id as u16)
}

impl Challenge {
    fn validate(&self) -> Result<()> {
        if self.health.is_some_and(|n| !(1..=999).contains(&n))
            || self.items.iter().filter(|n| **n != 0).count() > 6
            || self.items.iter().any(|n| *n != 255 && *n > 25)
            || self
                .pickups
                .iter()
                .any(|&id| id != 0 && !ground_item(id.into()))
            || self
                .profiles
                .iter()
                .any(|id| !GUARDS.iter().any(|(kind, _, _)| kind == id))
            || self.patrols.iter().any(|p| {
                p.facing.is_some_and(|hd| hd >= 360) || !(1..=400).contains(&p.health_percent)
            })
        {
            return Err("Invalid Return from Darkness challenge rules.".into());
        }
        Ok(())
    }

    pub(crate) fn pickup(&self, slot: i32, code: u16) -> u16 {
        if let Some(&id) = self.pickups.get(slot as usize)
            && id != 0
            && ground_item(usize::from(code.wrapping_sub(10000)))
        {
            10000 + u16::from(id)
        } else {
            code
        }
    }

    pub(crate) fn unlimited(&self, id: i16) -> bool {
        EQUIPMENT
            .iter()
            .zip(self.items)
            .any(|(&(code, _), n)| code == id as usize && n == 255)
    }
}

impl<S: ReadAt> Game<S> {
    pub fn start_challenge(&mut self, mission: Mission, rules: Challenge) -> Result<()> {
        rules.validate()?;
        if EQUIPMENT
            .iter()
            .zip(rules.items)
            .any(|(&(id, _), n)| n != 0 && !mission.hero.allows_extra(id))
            || rules
                .pickups
                .iter()
                .any(|&id| !mission.hero.allows_extra(usize::from(id)))
        {
            return Err("Only Tesshu can use the bamboo gun.".into());
        }
        self.start_mission(mission)?;
        self.host.rng.0 = rules.seed;
        self.host.tools.challenge = Some(Box::new(Active {
            mission,
            rules,
            overrides: Vec::new(),
            bodies: Vec::new(),
        }));
        Ok(())
    }

    pub fn challenge(&self) -> Option<&Challenge> {
        self.host.tools.challenge.as_deref().map(|a| &a.rules)
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) struct Active {
    mission: Mission,
    pub rules: Challenge,
    overrides: Vec<Option<Replacement>>,
    pub(crate) bodies: Vec<Option<String>>,
}

#[derive(Copy, Clone, Debug, serde::Serialize, serde::Deserialize)]
struct Replacement {
    profile: [u8; 2],
    heading: i16,
    health: u16,
}

impl Placement {
    pub(crate) fn patrol(&self, difficulty: u8) -> bool {
        let [kind, id] = self.profile;
        GUARDS.iter().any(|&(ty, _, ai)| kind == ty && id == ai)
            && self.difficulty & (1 << difficulty) != 0
            && self.mode == 0
            && self.variant == 0
            && self.group == 0
            && self.wait == 0
    }
}

impl Active {
    pub(crate) fn body(&self, index: usize) -> Option<&str> {
        self.overrides.get(index)?.as_ref()?;
        self.bodies.get(index)?.as_deref()
    }

    fn plan(&mut self, ram: &Memory<'_>, layout: u32, count: u32) -> Result<()> {
        let mut profiles = Vec::new();
        let mut placed = Vec::new();
        for index in 0..count {
            let slot: Placement = ram.read(layout + 64 * index)?;
            let patrol = slot.patrol(self.mission.difficulty);
            if patrol
                && self.rules.profiles.contains(&slot.profile[0])
                && !profiles.contains(&slot.profile)
            {
                profiles.push(slot.profile);
            }
            placed.push(patrol.then_some(slot));
        }
        self.overrides = placed
            .iter()
            .zip(self.rules.patrols)
            .map(|(slot, roll)| {
                let slot = slot.as_ref()?;
                let profile = if profiles.is_empty() {
                    slot.profile
                } else {
                    profiles[roll.choice as usize % profiles.len()]
                };
                Some(Replacement {
                    profile,
                    heading: roll.facing.map_or(slot.heading, |v| v as i16),
                    health: roll.health_percent,
                })
            })
            .collect();
        Ok(())
    }

    pub(crate) fn apply(
        &mut self,
        ram: &mut Memory<'_>,
        layout: u32,
        count: u32,
        stage: u32,
    ) -> Result<()> {
        if count > 128 || layout == 0 || stage != u32::from(self.mission.stage) {
            return Ok(());
        }
        // The bonus mission reuses its static placement table on retry.
        if self.overrides.len() != count as usize {
            self.plan(ram, layout, count)?;
        }
        for (index, entry) in self.overrides.iter().enumerate() {
            if let Some(change) = entry {
                let address = layout + index as u32 * 64;
                ram.write(address, &change.profile)?;
                ram.write(address + 6, bytes_of(&change.heading))?;
            }
        }
        Ok(())
    }

    pub(crate) fn guard_health(&self, index: u16, base: f32) -> f32 {
        if let Some(Some(change)) = self.overrides.get(index as usize) {
            (base * f32::from(change.health) * 0.01).max(1.)
        } else {
            base
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    fn rules() -> Challenge {
        Challenge {
            seed: 17,
            health: None,
            items: [0; EQUIPMENT.len()],
            pickups: [59; 64],
            profiles: vec![47, 48],
            patrols: [Patrol {
                choice: 1,
                facing: Some(135),
                health_percent: 125,
            }; 128],
        }
    }

    #[test]
    fn loose_supplies_change_without_replacing_armed_traps_or_keys() {
        let mut rules = rules();
        assert_eq!(rules.pickup(0, 10003), 10059);
        for code in [
            10010, 10041, 10048, 10049, 10050, 10051, 10052, 10053, 10056, 10057,
        ] {
            assert_eq!(rules.pickup(0, code), code);
        }
        rules.pickups[0] = 10;
        assert!(rules.validate().is_err());
        rules.pickups[0] = 11;
        rules.items[..7].fill(1);
        assert!(rules.validate().is_err());
    }

    #[test]
    fn placement_preserves_routes_loot_and_scripted_roles() -> Result<()> {
        let mut active = Active {
            mission: Mission::default(),
            rules: rules(),
            overrides: Vec::new(),
            bodies: Vec::new(),
        };
        let slot = Placement {
            profile: [46, 23],
            heading: 30,
            difficulty: 7,
            scripts: 5000,
            items: [10012, 0, 0, 0],
            ..Placement::zeroed()
        };
        let layout = [
            slot,
            Placement {
                profile: [47, 24],
                ..slot
            },
            Placement {
                profile: [48, 25],
                difficulty: 4,
                ..slot
            },
            Placement {
                profile: [46, 58],
                ..slot
            },
            Placement { wait: 1, ..slot },
            Placement { group: 2, ..slot },
            Placement { mode: 2, ..slot },
        ];
        let mut bytes = [0; 512];
        let mut ram = Memory(&mut bytes);
        ram.write(64, bytes_of(&layout))?;
        active.apply(&mut ram, 64, layout.len() as u32, 3)?;
        let updated = ram.read::<Placement>(64)?;
        assert_eq!(updated.profile, [47, 24]);
        assert_eq!(updated.heading, 135);
        assert_eq!((updated.scripts, updated.items), (slot.scripts, slot.items));
        assert_eq!(
            ram.bytes(192, 5 * 64)?.as_ref(),
            bytemuck::cast_slice::<_, u8>(&layout[2..])
        );
        assert_eq!(active.guard_health(0, 70.), 87.5);
        assert_eq!(active.guard_health(3, 70.), 70.);
        active.bodies = vec![Some("disc:32".into()); layout.len()];
        assert_eq!(active.body(0), Some("disc:32"));
        assert_eq!(active.body(1), Some("disc:32"));
        for index in 2..layout.len() {
            assert_eq!(active.body(index), None, "protected placement {index}");
        }
        Ok(())
    }
}
