//! The stage task chooses at most 102 lamps by distance from the
//! protagonist. Keep the same search for a partner in another room.
use super::Display;
use crate::{coop::Partner, random::Random, scenery::Flicker};
use tenchu_assets::kurenai::scenery::Light;

// Slots 0..=128 retain their retail meanings, including the rejected
// final effect slot. A weapon may still refer to last field's bank.
pub(super) const PARTNER_FIRST: u8 = 129;
pub(super) const PARTNER_LAST: u8 = PARTNER_FIRST + 101;

#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) struct RoomLights {
    // XZ at MapManDispTask time can differ from the actor at end of field.
    xz: [f32; 2],
    areas: u32,
    flicker: Flicker,
    #[serde(skip)]
    lights: Vec<Light>,
}

impl RoomLights {
    pub(super) fn valid(&self) -> bool {
        self.xz.into_iter().all(f32::is_finite)
    }

    pub(super) fn restore(&mut self, display: &Display) {
        let [x, z] = self.xz;
        self.lights = display.environment.lights([x, 0., z], self.areas);
        self.flicker.apply(&mut self.lights);
        self.shared(display);
    }

    fn shared(&mut self, display: &Display) {
        // A torch in overlapping groups has one visible intensity, even
        // if the second search placed it at a different candidate index.
        for light in &mut self.lights {
            if light.flags & 0x8700 != 0
                && let Some(main) = display.lights.iter().find(|l| l.same_source(light))
            {
                light.color = main.color;
            }
        }
    }

    pub(super) fn slots(&self, point: [f32; 3], effects: &[Light]) -> [u8; 2] {
        Light::model_slots(point, &self.lights, effects).map(|id| match id {
            8..=109 => PARTNER_FIRST + (id - 8),
            _ => id,
        })
    }
}

impl Partner {
    /// Absent while both heroes use the same stage light list.
    pub fn room_lights(&self) -> Option<&[Light]> {
        self.lamps.as_ref().map(|b| b.lights.as_slice())
    }

    fn select_lights(
        &mut self,
        display: &Display,
        areas: u32,
        second: u32,
    ) -> Option<&mut RoomLights> {
        if second != areas || display.lights.len() == 102 {
            let position = self.player.actor.position;
            let lights = display.environment.lights(position.into(), second);
            if lights != display.lights {
                let bank = self.lamps.get_or_insert_with(|| {
                    Box::new(RoomLights {
                        xz: [0.; 2],
                        areas: 0,
                        flicker: display.flicker.clone(),
                        lights: Vec::new(),
                    })
                });
                bank.xz = [position.x, position.z];
                bank.areas = second;
                bank.lights = lights;
                return Some(bank);
            }
        }
        self.lamps = None;
        None
    }
}

impl Display {
    pub(super) fn tick_lights(
        &mut self,
        areas: u32,
        partner: Option<(&mut Partner, u32)>,
        random: &mut Random,
        timer: &mut impl FnMut() -> u16,
    ) {
        let other = partner.and_then(|(p, second)| p.select_lights(self, areas, second));
        // Fork as for co-op weather. Only the lead list advances the
        // mission stream and consumes recorded Timer 0 samples.
        let mut local = *random;
        let mut count = 0;
        self.flicker.tick(&mut self.lights, |n| {
            count = timer();
            random.integer(n, count)
        });
        if let Some(bank) = other {
            bank.flicker
                .tick(&mut bank.lights, |n| local.integer(n, count));
            bank.shared(self);
        }
    }
}
