use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn bind_model_paths(&mut self) -> Result<()> {
        self.request(
            op::ModelPaths,
            [data::MODEL_FILES, data::LEGACY_FILES, data::NAMES, 16384],
        )?;
        Ok(())
    }

    pub(super) fn init_model_sources(&mut self, object_ptr: u32) -> Result<()> {
        self.put(object_ptr, data::ACTIVE_CLOTH)?;
        self.put(object_ptr + 4, self.ram.read::<u32>(data::GRAPHICS_DEVICE)?)?;
        self.put(object_ptr + 8, data::MODEL_RESOURCES)?;
        self.put(object_ptr + 12, data::MODEL_FILES)?;
        self.put(object_ptr + 16, data::LEGACY_ITEMS)?;
        self.put(object_ptr + 20, data::LEGACY_EQUIPMENT)?;
        self.put(object_ptr + 24, data::LEGACY_FILES)?;
        self.put(object_ptr + 28, data::LEGACY_FILES + 284)?;
        self.put(object_ptr + 32, data::LOADOUTS)?;
        self.put(
            object_ptr + 36,
            self.ram.read::<u16>(data::MISSION_STATS + 16)? as u32,
        )?;
        self.put(
            object_ptr + 40,
            self.ram.read::<i8>(data::PROGRESS + 1)? as u32,
        )?;
        self.put(
            object_ptr + 44,
            self.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000,
        )?;
        self.put(
            object_ptr + 48,
            self.ram.read::<u16>(data::GAME_LANGUAGE)? as u32,
        )?;
        let value1 = self.online_session_active()? as u32;
        self.put(object_ptr + 52, value1)?;
        Ok(())
    }

    pub(super) fn init_scene_sources(&mut self, object_ptr: u32) -> Result<()> {
        self.init_model_sources(object_ptr)?;
        self.put(
            object_ptr + 56,
            self.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
        )?;
        self.put(
            object_ptr + 60,
            self.ram.read::<u16>(data::MISSION_STATS + 44)? as u32,
        )?;
        self.put(
            object_ptr + 64,
            self.ram.read::<i16>(data::MISSION_NUMBER)? as u32,
        )?;
        self.put(
            object_ptr + 68,
            [
                self.ram.read::<i8>(data::PROGRESS)? as u32,
                self.ram.read::<i8>(data::PROGRESS + 2)? as u32,
            ],
        )?;
        self.put(object_ptr + 76, data::GAME_FLAGS)?;
        self.put(object_ptr + 80, data::COMMON_RESOURCES_READY)?;
        self.put(object_ptr + 84, data::PAUSE_MESSAGE)?;
        self.put(object_ptr + 88, call::UPDATE_RESOURCE_READ)?;
        self.put(
            object_ptr + 92,
            self.ram.read::<i16>(data::ENEMY_LAYOUT)? as u32,
        )?;
        self.put(object_ptr + 96, data::ENEMY_BANK)?;
        self.put(object_ptr + 100, data::ENEMY_READ)?;
        self.put(object_ptr + 104, data::PLACEMENTS)?;
        self.put(object_ptr + 108, data::STAGE_PROPS)?;
        self.put(object_ptr + 112, data::LEGACY_FILES)?;
        self.put(object_ptr + 116, data::STAGE_CLOTH)?;
        self.put(object_ptr + 120, data::STAGE_CLOTH_COUNT)?;
        self.put(object_ptr + 124, data::BAMBOO_MODELS)?;
        self.put(object_ptr + 128, data::STAGE30_SCENERY)?;
        self.put(
            object_ptr + 132,
            self.ram.read::<u32>(data::STAGE_BLOCK_COUNT)?,
        )?;
        self.put(object_ptr + 136, data::STAGE_BLOCKS)?;
        self.put(object_ptr + 140, data::STAGE_OBJECT_DATA)?;
        self.put(object_ptr + 144, data::STAGE_OBJECT_EXTRA)?;
        self.put(object_ptr + 148, data::STAGE_EFFECT_DATA)?;
        self.put(object_ptr + 152, data::STAGE_EFFECT_EXTRA)?;
        Ok(())
    }

    pub(super) fn stage_resource_index(&mut self) -> Result<i32> {
        Ok((self.request(
            op::SceneIndex,
            [self.ram.read::<i16>(data::CURRENT_STAGE)? as u32, 0, 0, 0],
        )?) as i32)
    }

    pub(super) fn start_scene_load(&mut self, scene: u16, ready: u32) -> Result<u32> {
        self.request(
            op::StartScene,
            [scene as u32, ready, call::RUN_SCENE_LOAD, 0],
        )
    }

    pub(super) fn run_scene_load(&mut self, task: u32) -> Result<()> {
        self.with_frame(160, |this, frame_base| {
            let scene = frame_base;
            this.init_scene_sources(scene)?;
            this.request(op::RunScene, [scene, task, 0, 0])?;
            Ok(())
        })
    }

    pub(super) fn release_scene(&mut self, index: i32) -> Result<()> {
        self.with_frame(160, |this, frame_base| {
            this.set_capture_size(1280., 480.)?;
            let scene = frame_base;
            this.init_scene_sources(scene)?;
            this.request(op::ReleaseScene, [scene, index as u32, 0, 0])?;
            Ok(())
        })
    }

    pub(super) fn start_stage9_swap(&mut self, ready: u32) -> Result<()> {
        self.with_frame(160, |this, frame_base| {
            let scene = frame_base;
            this.init_scene_sources(scene)?;
            this.request(
                op::StartSceneSwap,
                [scene, ready, call::UPDATE_STAGE9_SWAP, 0],
            )?;
            Ok(())
        })
    }

    pub(super) fn update_stage9_swap(&mut self, task: u32) -> Result<()> {
        self.with_frame(160, |this, frame_base| {
            let scene = frame_base;
            this.init_scene_sources(scene)?;
            this.request(op::SwapScene, [scene, task, 0, 0])?;
            Ok(())
        })
    }

    pub(super) fn start_stage21_pair(&mut self, pair: i32, ready: u32) -> Result<()> {
        self.request(
            op::StartScenePair,
            [pair as u32, ready, call::UPDATE_STAGE21_PAIR, 0],
        )?;
        Ok(())
    }

    pub(super) fn update_stage21_pair(&mut self, task: u32) -> Result<()> {
        self.with_frame(160, |this, frame_base| {
            let scene = frame_base;
            this.init_scene_sources(scene)?;
            this.request(op::SwapScenePair, [scene, task, 0, 0])?;
            Ok(())
        })
    }

    pub(super) fn release_startup_resources(&mut self) -> Result<i32> {
        Ok(1)
    }
}
