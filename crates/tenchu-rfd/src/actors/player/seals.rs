//! BS06 encounter AI and playable attacks.
mod cast;
mod combo;
mod movement;
use super::*;
use crate::Pad;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Hooks {
    combo: u32,
    alternate: u32,
    delayed: u32,
    read: u32,
    guard: u32,
    poll: u32,
    next: u32,
    negative: u32,
    positive: u32,
    landing: u32,
    fall: u32,
    windows: u32,
    japanese: u32,
}

type Point = [f32; 4];
const PRESSED: u32 = 832;
const MOTION_FRAME: u32 = MODEL + 84;
const FRAME: u32 = MODEL + 96;
const POSITION: u32 = MODEL + 112;
const ANCHORED: u32 = 0x10;
const SOUND: u32 = 28;
const COMBAT: u32 = 1228;
const BUTTONS: u32 = 824;
const STAGE_POSITION: u32 = 600;
const BEHAVIOR_PHASE: u32 = 1276;
use super::sequence::NEXT_WINDOW;
const HIT_PLAYER: u32 = 1824;
const WARP_POINT: u32 = 1796;
const DEPART: u32 = 94;
const ARRIVE: u32 = 95;

fn choose(points: &[Point; 8], p: Point, start: usize) -> Point {
    let distance = |q: &Point| {
        let dx = p[0] - q[0];
        let dz = p[2] - q[2];
        dx * dx + dz * dz
    };
    let initial = points[start];
    let floor = distance(&initial);
    points
        .iter()
        .copied()
        .find(|q| distance(q) > floor)
        .unwrap_or(initial)
}

impl Player<'_, '_> {
    fn seal_hooks(&self) -> Result<Hooks> {
        self.ram.read(self.scene.args[2])
    }

    fn unanchor(&mut self) -> Result<()> {
        if self.has(FLAGS, ANCHORED)? {
            actions::release(self.ram, self.actor, false)?;
        }
        Ok(())
    }

    pub(super) fn seal_guard(&mut self) -> Result<u32> {
        if self.scene.enemies == 0 {
            let button = if self.rng.below(100) < 80 { Pad::B } else { 0 };
            self.write(BUTTONS, u32::from(button))?;
        }
        Ok(0)
    }

    pub(super) fn seal_chain(&mut self) -> Result<u32> {
        let phase = self.read::<u16>(BEHAVIOR_PHASE)?;
        match phase {
            0 | 1 => {
                if phase == 0 {
                    let body = self.read::<u32>(140)?;
                    let hit = self.has(STATE, 0x100)?
                        && body != 0
                        && (1..=4).contains(&self.ram.read::<i16>(body + 132)?);
                    self.write(HIT_PLAYER, i16::from(hit))?;
                    if hit {
                        self.write(BEHAVIOR_PHASE, 1u16)?;
                    }
                }
                let window = self.read::<u32>(NEXT_WINDOW)?;
                if self.read::<i32>(MODEL + 96)? >= i32::from(self.ram.read::<i16>(window)?) {
                    let chance = if self.read::<i16>(HIT_PLAYER)? != 0 {
                        95
                    } else {
                        50
                    };
                    if self.rng.below(100) > chance {
                        self.write(BEHAVIOR_PHASE, 100u16)?;
                    } else {
                        self.write(BUTTONS, u32::from(Pad::X))?;
                        self.write(BEHAVIOR_PHASE, 2u16)?;
                    }
                }
            }
            2 if self.read::<i16>(PHASE)? > 2 => self.write(BEHAVIOR_PHASE, 100u16)?,
            100 => self.change(COMBAT, 0x10000, 0)?,
            _ => {}
        }
        Ok(0)
    }

    fn warp_to(&mut self, groups: &[[Point; 8]; 2]) -> Result<()> {
        let [start, group] = self.read::<[u16; 2]>(WARP_POINT)?.map(usize::from);
        let points = groups
            .get(group)
            .filter(|_| start < 8)
            .ok_or("Invalid BS06 warp index")?;
        let destination = choose(points, self.read(32)?, start);
        self.write(32, destination)?;
        let stage = self.read::<Point>(STAGE_POSITION)?;
        for field in [MODEL + 144, MODEL + 112, STAGE_POSITION] {
            let mut position = self.read::<Point>(field)?;
            for j in 0..3 {
                position[j] += destination[j] - stage[j];
            }
            position[3] = stage[3];
            self.write(field, position)?;
        }
        Ok(())
    }

    pub(super) fn seal_warp(&mut self, resume: u32, groups: &[[Point; 8]; 2]) -> Result<u32> {
        if self.read::<i16>(PHASE)? == 0 {
            if resume != DEPART {
                self.change(STATE, 0, 0x100)?;
                self.change(FLAGS, 0, 0x2820)?;
                self.change(COMBAT, 0, 0x10040)?;
                let start = (self.rng.next() & 7) as u16;
                self.write(WARP_POINT, [start, u16::from(self.scene.stage == 4)])?;
                self.play(123, 8)?;
                return Ok(DEPART);
            }
            self.phase(1)?;
        }
        if self.read::<i16>(PHASE)? == 1 {
            if resume != ARRIVE {
                if !self.has(FLAGS, ENDED)? {
                    return Ok(0);
                }
                if matches!(self.scene.stage, 4 | 6) {
                    self.warp_to(groups)?;
                }
                self.play(120, 8)?;
                return Ok(ARRIVE);
            }
            let other = self.read::<u32>(1268)?;
            let [x, _, z, _] = self.read::<Point>(32)?;
            let [tx, _, tz, _] = self.ram.read::<Point>(other + 32)?;
            self.write(HEADING, wrap((x - tx).atan2(z - tz)))?;
            self.phase(2)?;
        }
        if self.read::<i16>(PHASE)? == 2 && self.has(FLAGS, ENDED)? {
            self.change(STATE, 0x100, 0)?;
            self.change(FLAGS, 0x2820, 0)?;
            self.change(COMBAT, 0x10040, 0)?;
            actions::release(self.ram, self.actor, false)?;
            self.finish(70)?;
        }
        Ok(0)
    }
}

#[test]
fn warp_search_starts_at_zero_and_keeps_the_initial_point_on_ties() {
    let mut points = [[0.; 4]; 8];
    points[0] = [-2., 345., 0., 1.];
    points[1] = [1., 22., 2., 1.];
    points[2] = [9., 0., 0., 1.];
    points[6] = [0., -90., 2., 1.];
    assert_eq!(choose(&points, [0.; 4], 6), points[1]);
    assert_eq!(choose(&points, [0.; 4], 2), points[2]);
}
