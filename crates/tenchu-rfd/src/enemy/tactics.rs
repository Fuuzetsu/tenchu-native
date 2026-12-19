//! Combat tactic rolls use signed weights. An uncovered part of the
//! 0..100 interval leaves the decision to the character's own routine.
use super::{engage, focus};
use crate::{
    Pad,
    actors::{flags, target},
    host::{Host, Memory, op},
    math::wrap,
    random::Random,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{ReadAt, Result};

const QUEUE: u32 = 1196;
const COMBAT: u32 = 1228;
const DISTANCE: u32 = 1264;
const TARGET: u32 = 1268;
const PHASE: u32 = 1276;
const TIMER: u32 = 1280;
const INPUT: u32 = 1292;
const BLOCKED: u32 = 1330;
const LOST: u32 = 1340;
const VISIBLE: u32 = 0x80000000;
const UP: u32 = Pad::UP as u32;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct Weights {
    count: i16,
    weights: [i8; 18],
}

impl Weights {
    pub(super) fn choose(self, roll: i32) -> Result<i32> {
        let count = self.count.max(0) as usize;
        let entries = self
            .weights
            .get(..count)
            .ok_or("Invalid RFD tactic count")?;
        let mut total = 0;
        for (i, &weight) in entries.iter().enumerate() {
            if weight != 0 {
                total += i32::from(weight);
                if roll < total {
                    return Ok(i as i32);
                }
            }
        }
        Ok(-1)
    }
}

pub(super) fn ticks(frames: i32, pal: bool) -> i32 {
    if pal {
        frames.wrapping_mul(50) / 60
    } else {
        frames
    }
}

pub(super) fn sidestep(rng: &mut Random) -> u32 {
    u32::from(
        Pad::BLACK
            | if rng.next() & 1 != 0 {
                Pad::LEFT
            } else {
                Pad::RIGHT
            },
    )
}

fn dodge(rng: &mut Random) -> u32 {
    if rng.next() & 1 != 0 {
        0x80000
    } else {
        0x40000
    }
}

pub(super) fn movement(rng: &mut Random, tactic: i32) -> (Option<u32>, Option<u16>, Option<u32>) {
    match tactic {
        0 => (Some(0), Some(20u16), None),
        1 => (Some(UP), Some(30), None),
        2 => (Some(Pad::DOWN.into()), Some(30), None),
        3 => (Some(sidestep(rng)), Some(30), None),
        4 => (Some(0), None, Some(0x10000)),
        5 => (Some(0), None, Some(0x20000)),
        6 => (Some(0), None, Some(dodge(rng))),
        7 => (None, Some(13), None),
        8 => (Some(0), None, Some(0x100)),
        9 => (Some(0), None, Some(0x100000)),
        10 => (Some(0x40000000), None, None),
        11 => (Some(0), Some(40), None),
        12 => (Some(0), Some(10), None),
        _ => (None, None, None),
    }
}

fn start(
    ram: &mut Memory<'_>,
    actor: u32,
    rng: &mut Random,
    tactic: i32,
    frames: i32,
    pal: bool,
) -> Result<()> {
    let (input, phase, queued) = movement(rng, tactic);
    if let Some(n) = input {
        ram.write(actor + INPUT, bytes_of(&n))?;
    }
    if let Some(n) = phase {
        ram.write(actor + PHASE, bytes_of(&n))?;
    }
    if let Some(n) = queued {
        ram.write(actor + QUEUE, bytes_of(&n))?;
    }
    ram.write(actor + TIMER, bytes_of(&ticks(frames, pal)))
}

fn evade_shuriken(
    ram: &mut Memory<'_>,
    actor: u32,
    other: u32,
    rng: &mut Random,
    guards: &mut super::encounters::Guards,
    context: u32,
    pal: bool,
) -> Result<bool> {
    let [tick, scene, standby] = ram.read::<[u32; 3]>(context + 12)?;
    if scene != 0
        || !target::player(ram, other)?
        || ram.read::<i32>(actor + 808)? > 10
        || ram.read::<u32>(actor + 796)? & 32 != 0
        || ram.read::<u32>(actor + 800)? & 0x200 != 0
        || ram.read::<u32>(actor + QUEUE)? != 0
        || ram.read::<f32>(actor + 72)? < 1.
    {
        return Ok(false);
    }
    let item = ram.read::<u32>(other + 804)?;
    if item == 0 || ram.read::<i16>(item + 132)? != 10005 {
        return Ok(false);
    }
    for step in [21, 22] {
        if !crate::actors::actions::available(ram, actor, step, standby)? {
            return Ok(false);
        }
    }
    let slot = ram.read(actor + 1220)?;
    if !guards.evade(actor, slot, tick, if pal { 50 } else { 60 }) {
        return Ok(false);
    }
    ram.write(actor + QUEUE, bytes_of(&dodge(rng)))?;
    Ok(true)
}

pub(super) fn react_to_aim(
    ram: &mut Memory<'_>,
    actor: u32,
    rng: &mut Random,
    range: f32,
    timeout: i16,
    context: u32,
    evasion: Option<&mut super::encounters::Guards>,
) -> Result<u32> {
    let [pal, held, options] = ram.read::<[u32; 3]>(context)?;
    let pal = pal != 0;
    let combat = ram.read::<u32>(actor + COMBAT)?;
    if combat & VISIBLE == 0 {
        if ram.read::<i16>(actor + LOST)? <= timeout {
            return Ok(0);
        }
        let phase = if combat & 0x100 != 0 { 50u16 } else { 0 };
        ram.write(actor + PHASE, bytes_of(&phase))?;
        flags(ram, actor + COMBAT, 0x100, 0)?;
        ram.write(actor + 1224, bytes_of(&2u16))?;
        ram.write(actor + TIMER, bytes_of(&0i32))?;
        return Ok(u32::MAX);
    }
    ram.write(actor + LOST, bytes_of(&0i16))?;
    if ram.read::<i8>(actor + 1374)? != 1 {
        target::turn_toward(ram, actor, pal)?;
    }
    if ram.read::<u16>(actor + PHASE)? >= 30 || options & 1 == 0 {
        return Ok(0);
    }
    let other = ram.read::<u32>(actor + TARGET)?;
    let distance = ram.read::<f32>(actor + DISTANCE)?;
    if !(37..=40).contains(&ram.read::<i32>(other + 768)?)
        || ram.read::<u32>(held + u32::from(ram.read::<u8>(other + 915)?) * 4)? & u32::from(Pad::Y)
            == 0
        || distance >= range
    {
        return Ok(0);
    }
    let [x, z] = target::delta(ram, actor + 32, other + 32)?;
    let aim = wrap(x.atan2(z) - ram.read::<f32>(other + 52)?);
    if let Some(guards) = evasion
        && options & 6 != 0
        && aim.abs() <= 1.4835299
        && (aim.sin() * distance).abs() <= ram.read::<f32>(actor + 64)?
        && evade_shuriken(ram, actor, other, rng, guards, context, pal)?
    {
        // The caller leaves the queued action alone on a nonzero response.
        return Ok(1);
    }
    if aim.abs() > 1.4835299 {
        ram.write(actor + PHASE, bytes_of(&40u16))?;
    } else if distance < 170. {
        if rng.below(100) > 80 {
            ram.write(actor + QUEUE, bytes_of(&0x20000u32))?;
        } else {
            ram.write(actor + PHASE, bytes_of(&35u16))?;
            let [dx, dz] = target::delta(ram, other + 32, actor + 32)?;
            let heading = wrap(dx.atan2(dz));
            ram.write(actor + 292, bytes_of(&heading))?;
            ram.write(actor + TIMER, bytes_of(&ticks(rng.below(100), pal)))?;
            return Ok(Pad::X.into());
        }
    } else if options & 6 != 0 {
        ram.write(actor + PHASE, bytes_of(&30u16))?;
        ram.write(actor + TIMER, bytes_of(&ticks(rng.below(20) + 100, pal)))?;
        if options & 2 != 0 {
            ram.write(actor + INPUT, bytes_of(&sidestep(rng)))?;
        } else {
            ram.write(actor + QUEUE, bytes_of(&dodge(rng)))?;
        }
    }
    Ok(0)
}

fn avoid(ram: &mut Memory<'_>, actor: u32, rng: &mut Random, pal: bool) -> Result<u32> {
    let input = sidestep(rng);
    ram.write(actor + INPUT, bytes_of(&input))?;
    ram.write(actor + PHASE, bytes_of(&30u16))?;
    ram.write(actor + TIMER, bytes_of(&ticks(120, pal)))?;
    Ok(input)
}

impl<S: ReadAt> Host<S> {
    fn pursue(
        &mut self,
        ram: &mut Memory<'_>,
        actor: u32,
        range: f32,
        context: u32,
        resume: u32,
    ) -> Result<u32> {
        if resume == 1 {
            ram.write(actor + PHASE, bytes_of(&10u16))?;
            return Ok(0);
        }
        if resume >= 2 {
            flags(
                ram,
                actor + COMBAT,
                VISIBLE,
                if resume == 3 { VISIBLE } else { 0 },
            )?;
            return Ok(UP);
        }
        let [boss, jump, pal] = ram.read::<[u32; 3]>(context)?;
        let pal = pal != 0;
        let combat = ram.read::<u32>(actor + COMBAT)?;
        if combat & VISIBLE != 0 {
            let close = ram.read::<f32>(actor + DISTANCE)? < range;
            let hold = if boss == 0 && !close {
                engage::hold(ram, actor, pal)?
            } else {
                0
            };
            if hold & 2 != 0 {
                return Ok(0x10000);
            }
            if close || hold != 0 {
                if boss != 0 {
                    ram.write(actor + BLOCKED, bytes_of(&0i16))?;
                }
                ram.write(actor + PHASE, bytes_of(&10u16))?;
                return Ok(0);
            }
        }
        let other = ram.read::<u32>(actor + TARGET)?;
        let airborne = ram.read::<u32>(other + 800)? & 0x200 != 0;
        let y = ram.read::<f32>(actor + 36)?;
        let delta = ram.read::<f32>(other + 36)? - y;
        let [x, z] = target::delta(ram, actor + 32, other + 32)?;
        if !(delta > -350. && airborne) && x * x + z * z < 14400. {
            return avoid(ram, actor, &mut self.rng, pal);
        }
        if ram.read::<u32>(actor + 796)? & 0x8000 == 0 {
            ram.write(actor + BLOCKED, bytes_of(&0i16))?;
            return Ok(UP);
        }
        if focus::glancing(ram, actor)? {
            return Ok(UP);
        }
        let before = ram.read::<i16>(actor + BLOCKED)?;
        ram.write(actor + BLOCKED, bytes_of(&before.wrapping_add(1)))?;
        if before <= if pal { 25 } else { 30 } {
            return Ok(UP);
        }
        ram.write(actor + BLOCKED, bytes_of(&0i16))?;
        if combat & 0x1000 != 0 {
            return avoid(ram, actor, &mut self.rng, pal);
        }
        let ahead = self.ground_ahead(ram, actor, 120.)?[1];
        // Bosses compare absolute ground height. Guards compare a height change.
        let clear = if boss != 0 {
            ahead <= -30. || delta.abs() >= 50.
        } else {
            ahead - y <= -60. || delta <= -60.
        };
        if clear && !airborne && jump != 0 {
            flags(ram, actor + COMBAT, 0, VISIBLE)?;
            return Ok(UP | u32::from(Pad::A));
        }
        Ok(0x20000)
    }

    pub(super) fn tactics(
        &mut self,
        ram: &mut Memory<'_>,
        service: u32,
        [a, b, c, d]: [u32; 4],
    ) -> Result<u32> {
        let table = match service {
            op::RollTactic => a,
            op::RangeTactic => {
                let distance = ram.read::<f32>(a + DISTANCE)?;
                if ram.read::<u32>(a + COMBAT)? & 0x1000000 != 0 {
                    b
                } else if distance < f32::from_bits(c) {
                    b + 20
                } else if distance < f32::from_bits(d) {
                    b + 40
                } else {
                    return Ok(u32::MAX);
                }
            }
            op::StartTactic => {
                start(ram, a, &mut self.rng, b as i32, c as i32, d != 0)?;
                return Ok(0);
            }
            op::ReactToAim => {
                let guards = self
                    .tools
                    .tweaks
                    .quick_shuriken_dodge
                    .then_some(&mut self.tools.guards);
                return react_to_aim(
                    ram,
                    a,
                    &mut self.rng,
                    f32::from_bits(b),
                    c as i16,
                    d,
                    guards,
                );
            }
            op::EnemyPursuit => return self.pursue(ram, a, f32::from_bits(b), c, d),
            _ => unreachable!(),
        };
        let weights = ram.read::<Weights>(table)?;
        Ok(weights.choose(self.rng.below(100))? as u32)
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn retreat_ignores_the_adjacent_effect_phase_when_tracking_an_aimed_item() -> Result<()> {
    let mut ram = Memory(&mut [0; 4096]);
    let actor = 64;
    let other = 2048u32;
    let mut rng = Random(42);
    ram.write(actor + COMBAT, bytes_of(&VISIBLE))?;
    ram.write(actor + TARGET, bytes_of(&other))?;
    ram.write(other + 32, bytes_of(&100f32))?;
    ram.write(actor + 1374, &[1, 3])?;
    ram.write(actor + LOST, bytes_of(&8i16))?;
    react_to_aim(&mut ram, actor, &mut rng, 500., 2, 16, None)?;
    assert_eq!(ram.read::<i16>(actor + LOST)?, 0);
    assert_eq!(ram.read::<f32>(actor + 292)?, 0.);
    ram.write(actor + 1374, &[0])?;
    react_to_aim(&mut ram, actor, &mut rng, 500., 2, 16, None)?;
    assert!(ram.read::<f32>(actor + 292)? < 0.);
    Ok(())
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn shuriken_evasion_obeys_aim_busy_state_and_each_guards_clock() -> Result<()> {
    use super::encounters::Guards;
    let mut ram = Memory(&mut [0; 8192]);
    let (a, b, hero, item, kind, actions) = (256u32, 2304u32, 4352u32, 6400u32, 6800u32, 7000u32);
    let mut rng = Random(42);
    let mut guards = Guards::default();
    ram.write(16, bytes_of(&[0u32, 64, 3, 10, 0, 23]))?;
    ram.write(64, bytes_of(&u32::from(Pad::Y)))?;
    ram.write(hero + 32, bytes_of(&[0., 0., 100f32, 1.]))?;
    ram.write(hero + 768, bytes_of(&37i32))?;
    ram.write(hero + 804, bytes_of(&item))?;
    ram.write(item + 132, bytes_of(&10005i16))?;
    ram.write(kind + 20, bytes_of(&actions))?;
    ram.write(actions + 4 * 21, bytes_of(&[21u32, 22]))?;
    for (slot, id) in [a, b].into_iter().enumerate() {
        ram.write(id + 64, bytes_of(&[30f32, 120., 100.]))?;
        ram.write(id + 816, bytes_of(&kind))?;
        ram.write(id + COMBAT, bytes_of(&VISIBLE))?;
        ram.write(id + TARGET, bytes_of(&hero))?;
        ram.write(id + DISTANCE, bytes_of(&100f32))?;
        ram.write(id + 1220, bytes_of(&(slot as u16)))?;
    }
    let attempt =
        |ram: &mut Memory<'_>, id, tick, guards: &mut Guards, rng: &mut Random| -> Result<bool> {
            ram.write(28, bytes_of(&tick))?;
            ram.write(id + QUEUE, bytes_of(&0u32))?;
            evade_shuriken(ram, id, hero, rng, guards, 16, false)
        };
    ram.write(a + 808, bytes_of(&57u32))?;
    assert!(!attempt(&mut ram, a, 10u32, &mut guards, &mut rng)?);
    ram.write(a + 808, bytes_of(&3u32))?;
    ram.write(32, bytes_of(&1u32))?;
    assert!(!attempt(&mut ram, a, 10, &mut guards, &mut rng)?);
    ram.write(32, bytes_of(&0u32))?;
    ram.write(item + 132, bytes_of(&10007i16))?;
    assert!(!attempt(&mut ram, a, 10, &mut guards, &mut rng)?);
    ram.write(item + 132, bytes_of(&10005i16))?;
    ram.write(actions + 84, bytes_of(&23u32))?;
    assert!(!attempt(&mut ram, a, 10, &mut guards, &mut rng)?);
    ram.write(actions + 84, bytes_of(&21u32))?;
    assert_eq!(rng.0, 42);
    assert_eq!(
        react_to_aim(&mut ram, a, &mut rng, 500., 60, 16, Some(&mut guards))?,
        1
    );
    assert!(matches!(ram.read::<u32>(a + QUEUE)?, 0x40000 | 0x80000));
    guards.clear_detections();
    assert!(!attempt(&mut ram, a, 69, &mut guards, &mut rng)?);
    assert!(attempt(&mut ram, b, 69, &mut guards, &mut rng)?);
    assert!(attempt(&mut ram, a, 70, &mut guards, &mut rng)?);
    guards.spawn(0);
    assert!(attempt(&mut ram, a, 71, &mut guards, &mut rng)?);
    Ok(())
}
