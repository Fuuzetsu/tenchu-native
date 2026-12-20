use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn open_results(&mut self, choice: u32, player: i32) -> Result<u32> {
        let task: u32 = self.request(op::StartResults, [call::UPDATE_RESULTS, choice, 1120, 0])?;
        self.put(task + 212, choice)?;
        self.put(task + 220, player)?;
        Ok(task)
    }

    pub(super) fn show_monzen(&mut self, data: u32) -> Result<()> {
        self.with_frame(224, |this, frame_base| {
            let task: u32 = data;
            let motion = frame_base;
            this.init_motion_scene(motion, 0, 0)?;
            let world = frame_base + 48;
            this.init_draw_world(world)?;
            let figure = frame_base + 112;
            this.init_figure(figure)?;
            let input = frame_base + 136;
            this.put(
                input,
                [
                    task + 80,
                    task + 488,
                    task + 896,
                    task + 1304,
                    this.ram.read::<u32>(data::PRIMARY_CAMERA)?,
                    data::AREA_MESHES,
                    153632,
                    data::LEGACY_FILES,
                    this.ram.read::<u32>(data::GRAPHICS_DEVICE)?,
                    data::MEDIA_ROOT,
                    text::STG_MODEL_MONZENBARAI_MONZEN_BGM,
                    data::ACTIVE_CLOTH,
                    data::BOUNDS_TRANSFORM,
                    figure,
                    motion,
                    world,
                ],
            )?;
            let value1 = this.environment_bindings()?;
            this.put(
                input + 64,
                [
                    value1,
                    this.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                    this.ram.read::<u16>(data::MISSION_STATS + 16)? as u32,
                ],
            )?;
            this.request(op::StepMonzen, [task, input, 0, 0])?;
            Ok(())
        })
    }

    pub(super) fn update_results(&mut self, task: u32) -> Result<()> {
        self.with_frame(112, |this, frame_base| {
            let screen: u32 = task;
            let player: i32 = this.ram.read::<i32>(screen + 220)?;
            let hero: u32 = (this
                .ram
                .read::<u16>(data::MISSION_STATS + (player as u32) * 28 + 16)?)
                as u32;
            let input = frame_base;
            this.put(
                input,
                [
                    data::MISSION_STATS + (player as u32) * 28,
                    data::GAME_SAVE + 104,
                    data::GAME_FLAGS,
                    data::PROGRESS,
                    data::LOADOUTS + (player as u32) * 56,
                    data::INVENTORY_STORAGE + 112 + (player as u32) * 268,
                    data::PROGRESS + 12 + hero * 68,
                    this.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                    this.ram.read::<i16>(data::MISSION_NUMBER)? as u32,
                    this.ram.read::<i16>(data::ENEMY_LAYOUT)? as u32,
                    this.ram.read::<i8>(data::GAME_SAVE + 28)? as u32,
                    (this
                        .ram
                        .read::<u16>(data::ACTIVE_SKILLS + (player as u32) * 2)?)
                        as u32,
                    this.ram.read::<u16>(data::GAME_LANGUAGE)? as u32,
                    this.ram.read::<u16>(data::RELEASE_LANGUAGE)? as u32,
                    this.ram.read::<u32>(data::PRESSED_BUTTONS)?,
                    this.ram.read::<u32>(data::CONFIRM_BUTTON)?,
                    this.ram.read::<u32>(data::CANCEL_BUTTON)?,
                    screen + 274,
                    screen + 275,
                    call::STEP_AWARD,
                    call::BACKDROP,
                    2128,
                    1088,
                    call::SHOW_MONZEN,
                    109104,
                ],
            )?;
            let scene: u32 = this.request(op::StepResults, [task, input, 0, 0])?;
            if scene == 7 {
                this.set_fog(4000., 5000., 1.)?;
            }
            Ok(())
        })
    }

    pub(super) fn start_credits(&mut self, finished: u32, _arg1: i32) -> Result<u32> {
        self.request(op::StartRoll, [call::UPDATE_CREDITS, finished, 1764, 0])
    }

    pub(super) fn update_credits(&mut self, task: u32) -> Result<()> {
        self.with_frame(32, |this, frame_base| {
            let input = frame_base;
            let value1 = this.get_timer(3)? as u32;
            this.put(
                input,
                [
                    value1,
                    this.ram.read::<u32>(data::PRESSED_BUTTONS)?,
                    this.ram.read::<u16>(data::GAME_MODE)? as u32,
                    this.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                ],
            )?;
            let value2 = this.environment_bindings()?;
            this.put(input + 16, value2)?;
            this.request(op::StepRoll, [task, input, 0, 0])?;
            Ok(())
        })
    }
}
