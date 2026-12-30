use super::{Load, Streaming};
use crate::{Stage, mission::Mission, player::Player};
use std::f32::consts::{FRAC_PI_4, PI};
use tenchu_assets::kurenai::Start;

pub(crate) fn direction(player: &Player) -> u32 {
    // GetFrontModelDirection uses object.rotation, written by motionExecuteGame.
    // The character's stage rotation can still contain the pre-motion heading.
    let yaw = player.model.rotation.y;
    if yaw > -FRAC_PI_4 && yaw < FRAC_PI_4 {
        8
    } else if (FRAC_PI_4..3. * PI / 4.).contains(&yaw) {
        2
    } else if yaw <= -FRAC_PI_4 && yaw > -3. * PI / 4. {
        1
    } else {
        4
    }
}

// The same chapter locks apply whichever hero reaches the gate.
fn gate_locked(episode: u8, event: i8, judgment: i16) -> bool {
    matches!(
        (episode, event, judgment),
        (2, 90 | 91, 2) | (7 | 8, 82, 1 | 2)
    )
}

// Player_HofukuLoadOK remaps consecutive entry regions starting at 31.
// The other full load events in these stages are shared gates or scenes.
fn crawl_events(episode: i16) -> &'static [i8] {
    match episode {
        0..=2 => &[93, 92],
        7 | 8 => &[86, 87],
        15 => &[81, 83, 84, 85, 86, 87],
        _ => &[],
    }
}

fn crawl_event(episode: i16, entry: i8) -> Option<i8> {
    crawl_events(episode)
        .get(entry.wrapping_sub(31) as usize)
        .copied()
}

// GetEventStage03 shares the crawl loading table with two one-way
// swimming transitions. Only the character using the passage moves.
fn passage_flag(episode: i16, event: i8) -> u64 {
    if matches!((episode, event), (7 | 8, 88 | 89)) {
        0x20000000
    } else if crawl_events(episode).contains(&event) {
        0x40000
    } else {
        0
    }
}

// Event 92 spans both sides of the STG00 seam.
fn seam(episode: i16, event: i8, x: f32) -> i8 {
    if episode <= 2 && event == 92 && x > 4750. {
        93
    } else {
        event
    }
}

pub(crate) fn crawl_entry(stage: &Stage, p: &Player) -> Option<i8> {
    let anchor = p.actor.ledge.anchor;
    let entry = stage.events.get(1)?.lookup(anchor.into()) as i8;
    crawl_event(i16::from(stage.episode), entry)
}

impl Streaming {
    pub(super) fn active_passage(&self, episode: i16) -> u64 {
        let Some(request) = self.pending.or(self.current) else {
            return 0;
        };
        match request.load {
            Load::Route(index) if request.point.is_some() => {
                let base = if episode <= 2 { 90 } else { 80 };
                passage_flag(episode, base + index as i8)
            }
            _ => 0,
        }
    }

    // The other camera already has its own room slots. Use the entry
    // anchor because step 11 has moved the actor past the trigger cell.
    pub(crate) fn partner_passage(&self, stage: &Stage, m: &Mission, p: &Player) -> Option<Start> {
        let c = &p.actor;
        let crawling = c.action == 10 && matches!(c.step, 12 | 13);
        if (!crawling && c.action_flags & 0x20000000 == 0)
            || m.game.cutscene_status & 0x205 != 0
            || (self.loading_route() && self.active_passage(m.episode) == 0)
            || !m.game.can_shift(c)
        {
            return None;
        }
        let (event, height) = if crawling
            && c.step == 12
            && let Some(event) = crawl_entry(stage, p)
        {
            (event, c.ledge.anchor.y)
        } else {
            // Backing up while still prone crosses the seam directly.
            let raw = stage.events.get(1)?.lookup(c.position.into()) as i8;
            (seam(m.episode, raw, c.position.x), c.position.y)
        };
        if c.action_flags & passage_flag(m.episode, event) == 0 {
            return None;
        }
        let base = if m.episode <= 2 { 90 } else { 80 };
        let route = self.plan.routes.get((event - base) as usize)?;
        (height >= route.minimum_height && route.directions & direction(p) != 0)
            .then_some(route.warp)
    }

    // These reciprocal ground gates end at collision walls. Either
    // hero can request the party read there. Story cells, one-way
    // entries and arena changes belong to the lead.
    fn reciprocal_gate(&self, stage: &Stage, pos: [f32; 3], judgment: i16) -> Option<usize> {
        let event = stage.events.get(1)?.lookup(pos);
        if gate_locked(stage.episode, event as i8, judgment) {
            return None;
        }
        let origin = match (stage.episode, event) {
            // GetEventStage00 and GetEventStage02 skip the bank check.
            // STG02 even reads the same four files in both directions.
            (0..=2, 90 | 91) => return Some(usize::from(event - 90)),
            (5 | 6, 80 | 81) => return Some(usize::from(event - 80)),
            // STG01's exit into G starts a scene only in episode 3.
            (4, 90) => 91,
            (4, 91) => 90,
            (7 | 8, 80) => 81,
            (7 | 8, 81) => 80,
            (7 | 8, 82) => 83,
            (7 | 8, 83) => 82,
            (15, 80) => 82,
            (15, 82) => 80,
            (16 | 17, 89 | 90) => event + 2,
            (16 | 17, 91 | 92) => event - 2,
            _ => return None,
        };
        // After an independent swim or crawl, P2 can stand on the
        // other side of the gate with P1's original bank still loaded.
        // The upper STG07 rooms require the lead's one-way read.
        let slots = if matches!(stage.episode, 7 | 8 | 15) {
            let room = self.layout.visibility(stage, pos, 0, 0, 0);
            super::rooms::room_slots(&self.layout, self.resident, stage.episode, room)
        } else {
            self.resident
        };
        let base = if stage.episode == 4 { 90 } else { 80 };
        let loaded = |cell: u8| {
            let b = self.plan.routes[usize::from(cell - base)].blocks[0];
            slots.block(b.bank) == Some(b.block)
        };
        (loaded(origin) && !loaded(event)).then_some(usize::from(event - base))
    }

    pub(super) fn partner_gate(
        &mut self,
        stage: &Stage,
        m: &mut Mission,
        lead: &Player,
        other: &Player,
    ) {
        if !matches!(stage.episode, 0..=2 | 4..=8 | 15..=17)
            || self.shared_map_control(m)
            || m.game.flags & 9 != 0
            || m.game.cutscene_status & 0x205 != 0
            || m.game.stage_events & 0xff != 0
            || m.game.event_active
        {
            return;
        }
        let pos = other.actor.position;
        let Some(index) = self.reciprocal_gate(stage, pos.into(), m.game.judgment) else {
            return;
        };
        let route = &self.plan.routes[index];
        if (lead.actor.action_flags | other.actor.action_flags) & 0x20040000 == 0
            && m.game.can_shift(&lead.actor)
            && pos.y >= route.minimum_height
            && route.directions & direction(other) != 0
            && self.request(m, other, Load::Route(index), 0x15)
        {
            // A queued prefetch belongs to the lead's old room.
            self.queue.clear();
        }
    }

    pub(super) fn event(
        &mut self,
        stage: &Stage,
        m: &mut Mission,
        p: &Player,
        partner: Option<&Player>,
        shared_scene: bool,
    ) -> i8 {
        let ep = stage.episode;
        let c = &p.actor;
        let pos = c.position;
        let mut event = stage
            .events
            .get(1)
            .map_or(0, |a| a.lookup(pos.into()) as i8);
        let step = m.game.judgment;
        if matches!(ep, 7 | 8) {
            if matches!(step, 5 | 6) {
                self.door_locks &= !1;
            } else {
                self.door_locks |= 1;
            }
        }
        if ep >= 18 {
            return if ep == 32 { event } else { 0 };
        }
        if self.pending.is_some() {
            if m.game.stage_read_status == 1 {
                self.current = self.pending.take();
                m.game.stage_read_status = 4;
                self.queue.clear();
            }
            return 0;
        }
        // Only routes carrying a warp point relocate both heroes. The
        // revolving wall below still checks its own rider.
        let partner_ready = partner.is_none_or(|p| m.game.can_shift(&p.actor));
        if ep == 2 && m.game.stage_events & 3 != 0 {
            if m.game.stage_events & 2 == 0
                && partner_ready
                && self.request(m, p, Load::Route(4), 5)
            {
                m.game.stage_events |= 2;
            }
            return 0;
        }
        if matches!(ep, 7 | 8) && self.gimmicks & 0x40000000 != 0 {
            if self.gimmicks & 0x100 == 0 {
                if self.gimmicks & 0xff == 0 && !self.loaded(&self.plan.stage03_gate[0]) {
                    self.gimmicks |= 0x100;
                    let rider = if self.partner_wall {
                        partner.unwrap_or(p)
                    } else {
                        p
                    };
                    self.request(m, rider, Load::Gate, 0x28);
                }
            } else if m.game.stage_read_status == 1 {
                self.gimmicks &= !0x100;
            }
        }
        let crawling = c.action_flags & 0x40000 != 0;
        event = seam(m.episode, event, pos.x);
        if crawling && c.action_flags2 & 0x80000000 != 0 {
            event = crawl_event(m.episode, event).unwrap_or(event);
        } else if partner.is_some() && c.action == 10 && c.step == 12 && !self.loading_route() {
            // A stealth action can cover the entire entry animation.
            event = crawl_entry(stage, p).unwrap_or(event);
        }
        let (base, flags) = match (ep, event) {
            _ if gate_locked(ep, event, step) => return event,
            (0..=2, 90..=93) => (90, 0x15),
            (3, 90) => return event,
            (3, 91) | (4, 92) => (90, 0x105),
            (3, 92) if step == 2 => (90, 0x105),
            (4, 90 | 91) => (90, 0x15),
            (5 | 6, 80 | 81) => (80, 0x15),
            (7 | 8, 86) if !crawling => return event,
            (7 | 8, 88 | 89) if c.action_flags & 0x20000000 == 0 => return event,
            (7 | 8, 80..=89) => (80, 0x15),
            (7 | 8, _) => {
                if m.game.stage_events & 0x80 != 0 && self.request(m, p, Load::Route(2), 0) {
                    m.game.stage_events &= !0x80;
                }
                return event;
            }
            (11, 80) => (80, 0x105),
            // Only co-op can finish the sixth marker while the lead is
            // already at the gate. Its scene still needs the old rooms.
            (14, 90) if self.markers_left != 0 || shared_scene && step == 1 => return event,
            (13 | 14, 90) => (90, 0x105),
            (15, 80..=87) => (80, 0x15),
            (16, 93) if step == 1 => return event,
            // P1 can enter a reciprocal gate during the spy's fade or
            // wait at 93 while P2 finds the spy. Both reads would block
            // the scene's own return, even after judgment changes to 2.
            (16, 89..=93) if shared_scene && matches!(step, 1 | 2) => return event,
            (16 | 17, 93) => {
                if ep == 17 {
                    event = 94;
                }
                (80, 0x105)
            }
            (16 | 17, 88..=92) => (80, 0x15),
            (15..=17, 80..=93) => return event,
            (15..=17, _) => {
                if m.game.stage_events & 8 != 0 && self.request(m, p, Load::Route(8), 0) {
                    m.game.stage_events &= !8;
                }
                return event;
            }
            _ => return event,
        };
        let index = (event - base) as usize;
        let route = &self.plan.routes[index];
        let passage = partner.is_some() && c.action_flags & passage_flag(m.episode, event) != 0;
        if (partner_ready || passage)
            && (ep == 11 || pos.y >= route.minimum_height)
            && ((passage && crawling)
                || matches!(ep, 0..=2 | 5 | 6)
                || !self.loaded(&route.blocks[0]))
            && route.directions & direction(p) != 0
        {
            if ep >= 16 && flags == 0x105 {
                self.landscape = 1;
            }
            self.request(m, p, Load::Route(index), flags);
        }
        event
    }
}
