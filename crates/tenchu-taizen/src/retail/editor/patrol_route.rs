use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn routeHeight(&self, layer: i32, z: i32, x: i32) -> i32 {
        (self.i16(
            (self.i32(data::tileHeights)
                + (self.u8(((self.i32(data::mapData) + field::MapData_tiles)
                    + ((self.i32(x) as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul(self.i32(layer) as u32) as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * self.i32(z)) as u32,
                            ),
                    ) as i32)
                        * 44)
                    + field::MapTile_model) as i32)
                    * 8)
                + field::TileHeight_height,
        ) as i32)
            / 100
    }
    pub(crate) fn followMove(&self, step: i32, layer: i32, z: i32, x: i32, height: i32) {
        if (self.i8(step + field::RouteCommand_direction) as i32) == 0 {
            self.put_i32(z, self.i32(z).wrapping_sub(1));
        } else if (self.i8(step + field::RouteCommand_direction) as i32) == 1 {
            self.put_i32(x, self.i32(x).wrapping_sub(1));
        } else if (self.i8(step + field::RouteCommand_direction) as i32) == 2 {
            self.put_i32(z, self.i32(z).wrapping_add(1));
        } else if (self.i8(step + field::RouteCommand_direction) as i32) == 3 {
            self.put_i32(x, self.i32(x).wrapping_add(1));
        }
        self.put_i32(
            layer,
            self.findRouteLayer(self.i32(layer), self.i32(z), self.i32(x), height),
        );
    }
    pub(crate) fn getRoutePosition(&self, index: i32, last: i32, layer: i32, z: i32, x: i32) {
        let mut i: i32 = 0;
        let mut step: i32 = 0;
        let mut height: i32 = 0;
        let placement: i32 = (self.i32(data::mapData) + field::MapData_placements) + index * 432;
        self.put_i32(layer, self.u8(placement + field::Placement_layer) as i32);
        self.put_i32(z, self.u8(placement + field::Placement_z) as i32);
        self.put_i32(x, self.u8(placement + field::Placement_x) as i32);
        i = 0;
        'cycle1: while i <= last {
            step = (placement + field::Placement_route) + i * 4;
            height = self.routeHeight(layer, z, x);
            if (self.i8(step + field::RouteCommand_action) as i32) == 1 {
                self.followMove(step, layer, z, x, height);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn nextRouteMove(&self, index: i32, first: i32, layer: i32, z: i32, x: i32) -> i32 {
        let mut step: i32 = 0;
        let mut height: i32 = 0;
        let placement: i32 = (self.i32(data::mapData) + field::MapData_placements) + index * 432;
        let mut i: i32 = first;
        'cycle1: while i < (self.i8(placement + field::Placement_routeLength) as i32) {
            step = (placement + field::Placement_route) + i * 4;
            height = self.routeHeight(layer, z, x);
            if (self.i8(step + field::RouteCommand_action) as i32) == 1 {
                self.followMove(step, layer, z, x, height);
                return i;
            }
            i = i.wrapping_add(1);
        }
        -1
    }
    pub(crate) fn findRouteLayer(&self, mut layer: i32, z: i32, x: i32, height: i32) -> i32 {
        let mut info: i32 = 0;
        let mut tile: i32 = (self.i32(data::mapData) + field::MapData_tiles)
            + ((x as u32).wrapping_add(
                (self
                    .u32(self.i32(data::mapData) + field::MapData_layerSize)
                    .wrapping_mul(layer as u32) as u32)
                    .wrapping_add(
                        ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32) * z)
                            as u32,
                    ),
            ) as i32)
                * 44;
        if layer == 3 {
            if !(self.u8(tile + field::MapTile_type) != 0) {
                tile = (self.i32(data::mapData) + field::MapData_tiles)
                    + ((x as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul((layer - 1) as u32) as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * z) as u32,
                            ),
                    ) as i32)
                        * 44;
                info = self.i32(data::tileInfo) + (self.u8(tile + field::MapTile_type) as i32) * 16;
                if ((self.u8(info + field::TileInfo_shape) as i32) < 33)
                    || ((self.u8(info + field::TileInfo_shape) as i32) > 35)
                {
                    layer = self.findRouteLayer(layer - 1, z, x, height);
                }
            }
        } else if layer == 2 {
            info = self.i32(data::tileInfo) + (self.u8(tile + field::MapTile_type) as i32) * 16;
            if (((self.u8(self.i32(data::mapData) + field::MapData_layers) as i32) > 3)
                && (self.u8(((self.i32(data::mapData) + field::MapData_tiles)
                    + ((x as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul((layer + 1) as u32) as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * z) as u32,
                            ),
                    ) as i32)
                        * 44)
                    + field::MapTile_type)
                    != 0))
                && (((self.i8(((self.i32(data::mapData) + field::MapData_tiles)
                    + ((x as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul((layer + 1) as u32) as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * z) as u32,
                            ),
                    ) as i32)
                        * 44)
                    + field::MapTile_height) as i32)
                    - height)
                    < 4)
            {
                layer = layer.wrapping_add(1);
            }
            if ((self.u8(info + field::TileInfo_shape) as i32) >= 33)
                && ((self.u8(info + field::TileInfo_shape) as i32) <= 35)
            {
                if ((100.0f32 * (height as f32))
                    + ((self.i16((data::stageMap + field::MapData_layerHeights) + layer * 2) as i32)
                        as f32))
                    > 600.0f32
                {
                    layer = layer.wrapping_add(1);
                }
            } else if !(self.u8(tile + field::MapTile_type) != 0)
                || ((self.u8(info + field::TileInfo_shape) as i32) == 32)
            {
                tile = (self.i32(data::mapData) + field::MapData_tiles)
                    + ((x as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul((layer - 1) as u32) as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * z) as u32,
                            ),
                    ) as i32)
                        * 44;
                info = self.i32(data::tileInfo) + (self.u8(tile + field::MapTile_type) as i32) * 16;
                if ((self.u8(info + field::TileInfo_shape) as i32) != 29)
                    && ((100.0f32 * ((self.i8(tile + field::MapTile_height) as i32) as f32))
                        < ((self.i16((data::stageMap + field::MapData_layerHeights) + layer * 2)
                            as i32) as f32))
                {
                    layer = self.findRouteLayer(layer - 1, z, x, height);
                }
            }
        } else if layer == 1 {
            info = self.i32(data::tileInfo) + (self.u8(tile + field::MapTile_type) as i32) * 16;
            if (self.u8(info + field::TileInfo_shape) as i32) == 29 {
                if (self.u8(self.i32(data::mapData) + field::MapData_layers) as i32) > 2 {
                    if height > 3 {
                        layer = layer.wrapping_add(1);
                    } else if height < 4 {
                        layer = layer.wrapping_sub(1);
                    }
                } else if height < 4 {
                    layer = layer.wrapping_sub(1);
                }
            } else {
                if (((self.u8(self.i32(data::mapData) + field::MapData_layers) as i32) > 2)
                    && ((100.0f32 * ((self.i8(tile + field::MapTile_height) as i32) as f32))
                        >= ((self
                            .i16((data::stageMap + field::MapData_layerHeights) + (layer + 1) * 2)
                            as i32) as f32)))
                    && (height >= 3)
                {
                    layer = layer.wrapping_add(1);
                }
                if !(self.u8(tile + field::MapTile_type) != 0) {
                    layer = self.findRouteLayer(layer - 1, z, x, height);
                }
            }
        } else if !(layer != 0) {
            if !(self.u8(tile + field::MapTile_type) != 0) {
                layer = layer.wrapping_add(1);
            }
        }
        layer
    }
}
