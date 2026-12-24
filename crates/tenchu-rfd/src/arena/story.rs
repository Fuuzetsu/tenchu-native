//! Campaign rooms share one stage and one event script. Spatial queries still
//! belong to the actor using an item, approaching a door or entering a passage.
use super::{MAX_PLAYERS, id};
use crate::host::{Host, Memory};
use tenchu_assets::Result;

impl<S> Host<S> {
    pub(crate) fn story_room(&self) -> bool {
        self.tools
            .arena
            .as_ref()
            .is_some_and(|room| room.config.mission.is_some())
    }

    pub(crate) fn story_players(
        &self,
        ram: &Memory<'_>,
        lead: u32,
    ) -> Result<impl Iterator<Item = u32> + use<S>> {
        let active = lead != 0 && (!self.story_room() || ram.read::<f32>(lead + 72)? >= 1.);
        Ok(active
            .then_some(lead)
            .into_iter()
            .chain(self.story_partners(ram)?))
    }

    pub(crate) fn story_partners(
        &self,
        ram: &Memory<'_>,
    ) -> Result<impl Iterator<Item = u32> + use<S>> {
        let mut actors = [0; MAX_PLAYERS - 1];
        if let Some(room) = &self.tools.arena
            && room.config.mission.is_some()
        {
            for slot in 1..room.config.fighters.len() {
                let actor = ram.read::<u32>(self.layout.players + 4 * id(slot) as u32)?;
                if actor != 0 && ram.read::<f32>(actor + 72)? >= 1. {
                    actors[slot - 1] = actor;
                }
            }
        }
        Ok(actors.into_iter().filter(|&actor| actor != 0))
    }

    pub(crate) fn story_area(&self, ram: &Memory<'_>, actor: u32) -> Result<i8> {
        let stage = ram.read::<i16>(self.layout.stage)? as u16;
        let p: [f32; 3] = ram.read(actor + 32)?;
        let scene = self.layout.scene_for(ram, stage.into(), actor)?;
        if matches!(stage, 29 | 30) {
            return Ok(crate::events::bonus::area(
                stage,
                scene.layout,
                scene.index,
                p,
            ));
        }
        let map = if stage == 3 {
            usize::from(p[0] >= 10500.)
        } else {
            *scene.maps(stage).start()
        };
        let area = self.terrain.room(p, map);
        Ok(match stage {
            3 => {
                crate::areas::rooms::estate_area(area, map, scene.layout.into(), scene.index.into())
            }
            6 => crate::areas::rooms::stage6_floor(area, p[1]),
            _ => area,
        })
    }

    // A level change replaces the shared collision map. A closing seal can
    // also cut off the only route. Use the actual arrival as the fallback in
    // narrow passages where there is no unobstructed floor beside it.
    pub(crate) fn regroup(&mut self, ram: &mut Memory<'_>, anchor: u32) -> Result<()> {
        use crate::actors::position;
        use bytemuck::bytes_of;
        let Some(mission) = self.tools.arena.as_ref().and_then(|a| a.config.mission) else {
            return Ok(());
        };
        let leader = ram.read::<u32>(self.layout.players)?;
        let origin = ram.read::<[f32; 3]>(anchor + 32)?;
        let heading = ram.read::<f32>(anchor + 292)?;
        let partners = self.story_partners(ram)?;
        let group = std::iter::once(leader)
            .chain(partners)
            .filter(|&actor| actor != anchor && actor != 0);
        for (i, actor) in group.enumerate() {
            if ram.read::<f32>(actor + 72)? < 1. {
                continue;
            }
            let [x, y, z, _] =
                super::find_spot(self, mission.stage.into(), &[origin.into()], i + 1, true)
                    .unwrap_or([origin[0], origin[1], origin[2], heading]);
            position::place(ram, actor, [x, y, z])?;
            position::pair(ram, actor, [x, y, z, heading])?;
            ram.write(actor + 1188, bytes_of(&heading))?;
        }
        Ok(())
    }
}
