//! Stage 7 uses one bank of twelve spike bodies for every trap zone.
//! The vent, magma and each cannon run independently of the selected zone.
use super::*;
use crate::{
    bodies::Contacts,
    effects::trail,
    math::{self, wrap},
    terrain::normalize,
};
mod hazards;
mod rows;
mod spikes;

const LOAD: usize = 1;
const UPDATE: usize = 2;
const REDRAW: usize = 3;
const RELEASE: usize = 4;
const SHADOWS: usize = 5;
const GAS: usize = 6;
const MAGMA: usize = 7;
const CANNON: usize = 8;
const ITEM: usize = 9;

const TRAILS: u32 = 32 + 12 * SIZE;
const BODIES: u32 = TRAILS + 4 * trail::SIZE;
const ZONE: u32 = BODIES + 12 * 224;
const PHASE: u32 = ZONE + 4;
const TIMER: u32 = ZONE + 10;
const NEXT: u32 = ZONE + 16;
const POS: u32 = 32;
const ROT: u32 = 48;
const ORIGIN: u32 = 160;
const END: u32 = 164;
const DIR: u32 = 168;
const MODEL: u32 = 172;
const RANGE: u32 = 176;
const TRAVEL: u32 = 180;
const FLAGS: u32 = 184;
const STEP: u32 = 186;
const COUNT: u32 = 188;
const FLOOR: u32 = 212;
const TRAIL: u32 = 216;
const INDEX: u32 = 220;
const LAUNCH: u16 = 1;
const RESET: u16 = 2;
const REGISTERED: u16 = 8;
const DETONATED: u16 = 16;
const SHADOW: u16 = 32;
const STREAK: u16 = 64;
const VISIBLE: u16 = 128;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Frame {
    callbacks: [u32; 10],
    table: u32,
    mesh: u32,
    projection: u32,
    view: u32,
    effects: u32,
    lights: u32,
    commands: u32,
}

struct Traps<'a, 'm, S> {
    props: Props<'a, 'm, S>,
    frame: Frame,
    task: u32,
    signals: u32,
    emitted: u32,
}
fn body(t: u32, i: u32) -> u32 {
    t + BODIES + i * 224
}
fn inside(p: Vec3, low: [f32; 3], high: [f32; 3]) -> bool {
    p.cmpgt(Vec3::from_array(low)).all() && p.cmplt(Vec3::from_array(high)).all()
}
fn side(p: Vec3) -> bool {
    inside(p, [1000., -3300., -4600.], [1650., -2600., -4250.])
}
fn zone(player: Option<Vec3>, signals: u32) -> u16 {
    let Some(p) = player else { return 0 };
    if signals & 0x1000 != 0 {
        3
    } else if inside(p, [1500., -1100., -5600.], [3600., -600., -2000.]) {
        1
    } else if inside(p, [1700., -4100., -5000.], [2060., -3720., -3500.]) {
        4
    } else if inside(p, [1720., -1100., -1815.], [3115., -600., -500.]) {
        2
    } else if inside(p, [1000., -1100., -2400.], [1560., 20., -850.]) {
        7
    } else if inside(p, [1000., -4600., -5070.], [1590., 2600., -4000.]) {
        9
    } else {
        0
    }
}
pub(crate) fn request<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    [base, frame, task, cmd]: [u32; 4],
) -> Result<u32> {
    let s: Scene = ram.read(base)?;
    let frame = ram.read(frame)?;
    let signals = ram.read(s.signals)?;
    let mut state = Traps {
        props: Props { host, ram, s },
        frame,
        task,
        signals,
        emitted: 0,
    };
    let mut resume = 0;
    match (cmd & 255) as usize {
        0 => return state.start(),
        LOAD => state.load()?,
        UPDATE | REDRAW if s.end != 0 => {
            state.put(task, state.frame.callbacks[RELEASE])?;
            state.put(task + PHASE, 0i16)?;
            state.release()?;
        }
        UPDATE => resume = state.update(cmd >> 8)?,
        REDRAW => state.redraw()?,
        RELEASE => state.release()?,
        SHADOWS => state.shadows()?,
        GAS => state.gas()?,
        MAGMA => state.magma()?,
        CANNON => state.cannon(false)?,
        ITEM => state.cannon(true)?,
        _ => unreachable!(),
    }
    Ok((resume << 8) | state.emitted)
}
impl<S: ReadAt> Traps<'_, '_, S> {
    fn visitor(&self, matches: impl Fn(Vec3) -> bool) -> Result<Option<Vec3>> {
        for actor in self
            .props
            .host
            .story_players(self.props.ram, self.props.s.player)?
        {
            let p = Vec3::from_array(self.get(actor + 600)?);
            if matches(p) {
                return Ok(Some(p));
            }
        }
        Ok(None)
    }
    fn get<T: Pod>(&self, address: u32) -> Result<T> {
        self.props.ram.read(address)
    }
    fn put<T: Pod>(&mut self, address: u32, value: T) -> Result<()> {
        self.props.ram.write(address, bytes_of(&value))
    }
    fn point(&self, address: u32) -> Result<Vec4> {
        self.props.vec(address)
    }
    fn table(&self, i: u32) -> u32 {
        self.frame.table + 16 * i
    }
    fn down(&mut self, addr: u32) -> Result<i16> {
        let n = self.get::<i16>(addr)?.wrapping_sub(1);
        self.put(addr, n)?;
        Ok(n)
    }
    fn flags(&mut self, b: u32, clear: u16, set: u16) -> Result<()> {
        self.put(b + FLAGS, (self.get::<u16>(b + FLAGS)? & !clear) | set)
    }
    fn emit(&mut self, op: u32, a: u32, b: u32) -> Result<()> {
        if self.emitted == 48 {
            return Err("Too many RFD trap effects".into());
        }
        self.put(self.frame.commands + self.emitted * 12, [op, a, b])?;
        self.emitted += 1;
        Ok(())
    }
    fn serial(&mut self, b: u32) -> Result<()> {
        let id = self.props.host.actors.serial();
        self.put(b + 152, id)
    }
    fn register(&mut self, b: u32) -> Result<()> {
        if self.get::<u16>(b + FLAGS)? & REGISTERED == 0 {
            self.emit(1, b, 0)?;
            self.flags(b, 0, REGISTERED)?;
        }
        self.serial(b)
    }
    fn unregister(&mut self, b: u32) -> Result<()> {
        if self.get::<u16>(b + FLAGS)? & REGISTERED != 0 {
            self.emit(2, b, 0)?;
            self.flags(b, REGISTERED, 0)?;
        }
        Ok(())
    }
    fn schedule(&mut self, label: [u8; 4], size: u32, code: usize, alternate: u32) -> Result<u32> {
        self.props.host.tasks.schedule(
            self.props.ram,
            &mut self.props.host.pool,
            Spec {
                callback: self.frame.callbacks[code],
                alternate,
                priority: if code == SHADOWS { 22000 } else { 9150 },
                size,
                label,
                group: 2,
            },
        )
    }
    fn start(&mut self) -> Result<u32> {
        self.props.ram.write(
            self.frame.table,
            bytes_of(&self.props.host.files.regions.scenery.traps),
        )?;
        let t = self.schedule(*b"Trap", 8984, LOAD, 0)?;
        if t != 0 {
            self.put(t + ZONE, [0i16; 8])?;
        }
        Ok(t)
    }
    fn load(&mut self) -> Result<()> {
        let t = self.task;
        match self.get::<u16>(t + PHASE)? {
            0 => {
                let i = self.get::<u16>(t + TIMER)?;
                let m = t + 32 + u32::from(i) * SIZE;
                self.props.host.request(
                    self.props.ram,
                    op::InitProp,
                    [m, self.frame.mesh, 1, 1],
                )?;
                self.put(m + 380, [128u8; 2])?;
                self.put(m + 358, 30u16)?;
                let b = body(t, u32::from(i));
                self.put(b + FLAGS, 0u16)?;
                self.put(b + MODEL, 0u32)?;
                self.put(m + 56, 1u32)?;
                self.put(t + TIMER, i + 1)?;
                if i + 1 >= 12 {
                    self.put(t + PHASE, 1u16)?;
                }
            }
            1 => {
                for (i, slot) in [50, 52, 39].into_iter().enumerate() {
                    self.launcher(slot, slot + 1, 10018, i as u8 + 1)?;
                }
                let b = self.schedule(*b"Gus\0", 168, GAS, self.frame.callbacks[0])?;
                if b != 0 {
                    self.props.put(b + POS, self.point(self.table(54))?)?;
                    self.props.put(b + ROT, Vec4::ZERO)?;
                    self.put(b + 164, 0u8)?;
                    self.put(b + 160, 0i16)?;
                }
                self.put(t + PHASE, 2u16)?;
            }
            p @ (2 | 3) => {
                if p == 2 {
                    let b = self.schedule(*b"MAGM", 184, MAGMA, 0)?;
                    if b != 0 {
                        self.put(b + 160, [self.table(61), self.table(67)])?;
                        self.put(b + 168, 0f32)?;
                        self.put(b + 172, [0i16, 0, 3, 0])?;
                        self.put(b + 180, 0u8)?;
                        self.put(b + 128, 10f32)?;
                        self.put(b + POS, [0f32; 8])?;
                    }
                    self.put(t + PHASE, 3u16)?;
                }
                let shadow = self.schedule(*b"Trap", 40, SHADOWS, self.frame.callbacks[SHADOWS])?;
                if shadow != 0 {
                    self.put(shadow + 32, t)?;
                    self.put(shadow + 36, 0u16)?;
                }
                self.put(
                    t,
                    [self.frame.callbacks[UPDATE], self.frame.callbacks[REDRAW]],
                )?;
                self.put(t + PHASE, 0u16)?;
            }
            _ => {}
        }
        Ok(())
    }
    fn release(&mut self) -> Result<()> {
        let t = self.task;
        match self.get::<u16>(t + PHASE)? {
            0 => {
                self.put(t + 4, 0u32)?;
                for i in 0..12 {
                    self.unregister(body(t, i))?;
                }
                self.put(t + PHASE, 1u16)?;
            }
            1 => {
                for i in 0..12 {
                    self.props.host.request(
                        self.props.ram,
                        op::DropAppearance,
                        [t + 32 + i * SIZE, self.props.s.cloth, 0, 0],
                    )?;
                }
                self.put(t + PHASE, 2u16)?;
            }
            2 => Tasks::destroy(self.props.ram, t)?,
            _ => {}
        }
        Ok(())
    }
    fn update(&mut self, resume: u32) -> Result<u32> {
        let t = self.task;
        // The twelve shared launchers can occupy only one zone at a time.
        let player = self.visitor(|p| zone(Some(p), self.signals) != 0)?;
        let z = zone(player, self.signals);
        if resume == 0 {
            self.put(t + ZONE, z)?;
            if z != self.get::<u16>(t + ZONE + 2)? {
                for i in 0..12 {
                    let b = body(t, i);
                    self.put(b + 137, 0u8)?;
                    self.unregister(b)?;
                    self.put(b + FLAGS, 0u16)?;
                }
                self.put(t + PHASE, [0i16; 3])?;
            }
        }
        match z {
            1 => self.launched()?,
            2 => self.row(11, 0)?,
            3 => self.volley()?,
            4 => {
                let next = self.blasts(resume)?;
                if next != 0 {
                    return Ok(next);
                }
            }
            7 => self.row(55, 0)?,
            9 => {
                for n in 0..3 {
                    self.row(18 + n * 7, n)?;
                }
            }
            _ => {}
        }
        self.put(t + ZONE + 2, z)?;
        Ok(0)
    }
}

#[test]
fn crossing_the_side_cannon_boundary_keeps_the_three_rows_loaded() {
    let edge = Vec3::new(1250., -3300., -4300.);
    assert_eq!(zone(Some(edge), 0), 9);
    assert!(!side(edge));
    assert!(side(edge + Vec3::Y));
    assert_eq!(zone(Some(edge), 0x1000), 3);
    assert_eq!(zone(None, 0x1000), 0);
    assert_eq!(zone(Some(edge.with_y(2500.)), 0), 9);
}
