//! Event walls, two-way gates and Ayame's five destructible seal stones.
use super::*;
use crate::{bodies::Contacts, effects::seals, items};
const WALL: u32 = 2;
const GATE: u32 = 3;
const DRAW: u32 = 4;
const STONE: u32 = 5;
const PHASE: u32 = 160;
const INDEX: u32 = 162;
const SLOT: u32 = 166;
const LATCH: u32 = 168;
const SPEED: u32 = 172;
const TRAVEL: u32 = 176;
const EVENT: u32 = 588;
const SOUND: u32 = 1;
const SHAKE: u32 = 2;
const CHECKPOINT: u32 = 4;
const HIT: u32 = 8;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Frame {
    flags: u32,
    effects: u32,
    wall: u32,
    gate: u32,
    draw: u32,
    stone: u32,
    seals: [u32; 2],
    target: u32,
    sound: [f32; 4],
}

pub(crate) fn request<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [base, out, t, request]: [u32; 4],
) -> Result<u32> {
    let s: Scene = ram.read(base)?;
    let world: Frame = ram.read(out)?;
    let kind = request & 255;
    match kind {
        1 if s.layout != 1 => Ok(0),
        1 => seals::start(host, ram, world.seals),
        6 | 7 => {
            seals::run(
                host,
                ram,
                t,
                world.effects,
                world.target,
                kind == 6,
                s.end != 0,
            )?;
            Ok(0)
        }
        0 => Props { host, ram, s }.place_seal(&world, t, request >> 8),
        WALL..=STONE => {
            let mut props = Props { host, ram, s };
            let position = props.vec(t + MECHANISM + POSITION)?;
            let result = props.seal(t, kind, world.flags)?;
            if result & SOUND != 0 {
                props.put(out + std::mem::offset_of!(Frame, sound) as u32, position)?;
            }
            Ok(result)
        }
        _ => unreachable!(),
    }
}

enum Placement {
    Absent,
    Wall(i32),
    Stone,
    Gate { phase: u16, latched: bool },
}
fn placement(layout: u32, variant: u32, slot: u8) -> Placement {
    use Placement::*;
    match (layout, variant) {
        (0, 0) => Wall(2),
        (0, 1) => Gate {
            phase: 2,
            latched: false,
        },
        (0, 2 | 3) => Gate {
            phase: 0,
            latched: false,
        },
        (0, _) => Absent,
        (1, 1) => Wall(1),
        (1, 8) => Stone,
        (_, 0) => Gate {
            phase: 100,
            latched: false,
        },
        (1, 4..=7) => Gate {
            phase: if slot <= 1 { 2 } else { 0 },
            latched: slot > 1,
        },
        (_, 4..=7) => Gate {
            phase: 0,
            latched: false,
        },
        _ => Absent,
    }
}

impl<S: ReadAt> Props<'_, '_, S> {
    fn place_seal(&mut self, world: &Frame, g: u32, variant: u32) -> Result<u32> {
        if variant > 8 {
            return Ok(0);
        }
        let slot = self.ram.read::<u8>(g + 3)?;
        let which = placement(self.s.layout, variant, slot);
        let (update, alternate) = match which {
            Placement::Absent => {
                self.disable(g, true)?;
                return Ok(1);
            }
            Placement::Stone => return self.stone(g, world.stone, slot),
            Placement::Wall(_) => (world.wall, world.wall),
            Placement::Gate { .. } => (world.gate, world.draw),
        };
        let t = self.task(*b"EvWa", 600, update, alternate, 16)?;
        let model = t + MECHANISM;
        let gate = self.host.files.regions.scenery.seal_gates[variant as usize];
        self.ram.write(t + TRAVEL, bytes_of(&variant))?;
        self.ram.write(t + GEOMETRY, bytes_of(&g))?;
        self.load(model, gate.file)?;
        let mut p = gate.start;
        match which {
            Placement::Wall(trigger) => self.ram.write(t + EVENT, bytes_of(&trigger))?,
            Placement::Gate { phase, latched } => {
                self.phase(t + PHASE, phase)?;
                self.phase(t + SLOT, slot.into())?;
                self.ram.write(t + LATCH, &[u8::from(latched)])?;
                let areas = match variant {
                    1..=3 => [28 + variant as u8, 255],
                    4 => [26, 28],
                    5 => [28, 26],
                    6 => [27, 255],
                    7 => [25, 255],
                    _ => [255; 2],
                };
                self.ram.write(t + AREA, &areas)?;
                if phase == 0 {
                    self.disable(g, true)?;
                } else {
                    p = gate.end;
                }
            }
            _ => unreachable!(),
        }
        self.ram.write(model + POSITION, bytes_of(&p))?;
        Ok(1)
    }
    fn stone(&mut self, g: u32, update: u32, slot: u8) -> Result<u32> {
        let t = self.task(*b"SStn", 600, update, update, 16)?;
        self.ram.write(t + GEOMETRY, bytes_of(&g))?;
        self.phase(t + PHASE, 0)?;
        self.phase(t + SLOT, slot.into())?;
        self.load(t + MECHANISM, 356)?;
        self.put(t + MECHANISM + POSITION, self.vec(g + 64)?.with_w(1.))?;
        let min = self.vec(g + 16)?;
        let max = self.vec(g + 32)?;
        let span = max - min;
        let mut p = span * 0.5;
        let radius = p.x;
        p.x += min.x;
        p.z += min.z;
        p.y = max.y;
        self.put(t + 32, p.with_w(1.))?;
        self.put(t + 48, Vec4::W)?;
        Contacts::init_body(self.ram, t, radius, -(span.y + 50. - 10.), 20000)?;
        Ok(t)
    }
    fn seal(&mut self, t: u32, kind: u32, flags: u32) -> Result<u32> {
        if kind != DRAW && self.s.end != 0 {
            self.phase(t + PHASE, 0)?;
            self.ram.write(t, bytes_of(&[self.s.drop, 0]))?;
            return Ok(0);
        }
        if self.s.active == 0 {
            return Ok(0);
        }
        let g = self.ram.read::<u32>(t + GEOMETRY)?;
        let m = t + MECHANISM;
        let pos = m + POSITION;
        let mut commands = 0;
        match kind {
            DRAW => {}
            STONE => {
                let phase = self.ram.read::<u16>(t + PHASE)?;
                if phase != 0 {
                    if phase == 1 {
                        self.phase(t + PHASE, 2)?;
                    }
                    return Ok(0);
                }
                if self.ram.read::<u32>(t + 144)? != 0 {
                    if self.ram.read::<u8>(t + 138)? != 0 {
                        self.disable(g, true)?;
                        self.phase(t + PHASE, 1)?;
                        let slot = self.ram.read::<u16>(t + SLOT)?;
                        let bits =
                            self.ram.read::<u16>(flags)? & !(0x100u16.wrapping_shl(slot.into()));
                        self.phase(flags, bits)?;
                        commands = HIT;
                    }
                    self.ram.write(t + 144, &[0; 4])?;
                }
            }
            WALL | GATE => {
                let index = self.ram.read::<u32>(t + TRAVEL)?;
                let limits = self.host.files.regions.scenery.seal_gates[index as usize];
                if kind == WALL {
                    let shut = self.ram.read::<i32>(t + EVENT)? <= self.s.event;
                    let closing = shut && self.ram.read::<u8>(g + 2)? & 16 != 0;
                    self.disable(g, !shut)?;
                    if closing {
                        self.host.regroup(self.ram, self.s.player)?;
                    }
                    self.ram.write(
                        pos,
                        bytes_of(if shut { &limits.end } else { &limits.start }),
                    )?;
                } else {
                    commands = self.seal_motion(t, g, flags, limits.start[1], limits.end[1])?;
                }
            }
            _ => unreachable!(),
        }
        self.draw(m)?;
        Ok(commands)
    }
    fn carries_seal(&self) -> Result<bool> {
        for actor in std::iter::once(self.s.player).chain(self.host.story_partners(self.ram)?) {
            if items::placements::carried(self.ram, actor + items::BAG, 52)? != 0 {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn seal_motion(&mut self, t: u32, g: u32, flags: u32, start: f32, end: f32) -> Result<u32> {
        let mut state = self.ram.read::<u16>(t + PHASE)?;
        let mut commands = 0;
        if state == 0 {
            let [front, back] = self.ram.read::<[u8; 2]>(t + AREA)?;
            let Some((anchor, area)) =
                self.visitor(|a| i32::from(front) == a || i32::from(back) == a)?
            else {
                return Ok(0);
            };
            self.phase(t + INDEX, u16::from(area == i32::from(front)))?;
            self.disable(g, false)?;
            self.host.regroup(self.ram, anchor)?;
            commands = SOUND;
            self.ram.write(t + SPEED, &[0; 4])?;
            state = 1;
        }
        match state {
            1 | 3 => {
                let y = t + MECHANISM + POSITION + 4;
                let speed = self.ram.read::<f32>(t + SPEED)?;
                let step = 2. + speed;
                let closing = state == 1;
                let mut height = self.ram.read::<f32>(y)?;
                height = if closing {
                    height + step
                } else {
                    height - step
                };
                if (closing && height >= end) || (!closing && height <= start) {
                    height = if closing { end } else { start };
                    if !closing || self.ram.read::<u16>(t + INDEX)? != 0 {
                        commands |= SHAKE;
                    }
                    if closing {
                        self.ram.write(t + LATCH, &[1])?;
                    }
                    state = if closing { 2 } else { 0 };
                    commands |= CHECKPOINT;
                } else {
                    self.ram.write(t + SPEED, bytes_of(&(speed + 1.5)))?;
                }
                self.ram.write(y, bytes_of(&height))?;
                self.phase(t + PHASE, state)?;
            }
            2 if self.ram.read::<u8>(t + LATCH)? == 0 => {
                let slot = self.ram.read::<u16>(t + SLOT)?;
                let flags = self.ram.read::<u16>(flags)?;
                if self
                    .host
                    .request(self.ram, op::EventGate, [flags.into(), slot.into(), 0, 0])?
                    != 0
                    && (self.s.layout != 0 || slot != 3 || self.carries_seal()?)
                {
                    self.disable(g, true)?;
                    self.ram.write(t + SPEED, &[0; 4])?;
                    self.phase(t + PHASE, 3)?;
                    commands = SOUND;
                }
            }
            _ => {}
        }
        Ok(commands)
    }
}
