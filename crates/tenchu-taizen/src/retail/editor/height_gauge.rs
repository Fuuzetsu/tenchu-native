use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn drawHeightGauge(&self, editor: i32) {
        let mut upper: i32 = 0;
        let mut lower: i32 = 0;
        let mut height: i32 = 0;
        let mut info: i32 = 0;
        let mut level: i32 = 0;
        let mut y: i32 = 0;
        let mut number: i32 = 0;
        let mut i: i32 = 0;
        let mut tile: i32 = 0;
        let mut variant: i32 = 0;
        let mut bar: i32 = 0;
        let mut u: i32 = 0;
        let mut v: i32 = 0;
        let mut below: i32 = 0;
        if self.i8((data::stageMap + field::MapData_selectionLimits)
            + (if self.i32(editor + field::MapEditor_category) == 3 {
                self.i32(editor + field::MapEditor_category)
                    + self.i32(editor + field::MapEditor_layer)
            } else {
                self.i32(editor + field::MapEditor_category)
            }) * 1)
            != 0
        {
            tile = (self.i32(data::mapData) + field::MapData_tiles)
                + ((self.i32(editor + field::MapEditor_x) as u32).wrapping_add(
                    (self
                        .u32(self.i32(data::mapData) + field::MapData_layerSize)
                        .wrapping_mul(self.i32(editor + field::MapEditor_layer) as u32)
                        as u32)
                        .wrapping_add(
                            ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                * self.i32(editor + field::MapEditor_z))
                                as u32,
                        ),
                ) as i32)
                    * 44;
            if !(self.u8(tile + field::MapTile_type) != 0)
                && (self.i32(editor + field::MapEditor_layer) == 1)
            {
                tile = (self.i32(data::mapData) + field::MapData_tiles)
                    + ((self.i32(editor + field::MapEditor_x) as u32).wrapping_add(
                        (self
                            .u32(self.i32(data::mapData) + field::MapData_layerSize)
                            .wrapping_mul((self.i32(editor + field::MapEditor_layer) - 1) as u32)
                            as u32)
                            .wrapping_add(
                                ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32)
                                    * self.i32(editor + field::MapEditor_z))
                                    as u32,
                            ),
                    ) as i32)
                        * 44;
                info = self.i32(data::tileInfo) + (self.u8(tile + field::MapTile_type) as i32) * 16;
                below = 1;
            } else {
                info = self.i32(data::tileInfo) + (self.u8(tile + field::MapTile_type) as i32) * 16
            }
            lower = self.i8(info + field::TileInfo_lowerBase) as i32;
            upper = self.i8(info + field::TileInfo_upperBase) as i32;
            if (self.u8(tile + field::MapTile_type) as i32)
                == ((self.i8((data::stageMap + field::MapData_tileStarts)
                    + self.i32(editor + field::MapEditor_layer) * 1) as i32)
                    + self.i32(self.i32(editor + field::MapEditor_selected)))
            {
                variant = if (self.i8(tile + field::MapTile_variant) as i32)
                    < (self.i8(info + field::TileInfo_variants) as i32)
                {
                    self.i8(tile + field::MapTile_variant) as i32
                } else {
                    0
                };
            } else {
                variant = 0
            }
            height = self.i8((self.i32(data::tileHeights)
                + (self.u8(self.i32(data::tileVariants)
                    + (variant + (self.u8(info + field::TileInfo_firstModel) as i32)) * 1)
                    as i32)
                    * 8)
                + field::TileHeight_level) as i32;
        } else {
            lower = 0;
            upper = 15;
            height = 0;
        }
        number = data::heightNumbers;
        level = if self.i32(editor + field::MapEditor_layer) == 3 {
            12
        } else {
            10
        };
        if (self.i32(editor + field::MapEditor_layer) == 0) || (below != 0) {
            height = height.wrapping_sub(1);
            lower = lower.wrapping_sub(1);
        }
        i = 0;
        'cycle1: while i < 20 {
            bar = data::heightBars;
            y = i * 12;
            if self.i32(editor + field::MapEditor_category) == 3 {
                if (level <= lower) && (height < level) {
                    if !(self.i32(editor + field::MapEditor_layer) != 0) || (below != 0) {
                        if (self.i8(info + field::TileInfo_variants) as i32) != 1 {
                            u = 192;
                            v = 144;
                        } else {
                            u = 0;
                            v = 32;
                        }
                    } else {
                        u = 0;
                        v = 16;
                    }
                    self.drawSprite(
                        self.i32(bar + field::Sprite_x) as i16,
                        (self.i32(bar + field::Sprite_y) + y) as i16,
                        0,
                        self.i32(bar + field::Sprite_width) as i16,
                        self.i32(bar + field::Sprite_height) as i16,
                        (self.f32(bar + field::Sprite_u) + (u as f32)) as u16,
                        (self.f32(bar + field::Sprite_v) + (v as f32)) as u16,
                        self.f32(bar + field::Sprite_du) as u16,
                        self.f32(bar + field::Sprite_dv) as u16,
                        self.u32(bar + field::Sprite_color),
                    );
                    self.setBlendMode(3);
                } else if (level <= height) && (level >= upper) {
                    if !(self.i32(editor + field::MapEditor_layer) != 0) || (below != 0) {
                        u = 0;
                        v = 16;
                    } else if (self.i8(info + field::TileInfo_variants) as i32) != 1 {
                        u = 192;
                        v = 144;
                    } else {
                        u = 0;
                        v = 32;
                    }
                    self.drawSprite(
                        self.i32(bar + field::Sprite_x) as i16,
                        (self.i32(bar + field::Sprite_y) + y) as i16,
                        0,
                        self.i32(bar + field::Sprite_width) as i16,
                        self.i32(bar + field::Sprite_height) as i16,
                        (self.f32(bar + field::Sprite_u) + (u as f32)) as u16,
                        (self.f32(bar + field::Sprite_v) + (v as f32)) as u16,
                        self.f32(bar + field::Sprite_du) as u16,
                        self.f32(bar + field::Sprite_dv) as u16,
                        self.u32(bar + field::Sprite_color),
                    );
                    self.setBlendMode(3);
                } else {
                    self.drawSprite(
                        self.i32(bar + field::Sprite_x) as i16,
                        (self.i32(bar + field::Sprite_y) + y) as i16,
                        0,
                        self.i32(bar + field::Sprite_width) as i16,
                        self.i32(bar + field::Sprite_height) as i16,
                        self.f32(bar + field::Sprite_u) as u16,
                        self.f32(bar + field::Sprite_v) as u16,
                        self.f32(bar + field::Sprite_du) as u16,
                        self.f32(bar + field::Sprite_dv) as u16,
                        self.u32(bar + field::Sprite_color),
                    );
                }
            } else {
                self.drawSprite(
                    self.i32(bar + field::Sprite_x) as i16,
                    (self.i32(bar + field::Sprite_y) + y) as i16,
                    0,
                    self.i32(bar + field::Sprite_width) as i16,
                    self.i32(bar + field::Sprite_height) as i16,
                    self.f32(bar + field::Sprite_u) as u16,
                    self.f32(bar + field::Sprite_v) as u16,
                    self.f32(bar + field::Sprite_du) as u16,
                    self.f32(bar + field::Sprite_dv) as u16,
                    self.u32(bar + field::Sprite_color),
                );
            }
            if level < 0 {
                u = 32;
                v = (-1 - level) * 12;
            } else {
                u = 0;
                v = (15 - level) * 12;
            }
            self.drawSprite(
                self.i32(number + field::Sprite_x) as i16,
                (self.i32(number + field::Sprite_y) + y) as i16,
                0,
                self.i32(number + field::Sprite_width) as i16,
                self.i32(number + field::Sprite_height) as i16,
                (self.f32(number + field::Sprite_u) + (u as f32)) as u16,
                (self.f32(number + field::Sprite_v) + (v as f32)) as u16,
                self.f32(number + field::Sprite_du) as u16,
                self.f32(number + field::Sprite_dv) as u16,
                self.u32(number + field::Sprite_color),
            );
            self.setBlendMode(1);
            {
                i = i.wrapping_add(1);
                {
                    let prior_value = level;
                    level = prior_value.wrapping_sub(1);
                }
            };
        }
    }
}
