use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn tileIndex(&self, layer: i32, z: i32, x: i32) -> i32 {
        (x as u32).wrapping_add(
            (self
                .u32(self.i32(data::mapData) + field::MapData_layerSize)
                .wrapping_mul(layer as u32) as u32)
                .wrapping_add(
                    ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32) * z) as u32,
                ),
        ) as i32
    }
}
