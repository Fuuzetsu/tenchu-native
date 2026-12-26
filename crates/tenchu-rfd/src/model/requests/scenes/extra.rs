use super::*;

impl<S: ReadAt> Loader<'_, '_, S> {
    pub(super) fn extra_stage(&mut self) -> Result<bool> {
        match self.load.phase {
            0 => {
                let active = &mut self.host.loading;
                active.movesets = Default::default();
                active.execution = None;
                active.unarmed = false;
                active.merged.clear();
                self.host.files.rig.styles[0].prepare(None);
                active.add_fighter(self.host.files.resources.fighter(self.src.models.layout));
                let map = &self
                    .host
                    .extra
                    .as_ref()
                    .ok_or("Missing extra-stage map")?
                    .map;
                for actor in &map.actors {
                    active.add_fighter(self.host.files.resources.actor(actor.kind)?);
                }
                for animal in &map.animals {
                    let spawn = animal.spawn(&self.host.files.animals)?;
                    active.add_fighter(&[[u16::from(spawn.model), 0]]);
                }
                self.load.phase = 1;
            }
            1 => {
                let request = self
                    .host
                    .loading
                    .merged
                    .get(self.load.index as usize)
                    .copied();
                self.list(request)?;
            }
            2 => {
                let map = self
                    .host
                    .extra
                    .as_ref()
                    .ok_or("Missing extra-stage map")?
                    .map
                    .clone();
                if let Some(group) = map.texture_groups.get(self.load.index as usize) {
                    if self.group(group)? {
                        self.load.index += 1;
                    }
                } else {
                    self.load.phase = 3;
                    self.load.index = 0;
                }
            }
            3 => {
                let map = self
                    .host
                    .extra
                    .as_ref()
                    .ok_or("Missing extra-stage map")?
                    .map
                    .clone();
                if let Some(texture) = map.textures.get(self.load.index as usize) {
                    if self.host.load_scoped_texture(self.ram, &texture.path)? {
                        self.load.index += 1;
                    }
                } else {
                    return Ok(true);
                }
            }
            _ => return Err("Invalid extra-stage resource phase".into()),
        }
        Ok(false)
    }

    pub(super) fn release_extra_stage(&mut self) -> Result<()> {
        let slots: Vec<_> = self
            .host
            .loading
            .merged
            .iter()
            .map(|r| u32::from(r[0]))
            .collect();
        self.drop_slots(slots)?;
        let map = self
            .host
            .extra
            .as_ref()
            .ok_or("Missing extra-stage map")?
            .map
            .clone();
        for group in &map.texture_groups {
            self.host.release_group(self.ram, group)?;
        }
        for texture in &map.textures {
            self.host.release_scoped_texture(self.ram, &texture.path)?;
        }
        Ok(())
    }
}
