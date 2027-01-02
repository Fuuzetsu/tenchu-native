use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn getStageTile(&self, layer: i32, z: i32, x: i32) -> i32 {
        let map: i32 = data::stageMap;
        (map + field::MapData_tiles)
            + ((x as u32).wrapping_add(
                (self
                    .u32(map + field::MapData_layerSize)
                    .wrapping_mul(layer as u32) as u32)
                    .wrapping_add(((self.u8(map + field::MapData_width) as i32) * z) as u32),
            ) as i32)
                * 44
    }
    pub(crate) fn getPlacement(&self, index: i32) -> i32 {
        let map: i32 = data::stageMap;
        (map + field::MapData_placements) + index * 432
    }
}
