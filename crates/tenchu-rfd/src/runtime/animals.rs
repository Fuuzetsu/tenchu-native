use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn submit(&mut self, animal: u32, mode: u32) -> Result<()> {
        self.with_frame(224, |this, frame_base| {
            let model = animal + 160;
            let scene = frame_base;
            this.zero_memory(scene, 32)?;
            this.zero_memory(scene + 32, 8)?;
            this.zero_memory(scene + 40, 4)?;
            this.zero_memory(scene + 44, 4)?;
            this.zero_memory(scene + 48, 4)?;
            let action = frame_base + 56;

            if mode == 1 {
                this.put(scene + 40, this.ram.read::<u32>(data::RENDER_FRAME)?)?;
                this.put(
                    scene + 48,
                    u32::from((this.ram.read::<u32>(model + 80)? & 4) != 0),
                )?;
                this.put(
                    scene + 44,
                    u32::from((this.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000) != 0),
                )?;
                let mut i: u32 = 0;
                while i <= this.ram.read::<u32>(scene + 44)? {
                    this.copy(
                        scene + i * 16,
                        this.ram.read::<u32>(data::PLAYER_ACTORS + i * 4)? + 32,
                        16,
                    )?;
                    let value1 =
                        this.actor_state(this.ram.read::<u32>(data::PLAYER_ACTORS + i * 4)?)?;
                    this.put(scene + 32 + i * 4, value1)?;
                    i += 1;
                }
            }
            let work: u32 = this.ram.read::<u32>(data::SPRITE_BUFFER)?;
            let input = frame_base + 160;
            this.copy(input, scene, 52)?;
            this.put(input + 52, work + 1656)?;
            if this.request(op::AnimalFrame, [animal, mode, input, action])? == 0 {
                return Ok(());
            }
            let mut i_2: u32 = 0;
            while i_2 < this.ram.read::<u32>(action + 100)? {
                let clip = action + i_2 * 24;
                this.copy(model + 128, clip, 16)?;
                this.init_model_animation(
                    model,
                    this.ram.read::<u16>(model + 216)? as i32,
                    this.ram.read::<i32>(clip + 16)?,
                )?;
                if this.ram.read::<i32>(clip + 20)? != 0 {
                    this.put(model + 80, this.ram.read::<u32>(model + 80)? | 1)?;
                } else {
                    this.put(model + 80, this.ram.read::<u32>(model + 80)? & (!1))?;
                }
                this.advance_model_animation(model)?;
                i_2 += 1;
            }
            if mode == 0 {
                return Ok(());
            }
            if this.ram.read::<f32>(action + 92)? != 0. {
                this.play_actor_sound(3130, animal)?;
                this.record_noise(action + 80, 1.0E+6)?;
            }
            this.copy(model + 128, action + 64, 16)?;
            if mode == 1 {
                this.advance_model_animation(model)?;
            }
            this.put(model + 132, this.ram.read::<f32>(action + 96)?)?;
            this.copy(model + 112, action + 48, 16)?;
            this.copy(animal + 32, model + 144, 16)?;
            if (this.position_is_active(model + 144)?) != 0 {
                this.draw_actor_model(model, 3)?;
            }
            Ok(())
        })
    }

    pub(super) fn release(&mut self, data: u32) -> Result<()> {
        let animal: u32 = data;
        self.release_actor_model(animal + 160)?;
        self.request(op::ReleaseAnimal, [animal, 0, 0, 0])?;
        self.destroy_task(animal)?;
        Ok(())
    }

    pub(super) fn update(&mut self, data: u32) -> Result<()> {
        let animal: u32 = data;
        if self.ram.read::<i32>(data::ENEMY_SHUTDOWN)? != 0 {
            self.put(animal, call::RELEASE)?;
            self.put(animal + 4, 0u32)?;
            return Ok(());
        }
        self.submit(animal, 1)?;
        Ok(())
    }

    pub(super) fn load(&mut self, data: u32) -> Result<()> {
        let animal: u32 = data;
        let model: u32 = self.request(op::AnimalModel, [animal, 0, 0, 0])?;
        if model == 0 {
            self.zero_memory(animal + 288, 4)?;
            self.zero_memory(animal + 288 + 4, 4)?;
            self.zero_memory(animal + 288 + 8, 4)?;
            self.zero_memory(animal + 288 + 12, 4)?;
            return Ok(());
        }
        if (self.load_actor_model(animal + 160, model as i32, 0)?) == 0 {
            return Ok(());
        }
        self.submit(animal, 0)?;
        self.put(animal, call::UPDATE)?;
        self.put(animal + 4, call::DRAW)?;
        self.put(animal + 26, 17u8)?;
        Ok(())
    }

    pub(super) fn start_stage_animals(&mut self, stage: i32) -> Result<()> {
        self.request(
            op::StartAnimals,
            [
                stage as u32,
                self.ram.read::<u16>(data::MISSION_STATS + 16)? as u32,
                call::LOAD,
                0,
            ],
        )?;
        Ok(())
    }
}
