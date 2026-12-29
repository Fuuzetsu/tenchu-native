use super::{Enemy, State};
use crate::{
    Stage,
    character::Character,
    combat::weapon::Weapons,
    ground::Ground,
    math::wrap,
    mission::{GameMode, Mission},
    motion::Model,
    player::{Actor, Resources},
};
use glam::Vec3;
use tenchu_assets::{
    Result,
    kurenai::{Start, patrol::Placement, sequence::Event},
};

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct Pending {
    pub actor: Character,
    pub(super) state: State,
}

impl Pending {
    pub fn prepare(
        slot: usize,
        placement: usize,
        delay: i16,
        row: &Placement,
        data: &Resources,
        m: &mut Mission,
    ) -> Result<Option<Self>> {
        if row.guard_mode == 0 {
            return Ok(None);
        }
        let def = data
            .characters
            .get(&row.selector)
            .ok_or_else(|| format!("Missing Kurenai enemy selector {}", row.selector))?;
        if def.id == 7 {
            m.enemy_control &= !0x10;
        }
        if !row.enabled(m.difficulty as u8) {
            return Ok(None);
        }

        let [x, y, z, _] = row.position;
        let mut c = Character::at(
            Start {
                position: [x, y, z],
                yaw: wrap(0.017453292 * f32::from(row.yaw_degrees)),
            },
            def,
        );
        c.id = 0x100 + slot;
        c.control_type = 1;
        c.behavior_state = 1;
        c.selector = Some(row.selector);
        c.guard.mode = u16::from(row.guard_mode);
        c.status_delay = delay;
        if !row.routes.is_empty() && row.noise_group == 0 {
            c.flags |= 0x40000;
        }
        for item in row.items {
            if (10000..10080).contains(&item) {
                c.inventory.add(item as i16, 1);
            }
        }
        if def.secret.item != 0 {
            c.inventory.add(0x276b, def.secret.count);
        }
        match def.id {
            13 => {
                c.inventory.add(0x274d, 4);
            }
            14 => {
                c.inventory.add(0x2742, 4);
            }
            _ => (),
        }
        let state = State {
            placement,
            group: row.group,
            noise_group: row.noise_group,
            placement_flags: row.flags(),
            patrol_range_squared: row.patrol_radius * row.patrol_radius,
            anchor: Vec3::new(
                10.0 * f32::from(row.anchor[0]),
                y,
                10.0 * f32::from(row.anchor[1]),
            ),
            special_attack_ready: match def.id {
                25 => 1,
                26 | 27 => 3,
                _ => 0,
            },
            reserved_1780: 4,
            ..Default::default()
        };
        Ok(Some(Self { actor: c, state }))
    }

    pub fn activate(
        self,
        data: &Resources,
        stage: &Stage,
        m: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<Enemy> {
        let Self {
            actor: mut c,
            mut state,
        } = self;
        let def = data.character(&c);
        let mut model = Model::new(&data.rigs[&def.model]);
        if model.parts & 0x100 != 0 {
            model.shapes[0].animate(0, true);
        }
        if model.parts & 0x200 != 0 {
            model.shapes[1].animate(2, true);
        }
        model.nearest_lights = [0, 3];
        model.set_direction(c.rotation);
        model.set_position(c.position);
        c.target = m.combat.players[0].map(|p| p.id);
        c.target_distance = 10000000.0;
        state.player_distance = 10000000.0;
        state.escape_state = if (15..=17).contains(&def.id) { 0 } else { -1 };
        c.action_flags2 = 0x1001;
        c.flags |= 0x400;

        let (motion, action) = if c.guard.mode == 0x35 {
            c.life = 0.0;
            c.previous_life = 0.0;
            (
                if m.random.draw(timer()) & 1 != 0 {
                    0x3d
                } else {
                    0x3f
                },
                0x21,
            )
        } else if m.mode == GameMode::Survival {
            if !(9000..10000).contains(&c.category) {
                c.life *= 0.5;
                c.previous_life = c.life;
                c.maximum_life = c.life;
            }
            if Ground::new(stage).height(c.position).y <= 60.0 + c.position.y {
                (8, 5)
            } else {
                (0x45, 0x19)
            }
        } else {
            (8, 5)
        };
        let selected = data.motion(&c, motion)?;
        model.select(data.resolve(selected)?, c.position, c.rotation, 0);
        c.motion = motion;
        c.change_action(action);

        let mut weapons = Weapons::new(def.weapon)?;
        let visible =
            c.guard.mode != 0x2d && matches!(c.category, 9000 | 9100 | 9200 | 1300 | 1400 | 1500);
        weapons.event(Event::Weapon(visible), &c, &mut model);
        if matches!(def.id, 6 | 8 | 10) {
            weapons.event(Event::Weapon(false), &c, &mut model);
            weapons.restore |= 1;
        }
        weapons.attach(&c);
        if (1000..9000).contains(&c.category) {
            m.score.enemies = m.score.enemies.wrapping_add(1);
        } else if c.category == 100 {
            m.score.civilians = m.score.civilians.wrapping_add(1);
        }
        model.palette = if matches!(def.model, 40 | 42) {
            (state.placement % 3) as i8
        } else {
            def.palette
        };
        c.enter_hit_list(&mut m.combat, false);
        c.guard.remaining = def.guard_duration << 3;
        if c.guard.mode == 0x2d {
            m.enemy_control |= 0x40;
            state.ignore_rice = true;
        }
        let unit = Actor::from_parts(c, model, weapons, selected);
        unit.store_pose(data, m);
        Ok(Enemy { unit, state })
    }
}
