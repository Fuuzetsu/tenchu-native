use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn mapPositionVisible(&self, position: i32, cell: i32) -> i8 {
        1
    }
    pub(crate) fn queueMapDrawing(&self, entry: i32, options: u32) -> i32 {
        self.put_i32(
            data::sceneEntryCount,
            self.i32(data::sceneEntryCount).wrapping_add(1),
        );
        self.put_u16(entry + field::SceneEntry_flags, 8);
        self.put_u16(entry + field::SceneEntry_options, options as u16);
        self.put_u32(
            entry + field::SceneEntry_key,
            ((options & 0x7000) as u32).wrapping_shl(16),
        );
        self.queueSceneEntry(entry);
        1
    }
}
