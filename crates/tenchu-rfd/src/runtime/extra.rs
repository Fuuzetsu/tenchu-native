use super::*;

impl<S: ReadAt> Session<'_, S> {
    pub(super) fn restore_extra_players(&mut self) -> Result<()> {
        let task = self.ram.read::<u32>(data::MISSION)?;
        if self.ram.read::<u16>(data::GAME_MODE)? != 3
            || task == 0
            || self.ram.read::<u32>(task + 40)? != 5
        {
            return Ok(());
        }
        let Some(route) = self.host.extra_route.as_mut().filter(|r| r.restore_pending) else {
            return Ok(());
        };
        route.restore_pending = false;
        let carry = route.carry.clone();
        for player in &carry.players {
            let actor = self.ram.read::<u32>(data::PLAYER_ACTORS + player.id * 4)?;
            if actor == 0 {
                continue;
            }
            if let Some(item) = player.restore_items(&mut self.ram, actor)? {
                self.put(actor + 1360, item as u16)?;
                self.change_equipment_action(actor)?;
                crate::actors::set_action(&mut self.ram, actor, 0)?;
                self.play_actor_animation(actor, 0, 0)?;
            }
            player.restore_vitals(&mut self.ram, actor, data::MISSION_STATS)?;
            let health = self.ram.read::<f32>(actor + 72)?;
            self.put(data::HEALTH_BEFORE_CHANGE + player.id * 4, health)?;
            self.put(data::HEALTH_AFTER_CHANGE + player.id * 4, health)?;
        }
        Ok(())
    }

    pub(super) fn update_extra_objective(&mut self) -> Result<()> {
        use crate::extra::mission::{Player, Vitals};
        let Some(progress) = self.host.extra.as_mut().and_then(|a| a.mission.as_mut()) else {
            return Ok(());
        };
        let task = self.ram.read::<u32>(data::MISSION)?;
        if self.ram.read::<u16>(data::GAME_MODE)? != 3
            || task == 0
            || self.ram.read::<u32>(task + 40)? != 5
        {
            return Ok(());
        }
        for (index, vitals) in progress.actors.iter_mut().enumerate() {
            let actor = self
                .ram
                .read::<u32>(data::STAGE_ACTORS + index as u32 * 4)?;
            if actor != 0 && self.ram.read::<u32>(actor + 816)? != 0 {
                let maximum = self.ram.read::<f32>(actor + 80)?;
                if maximum > 0. {
                    *vitals = Some(Vitals {
                        health: self.ram.read(actor + 72)?,
                        maximum,
                    });
                }
            }
        }
        let count = self
            .host
            .tools
            .arena
            .as_ref()
            .map_or(2, |a| a.config.fighters.len());
        let mut players = Vec::new();
        for slot in 0..count {
            let id = crate::arena::id(slot) as u32;
            let actor = self.ram.read::<u32>(data::PLAYER_ACTORS + id * 4)?;
            if actor != 0 {
                players.push(Player {
                    position: self.ram.read(actor + 272)?,
                    vitals: Vitals {
                        health: self.ram.read(actor + 72)?,
                        maximum: self.ram.read(actor + 80)?,
                    },
                    busy: self.ram.read::<u32>(actor + 800)? & 0x8c4896d4 != 0,
                });
            }
        }
        let frame = self.ram.read::<u32>(data::FRAME_TIMERS + 8)?;
        let detected = self.ram.read::<u16>(data::MISSION_STATS + 14)? != 0;
        if let Some(outcome) = progress.update(frame, &players, detected) {
            if let Some(route) = &mut self.host.extra_route {
                route.carry = crate::extra::tenchu2::carry::Carry::read(
                    &self.ram,
                    data::PLAYER_ACTORS,
                    data::MISSION_STATS,
                )?;
                route.finish_area(outcome)?;
            }
            let actor = self.ram.read::<u32>(data::PLAYER_ACTORS)?;
            let requests = self.ram.read::<u16>(actor + 760)?;
            self.put(
                actor + 760,
                requests | if outcome.success() { 2u16 } else { 1 },
            )?;
        }
        Ok(())
    }

    pub(super) fn extra_mission_command(&mut self, command: u32, task: u32) -> Result<Option<u32>> {
        let map = self
            .host
            .extra
            .as_ref()
            .ok_or("Missing extra-stage map")?
            .map
            .clone();
        match command {
            11 => {
                if self
                    .host
                    .extra_route
                    .as_ref()
                    .is_some_and(|route| route.hero() == 2)
                    && self.host.tools.arena.is_none()
                {
                    self.put(data::MISSION_STATS + 16, 86u16)?;
                }
                self.start_scene_load(1, task + 80)?;
                self.reset_lights()?;
                self.start_body_contacts()?;
                self.reset_noticeable_items()?;
                self.reset_fallen_actors()?;
                self.host.collision.load(map.collision().len() as u32);
            }
            12 => {
                self.open_loading_screen(task + 84, u32::from(crate::extra::STAGE))?;
            }
            13 => {
                self.reset_stage()?;
                self.put(task + 80, 0u8)?;
                self.start_scene_load(23, task + 80)?;
            }
            14 => {
                if self.ram.read::<u32>(data::STAGE_LOAD_STEP)? == 0 {
                    self.clear_view_boxes()?;
                    self.init_area_loading()?;
                    self.host.terrain.extra_stage(map.void_height());
                    self.put(data::HEIGHT_MAP_SPACING, 20f32)?;
                    self.put(data::MAP_READY, 1u16)?;
                    let device = self.ram.read(data::GRAPHICS_DEVICE)?;
                    let visible: Vec<_> = map.surfaces.iter().filter(|s| s.visible).collect();
                    for (index, faces) in visible.chunks(crate::extra::FACES_PER_MESH).enumerate() {
                        let index = index as u32;
                        let mesh = data::AREA_MESHES + index * 153632;
                        self.init_stage_mesh(mesh)?;
                        crate::model::stage::extra::install(
                            self.host,
                            &mut self.ram,
                            mesh,
                            device,
                            &map,
                            faces,
                        )?;
                        self.put(data::AREA_DRAW_MESHES + index * 4, mesh)?;
                        self.init_stage_draw(data::AREA_DRAW_NODES + index * 107800, mesh, 0)?;
                    }
                    self.put(data::DRAW_STAGE_MODEL, call::ANIMATE_STAGE_MODEL)?;
                    self.put(data::STAGE_LOAD_STEP, 1u32)?;
                    self.put(data::CAMERA_STEP, 0u8)?;
                }
                return self.with_frame(16, |this, actors| {
                    this.put(
                        actors,
                        [
                            u32::from(this.ram.read::<u16>(data::MISSION_STATS + 16)?),
                            u32::from(this.ram.read::<u16>(data::MISSION_STATS + 44)?),
                            this.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000,
                        ],
                    )?;
                    let ready = crate::camera::load(
                        this.host,
                        &mut this.ram,
                        data::CAMERA_STEP,
                        data::MAP_READY,
                        u32::from(crate::extra::STAGE),
                        actors,
                    )?;
                    Ok(Some(ready))
                });
            }
            15 => {
                let result = self.request(
                    op::LoadCollision,
                    [
                        self.ram.read(data::COLLISION_DATA)?,
                        u32::from(self.ram.read::<u8>(data::COLLISION_READY)?),
                        data::COLLISION_GROUPS,
                        data::COLLISION_GROUP_COUNT,
                    ],
                )?;
                if result == 1 {
                    let bytes = map.collision();
                    let base = self.host.pool.buffer(&mut self.ram, bytes.len() as u32)?;
                    self.ram.write(base, &bytes)?;
                    self.put(data::COLLISION_DATA, base)?;
                    self.put(data::COLLISION_READY, 1u8)?;
                }
                return Ok(Some(u32::from(result == 2)));
            }
            16 | 29 | 30 => {}
            19 => {
                self.init_weapon_effects()?;
                self.load_stage_lighting(0)?;
            }
            20 => return Ok(Some(1)),
            28 => {
                self.set_stage_active(1)?;
                self.set_environment(0)?;
                self.start_item_manager()?;
                self.init_enemies(i32::from(crate::extra::STAGE))?;
                self.start_stage_animals(i32::from(crate::extra::STAGE))?;
                self.create_blood_marks()?;
                self.create_burning_manager()?;
                self.init_puppets()?;
                self.create_stealth_gauge(0)?;
                self.start_footprints()?;
            }
            _ => return Ok(None),
        }
        Ok(Some(0))
    }
}
