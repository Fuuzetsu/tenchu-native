use super::*;

impl<S: ReadAt> Session<'_, S> {
    pub(super) fn update_extra_tenchu2(&mut self) -> Result<()> {
        let task = self.ram.read::<u32>(data::MISSION)?;
        if self.ram.read::<u16>(data::GAME_MODE)? != 3
            || task == 0
            || self.ram.read::<u32>(task + 40)? != 5
        {
            return Ok(());
        }
        let Some(director) = self
            .host
            .extra
            .as_mut()
            .and_then(|extra| extra.tenchu2.as_mut())
        else {
            return Ok(());
        };
        if director.update(self.ram.read(data::FRAME_TIMERS + 8)?)? && director.finished() {
            if let Some(route) = &mut self.host.extra_route {
                route.scene_seed = director.state.random.seed;
                route.advance(false)?;
            }
            let actor = self.ram.read::<u32>(data::PLAYER_ACTORS)?;
            let requests = self.ram.read::<u16>(actor + 760)?;
            self.put(actor + 760, requests | 2)?;
        }
        self.sync_extra_views()
    }

    pub(super) fn extra_tenchu2_actor(&mut self, actor: u32) -> Result<bool> {
        let Some(director) = self
            .host
            .extra
            .as_ref()
            .and_then(|extra| extra.tenchu2.as_ref())
        else {
            return Ok(false);
        };
        if self.ram.read::<u32>(data::ENEMY_SHUTDOWN)? != 0 {
            return Ok(false);
        }
        // A scene owns a separate cast; every local/online player is held
        // outside the authored shot until the next gameplay area is loaded.
        let mut source_slot = None;
        for (index, source) in director.scene.cast.actors.iter().enumerate() {
            if self
                .ram
                .read::<u32>(data::STAGE_ACTORS + index as u32 * 4)?
                == actor
            {
                source_slot = Some(source.source_slot);
                break;
            }
        }
        let Some(slot) = source_slot.filter(|_| director.state.frame >= 0) else {
            return Ok(true);
        };
        let scene = director.scene.clone();
        let motion = &director.state.actors[slot];
        let animation = &scene.resources.script.actors[slot];
        let source = &scene.resources.models[&animation.model];
        let mut pose = motion.pose(&source.parts)?;
        let height = pose.root_height();
        let [x, y, z] = motion.position.to_array();
        let position = [x, y - i32::from(height), z].map(|value| value as f32 / 10.);
        pose.translation[0] = [0, i32::from(height), 0].into();
        let drawn = scene
            .resources
            .attachments
            .iter()
            .any(|attachment| attachment.actor == slot && matches!(attachment.bone, 5 | 11));
        crate::actors::position::place(&mut self.ram, actor, position)?;
        self.put(actor + 292, 0f32)?;
        crate::actors::visibility(&mut self.ram, actor + 160, drawn, false)?;
        crate::model::motion::cinematic::tenchu2(
            &mut self.ram,
            &self.host.files.rig,
            data::MODEL_RESOURCES,
            actor,
            &pose,
            &scene.math,
        )?;
        self.draw_actor_model(actor + 160, 3)?;
        Ok(true)
    }

    pub(super) fn extra_tenchu2_camera(&mut self, camera: u32) -> Result<()> {
        let Some(director) = self
            .host
            .extra
            .as_ref()
            .and_then(|extra| extra.tenchu2.as_ref())
            .filter(|director| director.state.frame >= 0)
        else {
            return Ok(());
        };
        let source = &director.state.camera;
        let direction = source.camera_direction(&director.scene.math)?;
        let eye = source.position.to_array().map(|value| value as f32 / 10.);
        let target = source
            .position
            .wrapping_add(direction)
            .to_array()
            .map(|value| value as f32 / 10.);
        self.put(camera, [eye[0], eye[1], eye[2], 1.])?;
        self.put(camera + 64, [target[0], target[1], target[2], 1.])?;
        self.put(
            camera + 80,
            f32::from(tenchu_core::projection::DISTANCE) * 2.,
        )?;
        Ok(())
    }
}
