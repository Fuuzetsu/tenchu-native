use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn init_legacy_model(&mut self, object_ptr: u32) -> Result<()> {
        self.memset(object_ptr, 0, 2132)?;
        Ok(())
    }

    pub(super) fn init_shared_model(
        &mut self,
        model: u32,
        _arg1: u32,
        _arg2: u32,
        mesh: u32,
        _arg4: i32,
    ) -> Result<()> {
        self.request(op::InitProp, [model, mesh, 1, 1])?;
        Ok(())
    }

    pub(super) fn init_legacy_file(
        &mut self,
        model: u32,
        _arg1: u32,
        _arg2: u32,
        path: u32,
        mode: i8,
    ) -> Result<()> {
        self.request(
            op::InitFileProp,
            [
                model,
                self.ram.read::<u32>(data::GRAPHICS_DEVICE)?,
                path,
                mode as u32,
            ],
        )?;
        Ok(())
    }

    pub(super) fn init_legacy_item(
        &mut self,
        model: u32,
        offset: u32,
        variant: u32,
        file: i32,
        mode: i8,
    ) -> Result<()> {
        self.init_legacy_file(
            model,
            offset,
            variant,
            self.ram
                .read::<u32>(data::LEGACY_FILES + (file as u32) * 4)?,
            mode,
        )?;
        Ok(())
    }

    pub(super) fn load_actor_model(&mut self, model: u32, id: i32, _arg2: i32) -> Result<i32> {
        self.with_frame(32, |this, frame_base| {
            let scene = frame_base;
            this.init_figure(scene)?;
            Ok((this.request(op::BeginAppearance, [model, id as u32, scene, 0])?) as i32)
        })
    }

    pub(super) fn set_actor_appearance(&mut self, model: u32, id: i32) -> Result<i32> {
        self.with_frame(32, |this, frame_base| {
            let scene = frame_base;
            this.init_figure(scene)?;
            Ok((this.request(op::ChangeAppearance, [model, id as u32, scene, 0])?) as i32)
        })
    }

    pub(super) fn release_actor_model(&mut self, model: u32) -> Result<()> {
        self.request(op::DropAppearance, [model, data::ACTIVE_CLOTH, 0, 0])?;
        Ok(())
    }

    pub(super) fn release_legacy_model(&mut self, model: u32) -> Result<()> {
        self.release_actor_model(model)?;
        Ok(())
    }

    pub(super) fn create_attachment(
        &mut self,
        id: i32,
        mode: i32,
        model: u32,
        actor: u32,
    ) -> Result<u32> {
        self.with_frame(48, |this, frame_base| {
            let callbacks = frame_base;
            this.init_weapon_bindings(callbacks)?;
            let owner = frame_base + 40;
            this.put(owner, [actor, model])?;
            this.request(
                op::CreateAttachment,
                [owner, callbacks, id as u32, mode as u32],
            )
        })
    }

    pub(super) fn replace_attachment(&mut self, id: i32, mode: i32, current: u32) -> Result<u32> {
        self.with_frame(48, |this, frame_base| {
            let callbacks = frame_base;
            this.init_weapon_bindings(callbacks)?;
            this.request(
                op::ReplaceAttachment,
                [current, callbacks, id as u32, mode as u32],
            )
        })
    }

    pub(super) fn free_attachment(&mut self, item: u32) -> Result<()> {
        self.request(op::FreeAttachment, [item, call::RETIRE_ATTACHMENT, 0, 0])?;
        Ok(())
    }

    pub(super) fn retire_attachment(&mut self, data: u32) -> Result<()> {
        let item: u32 = data;
        if self.request(op::RetireAttachment, [item, 0, 0, 0])? != 0 {
            self.release_legacy_model(item + 168)?;
            self.destroy_task(item)?;
        }
        Ok(())
    }

    pub(super) fn setup_appearance(&mut self) -> Result<()> {
        for entry in 0..72 {
            self.init_legacy_model(data::LEGACY_ITEMS + entry * 2132)?;
        }
        for entry in 0..36 {
            self.init_legacy_model(data::LEGACY_EQUIPMENT + entry * 2132)?;
        }
        for entry in 0..90 {
            self.init_legacy_model(data::STAGE_PROPS + entry * 2132)?;
        }
        Ok(())
    }
}
