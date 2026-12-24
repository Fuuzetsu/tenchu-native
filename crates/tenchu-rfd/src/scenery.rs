//! Region visibility, suspension and animation for non-actor stage models.
//! All callbacks use the same prop cache and collision groups as the actors.
use crate::{
    host::{Host, Memory, op},
    tasks::{Spec, Tasks},
    terrain::Activity,
};
use bytemuck::{Pod, Zeroable, bytes_of};
use glam::{Vec3, Vec4};
use tenchu_assets::{ReadAt, Result, darkness::areas::scenery::Model};
include!(concat!(env!("OUT_DIR"), "/scenery.rs"));
mod animated;
pub(crate) mod breakage;
mod figures;
pub(crate) mod hands;
pub(crate) mod hazards;
pub(crate) mod hive;
mod machinery;
mod panels;
mod placement;
pub(crate) mod seals;
pub(crate) mod traps;

const PROP: u32 = 52;
const MECHANISM: u32 = 180;
const GROUP: u32 = 40;
const PAIR: u32 = 36;
const SIZE: u32 = 408;
const POSITION: u32 = 112;
const ROTATION_Y: u32 = 132;
const AREA: u32 = 170;
const GEOMETRY: u32 = 592;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Scene {
    device: u32,
    files: u32,
    motion: u32,
    world: u32,
    bounds: u32,
    update: u32,
    alternate: u32,
    drop: u32,
    layout: u32,
    end: u32,
    active: u32,
    mission: u32,
    mask: u32,
    event: i32,
    area: i32,
    pal: u32,
    player: u32,
    view: Activity,
    paused: u32,
    figure: u32,
    cloth: u32,
    effects: u32,
    cameras: [u32; 2],
    signals: u32,
    state: u32,
    difficulty: i32,
    sector: i32,
    leader: u32,
    mode: u32,
    region: u32,
    stage: u32,
}
struct Props<'a, 'm, S> {
    host: &'a mut Host<S>,
    ram: &'a mut Memory<'m>,
    s: Scene,
}

pub(crate) fn request<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    service: u32,
    [scene, kind, task, arg]: [u32; 4],
) -> Result<u32> {
    if service == op::DropScenery {
        return retire(host, ram, scene, kind, task);
    }
    let s = ram.read(scene)?;
    let mut props = Props { host, ram, s };
    if service == op::PlaceScenery {
        if matches!(kind, BLADE | GEAR_PAIR | BIG_GEAR) {
            return props.install(kind, arg);
        }
        if matches!(kind, SLIDING | TRANSOM) {
            return props.create_panel(kind, task);
        }
        props.place(kind, task, arg)?;
        Ok(0)
    } else {
        if (BLADE..=CASTLE_GATE).contains(&kind) {
            return props.machine(kind, task, arg);
        }
        props.advance(kind, task, arg)
    }
}

fn retire(
    host: &mut Host<impl ReadAt>,
    ram: &mut Memory<'_>,
    task: u32,
    kind: u32,
    cloth: u32,
) -> Result<u32> {
    let (phase, model, count) = match kind {
        RELEASE_BIG => (32, GROUP, 1),
        RELEASE_TREE => (32, 40, 1),
        RELEASE_PROP => (32, PROP, 1),
        RELEASE_ACTOR => (762, 160, 1),
        RELEASE_GROUP => (32, GROUP, ram.read::<u16>(task + 38)?),
        RELEASE_MECHANISM => (160, MECHANISM, 1),
        RELEASE_PAIR => (32, PAIR, 2),
        _ => unreachable!(),
    };
    if ram.read::<u16>(task + phase)? != 0 {
        Tasks::destroy(ram, task)?;
    } else {
        for i in 0..count {
            if kind == RELEASE_GROUP {
                ram.write(task + 34, bytes_of(&i))?;
            }
            host.request(
                ram,
                op::DropAppearance,
                [task + model + u32::from(i) * SIZE, cloth, 0, 0],
            )?;
        }
        if kind == RELEASE_GROUP {
            ram.write(task + 34, bytes_of(&count))?;
        }
        ram.write(task + phase, bytes_of(&1u16))?;
    }
    Ok(0)
}

impl<S: ReadAt> Props<'_, '_, S> {
    fn vec(&self, addr: u32) -> Result<Vec4> {
        Ok(Vec4::from_array(self.ram.read(addr)?))
    }
    fn put(&mut self, addr: u32, v: Vec4) -> Result<()> {
        self.ram.write(addr, bytes_of(&v.to_array()))
    }
    fn disable(&mut self, g: u32, disabled: bool) -> Result<()> {
        self.host
            .collision
            .set_group_disabled(self.ram, g, disabled)
    }
    fn draw(&mut self, model: u32) -> Result<()> {
        self.draw_mode(model, 2)
    }
    fn draw_mode(&mut self, model: u32, mode: u32) -> Result<()> {
        let s = self.s;
        self.host
            .request(self.ram, op::AdvanceModel, [model, s.motion, 0, 0])?;
        self.host
            .request(self.ram, op::ModelBounds, [model, s.bounds, 0, 0])?;
        self.submit(model, mode, false)
    }
    fn visible(&self, model: u32) -> Result<bool> {
        let pos = Vec3::from_array(self.ram.read(model + POSITION)?);
        Ok(self
            .s
            .view
            .visible(pos, &self.host.terrain, &self.host.files.regions))
    }
    fn phase(&mut self, addr: u32, n: u16) -> Result<()> {
        self.ram.write(addr, bytes_of(&n))
    }
    fn advance(&mut self, kind: u32, t: u32, prev: u32) -> Result<u32> {
        let f = self.s;
        let model = t + PROP;
        match kind {
            SLIDING | TRANSOM | SHOW_PANEL => return self.panel(kind, t),
            SHOW_KIKU if f.event == 0 || f.mode == 5 => return Ok(0),
            SHOW_TREE | SHOW_KIKU => return self.draw_actor(t, false).map(|()| 0),
            SHOW_TOWER if f.mission & 1 != 0 || f.event >= 1 => return Ok(0),
            SHOW_TOWER | SHOW_PROP => return self.submit(model, 2, false).map(|()| 0),
            STANDARD => return self.draw(model).map(|()| 0),
            _ => {}
        }
        if kind == SHUTTER && prev == 5 {
            if f.active != 0 && self.visible(t + MECHANISM)? {
                self.draw(t + MECHANISM)?;
            }
            return Ok(0);
        }
        let phase = t + if matches!(kind, SHUTTER | STONE) {
            160
        } else {
            32
        };
        if f.end != 0 {
            self.phase(phase, 0)?;
            self.ram.write(t, bytes_of(&f.drop))?;
            if kind != BOSS_DOOR {
                self.ram.write(t + 4, &[0; 4])?;
            }
            return Ok(0);
        }
        let state = self.ram.read::<u16>(phase)?;
        if matches!(kind, TREE | GARDEN_TREE) {
            if kind == TREE || f.mask & 16 != 0 {
                self.draw_actor(t, true)?;
            }
            return Ok(0);
        }
        if kind == EVENT_DOOR && state == 0 {
            for (id, file, z) in [(t + PAIR, 312, -2448f32), (t + PAIR + SIZE, 311, -2549.)] {
                self.load(id, file)?;
                self.ram
                    .write(id + POSITION, bytes_of(&[14841., -621., z]))?;
            }
            self.phase(phase, 1)?;
            return Ok(0);
        }
        if f.active == 0 {
            return Ok(0);
        }
        let hidden = f.mission & 1 != 0;
        match kind {
            EVENT_DOOR if state == 1 && (!hidden || f.event == 0) => {
                self.draw(t + PAIR)?;
                self.draw(t + PAIR + SIZE)?;
            }
            GIRL if !hidden && f.event < 3 => self.draw_actor(t, f.paused == 0)?,
            TOWER if !hidden && f.event < 1 => self.draw(model)?,
            ANIMATED => self.draw(model)?,
            BIRD => self.bird(t, state)?,
            BODY3 => self.body3(t, state)?,
            BODY4 if !hidden && f.event == 2 && self.visible(t + GROUP)? => {
                self.draw_actor(t, true)?
            }
            MASK4 if !hidden && f.mask & self.ram.read::<u32>(t + 44)? != 0 && f.event == 2 => {
                self.draw(model)?
            }
            BODY5 if !hidden && f.event != 0 => self.draw_actor(t, true)?,
            KIKU if f.mode != 5 => self.kiku(t)?,
            PLATFORM if !hidden => self.platform(t)?,
            HANGING => self.hanging(t, state)?,
            PORT if !hidden => self.draw(model)?,
            CASTLE | ORNAMENT if (kind == CASTLE || !hidden) && self.visible(model)? => {
                self.draw(model)?
            }
            SCREEN_FILE if f.mask & self.ram.read::<u32>(t + 44)? != 0 => self.draw(model)?,
            BOSS_DOOR if f.mission & 2 != 0 => self.draw(model)?,
            FENCE if !hidden && f.mask & 128 != 0 => {
                for i in 0..3u16 {
                    self.phase(t + 34, i)?;
                    self.draw(t + GROUP + SIZE * u32::from(i))?;
                }
                self.phase(t + 34, 3)?;
            }
            GATE | KEY | PRISON if !hidden && (state == 0 || kind == GATE && state == 1) => {
                self.draw(model)?;
                if state == 0 && f.event == 2 && kind != PRISON {
                    if kind == GATE {
                        self.ram.write(
                            model + POSITION,
                            bytes_of(&self.host.files.regions.scenery.gates[2]),
                        )?;
                        self.ram
                            .write(model + ROTATION_Y, bytes_of(&-1.7104228f32))?;
                    }
                    self.phase(phase, 1)?;
                }
            }
            STONE if state == 0 => {
                self.draw(t + MECHANISM)?;
                if (f.layout <= 1 && self.visitor(|area| area == 47)?.is_some())
                    || (f.layout == 2 && hidden)
                {
                    self.phase(phase, 1)?;
                }
            }
            STONE if state == 1 => {
                if prev == 0 {
                    return Ok(4);
                }
                let geo = self.ram.read(t + GEOMETRY)?;
                self.host
                    .collision
                    .set_group_disabled(self.ram, geo, true)?;
                self.phase(phase, 2)?;
            }
            SHUTTER => return self.shutter(t, state, prev),
            _ => {}
        }
        Ok(0)
    }
    fn visitor(&self, matches: impl Fn(i32) -> bool) -> Result<Option<(u32, i32)>> {
        self.visitor_on_layer(matches, None)
    }

    fn visitor_on_layer(
        &self,
        matches: impl Fn(i32) -> bool,
        layer: Option<i32>,
    ) -> Result<Option<(u32, i32)>> {
        for actor in self.host.story_players(self.ram, self.s.player)? {
            if let Some(layer) = layer
                && self.ram.read::<i32>(actor + 1348)? != layer
            {
                continue;
            }
            let area = if actor == self.s.player {
                self.s.area
            } else {
                self.host.story_area(self.ram, actor)?.into()
            };
            if matches(area) {
                return Ok(Some((actor, area)));
            }
        }
        Ok(None)
    }

    fn shutter(&mut self, t: u32, phase: u16, prev: u32) -> Result<u32> {
        let model = t + MECHANISM;
        let y = model + POSITION + 4;
        let index = self.ram.read::<u16>(t + 162)?;
        let travel = self.host.files.regions.scenery.shutters[usize::from(index) - 1];
        let area = i32::from(self.ram.read::<u8>(t + AREA)?);
        match (phase, prev) {
            (0, 0) => {
                let visible = self.visible(model)?;
                let mut nearby = visible;
                for actor in
                    std::iter::once(self.s.player).chain(self.host.story_partners(self.ram)?)
                {
                    if actor == 0 {
                        continue;
                    }
                    if actor == self.s.player {
                        if !visible || self.s.area != area {
                            continue;
                        }
                    } else if i32::from(self.host.story_area(self.ram, actor)?) != area {
                        continue;
                    }
                    nearby = true;
                    if self
                        .host
                        .request(self.ram, op::ActorBusy, [actor, 0, 0, 0])?
                        == 0
                        && crate::actors::facing(self.ram.read(actor + 52)?)
                            == self.ram.read::<u8>(t + 171)?
                    {
                        return Ok(u32::from(index));
                    }
                }
                if !nearby {
                    return Ok(0);
                }
            }
            (0, 1) => {
                let geo = self.ram.read(t + GEOMETRY)?;
                self.host
                    .collision
                    .set_group_disabled(self.ram, geo, true)?;
                return Ok(3);
            }
            (0, 3) => {
                self.ram.write(t + 172, &[0; 4])?;
                self.phase(t + 160, 1)?;
            }
            (1, _) => {
                let speed = self.ram.read::<f32>(t + 172)?;
                let next = self.ram.read::<f32>(y)? - (2. + speed);
                if next <= travel.floor {
                    self.ram.write(y, bytes_of(&travel.floor))?;
                    self.phase(t + 160, 2)?;
                } else {
                    self.ram.write(y, bytes_of(&next))?;
                    self.ram.write(t + 172, bytes_of(&(speed + 1.5)))?;
                }
            }
            (2, _) if self.visitor(|a| a == area)?.is_none() => {
                let geo = self.ram.read(t + GEOMETRY)?;
                self.host
                    .collision
                    .set_group_disabled(self.ram, geo, false)?;
                self.ram.write(y, bytes_of(&travel.model.at[1]))?;
                self.phase(t + 160, 0)?;
            }
            _ => {}
        }
        self.draw(model)?;
        Ok(0)
    }
}
