//! Geometry groups install their own contact bodies during the stage load.
//! Each hit only becomes visible to the prop on its next scheduled tick.
use super::*;
use crate::bodies::Contacts;
use tenchu_assets::darkness::areas::breakage::Material;
include!(concat!(env!("OUT_DIR"), "/breakage.rs"));
mod bamboo;
mod impact;
mod shards;

const ITEM: u32 = 176;
const GEOM: u32 = 160;
const CONTACT: u32 = 138;
const SOURCE: u32 = 144;
const LIFE: u32 = 164;
const COOLDOWN: u32 = 168;
const PIECE: u32 = 236;
const SPIN: u32 = 160;
const VELOCITY: u32 = 168;
const LAUNCH: u32 = 184;
const STATE: u32 = 222;
const FRAMES: u32 = 224;
const SLOT: u32 = 232;
const ALPHA: u32 = 172;
const COUNT: u32 = 16;
const ACTIVE: u8 = 128;
const START: u8 = 112;
const CAVE: u32 = 160;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct World {
    stage: u32,
    frame: u32,
    collision: u32,
    count: i32,
    groups: u32,
    pieces: u32,
    stalk_count: u32,
    stalks: u32,
    models: u32,
    data: u32,
    areas: u32,
    mask: u32,
    volumes: u32,
    init: u32,
    live: u32,
    draw: u32,
    drop: u32,
    shake: u32,
    dust: u32,
    puffs: u32,
    chips: u32,
    debris: u32,
    split: u32,
    fragment: u32,
    show: u32,
    remove: u32,
    wall: u32,
    hit: u32,
    breach: u32,
    empty: u32,
    gate: u32,
    lift: u32,
    show_lift: u32,
    crusher: u32,
    show_crusher: u32,
    previous: u32,
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Slot {
    flags: u8,
    mode: u8,
    prop: u8,
    piece: u8,
    task: u32,
}

enum Command {
    Done,
    Register(u32),
    Castle(u32),
    Door(u32),
    Seal(u32),
    Trap(u32),
    Revolving(u32),
    Fortress(u32),
    Mansion(u32),
    Sound(u32, u32),
    Unregister(u32),
    Fade(u32, u32),
    Shadow,
    Dust(u32, u32),
    Chips,
}
use Command::*;

pub(crate) fn request<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [base, kind, t, out]: [u32; 4],
) -> Result<u32> {
    let s = ram.read(base)?;
    let w = ram.read(base + size_of::<Scene>() as u32)?;
    let mut props = Props { host, ram, s };
    let mut step = props.ram.read::<u32>(out)?;
    let command = match kind {
        OBJECTS => props.build(&w, &mut step)?,
        INTACT => props.intact(&w, t)?,
        DAMAGE => props.damage(&w, t, step)?,
        DRAW_ITEM => props.draw_item(t)?,
        DELETE_ITEM | DELETE_PIECE => {
            props.remove_item(t, if kind == DELETE_ITEM { ITEM } else { PIECE })?
        }
        SHAKE => props.shake_item(t)?,
        PLANT => props.bamboo(&w, &mut step)?,
        ALLOCATE => props.allocate(&w)?,
        BAMBOO_PIECE | FRAGMENT | SHOW_PIECE => props.shard(&w, t, kind)?,
        CAVE_WALL | CAVE_SWITCH | CAVE_BREAK => props.cave(&w, t, kind, step)?,
        DUST | RENDER_DUST => props.puffs(t, kind, &mut step)?,
        CHIPS => props.chips(t, step)?,
        _ => unreachable!(),
    };
    let (code, a, b) = match command {
        Done => return Ok(0),
        Register(p) => (1, p, 0),
        Castle(p) => (2, p, 0),
        Door(p) => (3, p, 0),
        Seal(p) => (4, p, 0),
        Trap(p) => (5, p, 0),
        Revolving(p) => (14, p, 0),
        Fortress(p) => (6, p, 0),
        Mansion(p) => (7, p, 0),
        Sound(p, id) => (8, p, id),
        Unregister(p) => (9, p, 0),
        Fade(n, mode) => (10, n, mode),
        Shadow => return Ok(11),
        Dust(p, i) => (12, p, i),
        Chips => (13, 0, 0),
    };
    if !matches!(kind, OBJECTS | PLANT | DUST | RENDER_DUST) {
        step += 1;
    }
    ram.write(out, bytes_of(&[step, a, b]))?;
    Ok(code)
}

impl<S: ReadAt> Props<'_, '_, S> {
    fn material(&self, w: &World) -> Result<&Material> {
        self.host.files.regions.breakables.material(w.stage)
    }
    fn cylinder(&mut self, t: u32, g: u32, proportion: f32) -> Result<Command> {
        let min = self.vec(g + 16)?;
        let max = self.vec(g + 32)?;
        let span = max - min;
        let mut p = span * 0.5;
        p.x += min.x;
        p.y = max.y;
        p.z += min.z;
        p.w = 1.;
        self.put(t + 32, p)?;
        self.put(t + 48, Vec4::W)?;
        Contacts::init_body(self.ram, t, span.x * proportion, -(span.y - 10.), 20000)?;
        Ok(Register(t))
    }
    fn build(&mut self, w: &World, step: &mut u32) -> Result<Command> {
        // Check both flags, in order. A handler may have just changed the group.
        while *step < 2 * w.count.max(0) as u32 {
            let g = self.ram.read::<u32>(w.groups + 4 * (*step / 2))?;
            let flags = self.ram.read::<u8>(g + 2)?;
            *step += 1;
            if *step & 1 == 0 {
                if flags & 64 != 0 && matches!(w.stage, 0 | 2 | 3 | 16 | 17 | 29 | 30) {
                    return Ok(Door(g));
                }
            } else if flags & 128 != 0 {
                let index = self.ram.read::<u16>(g + 4)?;
                let variant = index as u8;
                let ty = self.ram.read::<u8>(g + 3)?;
                match w.stage {
                    1 if index < 10 => return self.stalk(w, g, usize::from(index), ty),
                    2 => return Ok(Castle(g)),
                    3 => {
                        if variant != 0 || self.s.layout != 2 {
                            self.disable(g, true)?;
                        }
                    }
                    4 if matches!(variant, 0 | 4..=6) => {
                        let gate = self.cave_init(w, g, variant, ty)?;
                        if !matches!(gate, Done) {
                            return Ok(gate);
                        }
                    }
                    5 if variant <= 8 => return Ok(Seal(g)),
                    6 => {}
                    7 => match index {
                        0..=15 => return Ok(Trap(g)),
                        16..=25 => return Ok(Revolving(g)),
                        26 | 27 => self.castle_gate(g, w.gate, index - 26)?,
                        28 => {
                            let t = self.create_lift(g, w.lift, w.show_lift)?;
                            self.ram.write(w.previous, bytes_of(&t))?;
                        }
                        29 | 30 => self.crushers(g, w.crusher, w.show_crusher, index == 30)?,
                        31 => {
                            let t = self.ram.read::<u32>(w.previous)?;
                            self.ram.write(t + GEOMETRY + 4, bytes_of(&g))?;
                        }
                        _ => {}
                    },
                    9 => return Ok(Fortress(g)),
                    29 if index == 3 => return Ok(Mansion(g)),
                    _ => {
                        let hits = *self
                            .material(w)?
                            .hits
                            .get(usize::from(ty))
                            .ok_or("Invalid RFD object type")?;
                        let t = self.task(*b"Back", 584, w.init, 0, 16)?;
                        self.ram.write(t + GEOM, bytes_of(&g))?;
                        self.phase(t + 172, 2)?;
                        self.phase(t + LIFE, hits)?;
                        self.ram.write(t + COOLDOWN, &[0; 4])?;
                        return self.cylinder(t, g, 0.75);
                    }
                }
            }
        }
        Ok(Done)
    }
    fn intact(&mut self, w: &World, t: u32) -> Result<Command> {
        let g = self.ram.read::<u32>(t + GEOM)?;
        let i = self.ram.read::<u16>(g + 4)?;
        let file = *self
            .material(w)?
            .files
            .get(usize::from(i))
            .ok_or("Invalid RFD object variant")?;
        let model = t + ITEM;
        self.load(model, file)?;
        let origin = self.vec(g + 64)?;
        self.put(model + POSITION, origin.with_w(1.))?;
        self.ram.write(model + ROTATION_Y, bytes_of(&origin.w))?;
        self.ram.write(t, bytes_of(&[w.live, w.draw]))?;
        self.ram.write(t + 26, &[16])?;
        Ok(Done)
    }
    fn draw_item(&mut self, t: u32) -> Result<Command> {
        self.draw_mode(t + ITEM, 0)?;
        Ok(Done)
    }
    fn remove_item(&mut self, t: u32, offset: u32) -> Result<Command> {
        self.host.request(
            self.ram,
            op::DropAppearance,
            [t + offset, self.s.cloth, 0, 0],
        )?;
        Tasks::destroy(self.ram, t)?;
        Ok(Done)
    }
    fn cave_init(&mut self, w: &World, g: u32, variant: u8, ty: u8) -> Result<Command> {
        let (label, run, file, at) = match variant {
            4 => {
                let t = self.task(*b"EvWa", 600, w.wall, 0, 16)?;
                self.ram.write(t + GEOMETRY, bytes_of(&g))?;
                return Ok(Done);
            }
            5 => (
                *b"DkLt",
                w.hit,
                323,
                self.host.files.regions.breakables.switch,
            ),
            6 if self.s.layout != 2 => (
                *b"BWAL",
                w.breach,
                324,
                self.host.files.regions.breakables.wall,
            ),
            _ => {
                if variant == 6 || self.s.layout != 0 {
                    self.disable(g, true)?;
                }
                return Ok(Done);
            }
        };
        let t = self.task(label, 600, run, run, 16)?;
        self.ram.write(t + GEOMETRY, bytes_of(&g))?;
        self.phase(t + CAVE, 0)?;
        self.phase(t + CAVE + 6, u16::from(ty))?;
        self.load(t + MECHANISM, file)?;
        self.ram.write(t + MECHANISM + POSITION, bytes_of(&at))?;
        self.cylinder(t, g, 0.5)
    }
    fn cave(&mut self, w: &World, t: u32, kind: u32, step: u32) -> Result<Command> {
        let g = self.ram.read::<u32>(t + GEOMETRY)?;
        if self.s.end != 0 {
            if kind == CAVE_WALL {
                Tasks::destroy(self.ram, t)?;
            } else {
                self.phase(t + CAVE, 0)?;
                self.ram.write(t, bytes_of(&[w.empty, 0]))?;
            }
            return Ok(Done);
        }
        if kind == CAVE_WALL {
            self.disable(g, self.s.mission & 2 == 0)?;
        } else if self.s.active != 0 {
            let state = self.ram.read::<u16>(t + CAVE)?;
            let source = self.ram.read::<u32>(t + SOURCE)?;
            let contact = self.ram.read::<u8>(t + CONTACT)?;
            if kind == CAVE_SWITCH && self.ram.read::<u8>(w.areas + 1)? == 0x82 {
                let volumes = self.ram.read::<u32>(w.volumes)?;
                match (state, step) {
                    (0, 0) if source != 0 && contact != 0 => return Ok(Unregister(t)),
                    (0, 1) => {
                        self.disable(g, true)?;
                        return Ok(Sound(t, 35));
                    }
                    (0, 2) => {
                        self.phase(t + CAVE, 1)?;
                        self.ram.write(w.mask, &[1])?;
                        self.ram.write(w.volumes, bytes_of(&(volumes | 0x10001)))?;
                        self.host.lights.cave_switch();
                        return Ok(Fade(15, 5));
                    }
                    (1, 0) => self.ram.write(w.volumes, bytes_of(&(volumes & !1)))?,
                    (0, _) | (1, 3) => self.ram.write(t + SOURCE, &[0; 4])?,
                    _ => {}
                }
            }
            if kind == CAVE_BREAK && self.s.mask & 0x1000 != 0 && state == 0 {
                if step == 1 {
                    self.phase(t + CAVE, 1)?;
                } else if source != 0
                    && contact != 0
                    && self.s.layout == 1
                    && self.ram.read::<u32>(source + 148)? & 0xf0000 == 0xb0000
                {
                    self.disable(g, true)?;
                    return Ok(Fade(if self.s.pal != 0 { 50 } else { 60 }, 3));
                }
                self.ram.write(t + SOURCE, &[0; 4])?;
                self.draw(t + MECHANISM)?;
            }
        }
        Ok(Done)
    }
}
