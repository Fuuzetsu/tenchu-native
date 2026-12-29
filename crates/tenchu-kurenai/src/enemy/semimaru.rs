//! Ayame's priority 100 companion task lives outside the enemy slot array.
use super::{Enemy, Roster, State};
use crate::{
    Stage,
    character::Character,
    combat::{Combat, weapon::Weapons},
    mission::{HitEvent, Mission},
    motion::Model,
    player::{Actor, Resources},
};
use glam::Vec3;
use tenchu_assets::{
    Result,
    kurenai::{Start, player::Hero, sequence::Event},
};

const SEMIMARU: usize = 0x180;

impl Character {
    pub(crate) fn companion(&self) -> bool {
        self.id == SEMIMARU
    }
}

impl Roster {
    pub(crate) fn by_id_mut(&mut self, id: usize) -> Option<&mut Enemy> {
        if id == SEMIMARU {
            self.semimaru.as_deref_mut()
        } else {
            self.get_mut(id.checked_sub(0x100)?)
        }
    }

    pub(crate) fn init_semimaru(
        &mut self,
        data: &Resources,
        m: &mut Mission,
        ready: &mut impl FnMut(u16) -> bool,
    ) -> Result<()> {
        if data.definition.hero != Hero::Ayame || self.semimaru.is_some() || self.kill_requested {
            return Ok(());
        }
        let def = data
            .characters
            .get(&49)
            .ok_or("Missing Kurenai companion definition")?;
        if !self.semimaru_ready {
            self.semimaru_ready = ready(def.model);
            return Ok(());
        }
        let mut c = Character::at(
            Start {
                position: [0.; 3],
                yaw: 0.,
            },
            def,
        );
        c.id = SEMIMARU;
        c.selector = Some(49);
        c.control_type = 1;
        c.guard.mode = 44;
        c.flags = 0x8000;
        c.change_action(1);
        c.motion = 0;
        c.chase_exempt = true;
        c.action_flags2 = 0x1001;
        c.behavior_state = 15;
        let mut model = Model::new(&data.rigs[&def.model]);
        let selected = data.motion(&c, 0)?;
        model.select(data.resolve(selected)?, c.position, c.rotation, 0);
        let mut weapons = Weapons::new(def.weapon)?;
        weapons.event(Event::Weapon(false), &c, &mut model);
        weapons.attach(&c);
        let unit = Actor::from_parts(c, model, weapons, selected);
        self.semimaru = Some(Box::new(Enemy {
            unit,
            state: State {
                placement_flags: 4,
                ..Default::default()
            },
        }));
        m.enemies.semimaru = Some(SEMIMARU);
        Ok(())
    }

    pub(crate) fn call_semimaru(
        &mut self,
        data: &Resources,
        combat: &mut Combat,
        position: Vec3,
        angles: Vec3,
    ) -> Result<()> {
        let placement = self.slot_count();
        let e = self
            .semimaru
            .as_mut()
            .ok_or("Kurenai companion task not initialized")?;
        e.state.placement = placement;
        let a = &mut e.unit;
        a.clear_state();
        let c = &mut a.actor;
        c.think(0);
        c.behavior_state = 15;
        c.flags = (c.flags | 0x8000) & !0x10000000;
        c.action_flags2 &= !0x40000000000;
        a.change_motion(data, 0x45, 0)?;
        let c = &mut a.actor;
        c.change_action(0x19);
        a.model.set_direction(angles);
        a.model.set_position(position);
        c.rotation = angles;
        c.position = position;
        c.stage_position = position;
        c.previous_stage_position = position;
        c.enter_hit_list(combat, false);
        c.chase_exempt = true;
        c.ground_type = 0;
        Ok(())
    }

    pub fn tick_semimaru(
        &mut self,
        data: &Resources,
        stage: &Stage,
        player: &mut Actor,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        if m.enemy_control & 4 == 0 {
            return Ok(());
        }
        let Some(mut e) = self.semimaru.take() else {
            return Ok(());
        };
        let result = e.tick(self, data, stage, player, m, timer);
        self.semimaru = Some(e);
        result
    }
}

impl Enemy {
    pub(crate) fn dismiss(&mut self, m: &mut Mission, visible: bool) {
        let c = &mut self.unit.actor;
        if visible {
            m.hit_events.push(HitEvent::Effect {
                actor: c.id,
                kind: 0x6e,
                position: c.position,
                angles: Vec3::NEG_Y,
            });
            m.hit_events.push(HitEvent::Sound(c.id, 0x3e));
        }
        m.enemy_control &= !4;
        c.leave_hit_list(&mut m.combat, false);
        c.action_flags2 |= 0x40000000000;
        c.action = -1;
        c.motion = -1;
    }
}
