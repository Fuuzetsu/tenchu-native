//! Both boss warps choose a random distance threshold then scan from point zero.
use super::*;
use tenchu_assets::darkness::motions::Warps;
type Point = [f32; 4];
const COMBAT: u32 = 1228;
const STAGE_POSITION: u32 = 600;
const WARP_POINT: u32 = 1796;
pub(super) const DEPART: u32 = 94;
const ARRIVE: u32 = 95;
const MAGIC: u32 = 106;
const SOUND: u32 = 28;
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
    fn warp_to(&mut self, groups: &[[Point; 8]]) -> Result<()> {
        let [start, group] = self.read::<[u16; 2]>(WARP_POINT)?.map(usize::from);
        let points = groups
            .get(group)
            .filter(|_| start < 8)
            .ok_or("Invalid encounter warp index")?;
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

    pub(super) fn fixed_warp(&mut self, resume: u32, warps: &Warps, magic: bool) -> Result<u32> {
        let (depart, arrive) = if magic {
            (MAGIC, SOUND)
        } else {
            (DEPART, ARRIVE)
        };
        if self.read::<i16>(PHASE)? == 0 {
            if resume != depart {
                self.change(STATE, 0, 0x100)?;
                self.change(FLAGS, 0, 0x2820)?;
                self.change(COMBAT, 0, 0x10040)?;
                let start = (self.rng.next() & 7) as u16;
                self.write(
                    WARP_POINT,
                    [start, u16::from(!magic && self.scene.stage == 4)],
                )?;
                self.play(if magic { 125 } else { 123 }, 8)?;
                return Ok(depart);
            }
            self.phase(1)?;
        }
        if self.read::<i16>(PHASE)? == 1 {
            if resume != arrive {
                if !self.has(FLAGS, ENDED)? {
                    return Ok(0);
                }
                if magic {
                    if self.scene.stage == 9 {
                        self.warp_to(std::slice::from_ref(&warps.magic))?;
                    }
                    self.play(126, 8)?;
                    return self.call_out(SOUND, 0xd5d);
                }
                if matches!(self.scene.stage, 4 | 6) {
                    self.warp_to(&warps.seals)?;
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
