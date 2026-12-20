use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn draw_flying_model(&mut self, effect: u32) -> Result<()> {
        if (self.request(
            op::DrawFlyingModel,
            [
                effect,
                data::BOUNDS_TRANSFORM,
                self.ram.read::<i32>(data::ENEMY_SHUTDOWN)? as u32,
                call::CANCEL_WEAPON_EFFECT,
            ],
        )?) != 0
        {
            self.draw_model(effect + 168, 0x1002)?;
        }
        Ok(())
    }

    pub(super) fn flight(&mut self, data: u32, kind: u32) -> Result<()> {
        self.with_frame(80, |this, frame_base| {
            let effect: u32 = data;
            let work: u32 = this.ram.read::<u32>(data::SPRITE_BUFFER)?;
            let scene = frame_base;
            this.put(
                scene,
                [
                    this.ram.read::<u32>(data::WEAPON_MASTER)?,
                    call::UPDATE_EMBEDDED_ARROW,
                    call::BURST_FIRE_ARROW,
                    call::CANCEL_WEAPON_EFFECT,
                    this.ram.read::<u32>(data::DISPLAY_FLAGS)?,
                    data::MODEL_RESOURCES,
                ],
            )?;
            this.put(scene + 24, this.ram.read::<i32>(data::ENEMY_SHUTDOWN)?)?;
            this.put(scene + 28, [data::PROJECTION, work + 1656])?;
            this.zero_memory(scene + 36, 4)?;
            this.zero_memory(scene + 40, 4)?;
            this.zero_memory(scene + 44, 4)?;
            this.zero_memory(scene + 48, 4)?;
            this.zero_memory(scene + 52, 4)?;
            this.zero_memory(scene + 56, 4)?;
            this.zero_memory(scene + 60, 4)?;
            this.zero_memory(scene + 64, 4)?;
            if (kind < 2) && (this.request(op::ReadyArrow, [data, 0, 0, 0])? != 0) {
                this.register_actor(effect)?;
                this.play_actor_sound(3004, effect)?;
            }
            let draw: bool = this.request(op::ArrowFlight, [data, kind, scene, 0])? != 0;
            if this.ram.read::<u32>(scene + 36)? != 0 {
                this.play_actor_sound_at(
                    this.ram.read::<u32>(scene + 36)? as u16,
                    effect,
                    scene + 40,
                )?;
            }
            if this.ram.read::<i32>(scene + 64)? != 0 {
                let position: u32 = effect + 280;
                this.record_noise(position, 6250000.)?;
                this.shake_camera(-1, 1, 0, position)?;
                this.create_fire_burst(position)?;
                this.play_actor_sound(28, effect)?;
                this.create_gust(position, 10., 100., 20.)?;
            }
            if this.ram.read::<i32>(scene + 60)? == 1 {
                this.create_item_light(effect + 32)?;
            }
            if this.ram.read::<i32>(scene + 56)? > 0 {
                this.register_actor(effect)?;
            }
            if this.ram.read::<i32>(scene + 56)? < 0 {
                this.unregister_actor(effect)?;
            }
            if this.ram.read::<i32>(scene + 60)? == 2 {
                this.create_item_light(effect + 32)?;
            }
            if draw {
                this.draw_flying_model(effect)?;
            }
            Ok(())
        })
    }

    pub(super) fn launch_arrow(&mut self, data: u32, fire: bool) -> Result<()> {
        self.with_frame(32, |this, frame_base| {
            let effect: u32 = data;
            let scene = frame_base;
            this.put(
                scene,
                [
                    call::UPDATE_ARROW,
                    call::UPDATE_FIRE_ARROW,
                    call::REDRAW_PAIRED_ATTACHMENT,
                    this.ram.read::<u32>(data::DISPLAY_FLAGS)?,
                    data::MODEL_RESOURCES,
                    data::BOUNDS_TRANSFORM,
                ],
            )?;
            this.put(scene + 24, this.ram.read::<i32>(data::ENEMY_SHUTDOWN)?)?;
            if this.request(op::LaunchArrow, [data, scene, u32::from(fire), 0])? != 0 {
                this.init_base_motion(effect + 168, 0)?;
                this.request(op::LaunchArrow, [data, scene, u32::from(fire), 1])?;
            }
            this.draw_flying_model(effect)?;
            Ok(())
        })
    }

    pub(super) fn initialize_weapon_profiles(&mut self) -> Result<()> {
        self.request(op::WeaponProfiles, [data::WEAPON_PRESETS, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn init_weapon_effects(&mut self) -> Result<()> {
        let value1 = self.request(
            op::StartWeapons,
            [
                call::UPDATE_WEAPON_EFFECTS,
                call::DRAW_WEAPON_EFFECTS,
                data::LEGACY_EQUIPMENT + 49036,
                0,
            ],
        )?;
        self.put(data::WEAPON_MASTER, value1)?;
        Ok(())
    }

    pub(super) fn stop_weapon_effects(&mut self) -> Result<()> {
        self.request(
            op::StopWeapons,
            [
                self.ram.read::<u32>(data::WEAPON_MASTER)?,
                call::RELEASE_WEAPON_EFFECTS,
                0,
                0,
            ],
        )?;
        Ok(())
    }

    pub(super) fn release_weapon_effects(&mut self, data: u32) -> Result<()> {
        if self.request(op::ReleaseWeapons, [data, 0, 0, 0])? != 0 {
            self.put(data::WEAPON_MASTER, 0u32)?;
        }
        Ok(())
    }

    pub(super) fn each_weapon(&mut self, data: u32, alternate: bool) -> Result<()> {
        self.with_frame(16, |this, frame_base| {
            let slot = frame_base;
            this.put(slot, 0u32)?;
            loop {
                let effect: u32 =
                    this.request(op::NextWeapon, [data, slot, u32::from(alternate), 0])?;

                if !(effect != 0) {
                    break;
                }
                let callback: u32 = if alternate {
                    this.ram.read::<u32>(effect + 4)?
                } else {
                    this.ram.read::<u32>(effect)?
                };
                this.callback(callback, effect)?;
            }
            Ok(())
        })
    }

    pub(super) fn allocate_weapon_effect(
        &mut self,
        preset: i32,
        joint: u16,
        parent: u32,
        owner: u32,
    ) -> Result<u32> {
        self.with_frame(32, |this, frame_base| {
            let bindings = frame_base;
            this.put(
                bindings,
                [
                    data::MODEL_RESOURCES,
                    call::INIT_FLYING_EFFECT,
                    call::UPDATE_LOOSE_EFFECT,
                    owner,
                    parent,
                ],
            )?;
            this.request(
                op::AllocateWeapon,
                [
                    this.ram.read::<u32>(data::WEAPON_MASTER)?,
                    preset as u32,
                    joint as u32,
                    bindings,
                ],
            )
        })
    }

    pub(super) fn init_held(
        &mut self,
        object_ptr: u32,
        item: u32,
        kind: u32,
        client: bool,
    ) -> Result<()> {
        self.put(object_ptr, self.ram.read::<u32>(data::RENDER_FRAME)?)?;
        self.put(
            object_ptr + 4,
            self.ram.read::<i32>(data::ENEMY_SHUTDOWN)? as u32,
        )?;
        self.put(object_ptr + 8, self.ram.read::<u32>(data::DEMO_FLAGS)?)?;
        self.put(
            object_ptr + 12,
            self.ram.read::<u16>(data::REGIONAL_EFFECT_MODE)? as u32,
        )?;
        self.put(object_ptr + 16, data::PROJECTION)?;
        self.put(object_ptr + 20, kind)?;
        self.put(object_ptr + 24, u32::from(client))?;
        self.put(
            object_ptr + 28,
            data::LEGACY_EQUIPMENT + (self.ram.read::<u16>(item + 164)? as u32) * 2132,
        )?;
        self.put(
            object_ptr + 32,
            if client {
                call::EMPTY_TASK
            } else {
                if kind == 0 {
                    call::REDRAW_MODEL_ATTACHMENT
                } else {
                    call::REDRAW_PAIRED_ATTACHMENT
                }
            },
        )?;
        self.put(object_ptr + 36, 0u32)?;
        self.put(object_ptr + 40, 0u32)?;
        self.put(object_ptr + 44, 0u32)?;
        self.put(object_ptr + 48, 0u32)?;
        self.put(object_ptr + 52, 0i32)?;
        self.put(object_ptr + 56, 0i32)?;
        self.put(object_ptr + 60, 0i32)?;
        self.zero_memory(object_ptr + 64, 4)?;
        self.zero_memory(object_ptr + 68, 4)?;
        self.zero_memory(object_ptr + 72, 4)?;
        self.zero_memory(object_ptr + 76, 4)?;
        Ok(())
    }

    pub(super) fn trail(&mut self, item: u32, command: u32) -> Result<()> {
        self.with_frame(64, |this, frame_base| {
            if command == 0 {
                return Ok(());
            }
            let frame = frame_base;
            this.init_effect_frame(frame)?;
            if this.request(
                op::BladeRibbon,
                [
                    item,
                    command,
                    frame,
                    this.ram.read::<u32>(data::STAGE_SIGNALS)? & 1,
                ],
            )? != 0
            {
                this.put(
                    data::EFFECT_VIEW_INDEX,
                    this.ram.read::<u32>(frame + 4)? as i32,
                )?;
            }
            Ok(())
        })
    }

    pub(super) fn weapons_held(&mut self, data: u32, kind: u32, remote: bool) -> Result<()> {
        self.with_frame(144, |this, frame_base| {
            let item: u32 = data;
            let equipment: u32 = data;
            let scene = frame_base;
            this.init_held(scene, item, kind, remote)?;
            let mut step: u32 = this.request(op::PrepareHeld, [data, scene, 0, 0])?;
            if step == 1 {
                this.init_base_motion(item + 168, 0)?;
                step = this.request(op::PrepareHeld, [data, scene, 1, 0])?;
            }
            match step {
                2 => {
                    this.advance_model_animation(item + 168)?;
                }
                3 => {}
                4 => {
                    this.release_legacy_model(item + 168)?;
                    return Ok(());
                }
                5 => {
                    this.release_legacy_model(item + 168)?;
                    this.destroy_task(item)?;
                    return Ok(());
                }
                6 => {
                    this.destroy_task(item)?;
                    return Ok(());
                }
                _ => {
                    return Ok(());
                }
            }
            if this.request(op::PlaceHeld, [data, scene, 0, 0])? != 0 {
                this.draw_model(item + 168, 0x1002)?;
            }
            this.trail(equipment, this.ram.read::<u32>(scene + 44)?)?;
            if this.ram.read::<u32>(scene + 48)? != 0 {
                this.update_attachment_blood(equipment)?;
            }
            if this.request(op::FinishHeld, [data, scene, 0, 0])? != 0 {
                if this.ram.read::<i32>(scene + 52)? != 0 {
                    let light = frame_base + 80;
                    this.put(light, [200f32, 255., 240., 130.])?;
                    let color = frame_base + 96;
                    let value1 = if this.ram.read::<i32>(scene + 52)? == 1 {
                        this.put(frame_base + 112, [32f32, 64., 140., 0.])?;
                        frame_base + 112
                    } else {
                        this.put(frame_base + 128, [220f32, 60., 0., 0.])?;
                        frame_base + 128
                    };
                    this.copy(color, value1, 16)?;
                    this.create_g_effect(
                        this.ram.read::<i32>(scene + 56)?,
                        scene + 64,
                        light,
                        color,
                    )?;
                }
                if this.ram.read::<i32>(scene + 60)? != 0 {
                    this.create_tuba(equipment)?;
                }
            }
            Ok(())
        })
    }

    pub(super) fn redraw_paired_attachment(&mut self, data: u32) -> Result<()> {
        let item: u32 = data;
        if self.request(
            op::ShowPair,
            [data, self.ram.read::<u32>(data::RENDER_FRAME)?, 0, 0],
        )? != 0
        {
            self.draw_model(item + 168, 0x1002)?;
        }
        Ok(())
    }

    pub(super) fn redraw_model_attachment(&mut self, data: u32) -> Result<()> {
        self.with_frame(80, |this, frame_base| {
            let item: u32 = data;
            if (this.area_is_active(this.ram.read::<u32>(item + 576)? + 32, item + 2060)?) == 0 {
                return Ok(());
            }
            let scene = frame_base;
            this.init_held(scene, item, 0, false)?;
            if this.request(op::RedrawHeld, [data, scene, 0, 0])? == 0 {
                return Ok(());
            }
            this.advance_model_animation(item + 168)?;
            if this.request(
                op::ShowPair,
                [data, this.ram.read::<u32>(data::RENDER_FRAME)?, 0, 0],
            )? != 0
            {
                if (this.draw_model(item + 168, 0x1002)?) != (-1) {
                    let value1 = this.request(op::RedrawHeld, [data, scene, 1, 0])?;
                    this.trail(item, value1)?;
                }
                if this.blood_effect_mode()? == 1 {
                    this.draw_attachment_blood(item)?;
                }
            }
            Ok(())
        })
    }
}
