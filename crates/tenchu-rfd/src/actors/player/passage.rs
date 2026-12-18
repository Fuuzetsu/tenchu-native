//! Crawlspaces keep a separate player update until the exit clip begins.
//! If a guard saw the entry the crawl goes to the four-blast sequence.
use super::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_6, PI};

const LOW: u32 = 0x20000000;
const HIDDEN: u32 = 0x800;
const RENDER: u32 = MODEL + 212;
const POSITION: u32 = MODEL + 112;
const BODY: u32 = 32;
const STAGE: u32 = 600;
const PREVIOUS: u32 = 616;
const MOVE: u32 = 632;
const ROUTE: u32 = 696;
const HEALTH: u32 = 72;
const DELAY: u32 = 1212;

const GUARD_VOICE: u32 = 19;
const EXIT: u32 = 20;
const SOUND: u32 = 21;
const BLAST: u32 = 22;
const HURT: u32 = 23;
const DETACH: u32 = 24;
const FINAL_VOICE: u32 = 25;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Passage {
    explosion: [f32; 4],
    view_x: f32,
    view_z: f32,
    view_distance: f32,
    pause: i32,
    heading: f32,
    distance: f32,
    speed: f32,
    sound: i16,
    blasts: i16,
    guard: u32,
    elapsed: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct SceneData {
    crawl: [u32; 2],
    stage: [u32; 2],
    before: u32,
    after: u32,
    alert: i32,
    level: i32,
    split: u32,
}

fn guard(ram: &Memory<'_>, actor: u32, roster: &[u32]) -> Result<u32> {
    let [x, _, z] = ram.read::<[f32; 3]>(actor + BODY)?;
    let y = ram.read::<f32>(actor + STAGE + 4)?;
    let mut selected = 0;
    for &other in roster {
        if other == 0
            || !matches!(
                ram.read::<i16>(other + 132)?,
                1..=4
                    | 1000
                    | 1100
                    | 1200
                    | 1300
                    | 1400
                    | 3000
                    | 3100
                    | 3200
                    | 3300
                    | 9000
                    | 9100
                    | 9200
            )
            || ram.read::<u16>(other + 1224)? != 8
            || ram.read::<f32>(other + HEALTH)? < 1.
            || (ram.read::<f32>(other + STAGE + 4)? - y).abs() > 400.
        {
            continue;
        }
        let [gx, _, gz] = ram.read::<[f32; 3]>(other + BODY)?;
        let dx = x - gx;
        let dz = z - gz;
        // Retail never narrows the search range after a match.
        if dx * dx + dz * dz <= 250000. {
            selected = other;
        }
    }
    Ok(selected)
}

impl Passage {
    fn exit(&mut self, slot: u32, yaw: f32) -> bool {
        self.heading = match slot {
            1 => return false,
            2 => FRAC_PI_2,
            3 => -FRAC_PI_2,
            4 => 0.,
            5 => PI,
            _ => {
                self.heading = yaw;
                self.speed = 0.;
                return true;
            }
        };
        self.speed = 2.;
        true
    }

    fn sound_due(&mut self, pal: bool) -> bool {
        self.elapsed += if pal { 1.2 } else { 1. };
        let threshold = match self.sound {
            0 => 16.,
            1 => 26.,
            2 => 32.,
            _ => return false,
        };
        self.elapsed > threshold
    }
}

impl Player<'_, '_> {
    fn crawl_animation(&mut self, p: &mut Passage, scene: SceneData, resume: u32) -> Result<u32> {
        if resume == 0 {
            self.play(205, 0)?;
            self.change(MOTION, 0, 1)?;
            self.change(FLAGS, 0x410, 32)?;
            self.write(CAMERA, 9u32)?;
            self.write(STATE, LOW)?;
            p.view_distance = 120.;
            p.guard = if scene.alert == 8 {
                guard(self.ram, self.actor, self.bodies.roster().1)?
            } else {
                0
            };
            if p.guard != 0 {
                return Ok(GUARD_VOICE);
            }
        }
        p.elapsed = 0.;
        p.sound = 0;
        self.phase(1)?;
        Ok(0)
    }

    fn approach_passage(&mut self, enter: bool, p: &mut Passage) -> Result<()> {
        let mut offset: [f32; 3] = self.read(ROUTE)?;
        if enter {
            let frames = self.read::<f32>(MODEL + 88)?;
            if frames != 0. {
                for i in [0, 2] {
                    offset[i] = offset[i].clamp(-80., 80.) / frames;
                }
                if self.scene.pal != 0 {
                    for f in &mut offset {
                        *f *= 1.2;
                    }
                }
                self.write(ROUTE, offset)?;
            }
            self.phase(2)?;
        }
        if self.has(FLAGS, ENDED)? {
            p.pause = 0;
            self.phase(3)?;
        } else {
            for i in [0, 2] {
                let at = MOVE + 4 * i as u32;
                self.write(at, self.read::<f32>(at)? + offset[i])?;
            }
        }
        Ok(())
    }

    fn crawl_input(
        &mut self,
        p: &mut Passage,
        scene: SceneData,
        resume: u32,
        reply: u32,
    ) -> Result<u32> {
        if resume == 0 {
            self.write(CAMERA, 9u32)?;
            if p.guard != 0 {
                self.phase(100)?;
                return Ok(0);
            }
            if matches!(scene.level, 0..=4 | 6 | 16 | 17 | 28 | 29) {
                return Ok(EXIT);
            }
        }
        let yaw = self.read::<f32>(HEADING)?;
        if resume == EXIT && p.exit(reply, yaw) {
            self.play(206, 0)?;
            self.write(0, scene.stage)?;
            self.change(RENDER, 0x80000200, 0)?;
            self.phase(14)?;
            p.view_distance = 0.;
            self.write(808, 20u32)?;
            return Ok(0);
        }
        if resume == ITEM {
            if reply != 0 {
                return Ok(0);
            }
        } else if self.has(RECENT, Y)? {
            return Ok(ITEM);
        }
        if self.has(HELD, 1)? {
            strikes::movement(self.ram, self.actor, yaw, 1.5)?;
        } else if self.has(HELD, 2)? {
            strikes::movement(self.ram, self.actor, yaw, -0.8)?;
        }
        let axis = self.read::<i8>(840)?;
        if axis <= 0 || self.has(HELD, 4)? {
            self.turn(-0.017453292)?;
        } else if axis >= 7 || self.has(HELD, 8)? {
            self.turn(0.017453292)?;
        }
        Ok(0)
    }

    fn hide_in_passage(&mut self, p: &Passage, scene: SceneData) -> Result<()> {
        self.write(0, scene.crawl)?;
        if p.guard == 0 {
            self.write(STATE, self.read::<u32>(STATE)?.wrapping_add(HIDDEN))?;
        }
        self.change(FLAGS, 0, 0x2000)?;
        self.change(RENDER, 0, 0x80000200)?;
        self.phase(11)
    }

    fn leave_passage(&mut self, p: &mut Passage, phase: i16) -> Result<()> {
        if phase == 14 {
            self.write(STATE, 2u32)?;
            self.write(CAMERA, 6u32)?;
            self.change(MOTION, 1, 0)?;
            self.phase(15)?;
            p.distance = 0.;
        }
        if phase != 16 {
            strikes::movement(self.ram, self.actor, p.heading, p.speed)?;
            p.distance += 2.;
            if p.distance > self.read::<f32>(64)? {
                self.phase(16)?;
            }
        }
        // The end of the clip can also cut short the fixed-distance move.
        if self.has(FLAGS, ENDED)? {
            self.change(FLAGS, 0x2800, 0)?;
            actions::finish(self.ram, self.actor)?;
            self.play(135, 0)?;
            self.action(16)?;
        }
        Ok(())
    }

    fn passage_blast(&mut self, p: &mut Passage, scene: SceneData, resume: u32) -> Result<u32> {
        match resume {
            BLAST => {
                // The explosion itself may also advance the random sequence.
                let delay = self.rng.below(20) + 20;
                self.write(DELAY, delay as i16)?;
                let health = self.read::<f32>(HEALTH)?;
                if health >= 1. {
                    self.write(84, health)?;
                    let health = (health - (self.rng.unit() * 10. + 32.)).max(0.);
                    self.write(HEALTH, health)?;
                    let offset = 4 * u32::from(self.read::<u8>(915)?);
                    let previous = self.ram.read::<f32>(scene.after + offset)?;
                    self.ram.write(scene.before + offset, bytes_of(&previous))?;
                    self.ram.write(scene.after + offset, bytes_of(&health))?;
                    if p.blasts == 1 {
                        return Ok(HURT);
                    }
                }
                p.blasts = p.blasts.wrapping_add(1);
                return Ok(0);
            }
            HURT => {
                p.blasts = p.blasts.wrapping_add(1);
                return Ok(0);
            }
            SOUND => p.sound += 1,
            _ if p.sound_due(self.scene.pal != 0) => return Ok(SOUND),
            _ => {}
        }
        if p.blasts > 3 {
            self.phase(102)?;
            return Ok(0);
        }
        let delay = self.read::<i16>(DELAY)?.wrapping_sub(1);
        self.write(DELAY, delay)?;
        if delay >= 0 {
            return Ok(0);
        }
        p.explosion = self.read(STAGE)?;
        let angle = self.rng.unit() * PI / 180. * 60. - FRAC_PI_6;
        let heading = wrap(self.read::<f32>(HEADING)? + angle);
        p.explosion[0] -= heading.sin() * (self.rng.unit() * 20. + 70.);
        p.explosion[2] -= heading.cos() * (self.rng.unit() * 20. + 70.);
        p.explosion[1] -= self.rng.unit() * 30.;
        Ok(BLAST)
    }

    fn blast_ending(&mut self, resume: u32) -> Result<u32> {
        match resume {
            DETACH => {
                if self.read::<f32>(HEALTH)? >= 1. {
                    self.write(1160, [self.actor; 3])?;
                }
                Ok(FINAL_VOICE)
            }
            FINAL_VOICE => {
                self.write(1224, 16u16)?;
                self.write(1264, 10000000f32)?;
                self.change(MODEL + 76, 0, 0x80)?;
                self.write(STATE, LOW | 0x80)?;
                self.phase(103)?;
                Ok(0)
            }
            _ => Ok(DETACH),
        }
    }

    pub(super) fn passage(&mut self, resume: u32, reply: u32) -> Result<u32> {
        let scene: SceneData = self.ram.read(self.scene.args[0])?;
        let mut p: Passage = self.read(WORK)?;
        let phase = self.read::<i16>(PHASE)?;
        let mut next = 0;
        match phase {
            0 => next = self.crawl_animation(&mut p, scene, resume)?,
            1 | 2 => self.approach_passage(phase == 1, &mut p)?,
            3 => {
                let delay = p.pause;
                p.pause = p.pause.wrapping_sub(1);
                if delay < 0 {
                    self.hide_in_passage(&p, scene)?;
                }
            }
            10 => self.hide_in_passage(&p, scene)?,
            11 => {
                self.write(68, -50f32)?;
                let mut position = self.read::<[f32; 4]>(POSITION)?;
                position[0] = p.view_x;
                position[2] = p.view_z;
                for offset in [POSITION, STAGE, PREVIOUS] {
                    self.write(offset, position)?;
                }
                p.view_distance = 0.;
                self.phase(12)?;
            }
            12 | 13 => {
                if phase == 12 {
                    p.speed = 2.;
                    self.phase(13)?;
                }
                next = self.crawl_input(&mut p, scene, resume, reply)?;
            }
            14..=16 => self.leave_passage(&mut p, phase)?,
            100 => {
                self.write(DELAY, 40i16)?;
                p.blasts = 0;
                self.phase(101)?;
            }
            101 => next = self.passage_blast(&mut p, scene, resume)?,
            102 => next = self.blast_ending(resume)?,
            103 => {
                self.write(STATE, LOW | 0x8000)?;
                self.phase(104)?;
            }
            104 => {
                let request = if scene.split != 0 { 4 } else { 1 };
                self.write(760, self.read::<u16>(760)? | request)?;
                self.phase(105)?;
            }
            _ => {}
        }
        self.write(WORK, p)?;
        Ok(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn last_eligible_guard_can_be_farther_than_the_first() -> Result<()> {
        let mut ram = Memory(&mut [0; 8192]);
        let actor = 64;
        let roster = [2000, 0, 4000, 6000];
        for candidate in [2000, 4000, 6000] {
            ram.write(candidate + 132, bytes_of(&9200i16))?;
            ram.write(candidate + 1224, bytes_of(&8u16))?;
            ram.write(candidate + HEALTH, bytes_of(&1f32))?;
        }
        ram.write(4000 + BODY, bytes_of(&[300f32, 800., 400.]))?;
        ram.write(4000 + STAGE + 4, bytes_of(&-400f32))?;
        ram.write(6000 + STAGE + 4, bytes_of(&401f32))?;
        assert_eq!(guard(&ram, actor, &roster)?, 4000);
        ram.write(4000 + BODY, bytes_of(&301f32))?;
        assert_eq!(guard(&ram, actor, &roster)?, 2000);
        ram.write(2000 + 132, bytes_of(&1500i16))?;
        assert_eq!(guard(&ram, actor, &roster)?, 0);
        Ok(())
    }

    #[test]
    fn alarm_plays_three_times_before_first_explosion() {
        for (pal, expected) in [(false, [17, 27, 33]), (true, [14, 22, 27])] {
            let mut p = Passage::zeroed();
            let mut sounds = Vec::new();
            for frame in 1..=41 {
                if p.sound_due(pal) {
                    sounds.push(frame);
                    p.sound += 1;
                }
            }
            assert_eq!(sounds, expected);
        }
    }
}
