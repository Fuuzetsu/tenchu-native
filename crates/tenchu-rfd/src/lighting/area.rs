//! Camera-visible lamps and the flame effects attached to the active list.
use super::{
    bank::{Bank, FIRST_AREA},
    visibility::Views,
};
use glam::Vec3;
use tenchu_assets::{
    Result,
    darkness::lighting::{Light, rooms::Room},
};

const LIMIT: usize = 21;
#[derive(Default, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub(super) struct Candidate {
    pub preset: Light,
    pub distance: f32,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Selection {
    pub(super) entries: [Candidate; LIMIT],
    pub(crate) count: usize,
}

impl Selection {
    pub(super) fn begin(&mut self, presets: &[Light]) {
        // Direct assignments (stage 0 and the stage 9 boss) preserve old distances.
        self.count = presets.len();
        for (slot, &preset) in self.entries.iter_mut().zip(presets) {
            slot.preset = preset;
        }
    }

    pub(super) fn set(
        &mut self,
        room: &Room,
        set: usize,
        first: bool,
        focus: Vec3,
        views: &Views,
    ) -> Result<()> {
        let Some(set) = room.sets.get(set) else {
            return Err("Unknown RFD light set".into());
        };
        let count = if first { 1 } else { set.count };
        for &id in &set.groups[..count] {
            if let Some(group) = room.groups.get(usize::from(id)) {
                self.consider(focus, group, |p| views.index(0, p) != 0);
            }
        }
        Ok(())
    }

    pub(super) fn consider(
        &mut self,
        focus: Vec3,
        group: &[Light],
        visible: impl Fn(Vec3) -> bool,
    ) {
        for &preset in group {
            let p = Vec3::from(preset.position);
            let x = p.x - focus.x;
            let z = p.z - focus.z;
            let distance = x * x + z * z;
            if distance > 400. * 400. && !visible(p) {
                continue;
            }
            let index = if self.count < LIMIT {
                self.count += 1;
                self.count - 1
            } else {
                let mut farthest = distance;
                let mut replace = None;
                for (i, candidate) in self.entries.iter().enumerate() {
                    if candidate.distance > farthest {
                        replace = Some(i);
                        farthest = candidate.distance;
                    }
                }
                let Some(index) = replace else {
                    continue;
                };
                index
            };
            self.entries[index] = Candidate { preset, distance };
        }
    }

    pub(super) fn apply(&self, bank: &mut Bank, hidden: u8, capacities: [i16; 3]) -> Effects {
        let mut effects = Effects::default();
        let mut index = FIRST_AREA;
        for entry in &self.entries[..self.count] {
            let source = entry.preset;
            let flags = source.flags;
            if flags & 0x1000 != 0 && hidden & source.mode != 0 {
                continue;
            }
            bank.set(index, source.into());
            let p = Vec3::from(source.position).extend(1.).to_array();
            let group = if flags & 0x8000 != 0 {
                Some(0)
            } else if flags & 0xc00 != 0 {
                Some(1)
            } else if flags & 0x4000 != 0 {
                Some(2)
            } else {
                None
            };
            if let Some(group) = group
                && effects.sites[group].count < capacities[group]
            {
                effects.sites[group].push(p, index);
                if group == 0 || group == 1 && flags & 0x400 == 0 {
                    effects.contacts.push(p, index);
                }
            }
            index += 1;
        }
        bank.disable_from(index);
        effects
    }
}

#[derive(Default)]
pub(super) struct Sites {
    count: i16,
    positions: [[f32; 4]; LIMIT],
    lights: [i16; LIMIT],
}

impl Sites {
    fn push(&mut self, position: [f32; 4], index: usize) {
        self.positions[self.count as usize] = position;
        self.lights[self.count as usize] = index as i16;
        self.count += 1;
    }
    pub fn positions(&self) -> &[[f32; 4]] {
        &self.positions[..self.count as usize]
    }
    pub fn lights(&self) -> &[i16] {
        &self.lights[..self.count as usize]
    }
}

#[derive(Default)]
pub(super) struct Effects {
    pub sites: [Sites; 3],
    pub contacts: Sites,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lamp(x: f32, flags: u16) -> Light {
        Light {
            position: [x, -1800., 0.],
            flags,
            mode: 2,
            enabled: 1,
            ..Light::default()
        }
    }

    #[test]
    fn keep_nearby_offscreen_lights_and_break_ties_in_source_order() {
        let mut selected = Selection::default();
        selected.consider(Vec3::ZERO, &[lamp(401., 0), lamp(400., 0)], |_| false);
        assert_eq!(selected.count, 1);
        selected.consider(Vec3::ZERO, &[lamp(500., 0); LIMIT - 1], |_| true);
        selected.consider(Vec3::ZERO, &[lamp(-500., 0), lamp(-450., 0)], |_| true);
        assert_eq!(selected.entries[0].preset.position[0], 400.);
        assert_eq!(selected.entries[1].preset.position[0], -450.);
        assert!(
            selected.entries[2..]
                .iter()
                .all(|c| c.preset.position[0] == 500.)
        );
    }

    #[test]
    fn hidden_lamps_compact_slots_and_flame_limits_also_restrict_contacts() {
        let mut selected = Selection::default();
        selected.begin(&[
            lamp(1., 0x9000),
            lamp(2., 0x8400),
            lamp(3., 0x8000),
            lamp(4., 0x400),
            lamp(5., 0x800),
            lamp(6., 0x4000),
        ]);
        let mut bank = Bank::default();
        let result = selected.apply(&mut bank, 2, [1, 2, 1]);
        assert_eq!(result.sites[0].lights(), [4]);
        assert_eq!(result.sites[1].lights(), [6, 7]);
        assert_eq!(result.sites[2].lights(), [8]);
        assert_eq!(result.contacts.lights(), [4, 7]);
        assert_eq!(bank.lights[5].position[0], 3.);
        assert_eq!(bank.lights[8].enabled, 1);
        selected.apply(&mut bank, 0, [0; 3]);
        assert_eq!(bank.lights[4].position[0], 1.);
    }
}
