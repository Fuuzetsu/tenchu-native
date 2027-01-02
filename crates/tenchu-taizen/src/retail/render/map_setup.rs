use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn setupMapDrawing(&self) {
        let mut mark: i32 = 0;
        let mut row: i32 = 0;
        let mut i: i32 = 0;
        let mut column: i32 = 0;
        let mut x: i8 = 0;
        let mut z: i8 = 0;
        let mut layer: i8 = 0;
        let mut chunk: i32 = 0;
        let mut edge: i32 = 0;
        let mut object: i32 = 0;
        let mut first: i32 = 0;
        let mut perimeter: i32 = 0;
        let start0: i32 = self.i32(data::mapStartLists);
        let start1: i32 = self.i32(data::mapStartLists + 4);
        let detail0: i32 = self.i32(data::mapDetailLists);
        let detail1: i32 = self.i32(data::mapDetailLists + 4);
        let extra0: i32 = self.i32(data::extraMapLists);
        let extra1: i32 = self.i32(data::extraMapLists + 4);
        let end0: i32 = self.i32(data::mapEndLists);
        let end1: i32 = self.i32(data::mapEndLists + 4);
        let mut n: i32 = 0;
        'cycle1: loop {
            self.put_u32(
                start0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3a000000,
            );
            self.put_u32(
                start0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b3f8000,
            );
            self.put_u32(
                start0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b000000,
            );
            self.put_u32(
                start0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b000000,
            );
            self.put_u32(
                start0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b000000,
            );
            self.put_u32(
                start0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b3f8000,
            );
            self.put_u32(
                start0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b000000,
            );
            self.put_u32(
                start0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b000000,
            );
            self.put_u32(
                start0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b000000,
            );
            self.put_u32(
                start0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b3f8000,
            );
            self.put_u32(
                start0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b000000,
            );
            self.put_u32(
                start0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b000000,
            );
            self.put_u32(
                start0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b000000,
            );
            if !(0 != 0) {
                break 'cycle1;
            }
        }
        self.put_u32(
            start0 + {
                let prior_value = n;
                n = prior_value.wrapping_add(1);
                prior_value
            } * 4,
            0x17000001,
        );
        self.put_u32(
            start0 + {
                let prior_value = n;
                n = prior_value.wrapping_add(1);
                prior_value
            } * 4,
            0x1f000001,
        );
        self.put_u32(
            start0 + {
                let prior_value = n;
                n = prior_value.wrapping_add(1);
                prior_value
            } * 4,
            0x1e000001,
        );
        self.put_u32(
            start0 + {
                let prior_value = n;
                n = prior_value.wrapping_add(1);
                prior_value
            } * 4,
            0x21000000,
        );
        self.put_u32(
            start0 + {
                let prior_value = n;
                n = prior_value.wrapping_add(1);
                prior_value
            } * 4,
            0x22000001,
        );
        self.put_u32(
            start0 + {
                let prior_value = n;
                n = prior_value.wrapping_add(1);
                prior_value
            } * 4,
            0xe7000000,
        );
        self.put_u32(
            start0 + {
                let prior_value = n;
                n = prior_value.wrapping_add(1);
                prior_value
            } * 4,
            0x23000001,
        );
        self.put_u32(
            start0 + {
                let prior_value = n;
                n = prior_value.wrapping_add(1);
                prior_value
            } * 4,
            0x9b000000,
        );
        'cycle2: loop {
            self.put_u32(
                start0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x1c000001,
            );
            self.put_u32(
                start0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                (0x1d000000 | 1) as u32,
            );
            self.put_u32(
                start0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0xc500ff03,
            );
            self.put_u32(
                start0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0xc2000001,
            );
            self.put_u32(
                start0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0xc3000005,
            );
            self.put_u32(
                start0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                (0x50000000 | 0) as u32,
            );
            self.put_u32(
                start0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0xdbff0007 | ((1 as i32).wrapping_shl(8) as u32),
            );
            self.put_u32(
                start0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x55ffffff,
            );
            self.put_u32(
                start0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x580000ff,
            );
            self.put_u32(
                start0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                ((self.u8((data::mapColors + 3) + 0) as i32)
                    | (((self.u8((data::mapColors + 3) + 2) as i32).wrapping_shl(16) | 0x56000000)
                        | (self.u8((data::mapColors + 3) + 1) as i32).wrapping_shl(8)))
                    as u32,
            );
            self.put_u32(
                start0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x57ffffff,
            );
            self.put_u32(
                start0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x5b000000,
            );
            if !(0 != 0) {
                break 'cycle2;
            }
        }
        self.put_u32(
            start0 + {
                let prior_value = n;
                n = prior_value.wrapping_add(1);
                prior_value
            } * 4,
            0x26000001,
        );
        mark = n;
        self.put_u32(
            start0 + {
                let prior_value = n;
                n = prior_value.wrapping_add(1);
                prior_value
            } * 4,
            0xb000000,
        );
        self.memcpy(start1, start0, (n * 4) as u32);
        self.put_i32(data::chunkEnds, start0 + mark * 4);
        self.put_i32(data::chunkEnds + 4, start1 + mark * 4);
        x = {
            layer = {
                z = 0;
                z
            };
            layer
        };
        chunk = self.i32(data::mapData) + field::MapData_chunks;
        self.put_i32(data::mapChunkCount, 0);
        self.put_i32(data::detailChunkCount, 0);
        self.put_i32(data::firstDetailChunk, -1);
        i = 0;
        'cycle3: while i < 256 {
            if (x as i32) >= (self.u8(self.i32(data::mapData) + field::MapData_width) as i32) {
                x = 0;
                z = ((z as i32) + 4) as i8;
                if (z as i32) >= (self.u8(self.i32(data::mapData) + field::MapData_depth) as i32) {
                    z = 0;
                    layer = layer.wrapping_add(1);
                    if (layer as i32)
                        >= (self.u8(self.i32(data::mapData) + field::MapData_layers) as i32)
                    {
                        break 'cycle3;
                    }
                }
            }
            self.put_i8(chunk + field::MapChunk_x, x);
            self.put_i8(chunk + field::MapChunk_z, z);
            self.put_i8(chunk + field::MapChunk_layer, layer);
            self.put_f32(
                (chunk + field::MapChunk_center) + field::Vec4_x,
                200.0f32 * (2.0f32 + ((self.i8(chunk + field::MapChunk_x) as i32) as f32)),
            );
            self.put_f32(
                (chunk + field::MapChunk_center) + field::Vec4_y,
                200.0f32 * (2.0f32 + ((self.i8(chunk + field::MapChunk_z) as i32) as f32)),
            );
            self.put_u8(chunk + field::MapChunk_dirty, 0);
            if (layer as i32) == 1 {
                if self.i32(data::firstDetailChunk) < 0 {
                    self.put_i32(data::firstDetailChunk, i);
                }
                self.put_i32(
                    data::detailChunkCount,
                    self.i32(data::detailChunkCount).wrapping_add(1),
                );
            }
            self.put_i32(
                data::mapChunkCount,
                self.i32(data::mapChunkCount).wrapping_add(1),
            );
            {
                {
                    i = i.wrapping_add(1);
                    x = ((x as i32) + 4) as i8;
                };
                {
                    let prior_value = chunk;
                    chunk = prior_value.wrapping_add(48);
                }
            };
        }
        'cycle4: while i < 256 {
            self.put_i8(chunk + field::MapChunk_x, 99);
            self.put_i8(chunk + field::MapChunk_z, 99);
            self.put_i8(chunk + field::MapChunk_layer, 99);
            self.put_u8(chunk + field::MapChunk_dirty, 0);
            {
                i = i.wrapping_add(1);
                {
                    let prior_value = chunk;
                    chunk = prior_value.wrapping_add(48);
                }
            };
        }
        n = 0;
        'cycle5: loop {
            self.put_u32(
                detail0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3a000000,
            );
            self.put_u32(
                detail0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b3f8000,
            );
            self.put_u32(
                detail0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b000000,
            );
            self.put_u32(
                detail0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b000000,
            );
            self.put_u32(
                detail0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b000000,
            );
            self.put_u32(
                detail0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b3f8000,
            );
            self.put_u32(
                detail0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b000000,
            );
            self.put_u32(
                detail0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b000000,
            );
            self.put_u32(
                detail0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b000000,
            );
            self.put_u32(
                detail0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b3f8000,
            );
            self.put_u32(
                detail0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b000000,
            );
            self.put_u32(
                detail0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b000000,
            );
            self.put_u32(
                detail0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b000000,
            );
            if !(0 != 0) {
                break 'cycle5;
            }
        }
        self.put_u32(
            detail0 + {
                let prior_value = n;
                n = prior_value.wrapping_add(1);
                prior_value
            } * 4,
            0x17000001,
        );
        self.put_u32(
            detail0 + {
                let prior_value = n;
                n = prior_value.wrapping_add(1);
                prior_value
            } * 4,
            0x1f000001,
        );
        self.put_u32(
            detail0 + {
                let prior_value = n;
                n = prior_value.wrapping_add(1);
                prior_value
            } * 4,
            0x1e000001,
        );
        self.put_u32(
            detail0 + {
                let prior_value = n;
                n = prior_value.wrapping_add(1);
                prior_value
            } * 4,
            0x21000001,
        );
        self.put_u32(
            detail0 + {
                let prior_value = n;
                n = prior_value.wrapping_add(1);
                prior_value
            } * 4,
            0xdf000032,
        );
        self.put_u32(
            detail0 + {
                let prior_value = n;
                n = prior_value.wrapping_add(1);
                prior_value
            } * 4,
            0xe0000000,
        );
        self.put_u32(
            detail0 + {
                let prior_value = n;
                n = prior_value.wrapping_add(1);
                prior_value
            } * 4,
            0xe1000000,
        );
        self.put_u32(
            detail0 + {
                let prior_value = n;
                n = prior_value.wrapping_add(1);
                prior_value
            } * 4,
            0x22000001,
        );
        self.put_u32(
            detail0 + {
                let prior_value = n;
                n = prior_value.wrapping_add(1);
                prior_value
            } * 4,
            0xe7000000,
        );
        self.put_u32(
            detail0 + {
                let prior_value = n;
                n = prior_value.wrapping_add(1);
                prior_value
            } * 4,
            0x23000001,
        );
        self.put_u32(
            detail0 + {
                let prior_value = n;
                n = prior_value.wrapping_add(1);
                prior_value
            } * 4,
            0x9b000000,
        );
        self.put_u32(
            detail0 + {
                let prior_value = n;
                n = prior_value.wrapping_add(1);
                prior_value
            } * 4,
            0x38000001,
        );
        'cycle6: loop {
            self.put_u32(
                detail0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x1c000001,
            );
            self.put_u32(
                detail0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                (0x1d000000 | 1) as u32,
            );
            self.put_u32(
                detail0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0xc500ff03,
            );
            self.put_u32(
                detail0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0xc2000001,
            );
            self.put_u32(
                detail0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0xc3000005,
            );
            self.put_u32(
                detail0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                (0x50000000 | 0) as u32,
            );
            self.put_u32(
                detail0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0xdbff0007 | ((1 as i32).wrapping_shl(8) as u32),
            );
            self.put_u32(
                detail0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x55ffffff,
            );
            self.put_u32(
                detail0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x580000ff,
            );
            self.put_u32(
                detail0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                ((self.u8((data::mapColors + 3) + 0) as i32)
                    | (((self.u8((data::mapColors + 3) + 2) as i32).wrapping_shl(16) | 0x56000000)
                        | (self.u8((data::mapColors + 3) + 1) as i32).wrapping_shl(8)))
                    as u32,
            );
            self.put_u32(
                detail0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x57ffffff,
            );
            self.put_u32(
                detail0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x5b000000,
            );
            if !(0 != 0) {
                break 'cycle6;
            }
        }
        mark = n;
        self.put_u32(
            detail0 + {
                let prior_value = n;
                n = prior_value.wrapping_add(1);
                prior_value
            } * 4,
            0xb000000,
        );
        self.memcpy(detail1, detail0, (n * 4) as u32);
        self.put_i32(data::detailEnds, detail0 + mark * 4);
        self.put_i32(data::detailEnds + 4, detail1 + mark * 4);
        n = 0;
        mark = n;
        'cycle7: loop {
            self.put_u32(
                extra0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3a000000,
            );
            self.put_u32(
                extra0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b3f8000,
            );
            self.put_u32(
                extra0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b000000,
            );
            self.put_u32(
                extra0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b000000,
            );
            self.put_u32(
                extra0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b000000,
            );
            self.put_u32(
                extra0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b3f8000,
            );
            self.put_u32(
                extra0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b000000,
            );
            self.put_u32(
                extra0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b000000,
            );
            self.put_u32(
                extra0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b000000,
            );
            self.put_u32(
                extra0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b3f8000,
            );
            self.put_u32(
                extra0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b000000,
            );
            self.put_u32(
                extra0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b000000,
            );
            self.put_u32(
                extra0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b000000,
            );
            if !(0 != 0) {
                break 'cycle7;
            }
        }
        self.put_u32(
            extra0 + {
                let prior_value = n;
                n = prior_value.wrapping_add(1);
                prior_value
            } * 4,
            0xb000000,
        );
        if n != 0 {
            self.memcpy(extra1, extra0, (n * 4) as u32);
        }
        self.put_i32(data::extraEnds, extra0 + mark * 4);
        self.put_i32(data::extraEnds + 4, extra1 + mark * 4);
        self.put_i32(data::extraChunkCount, 0);
        perimeter = ((((self.u8(self.i32(data::mapData) + field::MapData_width) as i32) + 4) / 4)
            + (((self.u8(self.i32(data::mapData) + field::MapData_depth) as i32) + 4) / 4))
            * 2;
        edge = self.i32(data::mapData) + field::MapData_extraChunks;
        x = -1;
        z = -1;
        first = 0;
        row = 0;
        'cycle8: while row
            < (((self.u8(self.i32(data::mapData) + field::MapData_depth) as i32) + 4) / 4)
        {
            self.put_u8(edge + field::ExtraChunk_first, first as u8);
            self.put_u8(
                edge + field::ExtraChunk_count,
                (if ((self.u8(self.i32(data::mapData) + field::MapData_depth) as i32) - (z as i32))
                    > 4
                {
                    4
                } else {
                    (self.u8(self.i32(data::mapData) + field::MapData_depth) as i32) - (z as i32)
                }) as u8,
            );
            self.put_i8(edge + field::ExtraChunk_x, x);
            self.put_i8(edge + field::ExtraChunk_z, z);
            self.put_i8(edge + field::ExtraChunk_layer, 0);
            self.put_i8(
                edge + field::ExtraChunk_midX,
                self.i8(edge + field::ExtraChunk_x),
            );
            self.put_i8(
                edge + field::ExtraChunk_midZ,
                ((self.i8(edge + field::ExtraChunk_z) as i32)
                    + ((self.u8(edge + field::ExtraChunk_count) as i32) / 2)) as i8,
            );
            'cycle9: loop {
                self.put_i8(edge + field::ExtraChunk_midLayer, 0);
                self.put_f32(
                    (edge + field::ExtraChunk_center) + field::Vec4_x,
                    200.0f32 * ((self.i8(edge + field::ExtraChunk_midX) as i32) as f32),
                );
                self.put_f32(
                    (edge + field::ExtraChunk_center) + field::Vec4_y,
                    200.0f32 * ((self.i8(edge + field::ExtraChunk_midZ) as i32) as f32),
                );
                self.put_u8(edge + field::ExtraChunk_dirty, 0);
                if !(0 != 0) {
                    break 'cycle9;
                }
            }
            z = ((z as i32) + (self.u8(edge + field::ExtraChunk_count) as i32)) as i8;
            first = first + (self.u8(edge + field::ExtraChunk_count) as i32);
            {
                let prior_value = edge;
                edge = prior_value.wrapping_add(48);
            };
            self.put_i32(
                data::extraChunkCount,
                self.i32(data::extraChunkCount).wrapping_add(1),
            );
            row = row.wrapping_add(1);
        }
        z = z.wrapping_add(1);
        column = 0;
        'cycle10: while column
            < (((self.u8(self.i32(data::mapData) + field::MapData_width) as i32) + 4) / 4)
        {
            self.put_u8(edge + field::ExtraChunk_first, first as u8);
            self.put_u8(
                edge + field::ExtraChunk_count,
                (if ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32) - (x as i32))
                    > 4
                {
                    4
                } else {
                    (self.u8(self.i32(data::mapData) + field::MapData_width) as i32) - (x as i32)
                }) as u8,
            );
            self.put_i8(edge + field::ExtraChunk_x, x);
            self.put_i8(edge + field::ExtraChunk_z, z);
            self.put_i8(edge + field::ExtraChunk_layer, 0);
            self.put_i8(
                edge + field::ExtraChunk_midX,
                ((self.i8(edge + field::ExtraChunk_x) as i32)
                    + ((self.u8(edge + field::ExtraChunk_count) as i32) / 2)) as i8,
            );
            self.put_i8(
                edge + field::ExtraChunk_midZ,
                self.i8(edge + field::ExtraChunk_z),
            );
            'cycle11: loop {
                self.put_i8(edge + field::ExtraChunk_midLayer, 0);
                self.put_f32(
                    (edge + field::ExtraChunk_center) + field::Vec4_x,
                    200.0f32 * ((self.i8(edge + field::ExtraChunk_midX) as i32) as f32),
                );
                self.put_f32(
                    (edge + field::ExtraChunk_center) + field::Vec4_y,
                    200.0f32 * ((self.i8(edge + field::ExtraChunk_midZ) as i32) as f32),
                );
                self.put_u8(edge + field::ExtraChunk_dirty, 0);
                if !(0 != 0) {
                    break 'cycle11;
                }
            }
            x = ((x as i32) + (self.u8(edge + field::ExtraChunk_count) as i32)) as i8;
            first = first + (self.u8(edge + field::ExtraChunk_count) as i32);
            {
                let prior_value = edge;
                edge = prior_value.wrapping_add(48);
            };
            self.put_i32(
                data::extraChunkCount,
                self.i32(data::extraChunkCount).wrapping_add(1),
            );
            column = column.wrapping_add(1);
        }
        x = x.wrapping_add(1);
        'cycle12: while row > 0 {
            self.put_u8(edge + field::ExtraChunk_first, first as u8);
            self.put_u8(
                edge + field::ExtraChunk_count,
                (if (z as i32) > 4 { 4 } else { z as i32 }) as u8,
            );
            self.put_i8(edge + field::ExtraChunk_x, ((column * 4) - 1) as i8);
            self.put_i8(edge + field::ExtraChunk_z, ((row * 4) - 1) as i8);
            self.put_i8(edge + field::ExtraChunk_layer, 0);
            self.put_i8(
                edge + field::ExtraChunk_midX,
                self.i8(edge + field::ExtraChunk_x),
            );
            self.put_i8(
                edge + field::ExtraChunk_midZ,
                ((self.i8(edge + field::ExtraChunk_z) as i32)
                    - ((self.u8(edge + field::ExtraChunk_count) as i32) / 2)) as i8,
            );
            'cycle13: loop {
                self.put_i8(edge + field::ExtraChunk_midLayer, 0);
                self.put_f32(
                    (edge + field::ExtraChunk_center) + field::Vec4_x,
                    200.0f32 * ((self.i8(edge + field::ExtraChunk_midX) as i32) as f32),
                );
                self.put_f32(
                    (edge + field::ExtraChunk_center) + field::Vec4_y,
                    200.0f32 * ((self.i8(edge + field::ExtraChunk_midZ) as i32) as f32),
                );
                self.put_u8(edge + field::ExtraChunk_dirty, 0);
                if !(0 != 0) {
                    break 'cycle13;
                }
            }
            z = ((z as i32) - (self.u8(edge + field::ExtraChunk_count) as i32)) as i8;
            first = first + (self.u8(edge + field::ExtraChunk_count) as i32);
            {
                let prior_value = edge;
                edge = prior_value.wrapping_add(48);
            };
            self.put_i32(
                data::extraChunkCount,
                self.i32(data::extraChunkCount).wrapping_add(1),
            );
            row = row.wrapping_sub(1);
        }
        'cycle14: while column > 0 {
            self.put_u8(edge + field::ExtraChunk_first, first as u8);
            self.put_u8(
                edge + field::ExtraChunk_count,
                (if (x as i32) > 4 { 4 } else { x as i32 }) as u8,
            );
            self.put_i8(edge + field::ExtraChunk_x, ((column * 4) - 1) as i8);
            self.put_i8(edge + field::ExtraChunk_z, ((row * 4) - 1) as i8);
            self.put_i8(edge + field::ExtraChunk_layer, 0);
            self.put_i8(
                edge + field::ExtraChunk_midX,
                ((self.i8(edge + field::ExtraChunk_x) as i32)
                    - ((self.u8(edge + field::ExtraChunk_count) as i32) / 2)) as i8,
            );
            self.put_i8(
                edge + field::ExtraChunk_midZ,
                self.i8(edge + field::ExtraChunk_z),
            );
            'cycle15: loop {
                self.put_i8(edge + field::ExtraChunk_midLayer, 0);
                self.put_f32(
                    (edge + field::ExtraChunk_center) + field::Vec4_x,
                    200.0f32 * ((self.i8(edge + field::ExtraChunk_midX) as i32) as f32),
                );
                self.put_f32(
                    (edge + field::ExtraChunk_center) + field::Vec4_y,
                    200.0f32 * ((self.i8(edge + field::ExtraChunk_midZ) as i32) as f32),
                );
                self.put_u8(edge + field::ExtraChunk_dirty, 0);
                if !(0 != 0) {
                    break 'cycle15;
                }
            }
            x = ((x as i32) - (self.u8(edge + field::ExtraChunk_count) as i32)) as i8;
            first = first + (self.u8(edge + field::ExtraChunk_count) as i32);
            {
                let prior_value = edge;
                edge = prior_value.wrapping_add(48);
            };
            self.put_i32(
                data::extraChunkCount,
                self.i32(data::extraChunkCount).wrapping_add(1),
            );
            column = column.wrapping_sub(1);
        }
        i = self.i32(data::extraChunkCount);
        'cycle16: while i < 100 {
            self.put_u8(edge + field::ExtraChunk_count, 0);
            self.put_i8(edge + field::ExtraChunk_x, 99);
            self.put_i8(edge + field::ExtraChunk_z, 99);
            self.put_i8(edge + field::ExtraChunk_layer, 99);
            self.put_u8(edge + field::ExtraChunk_dirty, 0);
            {
                i = i.wrapping_add(1);
                {
                    let prior_value = edge;
                    edge = prior_value.wrapping_add(48);
                }
            };
        }
        n = 0;
        'cycle17: loop {
            self.put_u32(
                end0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3a000000,
            );
            self.put_u32(
                end0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b3f8000,
            );
            self.put_u32(
                end0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b000000,
            );
            self.put_u32(
                end0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b000000,
            );
            self.put_u32(
                end0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b000000,
            );
            self.put_u32(
                end0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b3f8000,
            );
            self.put_u32(
                end0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b000000,
            );
            self.put_u32(
                end0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b000000,
            );
            self.put_u32(
                end0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b000000,
            );
            self.put_u32(
                end0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b3f8000,
            );
            self.put_u32(
                end0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b000000,
            );
            self.put_u32(
                end0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b000000,
            );
            self.put_u32(
                end0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b000000,
            );
            if !(0 != 0) {
                break 'cycle17;
            }
        }
        self.put_u32(
            end0 + {
                let prior_value = n;
                n = prior_value.wrapping_add(1);
                prior_value
            } * 4,
            0x17000001,
        );
        self.put_u32(
            end0 + {
                let prior_value = n;
                n = prior_value.wrapping_add(1);
                prior_value
            } * 4,
            0x1f000001,
        );
        self.put_u32(
            end0 + {
                let prior_value = n;
                n = prior_value.wrapping_add(1);
                prior_value
            } * 4,
            0x1e000001,
        );
        self.put_u32(
            end0 + {
                let prior_value = n;
                n = prior_value.wrapping_add(1);
                prior_value
            } * 4,
            0x21000001,
        );
        self.put_u32(
            end0 + {
                let prior_value = n;
                n = prior_value.wrapping_add(1);
                prior_value
            } * 4,
            0x22000001,
        );
        self.put_u32(
            end0 + {
                let prior_value = n;
                n = prior_value.wrapping_add(1);
                prior_value
            } * 4,
            0xe7000000,
        );
        self.put_u32(
            end0 + {
                let prior_value = n;
                n = prior_value.wrapping_add(1);
                prior_value
            } * 4,
            0x23000001,
        );
        self.put_u32(
            end0 + {
                let prior_value = n;
                n = prior_value.wrapping_add(1);
                prior_value
            } * 4,
            0x9b000000,
        );
        self.put_u32(
            end0 + {
                let prior_value = n;
                n = prior_value.wrapping_add(1);
                prior_value
            } * 4,
            0x38000001,
        );
        'cycle18: loop {
            self.put_u32(
                end0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x1c000001,
            );
            self.put_u32(
                end0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                (0x1d000000 | 0) as u32,
            );
            self.put_u32(
                end0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0xc500ff03,
            );
            self.put_u32(
                end0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0xc2000001,
            );
            self.put_u32(
                end0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0xc3000005,
            );
            self.put_u32(
                end0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                (0x50000000 | 1) as u32,
            );
            self.put_u32(
                end0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0xdbff0007 | ((64 as i32).wrapping_shl(8) as u32),
            );
            self.put_u32(
                end0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x55ffffff,
            );
            self.put_u32(
                end0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x580000ff,
            );
            self.put_u32(
                end0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                ((self.u8((data::mapColors + 3) + 0) as i32)
                    | (((self.u8((data::mapColors + 3) + 2) as i32).wrapping_shl(16) | 0x56000000)
                        | (self.u8((data::mapColors + 3) + 1) as i32).wrapping_shl(8)))
                    as u32,
            );
            self.put_u32(
                end0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x57ffffff,
            );
            self.put_u32(
                end0 + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x5b000000,
            );
            if !(0 != 0) {
                break 'cycle18;
            }
        }
        mark = n;
        self.put_u32(
            end0 + {
                let prior_value = n;
                n = prior_value.wrapping_add(1);
                prior_value
            } * 4,
            0xb000000,
        );
        self.memcpy(end1, end0, (n * 4) as u32);
        self.put_i32(data::objectListStart, end0 + mark * 4);
        self.put_i32(data::objectListStart + 4, end1 + mark * 4);
        object = self.i32(data::mapData) + field::MapData_objects;
        i = 0;
        'cycle19: while i < 416 {
            self.put_i32((object + field::MapObject_tail) + 0, 0);
            self.put_i32((object + field::MapObject_tail) + 4, 0);
            self.put_u8(object + field::MapObject_dirty, 0);
            {
                i = i.wrapping_add(1);
                {
                    let prior_value = object;
                    object = prior_value.wrapping_add(112);
                }
            };
        }
    }
}
