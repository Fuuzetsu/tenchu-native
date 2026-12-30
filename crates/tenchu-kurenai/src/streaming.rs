//! Logical model residency and map events at priority 200. Model setup
//! advances even when the GPU never requests the corresponding geometry.
mod events;
pub mod rooms;
pub(crate) use events::{crawl_entry, direction};

use crate::{
    Assets, Stage,
    mission::Mission,
    player::{Player, Resources, Warp},
};
use std::collections::VecDeque;
use tenchu_assets::{
    ReadAt, Result,
    kurenai::{
        BackgroundBlock, Start,
        scenery::{Layout, Residency},
        streaming::Plan,
    },
};

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Streaming {
    #[serde(skip)]
    pub plan: Plan,
    #[serde(skip)]
    pub layout: Layout,
    pub resident: Residency,
    pub animations: crate::scenery::Animations,
    pub event: i8,
    pub entered: i8,
    pub door_locks: u32,
    pub gimmicks: u32,
    pub(crate) partner_wall: bool,
    pub landscape: u8,
    pub markers_left: u8,
    pub load_pause: bool,
    history: i8,
    queue: VecDeque<(u8, usize)>,
    current: Option<Request>,
    pending: Option<Request>,
    step: Step,
    block: usize,
}

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
enum Load {
    Dynamic(usize),
    Route(usize),
    Gate,
}

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
struct Request {
    load: Load,
    flags: u16,
    point: Option<Start>,
}

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
enum Step {
    Check,
    Fade,
    Read,
    Model(usize),
    Next,
    Warp,
    Resume,
}

impl Streaming {
    pub(crate) fn compatible(&self, old: &Self) -> bool {
        let valid = |req: Request| match req.load {
            Load::Dynamic(i) => i < old.plan.dynamic.len(),
            Load::Route(i) => i < old.plan.routes.len(),
            Load::Gate => !old.plan.stage03_gate.is_empty(),
        };
        if !old.layout.accepts(&self.resident)
            || self.queue.len() > 14
            || self.queue.iter().any(|&(_, i)| i >= old.plan.dynamic.len())
            || !self.pending.is_none_or(valid)
            || !self.current.is_none_or(valid)
        {
            return false;
        }
        let Some(req) = self.current else {
            return matches!(self.step, Step::Check);
        };
        if matches!(self.step, Step::Read | Step::Model(_) | Step::Next) {
            let Some(block) = old.blocks(req.load).get(self.block) else {
                return false;
            };
            if let Step::Model(i) = self.step {
                return i < old.layout.entries(block.file).len();
            }
        }
        true
    }

    pub fn new(assets: &Assets<impl ReadAt>, stage: &Stage) -> Result<Self> {
        let layout = assets.scenery_layout(stage)?;
        Ok(Self {
            plan: assets.streaming(stage)?,
            resident: layout.initial(),
            animations: Default::default(),
            layout,
            event: -1,
            entered: -1,
            history: -1,
            door_locks: 0,
            gimmicks: 0x80000000,
            partner_wall: false,
            landscape: 0,
            markers_left: 0,
            load_pause: false,
            queue: VecDeque::new(),
            current: None,
            pending: None,
            step: Step::Check,
            block: 0,
        })
    }

    fn loaded(&self, block: &BackgroundBlock) -> bool {
        self.resident.block(block.bank) == Some(u16::from(block.block as u8))
    }

    pub(crate) fn tutorial_area(
        &mut self,
        area: usize,
        data: &Resources,
        p: &mut Player,
        m: &mut Mission,
    ) -> Result<()> {
        let route = self
            .plan
            .routes
            .get(area)
            .ok_or("Missing Kurenai lesson area")?;
        let first = route.blocks.first().ok_or("Empty Kurenai lesson area")?;
        if self.loaded(first) {
            p.warp(data, m, route.warp, Warp::Neutral)?;
        } else {
            self.request(m, p, Load::Route(area), 0x40);
        }
        Ok(())
    }

    fn request(&mut self, m: &mut Mission, p: &Player, load: Load, flags: u16) -> bool {
        let g = &mut m.game;
        if g.cutscene_status & 0x204 != 0 || !g.can_shift(&p.actor) {
            return false;
        }
        let point = match load {
            Load::Route(index) if flags & 0x41 != 0 => Some(self.plan.routes[index].warp),
            _ => None,
        };
        let req = Some(Request { load, flags, point });
        match g.stage_read_status {
            1 => {
                self.current = req;
                g.stage_read_status = 4;
            }
            2 if self.pending.is_none() => self.pending = req,
            _ => return false,
        }
        g.timer_stopped = true;
        if flags & 4 != 0 {
            g.fade.start(15, 0x40000000, 0);
        } else if flags & 8 != 0 {
            g.fade.start(15, 0xc0000000, 0);
        }
        if flags & 0x100 != 0 {
            g.cutscene_status |= 0x100;
        }
        m.map_control(true);
        true
    }

    fn enqueue(&mut self, bank: u8, index: usize) {
        if let Some(at) = self.queue.iter().position(|q| q.0 == bank) {
            if self.queue[at].1 == index {
                return;
            }
            self.queue.remove(at);
        }
        if self.queue.len() < 14 {
            self.queue.push_back((bank, index));
        }
    }

    fn completion(&self, event: i8) -> Result<Option<[u8; 2]>> {
        if event < 100 || self.plan.completion.is_empty() {
            return Ok(None);
        }
        self.plan
            .completion
            .get((event - 100) as usize)
            .copied()
            .map(Some)
            .ok_or_else(|| format!("Invalid Kurenai completion event {event}"))
    }

    fn dynamic_index(&self, block: u8) -> Result<usize> {
        self.plan
            .dynamic
            .iter()
            .position(|b| b.block == u16::from(block))
            .ok_or_else(|| format!("Missing Kurenai completion block {block}"))
    }

    // A tool warp can skip the prefetch strip before a completion cell.
    // Populate its bank before the next MapManDispTask. Normal traversal
    // retains the original queue, including the paused event of zero.
    pub(crate) fn teleport(&mut self, stage: &Stage, position: [f32; 3]) -> Result<()> {
        if stage.episode >= 18 {
            return Ok(());
        }
        let event = stage
            .events
            .get(1)
            .map_or(0, |grid| grid.lookup(position) as i8);
        let completion = self.completion(event)?;
        // STG03 event 40 owns a delayed gate load. Entering the
        // trigger, or moving a rider during that load, must leave
        // the far bank to the revolving wall's task.
        if completion.is_none()
            && (self.loading_route() || event == 40 && !self.plan.stage03_gate.is_empty())
        {
            return Ok(());
        }
        // Away from the paired prefetch/completion strips there may
        // be no load event at all. Resolve the destination directory
        // just as we would for a distant co-op camera.
        let room = self.layout.visibility(stage, position, 0, 0, 0);
        let destination = rooms::room_slots(&self.layout, self.resident, stage.episode, room);
        if completion.is_none() && destination == self.resident {
            return Ok(());
        }
        if self.pending.is_some()
            || self.current.is_some_and(|r| {
                !matches!(r.load, Load::Dynamic(_)) || !matches!(self.step, Step::Next)
            })
        {
            return Err("Wait for the current stage load before teleporting here.".into());
        }
        let mut slots = destination;
        if let Some([model, block]) = completion
            && slots.block(model) != Some(u16::from(block))
        {
            let entry = self.plan.dynamic[self.dynamic_index(block)?];
            slots.load(
                &self.layout,
                entry.bank,
                entry.file,
                entry.block,
                entry.evictions,
            );
        }
        self.queue.clear();
        for model in self.layout.visible_models(&slots, u32::MAX) {
            if self.resident.file(model.model) != Some(model.file) {
                self.animations.install(model);
            }
        }
        self.resident = slots;
        Ok(())
    }

    fn dynamic(&mut self, m: &mut Mission) -> Result<()> {
        if let Some([model, block]) = self.completion(self.event)? {
            let g = &mut m.game;
            if self.resident.block(model) != Some(block.into()) {
                if !self.load_pause {
                    let index = self.dynamic_index(block)?;
                    self.load_pause = true;
                    g.paused = true;
                    g.fade.start(15, 0xc0000000, 0);
                    self.enqueue(model, index);
                    g.timer_stopped = true;
                }
            } else if self.load_pause {
                self.load_pause = false;
                g.paused = false;
                g.fade.start(15, 0xa0000000, 0);
                g.timer_stopped = false;
            }
        }
        let index = self.event.wrapping_sub(1);
        if index >= 0 && (self.plan.first..=self.plan.last).contains(&(index as u8)) {
            let block = self
                .plan
                .dynamic
                .get(index as usize)
                .ok_or_else(|| format!("Invalid Kurenai dynamic load {index}"))?;
            self.enqueue(block.bank, index as usize);
        }
        Ok(())
    }

    pub(crate) fn loading_route(&self) -> bool {
        self.pending.is_some()
            || self
                .current
                .is_some_and(|r| matches!(r.load, Load::Route(_) | Load::Gate))
    }

    pub(crate) fn shared_map_control(&self, m: &Mission) -> bool {
        m.in_cutscene
            || m.game.screen != crate::game::Screen::Playing
            || m.game.continuing
            || m.game.timer_stopped
            || self.loading_route()
    }

    // The source locks the pad during a wall turn and a full read. In
    // co-op, dropping a held button can release a hook or interrupt the
    // other hero's climb, swim or crawl on the far side of the stage.
    pub(crate) fn player_flags(&self, m: &Mission, player: &Player) -> u32 {
        let flags = m.game.flags;
        if flags & 9 != 9 {
            return flags;
        }
        let actor = &player.actor;
        let partner = actor.id == crate::coop::PARTNER;
        let traversing = matches!(
            actor.action,
            8..=10 | 12 | 0x13..=0x1b | 0x3a | 0x5b | 0x5c | 0x5f | 0x60 | 0x64 | 0x66
        ) || actor.action == 0x61 && player.item.code == 0x2710;
        let other_wall = self.gimmicks & 0x40000000 != 0
            && self.partner_wall != partner
            && traversing
            && !self.shared_map_control(m);
        let other_passage = partner
            && (traversing
                || actor.action == 0
                || matches!(actor.action, 1 | 2)
                    && player.input.buttons.held & crate::input::R2 != 0)
            && self.active_passage(m.episode) != 0
            && !m.in_cutscene
            && m.game.cutscene_status & 0x205 == 0
            && !m.game.continuing
            && m.game.screen == crate::game::Screen::Playing;
        if other_wall || other_passage {
            flags & !1
        } else {
            flags
        }
    }

    pub(crate) fn wall_flags(&self, partner: bool) -> u32 {
        if partner == self.partner_wall {
            self.gimmicks
        } else {
            self.gimmicks & !0x40000000
        }
    }

    pub fn tick(
        &mut self,
        stage: &Stage,
        data: &Resources,
        p: &mut Player,
        m: &mut Mission,
        reading_scene: bool,
    ) -> Result<()> {
        self.tick_players(stage, data, (p, None), m, reading_scene)?;
        Ok(())
    }

    /// True on the field that commits a shared route's player warp.
    pub(crate) fn tick_players(
        &mut self,
        stage: &Stage,
        data: &Resources,
        (p, partner): (&mut Player, Option<&crate::coop::Partner>),
        m: &mut Mission,
        reading_scene: bool,
    ) -> Result<bool> {
        let shared_scene = partner.is_some() && m.in_cutscene;
        let partner = partner.filter(|p| p.visible).map(|p| &p.player);
        self.event = if m.game.paused {
            0
        } else {
            let event = self.event(stage, m, p, partner, shared_scene);
            if let Some(other) = partner {
                self.partner_gate(stage, m, p, other);
            }
            event
        };
        let warped = self.stream(data, p, m, reading_scene, partner.is_some())?;
        self.entered = if self.history == self.event {
            -1
        } else {
            self.event
        };
        self.history = self.event;
        Ok(warped)
    }

    pub(crate) fn tick_gallery(
        &mut self,
        data: &Resources,
        p: &mut Player,
        m: &mut Mission,
        reading_scene: bool,
    ) -> Result<()> {
        // SelCutSceneBackDispTask requests the same two banks as STG03
        // route 2, without the player shift checks or map events.
        if m.game.stage_events & 0x80 != 0 && m.game.stage_read_status == 1 {
            self.current = Some(Request {
                load: Load::Route(2),
                flags: 0,
                point: None,
            });
            self.step = Step::Check;
            m.game.stage_read_status = 4;
            m.game.stage_events &= !0x80;
        }
        if self.current.is_some() {
            self.stream(data, p, m, reading_scene, false)?;
        }
        Ok(())
    }

    fn blocks(&self, load: Load) -> &[BackgroundBlock] {
        match load {
            Load::Route(index) => &self.plan.routes[index].blocks,
            Load::Gate => &self.plan.stage03_gate,
            Load::Dynamic(index) => std::slice::from_ref(&self.plan.dynamic[index]),
        }
    }

    fn stream(
        &mut self,
        data: &Resources,
        p: &mut Player,
        m: &mut Mission,
        reading_scene: bool,
        coop: bool,
    ) -> Result<bool> {
        let g = &mut m.game;
        loop {
            match self.step {
                Step::Check => {
                    if g.stage_read_status == 1 {
                        if g.cutscene_status & 0x1d != 0 {
                            break;
                        }
                        let Some((_, index)) = self.queue.pop_front() else {
                            break;
                        };
                        self.current = Some(Request {
                            load: Load::Dynamic(index),
                            flags: 0,
                            point: None,
                        });
                        g.stage_read_status = 2;
                    }
                    self.block = 0;
                    self.step = Step::Fade;
                }
                Step::Fade => {
                    if g.stage_read_status == 4 {
                        if !g.fade.finished() {
                            break;
                        }
                        g.sound(crate::audio::Event::Ambient(false));
                    }
                    self.step = Step::Read;
                }
                Step::Read => {
                    if reading_scene {
                        break;
                    }
                    let Some(req) = self.current else {
                        return Err(format!(
                            "No Kurenai stage request for status {}",
                            g.stage_read_status
                        ));
                    };
                    let block = self.blocks(req.load)[self.block];
                    if self.resident.block(block.bank) == Some(block.block) {
                        self.step = Step::Next;
                        break;
                    }
                    self.resident.evict(block.evictions | (1 << block.bank));
                    self.step = Step::Model(0);
                }
                Step::Model(index) => {
                    let file = self.blocks(self.current.unwrap().load)[self.block].file;
                    let models = self.layout.entries(file);
                    let model = models.get(index).ok_or_else(|| {
                        format!("Missing Kurenai background model {file}/{index}")
                    })?;
                    self.resident.install(model);
                    self.animations.install(model);
                    if index + 1 < models.len() {
                        self.step = Step::Model(index + 1);
                        break;
                    }
                    self.step = Step::Next;
                }
                Step::Next => {
                    if g.stage_read_status == 2 {
                        self.current = None;
                        self.step = Step::Check;
                        g.stage_read_status = 1;
                        break;
                    }
                    self.block += 1;
                    if self.block < self.blocks(self.current.unwrap().load).len() {
                        self.step = Step::Read;
                        break;
                    }
                    g.stage_read_status = 0x4000;
                    self.step = Step::Warp;
                }
                Step::Warp | Step::Resume => {
                    return self.resume(data, p, m, coop);
                }
            }
        }
        // P2 can start a gate while P1 is still in a prefetch or
        // completion strip. The old cell would either reload its bank
        // after the fade or pause for the block we just evicted.
        let gate = coop
            && self.pending.or(self.current).is_some_and(|r| {
                r.point.is_some()
                    && matches!(
                        (m.episode, r.load),
                        (0..=2 | 5 | 6, Load::Route(0 | 1)) | (7 | 8, Load::Route(0..=3))
                    )
            });
        if !gate {
            self.dynamic(m)?;
        }
        Ok(false)
    }

    fn resume(
        &mut self,
        data: &Resources,
        p: &mut Player,
        m: &mut Mission,
        coop: bool,
    ) -> Result<bool> {
        let mut warped = false;
        if matches!(self.step, Step::Warp) {
            let req = self.current.unwrap();
            if let Some(point) = req.point {
                // Our file reads can finish before player_hofuku_main consumes
                // the 100-unit entry shift. At STG03 that would move the
                // player sideways through the floor of the turning duct.
                let rider = p.actor.action_flags & self.active_passage(m.episode) != 0;
                if rider && p.actor.action == 10 && p.actor.step < 12 {
                    return Ok(false);
                }
                let passage = coop && rider;
                let kind = if passage {
                    Warp::Passage
                } else if req.flags & 1 != 0 {
                    Warp::Direct
                } else {
                    Warp::Neutral
                };
                p.warp(data, m, point, kind)?;
                warped = !passage;
            }
            if req.flags & 0x10 != 0 {
                m.game.fade.start(15, 0x20000000, 0);
            } else if req.flags & 0x20 != 0 {
                m.game.fade.start(15, 0xa0000000, 0);
            }
            if m.game.cutscene_status & 1 == 0 {
                m.game.sound(crate::audio::Event::Ambient(true));
            }
            self.step = Step::Resume;
        }
        if m.game.fade.finished() {
            if m.game.cutscene_status & 1 == 0 {
                m.map_control(false);
                m.game.timer_stopped = false;
            }
            m.game.stage_read_status = 1;
            self.current = None;
            self.step = Step::Check;
        }
        Ok(warped)
    }
}
