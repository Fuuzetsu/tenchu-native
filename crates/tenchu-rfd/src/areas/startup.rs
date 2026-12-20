//! Stage-local scene construction. Some stages spread their setup over
//! several logic ticks, even when all resource reads complete immediately.
mod figures;
use crate::{
    host::{Host, Memory, op},
    tasks::Spec,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{ReadAt, Result};

include!(concat!(env!("OUT_DIR"), "/startup.rs"));

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Frame {
    stage: u32,
    layout: u32,
    step: u32,
    view: u32,
    mode: u32,
    zone: u32,
    reserve: u32,
    active: u32,
    group: u32,
    locks: u32,
    mission: u32,
    flags: u32,
    traps: u32,
    moon: u32,
    moon_size: u32,
    camera: u32,
    primary: u32,
    girl: u32,
    tower: u32,
    bell: u32,
    tree: u32,
    garden: u32,
    draw: u32,
    bird: u32,
    fixture: u32,
    show: u32,
    door: u32,
    fixture_file: u32,
    device: u32,
    files: u32,
    figure: u32,
    motion: u32,
    body3: u32,
    body4: u32,
    mask4: u32,
    body5: u32,
    kiku: u32,
    draw_kiku: u32,
    platform: u32,
    hanging: u32,
    draw_prop: u32,
    bells: [u32; 3],
    cursor: u32,
    complete: u32,
    args: [u32; 5],
}

#[derive(Clone, Copy)]
enum Action {
    Call(u32),
    View(u16),
    Ambient(u32),
    Contacts(u32),
    Flame(u32, u32, u32, u32, u32),
    Candles(u32, u32),
    Fixed,
    MeshReserve,
    FirstLightGroup,
    Activate,
    AreaMoon(usize),
    Events,
    Moon(usize),
    Tree(usize),
    BirdAndBell,
    Figures,
    Lamps,
    Background(usize),
    Gate,
    Panel(usize),
    Tower,
    ExtraProp,
    Ambience,
    Traps,
    GardenFlags,
    MountainFight,
    PrologueLock,
}

fn setup(stage: u32, layout: u32, step: i32) -> (&'static [Action], bool) {
    use Action::*;
    match (stage, step) {
        (0 | 16 | 28, 0) => (
            &[
                Ambient(0),
                Contacts(16),
                Flame(1, 16, 0, 1, 0x101),
                Call(START_FLAME_CONTACTS),
            ],
            false,
        ),
        (0 | 16 | 28, 1) => (&[Candles(8, 0x15)], false),
        (16, 2) => (&[Tower, Call(START_STAGE16_CUTS)], false),
        (28, 2) => (&[Call(CREATE_STAGE0_SPLASH)], false),
        (0, 2) => (
            &[Call(CREATE_STAGE0_SPLASH), Call(START_STAGE0_CUTS)],
            false,
        ),
        (0 | 16 | 28, 3) => (&[Background(0)], false),
        (0 | 16 | 28, 4) if layout == 2 => (&[View(0), Call(CREATE_STAGE0_BOSS), Ambience], false),
        (0, 4) if layout == 0 => (&[View(0)], false),
        (0 | 16 | 28, 4) => (&[View(0), Ambience], false),
        (0 | 16 | 28, 5) => (&[Events], true),
        (1, 0) => (
            &[
                View(0),
                Ambient(1),
                Contacts(10),
                Flame(0, 7, 0, 1, 0x101),
                Flame(1, 3, 0, 1, 0x115),
                Call(START_FLAME_CONTACTS),
                Candles(24, 0x15),
            ],
            false,
        ),
        (1, 1) => (
            &[
                Call(CREATE_STAGE1_DOOR),
                Call(START_STAGE1_CUTS),
                Call(CREATE_STAGE1_SPLASH),
            ],
            false,
        ),
        (1, 2) => (&[Background(1)], false),
        (1, 3) => (&[Events], true),
        (2, _) => (
            &[
                Ambient(2),
                Events,
                MeshReserve,
                View(1),
                Contacts(0),
                Flame(1, 24, 1, 0, 0x104),
                Call(PLACE),
                Call(CREATE_STAGE2_DOORS),
                AreaMoon(0),
                Call(CREATE_STAGE2_BOSS),
                Call(CREATE_STAGE2_PROPS),
                Call(START_STAGE2_CUTS),
            ],
            true,
        ),
        (3, _) => (
            &[
                Ambient(3),
                Events,
                Call(START_STAGE3_CUTS),
                Lamps,
                Call(CREATE_STAGE3_SPLASH),
                Call(CREATE_STAGE3_PROPS),
                Figures,
                Gate,
                Call(CREATE_MOTHS),
                Panel(0),
                Panel(1),
                Panel(2),
                Panel(3),
                Panel(4),
                Panel(5),
                Panel(6),
                Panel(7),
                Moon(0),
                Candles(24, 5),
                Contacts(26),
                Flame(0, 2, 0, 1, 0x105),
                Flame(1, 24, 1, 0, 0x104),
                Call(START_FLAME_CONTACTS),
                Call(PLACE),
                Background(2),
                Call(CREATE_STAGE3_DUST),
            ],
            true,
        ),
        (4, 0) => (
            &[
                Ambient(4),
                Contacts(18),
                Flame(0, 16, 0, 1, 0x105),
                Flame(1, 2, 0, 1, 0x115),
                Call(START_FLAME_CONTACTS),
            ],
            false,
        ),
        (4, 1) => (&[Candles(32, 5)], false),
        (4, 2) => (
            &[
                Call(CREATE_FIREFLIES),
                Call(CREATE_BATS),
                Call(CREATE_STAGE4_LOCKS),
            ],
            false,
        ),
        (4, 3) => (&[Tree(0), Tree(1)], false),
        (4, 4) => (&[Call(START_STAGE4_CUTS), Events, FirstLightGroup], false),
        (4, 5) if layout == 0 => (&[Call(CREATE_STAGE4_SPLASH), Figures], true),
        (4, 5) => (&[Call(CREATE_STAGE4_SPLASH)], true),
        (5, 0) => (&[Ambient(5), Tree(0), Tree(1), Tree(2)], false),
        (5, 1) => (&[Call(PLACE), Call(START_STAGE5_CUTS), Fixed], false),
        (5, 2) => (
            &[
                Contacts(6),
                Flame(1, 6, 0, 1, 0x101),
                Call(START_FLAME_CONTACTS),
                Candles(32, 5),
            ],
            false,
        ),
        (5, 3) if layout == 0 => (&[BirdAndBell], false),
        (5, 3) if layout == 2 => (&[Figures], false),
        (5, 4) => (&[Events], false),
        (5, 5) => (&[GardenFlags], true),
        (6, _) => (
            &[
                View(1),
                Ambient(6),
                Contacts(26),
                Flame(0, 24, 0, 1, 0x101),
                Flame(1, 2, 0, 1, 0x115),
                Call(START_FLAME_CONTACTS),
                Candles(16, 1),
                Lamps,
                Call(PLACE),
                Events,
                Call(CREATE_STAGE6_FIRE),
                AreaMoon(1),
                Call(START_STAGE6_CUTS),
                Background(3),
                MountainFight,
                ExtraProp,
            ],
            true,
        ),
        (7, _) => (
            &[
                Traps,
                Ambient(7),
                Figures,
                Call(CREATE_STAGE7_TRAPS),
                Call(CREATE_STAGE7_GEARS),
                Events,
                Call(START_STAGE7_CUTS),
                Candles(32, 5),
                Contacts(0),
                Flame(0, 24, 1, 0, 0x104),
                Flame(1, 16, 1, 0, 0x144),
                Call(PLACE),
                Background(4),
                Call(CREATE_STAGE7_LARGE_GEAR),
                View(0),
            ],
            true,
        ),
        (8, _) => (
            &[
                Events,
                Call(START_STAGE8_CUTS),
                Call(PLACE),
                Call(CREATE_STAGE8_FENCE),
                Contacts(4),
                Flame(0, 4, 0, 1, 0x101),
                Call(START_FLAME_CONTACTS),
            ],
            true,
        ),
        (9, _) => (
            &[
                Events,
                Call(START_STAGE9_CUTS),
                Call(PLACE),
                Contacts(0),
                Flame(1, 8, 0, 0, 0x115),
            ],
            true,
        ),
        (13 | 23, _) => (&[Call(FIXED_MAP), Moon(1)], true),
        (10..=15 | 20..=25, _) => (&[Call(FIXED_MAP)], true),
        (17, _) => (
            &[
                Ambient(17),
                Events,
                Call(PLACE),
                Contacts(2),
                Flame(0, 2, 0, 1, 0x101),
                Call(START_FLAME_CONTACTS),
                Call(CREATE_STAGE17_EFFECT),
            ],
            true,
        ),
        (18, _) => (&[Activate], true),
        (26, _) => (
            &[
                View(2),
                Ambient(26),
                Call(CREATE_STAGE26_GRASS),
                Call(CREATE_STAGE26_RIVER),
                Events,
                Call(START_STAGE26_CUTS),
                Contacts(0),
                Flame(1, 2, 0, 0, 0x115),
                PrologueLock,
            ],
            true,
        ),
        (29, _) => (
            &[
                Ambient(29),
                Events,
                Call(START_STAGE29_CUTS),
                Lamps,
                Moon(2),
                Candles(17, 5),
                Contacts(30),
                Flame(0, 10, 0, 1, 0x105),
                Flame(1, 20, 1, 0, 0x104),
                Call(START_FLAME_CONTACTS),
                Call(PLACE),
            ],
            true,
        ),
        (30, _) => (
            &[
                Ambient(30),
                Events,
                Call(START_STAGE30_CUTS),
                Figures,
                Call(CREATE_STAGE30_PARTICLES),
                Moon(3),
                Candles(11, 5),
                Contacts(27),
                Flame(1, 9, 0, 1, 0x115),
                Flame(0, 18, 1, 0, 0x104),
                Call(START_FLAME_CONTACTS),
                Call(PLACE),
            ],
            true,
        ),
        _ => (&[], false),
    }
}

struct Startup<'a, 'm, S> {
    host: &'a mut Host<S>,
    ram: &'a mut Memory<'m>,
    f: Frame,
    scratch: u32,
}

pub(crate) fn request<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [address, _, _, _]: [u32; 4],
) -> Result<u32> {
    let f = ram.read(address)?;
    let scratch = address + std::mem::offset_of!(Frame, args) as u32;
    let mut startup = Startup {
        host,
        ram,
        f,
        scratch,
    };
    let action = startup.run()?;
    startup.ram.write(address, bytes_of(&startup.f))?;
    Ok(action)
}
impl<S: ReadAt> Startup<'_, '_, S> {
    fn put<T: Pod>(&mut self, ptr: u32, v: T) -> Result<()> {
        self.ram.write(ptr, bytes_of(&v))
    }
    fn set_bits(&mut self, ptr: u32, bits: u32) -> Result<()> {
        self.put(ptr, self.ram.read::<u32>(ptr)? | bits)
    }
    fn request(&mut self, op: u32, args: [u32; 4]) -> Result<()> {
        self.host.request(self.ram, op, args)?;
        Ok(())
    }
    fn run(&mut self) -> Result<u32> {
        let f = self.f;
        let step = self.ram.read::<i32>(f.step)?;
        let (actions, complete) = setup(f.stage, f.layout, step);
        for &action in &actions[f.cursor as usize..] {
            self.f.cursor += 1;
            let call = self.apply(action)?;
            if call != 0 {
                return Ok(call);
            }
        }
        if !complete && matches!(f.stage, 0 | 1 | 4 | 5 | 16 | 28) {
            self.put(f.step, step.wrapping_add(1))?;
        }
        self.f.complete = complete as u32;
        Ok(0)
    }
    fn apply(&mut self, action: Action) -> Result<u32> {
        use Action::*;
        let f = self.f;
        match action {
            Call(CREATE_STAGE2_BOSS) if f.layout != 0 => {}
            Call(CREATE_STAGE3_PROPS) | Figures if f.stage == 3 && f.layout != 2 => {}
            Call(CREATE_STAGE7_LARGE_GEAR) if f.layout != 1 => {}
            Call(FIXED_MAP) => {
                self.request(op::SetTerrain, [255, 0, 0, 0])?;
                self.host.terrain.scene.fixed(matches!(f.stage, 12 | 22));
                return Ok(FIXED_MAP);
            }
            Call(code) => return Ok(code),
            Events if matches!(f.stage, 8 | 9) && f.layout == 2 => {}
            Events => return Ok(START_EVENTS),
            View(view) => {
                self.put(f.view, view)?;
                if matches!(f.stage, 6 | 26) {
                    self.put(f.zone, 0u16)?;
                }
                if f.stage == 6 {
                    self.put(f.mode, 0u16)?;
                }
            }
            Ambient(stage) => self.request(op::RoomAmbient, [stage, 3, 0, 0])?,
            Contacts(count) => {
                self.request(op::ClearFlameLights, [0; 4])?;
                if count > 0 {
                    self.request(op::ReserveFlames, [count, 0, 0, 0])?;
                }
            }
            Flame(group, count, kind, contact, flags) => {
                self.f.args = [group, count, kind, contact, flags];
                return Ok(SETUP);
            }
            Candles(count, flags) => {
                self.f.args = [2, count, 0, 0, flags];
                return Ok(SETUP);
            }
            Fixed => self.request(op::RoomFixed, [5, 32, 0, 0])?,
            MeshReserve => self.put(f.reserve, 0x200000u32)?,
            FirstLightGroup => self.put(f.group, 1i32)?,
            Activate => self.put(f.active, 1i32)?,
            AreaMoon(0) if f.layout != 0 => {}
            AreaMoon(index) => {
                let callback = crate::tasks::callback(op::AreaMoon);
                let t = self.host.tasks.schedule(
                    self.ram,
                    &mut self.host.pool,
                    Spec {
                        callback,
                        alternate: callback,
                        priority: 20000,
                        group: 2,
                        size: f.moon_size,
                        label: *b"MOON",
                    },
                )?;
                self.put(t + 32, 0u16)?;
                self.put(t + 200, self.host.files.regions.scenery.area_moons[index])?;
                self.put(t + 216, [u32::MAX, 25])?;
            }
            Moon(index) => self.moon(index)?,
            Tree(i) => return self.tree(i),
            BirdAndBell => self.bird_and_bell()?,
            Figures => self.figures()?,
            Lamps => self.lamps()?,
            Background(index) => self.background(index)?,
            Gate => {
                self.task(*b"EVED", 852, f.door, f.door)?;
            }
            Panel(i) => {
                let pos = self.host.files.regions.scenery.stage3_panels[i];
                self.f.args[..4].copy_from_slice(&pos.map(f32::to_bits));
                return Ok(if i == 7 { TRANSOM } else { PANEL });
            }
            Tower => self.tower()?,
            ExtraProp if f.layout == 2 => {
                let prop = self.host.files.regions.scenery.stage6_fixture;
                let t = self.task(*b"MITM", 460, f.fixture_file, f.fixture_file)?;
                self.put(t + 44, prop.mask)?;
                self.load(t + 52, prop.file)?;
                self.put(t + 164, prop.at)?;
            }
            Ambience => self.request(op::StoryAmbience, [f.stage, 1, 0, 0])?,
            Traps => self.put(f.traps, [0u32; 16])?,
            GardenFlags if f.layout == 1 => {
                self.put(f.flags, self.ram.read::<u16>(f.flags)? | 0x1f00)?
            }
            MountainFight if f.layout != 0 => self.set_bits(f.mission, 2)?,
            PrologueLock => self.set_bits(f.locks, 32)?,
            GardenFlags | MountainFight | ExtraProp => {}
        }
        Ok(0)
    }
    fn task(&mut self, label: [u8; 4], size: u32, callback: u32, alternate: u32) -> Result<u32> {
        let id = self.host.tasks.schedule(
            self.ram,
            &mut self.host.pool,
            Spec {
                label,
                size,
                callback,
                alternate,
                priority: 7000,
                group: 17,
            },
        )?;
        self.put(id + 32, 0u16)?;
        Ok(id)
    }
    fn load(&mut self, id: u32, file: u32) -> Result<()> {
        if file >= 543 {
            return Err("Invalid RFD scenery file".into());
        }
        let path = self.ram.read(self.f.files + 4 * file)?;
        self.request(op::InitFileProp, [id, self.f.device, path, 1])
    }
    fn moon(&mut self, index: usize) -> Result<()> {
        let f = self.f;
        let fixed = index == 1;
        let callback = crate::tasks::callback(op::UpdateMoon);
        let task = self.host.tasks.schedule(
            self.ram,
            &mut self.host.pool,
            Spec {
                label: *b"MOON",
                size: f.moon_size,
                callback,
                alternate: if fixed { 0 } else { callback },
                priority: if fixed { 23000 } else { 20000 },
                group: if fixed { 2 } else { 17 },
            },
        )?;
        self.put(task + 34, [3u16, 13, 29, 30][index])?;
        self.put(f.moon, 1u32)?;
        self.put(task + 32, 0u16)?;
        if fixed {
            self.put(task + 40, 400f32)?;
            self.put(task + 44, 1u32)?;
            self.put(task + 48, f.camera)?;
            self.put(task + 52, f.primary)?;
        }
        Ok(())
    }
    fn tower(&mut self) -> Result<()> {
        let f = self.f;
        let actor = self.task(*b"Girl", 480, f.girl, f.girl)?;
        let model = actor + 40;
        self.request(op::BeginAppearance, [model, 69, f.figure, 0])?;
        self.request(op::InitMotion, [model, f.motion, 69, 5])?;
        self.put(model + 112, [12249.965f32, -162.13661, -6955.0166])?;
        self.put(model + 132, std::f32::consts::PI)?;
        self.put(model + 380, 0x83u8)?;
        for (label, pos) in [
            (*b"Towe", [12200f32, -159., -5050.]),
            (*b"Kane", [12237., -794., -5143.]),
        ] {
            let t = self.task(label, 460, f.tower, f.bell)?;
            self.put(t + 164, pos)?;
        }
        Ok(())
    }
    fn tree(&mut self, i: usize) -> Result<u32> {
        let f = self.f;
        let trees = &self.host.files.regions.scenery;
        let garden = f.stage == 5;
        let (tree, update, size) = if garden {
            (trees.stage5_trees[i], f.garden, 480)
        } else {
            (trees.stage4_trees[i], f.tree, 460)
        };
        let t = self.task(*b"TREE", size, update, f.draw)?;
        let model = t + 40;
        self.request(op::BeginAppearance, [model, tree.model, f.figure, 0])?;
        self.set_bits(model + 76, 2)?;
        self.put(model + 112, tree.position)?;
        self.put(model + 132, tree.heading)?;
        let (bank, clip, lights) = if garden {
            (98, 2, [32u16, 35, 33, 34, 0])
        } else {
            (96, if tree.model == 96 { 2 } else { 3 }, [0, 1, 2, 3, 0])
        };
        self.request(op::InitMotion, [model, f.motion, bank, clip])?;
        self.put(self.scratch, lights)?;
        self.request(op::ModelLights, [model, self.scratch, 0, 0])?;
        self.request(op::RoomAmbient, [f.stage, 8, 0, 0])?;
        self.put(model + 382, 8u16)?;
        if garden {
            return Ok(0);
        }
        self.f.args[0] = model;
        Ok(RAIN)
    }
    fn bird_and_bell(&mut self) -> Result<()> {
        let f = self.f;
        let bird = self.task(*b"BIRD", 460, f.bird, f.show)?;
        self.load(bird + 52, 354)?;
        self.put(bird + 164, [2600f32, -2603., -3338.])?;
        let angle = (self.host.rng.unit() - 0.5) * 0.34906587;
        self.put(bird + 36, [angle, angle])?;
        let bell = self.task(*b"BELL", 460, f.fixture, f.show)?;
        self.put(bell + 36, 0f32)?;
        self.load(bell + 52, 355)?;
        self.put(bell + 164, [2015f32, -2053.5974, -2916.052])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_dispatch_and_readiness_can_fall_on_separate_ticks() {
        for (stage, start, ready) in [
            (0, 5, 5),
            (1, 3, 3),
            (4, 4, 5),
            (5, 4, 5),
            (16, 5, 5),
            (28, 5, 5),
        ] {
            for step in 0..=ready {
                let (actions, done) = setup(stage, 0, step);
                assert_eq!(
                    actions.iter().any(|a| matches!(a, Action::Events)),
                    step == start
                );
                assert_eq!(done, step == ready);
            }
        }
    }
    #[test]
    fn reserve_enough_contacts_before_the_flame_tasks_start() {
        for stage in 0..=30 {
            for step in 0..6 {
                let mut remaining = None;
                for action in setup(stage, 0, step).0 {
                    match *action {
                        Action::Contacts(n) if n > 0 => remaining = Some(n),
                        Action::Flame(_, count, _, _, _) => {
                            if let Some(n) = remaining {
                                remaining = Some(n.checked_sub(count).unwrap());
                            }
                        }
                        Action::Call(START_FLAME_CONTACTS) => assert_eq!(remaining.take(), Some(0)),
                        _ => {}
                    }
                }
                assert!(remaining.is_none());
            }
        }
    }
}
