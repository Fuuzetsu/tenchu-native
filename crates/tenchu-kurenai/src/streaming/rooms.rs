use crate::world::World;
use tenchu_assets::kurenai::scenery::{Layout, Residency, Visibility};

// STG07 event 93 selects file 12 except in episode ID 17, where event
// 94 selects file 13. A cutscene can have installed the other variant.
pub fn arena_file(resident: &Residency, episode: u8) -> u8 {
    resident
        .file(0)
        .filter(|&file| matches!(file, 12 | 13))
        .unwrap_or(if episode == 17 { 13 } else { 12 })
}

pub fn room_slots(
    layout: &Layout,
    resident: Residency,
    episode: u8,
    room: Visibility,
) -> Residency {
    // An out-of-grid fallback mask is not a request for every file.
    if matches!(room.areas, 0 | 0x7fff_ffff | u32::MAX) {
        return resident;
    }
    let arena = arena_file(&resident, episode);
    let mut requested = Residency::default();
    for model in layout.area_models(room.areas) {
        if !matches!(model.file, 12 | 13) || model.file == arena {
            requested.install(model);
        }
    }
    // A neighbouring camera can already have its complete scenery,
    // including live prefetches beyond its stage mask. Otherwise draw
    // just its own files to avoid stale pieces from the distant room.
    if layout
        .visible_models(&requested, room.background)
        .any(|m| resident.file(m.model) != Some(m.file))
    {
        requested
    } else {
        resident
    }
}

impl World {
    /// Resolve both MapManDispTask cells without changing the single
    /// BackMdlCtrlProc queue. The regular streamer owns shared areas.
    pub fn split_rooms(&self) -> Option<[(Residency, u32); 2]> {
        let partner = self
            .partner
            .as_deref()
            .filter(|p| self.stage.episode < 18 && p.separate_view(&self.mission))?;
        let g = &self.mission.game;
        let stream = &self.streaming;
        let rooms = [&self.player, &partner.player].map(|p| {
            stream.layout.visibility(
                &self.stage,
                p.actor.position.into(),
                g.cutscene_status,
                g.judgment,
                0,
            )
        });
        let shared = rooms[0].areas == rooms[1].areas;
        Some(rooms.map(|room| {
            let slots = if shared {
                stream.resident
            } else {
                room_slots(&stream.layout, stream.resident, self.stage.episode, room)
            };
            (slots, room.background)
        }))
    }
}
