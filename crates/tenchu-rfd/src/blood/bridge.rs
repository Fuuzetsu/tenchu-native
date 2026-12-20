use super::*;
use crate::math::Matrix;
use crate::{
    collision::Stage,
    effects::Frame,
    host::{Host, Memory, op},
    pool::Pool,
    tasks::{Spec, Tasks, callback},
    terrain::{Activity, Terrain},
};
use bytemuck::bytes_of;
use tenchu_assets::{Result, darkness::areas::Regions};

impl<S> Host<S> {
    pub(crate) fn blood_task(
        &mut self,
        ram: &mut Memory<'_>,
        id: u32,
        clock: &crate::effects::story::Scene,
        advance: bool,
    ) -> Result<bool> {
        let b = self.cues.roles;
        let scene = Scene {
            frame: clock.frame,
            activity: Activity::sample(self, ram)?,
            layout: ram.read::<u16>(self.layout.layout)?.into(),
            event: ram.read::<i8>(self.sky_data.event)?.into(),
            mission: ram.read(self.layout.mission_flags)?,
            index: ram.read::<u32>(b.buffer)? + b.hit,
            setting: ram.read::<u16>(b.region)?.into(),
            display: ram.read(self.sky_data.display)?,
            rendered: ram.read(b.render)?,
            cut: clock.cut.into(),
        };
        let layer = self.blood.layer(id);
        let start = clock.frame.cursors(ram)?;
        let status = self.blood.run(
            ram,
            World {
                tasks: &mut self.tasks,
                pool: &mut self.pool,
                terrain: &self.terrain,
                collision: &mut self.collision,
                regions: &self.files.regions,
                tiles: &self.files.blood,
                basis: self.files.rig.tables.axes,
                rng: &mut self.rng,
            },
            id,
            scene,
            advance,
            advance && clock.end,
        )?;
        clock
            .frame
            .tag(ram, &mut self.graphics.effects, start, layer)?;
        if status & 1 != 0 {
            Tasks::destroy(ram, id)?;
        }
        Ok(status & 2 != 0)
    }
}

struct Scene {
    frame: Frame,
    activity: Activity,
    layout: i32,
    event: i32,
    mission: u32,
    index: u32,
    setting: u32,
    display: u32,
    rendered: u32,
    cut: i32,
}

pub(crate) struct World<'a> {
    pub tasks: &'a mut Tasks,
    pub pool: &'a mut Pool,
    pub terrain: &'a Terrain,
    pub collision: &'a mut Stage,
    pub regions: &'a Regions,
    pub basis: Matrix,
    pub tiles: &'a Tiles,
    pub rng: &'a mut Random,
}

impl Effect {
    fn expired(&self, ram: &Memory<'_>, cut: i16, scene: bool) -> Result<bool> {
        let hidden =
            |model: u32| -> Result<bool> { Ok(ram.read::<u32>(model + 212)? & 0x400 != 0) };
        Ok(match self {
            Self::Pool(p) => p.life == 0,
            Self::Venom(Emission::Spray(p)) => p.life == 0 || hidden(p.model)?,
            Self::Venom(Emission::Ground(p)) => p.life == 0,
            Self::Venom(Emission::Mist(p)) => p.life == 0,
            Self::SceneSpray(p) => p.life == 0 || !scene,
            Self::SceneMarks(p) => p.cut != cut,
            Self::Spray(p) => p.done() || hidden(p.model)?,
            Self::Bleed(p) => p.done(cut) || hidden(p.model)?,
            Self::Burst(p) => p.life == 0 || hidden(p.model)?,
            Self::Spots(p) => p.life == 0,
            Self::Steam(p) => p.life == 0,
        })
    }
}

const HEAD_POSITION: u32 = 52;
const SPRAY_LIFE: u32 = 872;

pub(crate) struct Cut {
    pub model: u32,
    pub joint: u32,
    pub flags: u16,
    pub direction: Vec3,
    pub streams_only: bool,
    pub mode: u32,
}

impl Blood {
    pub fn layer(&self, id: u32) -> crate::EffectLayer {
        use crate::EffectLayer;
        if self.marks.as_ref().is_some_and(|marks| marks.id == id) {
            return EffectLayer::BloodMark;
        }
        match self.effects.get(&id) {
            Some(
                Effect::Spray(_) | Effect::Bleed(_) | Effect::Burst(_) | Effect::SceneSpray(_),
            ) => EffectLayer::BloodSpray,
            Some(Effect::Pool(_)) => EffectLayer::BloodPool,
            Some(Effect::Spots(_) | Effect::SceneMarks(_)) => EffectLayer::BloodMark,
            Some(Effect::Steam(_) | Effect::Venom(_)) | None => EffectLayer::None,
        }
    }

    pub fn mode(setting: u32) -> u32 {
        match setting {
            3 => 2,
            4 => 0,
            _ => 1,
        }
    }

    pub fn start(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
        tasks: &mut Tasks,
        point: Option<Vec3>,
        flags: u32,
    ) -> Result<u32> {
        let (priority, size, label) = if point.is_none() {
            (9299, 17764, *b"kabe")
        } else if flags == 1 {
            (8999, 588, *b"Deat")
        } else {
            return Ok(0);
        };
        let id = tasks.schedule(
            ram,
            pool,
            Spec {
                callback: callback(op::StepBlood),
                alternate: callback(op::DrawBlood),
                priority,
                size,
                label,
                group: 17,
            },
        )?;
        if let Some(origin) = point {
            self.serial = self.serial.wrapping_add(1);
            let mut pool = pools::Pool::new(origin);
            pool.serial = self.serial;
            self.effects.insert(id, Effect::Pool(Box::new(pool)));
        } else {
            let mut marks = Box::<Marks>::default();
            marks.id = id;
            self.marks = Some(marks);
        }
        Ok(id)
    }

    pub fn add(&mut self, position: [f32; 4], normal: Vec3, ground: f32, wall: bool) {
        if let Some(marks) = &mut self.marks {
            marks.add(
                &mut self.serial,
                spray::Contact {
                    position,
                    normal,
                    ground,
                    wall,
                },
            );
        }
    }

    pub(crate) fn projectile(&self, id: u32) -> Option<(i16, [f32; 4])> {
        let Effect::Venom(Emission::Spray(p)) = self.effects.get(&id)? else {
            return None;
        };
        Some((p.life.into(), p.contact()?))
    }

    pub(crate) fn projectile_slot(&self, ram: &Memory<'_>, id: u32) -> Result<(i16, [f32; 4])> {
        if let Some(pair) = self.projectile(id) {
            return Ok(pair);
        }
        Ok((ram.read(id + SPRAY_LIFE)?, ram.read(id + HEAD_POSITION)?))
    }

    fn schedule_poison(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
        tasks: &mut Tasks,
        effect: Emission,
    ) -> Result<u32> {
        let (size, label, group) = match &effect {
            Emission::Spray(p) if p.contact().is_some() => (916, *b"Gero", 2),
            Emission::Spray(_) => (1804, *b"Gero", 2),
            Emission::Ground(_) => (468, *b"Gero", 17),
            Emission::Mist(_) => (480, *b"oniB", 17),
        };
        let id = tasks.schedule(
            ram,
            pool,
            Spec {
                callback: callback(op::StepBlood),
                alternate: callback(op::DrawBlood),
                priority: 23000,
                size,
                label,
                group,
            },
        )?;
        self.effects.insert(id, Effect::Venom(effect));
        Ok(id)
    }

    pub fn start_poison(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
        tasks: &mut Tasks,
        rng: &mut Random,
        address: u32,
        mist: bool,
    ) -> Result<u32> {
        if mist {
            let center = Vec3::from_array(ram.read(address)?);
            return self.schedule_poison(
                ram,
                pool,
                tasks,
                Emission::Mist(Box::new(poison::Mist::new(center, rng))),
            );
        }
        let mut add = |tails| {
            self.schedule_poison(
                ram,
                pool,
                tasks,
                Emission::Spray(poison::Spray::new(address, tails)),
            )
        };
        let id = add(false)?;
        add(true)?;
        Ok(id)
    }

    fn run(
        &mut self,
        ram: &mut Memory<'_>,
        mut world: World<'_>,
        id: u32,
        inputs: Scene,
        advance: bool,
        end: bool,
    ) -> Result<u32> {
        let Scene {
            frame,
            activity,
            layout,
            event,
            mission,
            index,
            setting,
            display,
            rendered,
            cut,
        } = inputs;
        let stage = activity.stage;
        let scene = mission & 1 != 0;
        let visible =
            |p| !(stage == 2 && scene) && activity.visible(p, world.terrain, world.regions);
        let mut submitted = false;
        if let Some(marks) = &mut self.marks
            && marks.id == id
        {
            if end {
                self.marks = None;
                return Ok(1);
            }
            if advance {
                for mark in marks.marks.iter_mut().filter(|m| m.life != 0) {
                    mark.tick(stage, world.rng);
                }
            }
            frame.draw_views(ram, |view| {
                for mark in &marks.marks {
                    if mark.life != 0 && visible(mark.position) {
                        submitted = true;
                        mark.draw(view, world.tiles);
                    }
                }
            })?;

            return Ok(u32::from(submitted) << 1);
        }
        let Some(effect) = self.effects.get_mut(&id) else {
            return Ok(1);
        };
        if end || advance && effect.expired(ram, cut as i16, scene)? {
            // Removing the attacker can end the spray early. Its contact
            // keeps observing this slot even after the pool reuses it.
            if !end
                && let Effect::Venom(Emission::Spray(p)) = effect
                && let Some(head) = p.contact()
            {
                ram.write(id + HEAD_POSITION, bytes_of(&head))?;
                ram.write(id + SPRAY_LIFE, bytes_of(&i16::from(p.life)))?;
            }
            self.effects.remove(&id);
            return Ok(1);
        }
        match effect {
            Effect::Spray(spray) => {
                let source = crate::model::joint(ram, spray.model, spray.joint)?;
                let attachment =
                    crate::model::attachment(ram, spray.model, spray.joint, display, world.basis)?;
                if advance {
                    if spray.opening() {
                        self.wounds.push(Wound {
                            model: ram.read::<u32>(spray.model + 384)? as usize,
                            position: source,
                        });
                    }
                    let (contact, hit) = spray.tick(
                        world.collision,
                        world.terrain,
                        world.rng,
                        source,
                        attachment,
                    );
                    if let Some(hit) = hit {
                        ram.write(index, bytes_of(&hit))?;
                    }
                    if Self::mode(setting) == 1
                        && let Some(marks) = &mut self.marks
                        && let Some(contact) = contact
                    {
                        marks.add(&mut self.serial, contact);
                    }
                }
                frame.draw_views(ram, |view| spray.draw(view, source))?;
                submitted = true;
            }
            Effect::Bleed(emitter) => {
                let model = emitter.model;

                if advance {
                    let joint =
                        crate::model::attachment(ram, model, emitter.joint, display, world.basis)?;
                    if let Some(position) = emitter.tick(joint, world.rng) {
                        self.wounds.push(Wound {
                            model: ram.read::<u32>(model + 384)? as usize,
                            position,
                        });
                    }
                }
                if ram.read::<u32>(model + 376)? == rendered {
                    for half in 0..=frame.split as usize {
                        let camera = frame.camera(ram, half)?;
                        let mut view = frame.view(ram, half)?;
                        emitter.draw(&mut view, camera.target - camera.eye);
                        frame.append(ram, &view)?;
                    }
                }
            }
            Effect::SceneSpray(spray) => {
                if advance {
                    spray.tick(world.rng);
                }
                frame.primary(ram, |view| spray.draw(view))?;
            }
            Effect::SceneMarks(marks) => {
                if advance {
                    marks.tick(world.rng);
                }
                frame.primary(ram, |view| marks.draw(view))?;
            }
            Effect::Venom(emission) => {
                let mut spawn = Vec::new();
                if advance {
                    match emission {
                        Emission::Spray(p) => {
                            if p.life == 66 {
                                ram.write(id + 26, &[17])?;
                            }
                            let origin = crate::model::joint(ram, p.model, 11)?;
                            let joint =
                                crate::model::attachment(ram, p.model, 10, display, world.basis)?;
                            let (effects, hit) = p.tick(origin, joint, &mut world);
                            if let Some(hit) = hit {
                                ram.write(index, bytes_of(&hit))?;
                            }
                            spawn = effects;
                        }
                        Emission::Ground(p) => p.tick(world.rng),
                        Emission::Mist(p) => p.tick(frame.wind(ram)?, world.rng),
                    }
                }
                // Both iterations use camera zero and the same queue.
                frame.primary(ram, |view| {
                    for _ in 0..=frame.split {
                        match emission {
                            Emission::Spray(p) => p.draw(view, world.tiles),
                            Emission::Ground(p) => p.draw(view, world.tiles),
                            Emission::Mist(p) => p.draw(view),
                        }
                    }
                })?;
                for effect in spawn {
                    self.schedule_poison(ram, world.pool, world.tasks, effect)?;
                }
            }
            Effect::Burst(burst) => {
                let mut spawn = None;
                if advance {
                    let origin = crate::model::joint(ram, burst.model, 10)?;
                    let base = crate::model::joint(ram, burst.model, 20)?;
                    let (contact, hit) =
                        burst.tick(origin, base, world.collision, world.terrain, world.rng);
                    if let Some(hit) = hit {
                        ram.write(index, bytes_of(&hit))?;
                    }
                    spawn = contact;
                }
                frame.primary(ram, |view| burst.draw(view))?;
                if let Some(contact) = spawn {
                    self.boss_contact(ram, &mut world, contact)?;
                }
            }
            Effect::Spots(spots) => {
                if advance {
                    spots.tick(world.rng);
                }
                frame.primary(ram, |view| spots.draw(view, world.tiles))?;
            }
            Effect::Steam(steam) => {
                if advance {
                    steam.tick(world.rng, frame.wind(ram)?);
                }
                frame.primary(ram, |view| steam.draw(view))?;
            }
            Effect::Pool(pool) => {
                if advance {
                    let mut last = None;
                    pool.tick(stage, layout == 2 && scene && stage == 0, world.rng, |p| {
                        let (height, normal, hit, _) =
                            world.collision.effect_ground(world.terrain, p);
                        last = hit.or(last);
                        (height, normal)
                    });
                    if let Some(hit) = last {
                        ram.write(index, bytes_of(&hit))?;
                    }
                }
                if visible(pool.origin) && !(scene && layout == 1 && stage == 9 && event == 3) {
                    frame.draw_views(ram, |view| pool.draw(view))?;
                    submitted = true;
                }
            }
        }
        Ok(u32::from(submitted) << 1)
    }

    pub fn start_scene(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
        tasks: &mut Tasks,
        origin: Vec3,
        drop_cut: Option<i16>,
    ) -> Result<u32> {
        let id = tasks.schedule(
            ram,
            pool,
            Spec {
                callback: callback(op::StepBlood),
                alternate: callback(op::DrawBlood),
                priority: 23000,
                size: if drop_cut.is_none() { 1236 } else { 256 },
                label: *b"HyaB",
                group: 17,
            },
        )?;
        let effect = if let Some(cut) = drop_cut {
            self.serial = self.serial.wrapping_add(1);
            Effect::SceneMarks(Box::new(hya::Marks::new(origin, cut, self.serial)))
        } else {
            Effect::SceneSpray(Box::new(hya::Spray::new(origin)))
        };
        self.effects.insert(id, effect);
        Ok(id)
    }

    pub fn start_boss(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
        tasks: &mut Tasks,
        model: u32,
    ) -> Result<u32> {
        let id = tasks.schedule(
            ram,
            pool,
            Spec {
                callback: callback(op::StepBlood),
                alternate: callback(op::DrawBlood),
                priority: 23000,
                size: 3168,
                label: *b"BObl",
                group: 17,
            },
        )?;
        self.effects
            .insert(id, Effect::Burst(Box::new(boss::Burst::new(model))));
        Ok(id)
    }

    fn boss_contact(
        &mut self,
        ram: &mut Memory<'_>,
        world: &mut World<'_>,
        contact: spray::Contact,
    ) -> Result<()> {
        let mut schedule = |size, label| {
            world.tasks.schedule(
                ram,
                world.pool,
                Spec {
                    callback: callback(op::StepBlood),
                    alternate: callback(op::DrawBlood),
                    priority: 23000,
                    size,
                    label,
                    group: 17,
                },
            )
        };
        let center = Vec3::from_slice(&contact.position);
        let mark = schedule(592, *b"BOgb")?;
        self.serial = self.serial.wrapping_add(1);
        self.effects.insert(
            mark,
            Effect::Spots(Box::new(boss::Marks::new(
                self.serial,
                center,
                contact.normal,
            ))),
        );
        let steam = schedule(480, *b"BOst")?;
        self.effects
            .insert(steam, Effect::Steam(Box::new(boss::Steam::new(center))));
        Ok(())
    }

    pub fn start_bleed(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
        tasks: &mut Tasks,
        address: u32,
    ) -> Result<u32> {
        let [model, joint, offset, direction, flags, setting, cut] =
            ram.read::<[u32; 7]>(address)?;
        if Self::mode(setting) == 0 {
            return Ok(0);
        }
        let (offset, direction) = if offset == 0 {
            (Vec3::new(-3., -4., -8.5), [-0.2, -0.3, -0.5, 0.])
        } else {
            (Vec3::from_array(ram.read(offset)?), ram.read(direction)?)
        };
        let effect = bleed::Bleed::new(model, joint, offset, direction, flags as u16, cut as i16);
        self.schedule_bleed(ram, pool, tasks, effect)
    }

    pub(crate) fn schedule_bleed(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
        tasks: &mut Tasks,
        effect: Bleed,
    ) -> Result<u32> {
        let id = tasks.schedule(
            ram,
            pool,
            Spec {
                callback: callback(op::StepBlood),
                alternate: callback(op::DrawBlood),
                priority: 23000,
                size: 860,
                label: *b"Blee",
                group: if effect.flags & 8 != 0 { 3 } else { 17 },
            },
        )?;
        self.effects.insert(id, Effect::Bleed(Box::new(effect)));
        Ok(id)
    }

    pub fn start_cut(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
        tasks: &mut Tasks,
        addr: u32,
        only_streams: bool,
    ) -> Result<u32> {
        let [model, joint, direction, flags, setting] = ram.read::<[u32; 5]>(addr)?;
        let direction = if direction == 0 {
            Vec3::Z
        } else {
            Vec3::from_array(ram.read(direction)?)
        };
        self.schedule_cut(
            ram,
            pool,
            tasks,
            Cut {
                model,
                joint,
                flags: flags as u16,
                direction,
                streams_only: only_streams,
                mode: setting,
            },
        )
    }

    pub(crate) fn schedule_cut(
        &mut self,
        ram: &mut Memory<'_>,
        pool: &mut Pool,
        tasks: &mut Tasks,
        cut: Cut,
    ) -> Result<u32> {
        let Cut {
            model,
            joint,
            flags,
            direction,
            streams_only,
            mode,
        } = cut;
        if Self::mode(mode) == 0 || !streams_only && !impacts::allows_cut(ram.read(model + 216)?) {
            return Ok(0);
        }
        let mut launch = |streams| -> Result<u32> {
            let size = if streams { 276 } else { 1784 };
            let id = tasks.schedule(
                ram,
                pool,
                Spec {
                    callback: callback(op::StepBlood),
                    alternate: callback(op::DrawBlood),
                    priority: 23000,
                    size,
                    label: *b"kiri",
                    group: if flags & 8 != 0 { 3 } else { 17 },
                },
            )?;
            let spray = spray::Spray::new(model, joint, flags, direction, streams);
            self.effects.insert(id, Effect::Spray(spray));
            Ok(id)
        };
        if !streams_only {
            launch(false)?;
        }
        launch(true)
    }
}
