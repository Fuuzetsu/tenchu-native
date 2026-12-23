use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn init_area_activity(&mut self, object_ptr: u32) -> Result<()> {
        self.zero_memory(object_ptr, 4)?;
        self.zero_memory(object_ptr + 4, 4)?;
        self.zero_memory(object_ptr + 8, 4)?;
        self.zero_memory(object_ptr + 12, 4)?;
        self.put(
            object_ptr + 16,
            self.ram.read::<i16>(data::CURRENT_STAGE)? as i32,
        )?;
        self.put(object_ptr + 20, self.ram.read::<i32>(data::STAGE_ACTIVE)?)?;
        self.put(
            object_ptr + 24,
            self.ram.read::<u32>(data::MISSION_FLAGS)? as i32,
        )?;
        self.put(
            object_ptr + 28,
            self.ram.read::<u32>(data::ACTIVE_AREA_MASK)? as i32,
        )?;
        self.put(
            object_ptr + 32,
            self.ram.read::<u8>(data::LOADED_AREAS)? as i32,
        )?;
        self.put(
            object_ptr + 36,
            i32::from(
                (self.ram.read::<u32>(data::MISSION)? != 0)
                    && ((self
                        .ram
                        .read::<u32>(self.ram.read::<u32>(data::MISSION)? + 60)?)
                        != 0),
            ),
        )?;
        let value1 = self.gameplay_suspended()? as i32;
        self.put(object_ptr + 40, value1)?;
        if self.ram.read::<i32>(object_ptr + 36)? != 0 {
            self.copy(
                object_ptr,
                self.ram
                    .read::<u32>(self.ram.read::<u32>(data::MISSION)? + 60)?
                    + 32,
                16,
            )?;
        }
        Ok(())
    }

    pub(super) fn area_is_active(&mut self, point: u32, layer: u32) -> Result<i8> {
        self.with_frame(48, |this, frame_base| {
            let query = frame_base;
            this.init_area_activity(query)?;
            let active = this.request(op::ActiveArea, [point, layer, query, 0])? as i8;
            if active == 0
                && this
                    .host
                    .tools
                    .arena
                    .as_ref()
                    .is_some_and(|a| a.config.mission.is_some())
            {
                let [x, _, z] = this.ram.read::<[f32; 3]>(point)?;
                for player in this
                    .host
                    .bodies
                    .roster()
                    .0
                    .into_iter()
                    .skip(1)
                    .filter(|&p| p != 0)
                {
                    let [px, _, pz] = this.ram.read::<[f32; 3]>(player + 32)?;
                    let (dx, dz) = (px - x, pz - z);
                    if this.ram.read::<f32>(player + 72)? >= 1. && dx * dx + dz * dz <= 9000000. {
                        return Ok(1);
                    }
                }
            }
            Ok(active)
        })
    }

    pub(super) fn position_is_active(&mut self, point: u32) -> Result<u8> {
        Ok(self.area_is_active(point, 0)? as u8)
    }
}
