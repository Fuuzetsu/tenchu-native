use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn cable(&mut self, operation: u32, item: u32, hook: u32) -> Result<()> {
        self.with_frame(64, |this, frame_base| {
            let frame = frame_base;
            this.init_effect_frame(frame)?;
            this.request(operation, [item, hook, frame, 0])?;
            Ok(())
        })
    }

    pub(super) fn draw_loose_grapple(&mut self, item: u32, hook: u32) -> Result<()> {
        self.cable(op::LooseGrapple, item, hook)?;
        Ok(())
    }

    pub(super) fn draw_curved_grapple(&mut self, item: u32, hook: u32) -> Result<()> {
        self.cable(op::CurvedGrapple, item, hook)?;
        Ok(())
    }

    pub(super) fn draw_tight_grapple(&mut self, item: u32, hook: u32) -> Result<()> {
        self.cable(op::TightGrapple, item, hook)?;
        Ok(())
    }

    pub(super) fn redraw_grapple(&mut self, data: u32) -> Result<()> {
        let item: u32 = data;
        self.pair_callback(self.ram.read::<u32>(item + 736)?, item, item)?;
        Ok(())
    }

    pub(super) fn grapple_update(&mut self, operation: u32, data: u32) -> Result<()> {
        let item: u32 = data;
        let result: u32 = self.request(operation, [item, data::TASKS, 0, 0])?;
        if result == 0 {
            return Ok(());
        }
        if (result & 8) != 0 {
            self.play_item_flash(item, item + 616)?;
        }
        self.draw_item_model(item)?;
        match result & 7 {
            1 => {
                self.draw_loose_grapple(item, item)?;
            }
            2 => {
                self.draw_curved_grapple(item, item)?;
            }
            3 => {
                self.draw_tight_grapple(item, item)?;
            }
            _ => {}
        }
        Ok(())
    }

    pub(super) fn use_grapple(&mut self, actor: u32) -> Result<()> {
        self.with_frame(32, |this, frame_base| {
            let hooks = frame_base;
            this.put(
                hooks,
                [
                    0,
                    data::TASKS,
                    call::SHUTDOWN_WORLD_ITEM,
                    call::TURN_AIM_NEGATIVE,
                    call::TURN_AIM_POSITIVE,
                ],
            )?;
            loop {
                let value1 = this.motion_request(op::UseGrapple, actor, hooks)?;
                this.put(hooks, value1)?;
                match this.ram.read::<u32>(hooks)? {
                    0 => {
                        return Ok(());
                    }
                    1 => {
                        let value2 = this.spawn_item(actor, 0, 0)?;
                        this.put(actor + 804, value2)?;
                        this.play_actor_sound(26, actor)?;
                    }
                    2 => {
                        this.play_actor_sound(25, actor)?;
                        this.play_actor_sound(53, actor)?;
                    }
                    3 | 7 => {
                        this.lock_player_view(this.ram.read::<u8>(actor + 915)? as i16)?;
                    }
                    4 => {
                        this.play_frame_events(actor, data::GRAPPLE_EVENTS)?;
                    }
                    5 => {
                        this.play_actor_sound(53, this.ram.read::<u32>(actor + 804)?)?;
                    }
                    6 => {
                        this.play_actor_sound(3007, actor)?;
                    }
                    8 | 9 => {
                        this.draw_aim_marker(
                            1,
                            i32::from(this.ram.read::<u32>(hooks)? == 9),
                            this.ram.read::<u8>(actor + 915)? as i32,
                        )?;
                        return Ok(());
                    }
                    _ => {
                        return Err(
                            this.failure(text::INVALID_GRAPPLE_EVENT, this.ram.read::<u32>(hooks)?)
                        );
                    }
                }
            }
        })
    }

    pub(super) fn setup_grapple(&mut self) -> Result<()> {
        self.put(
            data::TASKS,
            [
                call::MOVE_GRAPPLE,
                call::SETTLE_GRAPPLE,
                call::HOLD_GRAPPLE,
                call::WAIT_FOR_GRAPPLE_END,
                call::REDRAW_GRAPPLE,
                call::EMPTY_TASK,
                call::DRAW_LOOSE_GRAPPLE,
                call::DRAW_CURVED_GRAPPLE,
                call::DRAW_TIGHT_GRAPPLE,
            ],
        )?;
        Ok(())
    }
}
