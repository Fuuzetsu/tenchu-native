//! Only the setup of a retail spray can paint a weapon. Keep the film
//! on its original mount while sheathed, never on part 7 of the body.
use super::{Settings, UNITS, World};
use crate::visuals::blood::{Blood, WeaponFilm};
use glam::{Mat3, Vec3};
use std::collections::BTreeMap;
use tenchu_kurenai::{combat::weapon::Mount, player::Actor};

#[derive(serde::Serialize, serde::Deserialize)]
struct Stain {
    owner: usize,
    definition: u16,
    kind: u16,
    bone: usize,
    film: WeaponFilm,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Blades(Vec<Stain>);

#[derive(Clone, Copy)]
pub(crate) struct Sample {
    pub amount: f32,
    pub wet: f32,
    pub flow: Vec3,
}

fn mounts(unit: &Actor) -> impl Iterator<Item = &Mount> {
    std::iter::once(&unit.weapons.primary).chain(unit.weapons.secondary.as_ref())
}

fn visible(world: &World, unit: &Actor, mount: &Mount) -> bool {
    world.mission.weapon_override(unit).unwrap_or(mount.visible)
}

// Attack shapes 1 and 2 sweep the primary and secondary attachment.
// A hit can close that slot before the victim starts its reaction.
// In that case use the hand flags sampled by the original weapon trail task.
fn hands(world: &World, unit: &Actor) -> u16 {
    let mut hands = 0;
    for strike in unit.actor.strike.slots.iter().flatten() {
        hands |= match strike.shape as i8 {
            1 => 2,
            2 => 4,
            _ => 0,
        };
    }
    if hands == 0 && !unit.actor.strike.active() {
        hands = world
            .mission
            .combat
            .poses
            .get(&unit.actor.id)
            .map_or(unit.weapons.flags, |p| p.weapon_flags)
            & 6;
    }
    hands
}

impl Blades {
    pub fn empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    pub fn hit(&mut self, w: &World, actors: &BTreeMap<usize, &Actor>, victim: &Actor, tick: u64) {
        let d = &victim.actor.damage;
        let Some(owner) = d.owner else { return };
        let Some(unit) = actors.get(&owner) else {
            return;
        };
        // An arrow or item can have the same owner as a drawn blade.
        // A death reaction can replace the direct source with the victim.
        if victim.actor.id == owner
            || d.flags & 0x2000 != 0
            || (d.source != Some(owner)
                && !(d.source == Some(victim.actor.id) && d.category == unit.actor.category))
        {
            return;
        }
        let active = hands(w, unit);
        if active == 0 && (unit.actor.strike.active() || !matches!(d.flags & 0x3f, 1 | 2)) {
            return;
        }
        for m in mounts(unit) {
            if !visible(w, unit, m)
                || !super::super::actors::blade(m.kind, Some(1))
                || active != 0 && active & (1 << m.hand) == 0
            {
                continue;
            }
            let mark = if let Some(mark) = self.0.iter_mut().find(|s| {
                s.owner == owner
                    && s.bone == m.bone
                    && s.kind == m.kind
                    && s.definition == unit.actor.definition
            }) {
                mark
            } else {
                self.0.push(Stain {
                    owner,
                    definition: unit.actor.definition,
                    kind: m.kind,
                    bone: m.bone,
                    film: WeaponFilm::new(m.current.end * UNITS),
                });
                self.0.last_mut().unwrap()
            };
            mark.film.stain(tick);
        }
    }

    pub fn advance(
        &mut self,
        w: &World,
        actors: &BTreeMap<usize, &Actor>,
        blood: &mut Blood,
        field: u32,
    ) {
        self.0.retain_mut(|mark| {
            let Some(unit) = actors.get(&mark.owner) else {
                return false;
            };
            let Some(m) = mounts(unit).find(|m| {
                m.bone == mark.bone
                    && m.kind == mark.kind
                    && unit.actor.definition == mark.definition
            }) else {
                return false;
            };
            if field.is_multiple_of(2) && visible(w, unit, m) {
                blood.step_mounted_weapon(
                    &mut mark.film,
                    u64::from(field / 2),
                    hands(w, unit) & (1 << m.hand) != 0,
                    Mat3::from_mat4(m.matrix),
                    [m.current.start * UNITS, m.current.end * UNITS],
                );
            }
            true
        });
    }

    pub fn sample(&self, s: &Settings, owner: usize, mount: &Mount) -> Option<Sample> {
        let mark = self
            .0
            .iter()
            .find(|m| m.owner == owner && m.kind == mount.kind && m.bone == mount.bone)?;
        let (amount, wet, flow) = mark.film.sample(s, 1.);
        (amount > 0.).then_some(Sample { amount, wet, flow })
    }
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_weapon_hands_and_swap() -> tenchu_assets::Result<()> {
    use crate::visuals::blood::DropKind;
    use tenchu_assets::kurenai::sequence::{Attack, Event};
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = tenchu_kurenai::Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut w = super::super::weather_tests::load(&assets, 0, Vec3::new(12900., -5000., -3600.))?;
    let owner = w.player.actor.id;
    let settings = Settings {
        weapons: true,
        weapon_flow: 100,
        ..Default::default()
    };
    let mut blood = Blood::default();
    blood.configure(&settings);
    let mut marks = Blades::default();
    let show = |w: &mut World, shown| {
        let unit = &mut w.player;
        unit.weapons
            .event(Event::Weapon(shown), &unit.actor, &mut unit.model);
        unit.weapons
            .update(&unit.model, &w.data.weapons, w.mission.total_count);
    };
    let hit = |w: &World, marks: &mut Blades| {
        let units = BTreeMap::from([(owner, &w.player)]);
        marks.hit(w, &units, &w.partner.as_ref().unwrap().player, 1);
    };
    let advance = |w: &World, marks: &mut Blades, blood: &mut Blood, field| {
        let units = BTreeMap::from([(owner, &w.player)]);
        marks.advance(w, &units, blood, field);
    };
    let secondary = |w: &World, marks: &Blades| {
        marks.sample(
            &settings,
            owner,
            w.player.weapons.secondary.as_ref().unwrap(),
        )
    };
    show(&mut w, true);
    w.player.actor.strike.slots[0] = Some(Attack {
        slot: 0,
        shape: 2,
        radius: 1,
        height: 1,
        damage: 1,
        impact: 1,
        offset: [0; 3],
        flags: 1,
        bones: [0; 2],
    });
    let damage = &mut w.partner.as_mut().unwrap().player.actor.damage;
    damage.owner = Some(owner);
    damage.source = Some(0x2710);
    damage.flags = 1;
    hit(&w, &mut marks);
    assert!(marks.empty());
    w.partner.as_mut().unwrap().player.actor.damage.source = Some(owner);
    hit(&w, &mut marks);
    assert!(
        marks
            .sample(&settings, owner, &w.player.weapons.primary)
            .is_none()
    );
    assert_eq!(secondary(&w, &marks).unwrap().amount, 0.7);
    advance(&w, &mut marks, &mut blood, 60);
    let wet = secondary(&w, &marks).unwrap();
    assert!(wet.amount < 0.7 && wet.flow.length() > 0.);
    let weapon = w.player.weapons.secondary.as_ref().unwrap();
    let endpoints = weapon.current;
    let drip = blood
        .droplets()
        .find(|(_, _, kind)| *kind == DropKind::Weapon)
        .unwrap();
    assert_eq!(drip.0.y, endpoints.start.y.max(endpoints.end.y) * UNITS);
    show(&mut w, false);
    advance(&w, &mut marks, &mut blood, 120);
    assert_eq!(wet.flow, secondary(&w, &marks).unwrap().flow);
    show(&mut w, true);
    hit(&w, &mut marks);
    assert_eq!(secondary(&w, &marks).unwrap().amount, 1.);
    for tick in 61..1870 {
        advance(&w, &mut marks, &mut blood, tick * 2);
    }
    let dry = secondary(&w, &marks).unwrap();
    assert_eq!(dry.wet, 0.);
    assert!(dry.amount > 0.);
    advance(&w, &mut marks, &mut blood, 3740);
    assert_eq!(dry.flow, secondary(&w, &marks).unwrap().flow);
    w.player.weapons.equip(4)?;
    advance(&w, &mut marks, &mut blood, 3742);
    assert!(marks.empty());
    show(&mut w, true);
    w.player.actor.strike.slots[0].as_mut().unwrap().shape = 3;
    hit(&w, &mut marks);
    assert!(marks.empty());
    Ok(())
}
