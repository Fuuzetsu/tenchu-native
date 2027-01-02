use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn reserveMeshSpace(&self, size: u32) -> i32 {
        let aligned: u32 = (size as u32).wrapping_add(15) & ((!15) as u32);
        let ptr: i32 = self.i32(data::meshNext);
        {
            let place = data::meshNext;
            self.put_i32(place, self.i32(place) + (aligned as i32) * 1);
        };
        {
            let place = data::meshUsed;
            self.put_u32(place, self.u32(place).wrapping_add(aligned));
        };
        ptr
    }
    pub(crate) fn buildMapMeshes(&self, task: i32) {
        let locals = self.locals(64);
        let mut row: i32 = 0;
        let mut col: i32 = 0;
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let mut build: i32 = 0;
        let mut layer: i32 = 0;
        let mut block: i32 = 0;
        let mut mesh: i32 = 0;
        let mut tail: i32 = 0;
        let mut k: i32 = 0;
        let surface = locals.at(0);
        let mut required: u32 = 0;
        let mut empty: i32 = 0;
        let mut position: i32 = 0;
        let mut gridX: i32 = 0;
        let mut gridZ: i32 = 0;
        let mut block_id = 151;
        'jump: loop {
            match block_id {
                0 => {
                    break;
                }
                1 => {
                    block_id = 0;
                    continue 'jump;
                }
                2 => {
                    self.put_u8(self.i32(build + field::MeshTask_finished), 1);
                    self.endTask(task);
                    block_id = 1;
                    continue 'jump;
                    block_id = 1;
                    continue 'jump;
                }
                3 => {
                    self.put_i32(
                        self.i32(build + field::MeshTask_result) + field::CollisionGrid_cellCount,
                        self.i32(build + field::MeshTask_depth)
                            * self.i32(build + field::MeshTask_width),
                    );
                    self.put_i32(
                        self.i32(build + field::MeshTask_result) + field::CollisionGrid_cells,
                        self.i32(data::meshCells),
                    );
                    self.put_i32(
                        self.i32(build + field::MeshTask_result) + field::CollisionGrid_reserved08,
                        0,
                    );
                    self.put_f32(
                        self.i32(build + field::MeshTask_result) + field::CollisionGrid_minX,
                        -100.0f32,
                    );
                    self.put_f32(
                        self.i32(build + field::MeshTask_result) + field::CollisionGrid_minY,
                        0.0f32,
                    );
                    self.put_f32(
                        self.i32(build + field::MeshTask_result) + field::CollisionGrid_minZ,
                        -100.0f32,
                    );
                    self.put_f32(
                        self.i32(build + field::MeshTask_result) + field::CollisionGrid_maxX,
                        -100.0f32 + (200.0f32 * (self.i32(build + field::MeshTask_width) as f32)),
                    );
                    self.put_f32(
                        self.i32(build + field::MeshTask_result) + field::CollisionGrid_maxY,
                        600.0f32 * ((self.i32(build + field::MeshTask_layers) - 1) as f32),
                    );
                    self.put_f32(
                        self.i32(build + field::MeshTask_result) + field::CollisionGrid_maxZ,
                        -100.0f32 + (200.0f32 * (self.i32(build + field::MeshTask_depth) as f32)),
                    );
                    self.put_i16(
                        data::cellCount,
                        self.i32(
                            self.i32(build + field::MeshTask_result)
                                + field::CollisionGrid_cellCount,
                        ) as i16,
                    );
                    self.put_i32(
                        data::cells,
                        self.i32(
                            self.i32(build + field::MeshTask_result) + field::CollisionGrid_cells,
                        ),
                    );
                    self.linkDoorMeshes();
                    self.put_i32(
                        build + field::MeshTask_step,
                        self.i32(build + field::MeshTask_step).wrapping_add(1),
                    );
                    block_id = 1;
                    continue 'jump;
                    block_id = 2;
                    continue 'jump;
                }
                4 => {
                    self.gameFree(self.i32(data::meshParts));
                    block_id = 3;
                    continue 'jump;
                }
                5 => {
                    block_id = if self.i32(build + field::MeshTask_objectCount) > 0 {
                        4
                    } else {
                        3
                    };
                }
                6 => {
                    self.gameFree(self.i32(data::meshLayout));
                    block_id = 5;
                    continue 'jump;
                }
                7 => {
                    block_id = if self.i32(build + field::MeshTask_layer)
                        < self.i32(build + field::MeshTask_totalLayers)
                    {
                        9
                    } else {
                        6
                    };
                }
                8 => {
                    self.put_i32(
                        build + field::MeshTask_layer,
                        self.i32(build + field::MeshTask_layer).wrapping_add(1),
                    );
                    block_id = 7;
                    continue 'jump;
                }
                9 => {
                    self.gameFree(self.i32(
                        (self.i32(data::meshLayout) + self.i32(build + field::MeshTask_layer) * 8)
                            + field::MeshLayer_blocks,
                    ));
                    block_id = 8;
                    continue 'jump;
                }
                10 => {
                    self.put_i32(build + field::MeshTask_layer, 0);
                    block_id = 7;
                    continue 'jump;
                }
                11 => {
                    block_id = 10;
                    continue 'jump;
                }
                12 => {
                    block_id = if i < self.i32(build + field::MeshTask_depth) {
                        19
                    } else {
                        11
                    };
                }
                13 => {
                    i = i.wrapping_add(1);
                    block_id = 12;
                    continue 'jump;
                }
                14 => {
                    block_id = 13;
                    continue 'jump;
                }
                15 => {
                    block_id = if j < self.i32(build + field::MeshTask_width) {
                        17
                    } else {
                        14
                    };
                }
                16 => {
                    j = j.wrapping_add(1);
                    block_id = 15;
                    continue 'jump;
                }
                17 => {
                    self.put_i32(
                        self.i32(data::meshCells)
                            + (j + (i * self.i32(build + field::MeshTask_width))) * 4,
                        self.i32(self.i32(data::meshLayers) + 0)
                            + (j + (i * self.i32(build + field::MeshTask_width))) * 112,
                    );
                    block_id = 16;
                    continue 'jump;
                }
                18 => {
                    j = 0;
                    block_id = 15;
                    continue 'jump;
                }
                19 => {
                    block_id = 18;
                    continue 'jump;
                }
                20 => {
                    i = 0;
                    block_id = 12;
                    continue 'jump;
                }
                21 => {
                    block_id = 20;
                    continue 'jump;
                }
                22 => {
                    self.put_i32(
                        data::meshCells,
                        self.reserveMeshSpace(
                            (self.i32(build + field::MeshTask_depth) as u32).wrapping_mul(
                                (self.i32(build + field::MeshTask_width) as u32).wrapping_mul(4),
                            ),
                        ),
                    );
                    block_id = 21;
                    continue 'jump;
                }
                23 => {
                    block_id = 22;
                    continue 'jump;
                }
                24 => {
                    block_id = if j < self.i32(build + field::MeshTask_objectCount) {
                        35
                    } else {
                        23
                    };
                }
                25 => {
                    j = j.wrapping_add(1);
                    block_id = 24;
                    continue 'jump;
                }
                26 => {
                    self.put_i32(tail + field::MeshBounds_next, mesh);
                    block_id = 25;
                    continue 'jump;
                }
                27 => {
                    block_id = if self.i32(tail + field::MeshBounds_next) != 0 {
                        28
                    } else {
                        26
                    };
                }
                28 => {
                    tail = self.i32(tail + field::MeshBounds_next);
                    block_id = 27;
                    continue 'jump;
                }
                29 => {
                    self.gameFree(self.i32((surface + field::Local_work) + 0));
                    tail = self.i32(
                        self.i32(data::meshLayers)
                            + (self.i32(build + field::MeshTask_layer) - 1) * 4,
                    ) + (col + (row * self.i32(build + field::MeshTask_width))) * 112;
                    col = ((self.f32(
                        ((self.i32(data::meshParts) + j * 32) + field::MeshPart_position)
                            + field::Vec4_x,
                    ) + 100.0f32)
                        / 200.0f32) as i32;
                    row = ((self.f32(
                        ((self.i32(data::meshParts) + j * 32) + field::MeshPart_position)
                            + field::Vec4_z,
                    ) + 100.0f32)
                        / 200.0f32) as i32;
                    tail = self.i32(
                        self.i32(data::meshLayers)
                            + (self.i32(build + field::MeshTask_layer) - 1) * 4,
                    ) + (col + (row * self.i32(build + field::MeshTask_width))) * 112;
                    block_id = 27;
                    continue 'jump;
                }
                30 => block_id = if 0 != 0 { 31 } else { 29 },
                31 => {
                    self.put_i32(
                        mesh + field::MeshBounds_triangles,
                        self.reserveMeshSpace(
                            (self.u16(mesh + field::MeshBounds_count) as u32).wrapping_mul(64),
                        ),
                    );
                    self.memcpy(
                        self.i32(mesh + field::MeshBounds_triangles),
                        self.i32((surface + field::Local_work) + 0),
                        (self.u16(mesh + field::MeshBounds_count) as u32).wrapping_mul(64),
                    );
                    block_id = 30;
                    continue 'jump;
                }
                32 => {
                    self.buildObjectMesh(
                        mesh,
                        self.i32((self.i32(data::meshParts) + j * 32) + field::MeshPart_data),
                        (self.i32(data::meshParts) + j * 32) + field::MeshPart_position,
                        self.i32((self.i32(data::meshParts) + j * 32) + field::MeshPart_rotation),
                        surface + field::Local_work,
                    );
                    self.put_i32(mesh + field::MeshBounds_next, 0);
                    block_id = 31;
                    continue 'jump;
                }
                33 => {
                    block_id = 23;
                    continue 'jump;
                    block_id = 32;
                    continue 'jump;
                }
                34 => {
                    block_id = if self.u32(data::meshCapacity)
                        <= self.u32(data::meshUsed).wrapping_add(required)
                    {
                        33
                    } else {
                        32
                    };
                }
                35 => {
                    mesh = self.i32(
                        self.i32(data::meshLayers) + self.i32(build + field::MeshTask_layer) * 4,
                    ) + (i + j) * 112;
                    self.put_i32((surface + field::Local_work) + 0, 0);
                    required = (((self.i32(build + field::MeshTask_depth) as u32).wrapping_mul(
                        (self.i32(build + field::MeshTask_width) as u32).wrapping_mul(4),
                    ) as u32)
                        .wrapping_add(8192) as u32)
                        .wrapping_add(15)
                        & ((!15) as u32);
                    block_id = 34;
                    continue 'jump;
                }
                36 => {
                    j = 0;
                    block_id = 24;
                    continue 'jump;
                }
                37 => {
                    block_id = 36;
                    continue 'jump;
                }
                38 => {
                    block_id = if i < self.i32(build + field::MeshTask_extraCount) {
                        53
                    } else {
                        37
                    };
                }
                39 => {
                    i = i.wrapping_add(1);
                    block_id = 38;
                    continue 'jump;
                }
                40 => {
                    self.put_i32(tail + field::MeshBounds_next, mesh);
                    block_id = 39;
                    continue 'jump;
                }
                41 => {
                    block_id = if self.i32(tail + field::MeshBounds_next) != 0 {
                        42
                    } else {
                        40
                    };
                }
                42 => {
                    tail = self.i32(tail + field::MeshBounds_next);
                    block_id = 41;
                    continue 'jump;
                }
                43 => {
                    self.gameFree(self.i32((surface + field::Local_work) + 0));
                    gridX = ((self.f32(
                        ((self.i32(
                            (self.i32(data::meshLayout)
                                + self.i32(build + field::MeshTask_layer) * 8)
                                + field::MeshLayer_blocks,
                        ) + i * 64)
                            + field::MeshBlock_origin)
                            + field::Vec4_x,
                    ) + 100.0f32)
                        / 200.0f32) as i32;
                    gridZ = ((self.f32(
                        ((self.i32(
                            (self.i32(data::meshLayout)
                                + self.i32(build + field::MeshTask_layer) * 8)
                                + field::MeshLayer_blocks,
                        ) + i * 64)
                            + field::MeshBlock_origin)
                            + field::Vec4_z,
                    ) + 100.0f32)
                        / 200.0f32) as i32;
                    tail = self.i32(
                        self.i32(data::meshLayers)
                            + (self.i32(build + field::MeshTask_layer) - 1) * 4,
                    ) + (gridX + (gridZ * self.i32(build + field::MeshTask_width))) * 112;
                    block_id = 41;
                    continue 'jump;
                }
                44 => block_id = if 0 != 0 { 45 } else { 43 },
                45 => {
                    self.put_i32(
                        mesh + field::MeshBounds_triangles,
                        self.reserveMeshSpace(
                            (self.u16(mesh + field::MeshBounds_count) as u32).wrapping_mul(64),
                        ),
                    );
                    self.memcpy(
                        self.i32(mesh + field::MeshBounds_triangles),
                        self.i32((surface + field::Local_work) + 0),
                        (self.u16(mesh + field::MeshBounds_count) as u32).wrapping_mul(64),
                    );
                    block_id = 44;
                    continue 'jump;
                }
                46 => {
                    {
                        let place = mesh + field::MeshBounds_group;
                        self.put_u8(place, ((self.u8(place) as i32) | 8) as u8);
                    };
                    self.put_i32(mesh + field::MeshBounds_next, 0);
                    block_id = 45;
                    continue 'jump;
                }
                47 => {
                    self.put_u16(
                        mesh + field::MeshBounds_surface,
                        self.i32(build + field::MeshTask_surfaceCount) as u16,
                    );
                    self.put_i32(
                        build + field::MeshTask_surfaceCount,
                        self.i32(build + field::MeshTask_surfaceCount)
                            .wrapping_add(1),
                    );
                    block_id = 46;
                    continue 'jump;
                }
                48 => {
                    self.put_u16(mesh + field::MeshBounds_surface, 255);
                    block_id = 46;
                    continue 'jump;
                }
                49 => {
                    block_id = if ((self.u8(mesh + field::MeshBounds_group) as i32) & 64) != 0 {
                        47
                    } else {
                        48
                    };
                }
                50 => {
                    self.dispatch(
                        self.i32(
                            data::extraBuilders + self.i32(block + field::MeshBlock_shape) * 4,
                        ),
                        &[
                            mesh as i32,
                            self.i32(block + field::MeshBlock_flags),
                            (block + field::MeshBlock_sides) as i32,
                            (block + field::MeshBlock_size) as i32,
                            (block + field::MeshBlock_origin) as i32,
                            (surface + field::Local_work) as i32,
                        ],
                    );
                    block_id = 49;
                    continue 'jump;
                }
                51 => {
                    block_id = 22;
                    continue 'jump;
                    block_id = 50;
                    continue 'jump;
                }
                52 => {
                    block_id = if self.u32(data::meshCapacity)
                        <= self.u32(data::meshUsed).wrapping_add(required)
                    {
                        51
                    } else {
                        50
                    };
                }
                53 => {
                    mesh = self.i32(
                        self.i32(data::meshLayers) + self.i32(build + field::MeshTask_layer) * 4,
                    ) + i * 112;
                    block = self.i32(layer + field::MeshLayer_blocks) + i * 64;
                    self.put_i32((surface + field::Local_work) + 0, 0);
                    required = (((self.i32(build + field::MeshTask_depth) as u32).wrapping_mul(
                        (self.i32(build + field::MeshTask_width) as u32).wrapping_mul(4),
                    ) as u32)
                        .wrapping_add(1536) as u32)
                        .wrapping_add(15)
                        & ((!15) as u32);
                    block_id = 52;
                    continue 'jump;
                }
                54 => {
                    i = 0;
                    block_id = 38;
                    continue 'jump;
                }
                55 => {
                    layer =
                        self.i32(data::meshLayout) + self.i32(build + field::MeshTask_layer) * 8;
                    self.put_i32(
                        self.i32(data::meshLayers) + self.i32(build + field::MeshTask_layer) * 4,
                        self.reserveMeshSpace(
                            ((self.i32(build + field::MeshTask_extraCount)
                                + self.i32(build + field::MeshTask_objectCount))
                                as u32)
                                .wrapping_mul(112),
                        ),
                    );
                    block_id = 54;
                    continue 'jump;
                }
                56 => {
                    block_id = 1;
                    continue 'jump;
                    block_id = 55;
                    continue 'jump;
                }
                57 => {
                    self.put_i32(
                        build + field::MeshTask_step,
                        self.i32(build + field::MeshTask_step).wrapping_add(1),
                    );
                    block_id = 56;
                    continue 'jump;
                }
                58 => {
                    block_id = if self.i32(build + field::MeshTask_layer)
                        >= self.i32(build + field::MeshTask_layers)
                    {
                        57
                    } else {
                        56
                    };
                }
                59 => {
                    self.put_i32(
                        build + field::MeshTask_layer,
                        self.i32(build + field::MeshTask_layer).wrapping_add(1),
                    );
                    block_id = 58;
                    continue 'jump;
                }
                60 => {
                    block_id = if i < self.i32(build + field::MeshTask_depth) {
                        122
                    } else {
                        59
                    };
                }
                61 => {
                    i = i.wrapping_add(1);
                    block_id = 60;
                    continue 'jump;
                }
                62 => {
                    block_id = 61;
                    continue 'jump;
                }
                63 => {
                    block_id = if j < self.i32(build + field::MeshTask_width) {
                        120
                    } else {
                        62
                    };
                }
                64 => {
                    j = j.wrapping_add(1);
                    block_id = 63;
                    continue 'jump;
                }
                65 => {
                    block_id = 64;
                    continue 'jump;
                }
                66 => {
                    self.gameFree(self.i32((surface + field::Local_work) + 0));
                    block_id = 65;
                    continue 'jump;
                }
                67 => {
                    block_id = if self.i32((surface + field::Local_work) + 0) != 0 {
                        66
                    } else {
                        65
                    };
                }
                68 => {
                    block_id = 67;
                    continue 'jump;
                }
                69 => {
                    tail = self.i32(
                        self.i32(data::meshLayers)
                            + (self.i32(build + field::MeshTask_layer) - 1) * 4,
                    ) + (j + (i * self.i32(build + field::MeshTask_width))) * 112;
                    self.put_i32(tail + field::MeshBounds_next, mesh);
                    block_id = 68;
                    continue 'jump;
                }
                70 => {
                    block_id = if self.i32(build + field::MeshTask_layer) > 0 {
                        69
                    } else {
                        68
                    };
                }
                71 => {
                    self.put_u8(
                        mesh + field::MeshBounds_layer,
                        self.i32(
                            (self.i32(data::meshLayout)
                                + self.i32(build + field::MeshTask_layer) * 8)
                                + field::MeshLayer_index,
                        ) as u8,
                    );
                    block_id = 70;
                    continue 'jump;
                }
                72 => {
                    block_id = 71;
                    continue 'jump;
                }
                73 => {
                    block_id = 72;
                    continue 'jump;
                }
                74 => {
                    self.put_u16(
                        mesh + field::MeshBounds_surface,
                        self.registerSurface(
                            self.spawnOtosM(surface + field::Local_center, data::surfaceFaces),
                        ) as u16,
                    );
                    block_id = 73;
                    continue 'jump;
                }
                75 => {
                    self.put_u16(
                        mesh + field::MeshBounds_surface,
                        self.registerSurface(self.spawnTRanM(surface + field::Local_center)) as u16,
                    );
                    block_id = 73;
                    continue 'jump;
                }
                76 => {
                    self.put_u16(
                        mesh + field::MeshBounds_surface,
                        self.registerSurface(self.spawnTKemM(surface + field::Local_center)) as u16,
                    );
                    block_id = 73;
                    continue 'jump;
                }
                77 => {
                    block_id = if (self.u8(mesh + field::MeshBounds_group) as i32) == 3 {
                        76
                    } else {
                        73
                    };
                }
                78 => {
                    block_id = if (self.u8(mesh + field::MeshBounds_group) as i32) == 2 {
                        75
                    } else {
                        77
                    };
                }
                79 => {
                    block_id = if (self.u8(mesh + field::MeshBounds_group) as i32) == 1 {
                        74
                    } else {
                        78
                    };
                }
                80 => {
                    position = surface + field::Local_center;
                    self.storeVector(position, block + field::MeshBlock_origin);
                    {
                        let place = (surface + field::Local_center) + field::Vec4_x;
                        self.put_f32(
                            place,
                            self.f32(place)
                                + (self.f32((block + field::MeshBlock_size) + field::Vec4_x)
                                    / 2.0f32),
                        );
                    };
                    {
                        let place = (surface + field::Local_center) + field::Vec4_z;
                        self.put_f32(
                            place,
                            self.f32(place)
                                + (self.f32((block + field::MeshBlock_size) + field::Vec4_z)
                                    / 2.0f32),
                        );
                    };
                    self.put_f32(
                        (surface + field::Local_center) + field::Vec4_y,
                        self.f32(
                            (self.i32(
                                data::surfaceFaces + (self.i32(data::meshIndexCount) - 3) * 4,
                            ) + field::Triangle_a)
                                + field::Vec4_y,
                        ),
                    );
                    block_id = 79;
                    continue 'jump;
                }
                81 => block_id = if k < 12 { 87 } else { 80 },
                82 => {
                    k = k.wrapping_add(1);
                    block_id = 81;
                    continue 'jump;
                }
                83 => {
                    block_id = 82;
                    continue 'jump;
                }
                84 => {
                    self.put_i32(
                        data::surfaceFaces + k * 4,
                        self.i32(mesh + field::MeshBounds_triangles)
                            + self.i32(data::meshIndices + k * 4) * 64,
                    );
                    block_id = 83;
                    continue 'jump;
                }
                85 => {
                    self.put_i32(data::surfaceFaces + k * 4, 0);
                    block_id = 83;
                    continue 'jump;
                }
                86 => {
                    block_id = if self.i32(data::meshIndices + k * 4) != -1 {
                        84
                    } else {
                        85
                    };
                }
                87 => {
                    block_id = 86;
                    continue 'jump;
                }
                88 => {
                    k = 0;
                    block_id = 81;
                    continue 'jump;
                }
                89 => {
                    block_id = 88;
                    continue 'jump;
                }
                90 => {
                    block_id = if ((self.u8(mesh + field::MeshBounds_group) as i32) & 3) != 0 {
                        89
                    } else {
                        72
                    };
                }
                91 => {
                    block_id = 90;
                    continue 'jump;
                }
                92 => block_id = if 0 != 0 { 93 } else { 91 },
                93 => {
                    self.put_i32(
                        mesh + field::MeshBounds_triangles,
                        self.reserveMeshSpace(
                            (self.u16(mesh + field::MeshBounds_count) as u32).wrapping_mul(64),
                        ),
                    );
                    self.memcpy(
                        self.i32(mesh + field::MeshBounds_triangles),
                        self.i32((surface + field::Local_work) + 0),
                        (self.u16(mesh + field::MeshBounds_count) as u32).wrapping_mul(64),
                    );
                    block_id = 92;
                    continue 'jump;
                }
                94 => {
                    block_id = 93;
                    continue 'jump;
                }
                95 => {
                    block_id = if !(((self.u8(mesh + field::MeshBounds_group) as i32) & 16) != 0) {
                        94
                    } else {
                        71
                    };
                }
                96 => {
                    block_id = 95;
                    continue 'jump;
                }
                97 => {
                    self.dispatch(
                        self.i32(
                            data::layer0Builders + self.i32(block + field::MeshBlock_shape) * 4,
                        ),
                        &[
                            mesh as i32,
                            self.i32(block + field::MeshBlock_flags),
                            (block + field::MeshBlock_sides) as i32,
                            (block + field::MeshBlock_size) as i32,
                            (block + field::MeshBlock_origin) as i32,
                            (surface + field::Local_work) as i32,
                        ],
                    );
                    self.put_i32(mesh + field::MeshBounds_next, 0);
                    block_id = 96;
                    continue 'jump;
                }
                98 => {
                    block_id = 96;
                    continue 'jump;
                }
                99 => {
                    self.appendWestEdge(
                        mesh,
                        self.i32(block + field::MeshBlock_flags),
                        block + field::MeshBlock_sides,
                        block + field::MeshBlock_size,
                        block + field::MeshBlock_origin,
                        surface + field::Local_work,
                    );
                    block_id = 98;
                    continue 'jump;
                }
                100 => {
                    self.appendEastEdge(
                        mesh,
                        self.i32(block + field::MeshBlock_flags),
                        block + field::MeshBlock_sides,
                        block + field::MeshBlock_size,
                        block + field::MeshBlock_origin,
                        surface + field::Local_work,
                    );
                    block_id = 98;
                    continue 'jump;
                }
                101 => {
                    block_id = if j == (self.i32(build + field::MeshTask_width) - 1) {
                        100
                    } else {
                        98
                    };
                }
                102 => block_id = if j == 0 { 99 } else { 101 },
                103 => {
                    block_id = 102;
                    continue 'jump;
                }
                104 => {
                    self.appendNorthEdge(
                        mesh,
                        self.i32(block + field::MeshBlock_flags),
                        block + field::MeshBlock_sides,
                        block + field::MeshBlock_size,
                        block + field::MeshBlock_origin,
                        surface + field::Local_work,
                    );
                    block_id = 103;
                    continue 'jump;
                }
                105 => {
                    self.appendSouthEdge(
                        mesh,
                        self.i32(block + field::MeshBlock_flags),
                        block + field::MeshBlock_sides,
                        block + field::MeshBlock_size,
                        block + field::MeshBlock_origin,
                        surface + field::Local_work,
                    );
                    block_id = 103;
                    continue 'jump;
                }
                106 => {
                    block_id = if i == (self.i32(build + field::MeshTask_depth) - 1) {
                        105
                    } else {
                        103
                    };
                }
                107 => block_id = if i == 0 { 104 } else { 106 },
                108 => {
                    self.dispatch(
                        self.i32(
                            data::layer1Builders + self.i32(block + field::MeshBlock_shape) * 4,
                        ),
                        &[
                            mesh as i32,
                            self.i32(block + field::MeshBlock_flags),
                            (block + field::MeshBlock_sides) as i32,
                            (block + field::MeshBlock_size) as i32,
                            (block + field::MeshBlock_origin) as i32,
                            (surface + field::Local_work) as i32,
                        ],
                    );
                    self.put_i32(mesh + field::MeshBounds_next, 0);
                    block_id = 107;
                    continue 'jump;
                }
                109 => {
                    self.dispatch(
                        self.i32(
                            data::layer2Builders + self.i32(block + field::MeshBlock_shape) * 4,
                        ),
                        &[
                            mesh as i32,
                            self.i32(block + field::MeshBlock_flags),
                            (block + field::MeshBlock_sides) as i32,
                            (block + field::MeshBlock_size) as i32,
                            (block + field::MeshBlock_origin) as i32,
                            (surface + field::Local_work) as i32,
                        ],
                    );
                    self.put_i32(mesh + field::MeshBounds_next, 0);
                    block_id = 96;
                    continue 'jump;
                }
                110 => {
                    self.dispatch(
                        self.i32(
                            data::layer3Builders + self.i32(block + field::MeshBlock_shape) * 4,
                        ),
                        &[
                            mesh as i32,
                            self.i32(block + field::MeshBlock_flags),
                            (block + field::MeshBlock_sides) as i32,
                            (block + field::MeshBlock_size) as i32,
                            (block + field::MeshBlock_origin) as i32,
                            (surface + field::Local_work) as i32,
                        ],
                    );
                    self.put_i32(mesh + field::MeshBounds_next, 0);
                    block_id = 96;
                    continue 'jump;
                }
                111 => {
                    block_id = if self.i32(layer + field::MeshLayer_index) == 3 {
                        110
                    } else {
                        96
                    };
                }
                112 => {
                    block_id = if self.i32(layer + field::MeshLayer_index) == 2 {
                        109
                    } else {
                        111
                    };
                }
                113 => {
                    block_id = if self.i32(layer + field::MeshLayer_index) == 1 {
                        108
                    } else {
                        112
                    };
                }
                114 => {
                    block_id = if self.i32(layer + field::MeshLayer_index) == 0 {
                        97
                    } else {
                        113
                    };
                }
                115 => {
                    self.put_i32(data::meshIndexCount, 0);
                    self.put_i32((surface + field::Local_work) + 0, 0);
                    block_id = 114;
                    continue 'jump;
                }
                116 => block_id = if k < 12 { 118 } else { 115 },
                117 => {
                    k = k.wrapping_add(1);
                    block_id = 116;
                    continue 'jump;
                }
                118 => {
                    self.put_i32(data::meshIndices + k * 4, -1);
                    block_id = 117;
                    continue 'jump;
                }
                119 => {
                    k = 0;
                    block_id = 116;
                    continue 'jump;
                }
                120 => {
                    mesh = self.i32(
                        self.i32(data::meshLayers) + self.i32(build + field::MeshTask_layer) * 4,
                    ) + (j + (i * self.i32(build + field::MeshTask_width))) * 112;
                    block = self.i32(layer + field::MeshLayer_blocks)
                        + (j + (i * self.i32(build + field::MeshTask_width))) * 64;
                    block_id = 119;
                    continue 'jump;
                }
                121 => {
                    j = 0;
                    block_id = 63;
                    continue 'jump;
                }
                122 => {
                    block_id = 121;
                    continue 'jump;
                }
                123 => {
                    i = 0;
                    block_id = 60;
                    continue 'jump;
                }
                124 => {
                    layer =
                        self.i32(data::meshLayout) + self.i32(build + field::MeshTask_layer) * 8;
                    self.put_i32(
                        self.i32(data::meshLayers) + self.i32(build + field::MeshTask_layer) * 4,
                        self.reserveMeshSpace(
                            (self.i32(build + field::MeshTask_depth) as u32).wrapping_mul(
                                (self.i32(build + field::MeshTask_width) as u32).wrapping_mul(112),
                            ),
                        ),
                    );
                    block_id = 123;
                    continue 'jump;
                }
                125 => {
                    self.prepareMeshLayout();
                    self.put_i32(
                        data::meshLayers,
                        self.reserveMeshSpace(
                            (self.i32(build + field::MeshTask_totalLayers) as u32).wrapping_mul(4),
                        ),
                    );
                    self.put_i32(build + field::MeshTask_layer, 0);
                    self.put_i32(
                        build + field::MeshTask_step,
                        self.i32(build + field::MeshTask_step).wrapping_add(1),
                    );
                    block_id = 1;
                    continue 'jump;
                    block_id = 124;
                    continue 'jump;
                }
                126 => {
                    block_id = if i < self.i32(build + field::MeshTask_objectCount) {
                        128
                    } else {
                        125
                    };
                }
                127 => {
                    i = i.wrapping_add(1);
                    block_id = 126;
                    continue 'jump;
                }
                128 => {
                    self.put_f32(
                        ((self.i32(data::meshParts) + i * 32) + field::MeshPart_position)
                            + field::Vec4_x,
                        0.0f32,
                    );
                    self.put_f32(
                        ((self.i32(data::meshParts) + i * 32) + field::MeshPart_position)
                            + field::Vec4_y,
                        0.0f32,
                    );
                    self.put_f32(
                        ((self.i32(data::meshParts) + i * 32) + field::MeshPart_position)
                            + field::Vec4_z,
                        0.0f32,
                    );
                    self.put_f32(
                        ((self.i32(data::meshParts) + i * 32) + field::MeshPart_position)
                            + field::Vec4_w,
                        0.0f32,
                    );
                    self.put_i32(
                        (self.i32(data::meshParts) + i * 32) + field::MeshPart_rotation,
                        0,
                    );
                    self.put_i32(
                        (self.i32(data::meshParts) + i * 32) + field::MeshPart_data,
                        0,
                    );
                    block_id = 127;
                    continue 'jump;
                }
                129 => {
                    i = 0;
                    block_id = 126;
                    continue 'jump;
                }
                130 => {
                    block_id = 129;
                    continue 'jump;
                }
                131 => {
                    block_id = if self.i32(build + field::MeshTask_layer)
                        < self.i32(build + field::MeshTask_totalLayers)
                    {
                        143
                    } else {
                        130
                    };
                }
                132 => {
                    self.put_i32(
                        build + field::MeshTask_layer,
                        self.i32(build + field::MeshTask_layer).wrapping_add(1),
                    );
                    block_id = 131;
                    continue 'jump;
                }
                133 => {
                    block_id = 132;
                    continue 'jump;
                }
                134 => {
                    block_id = if i < self.i32(build + field::MeshTask_depth) {
                        141
                    } else {
                        133
                    };
                }
                135 => {
                    i = i.wrapping_add(1);
                    block_id = 134;
                    continue 'jump;
                }
                136 => {
                    block_id = 135;
                    continue 'jump;
                }
                137 => {
                    block_id = if j < self.i32(build + field::MeshTask_width) {
                        139
                    } else {
                        136
                    };
                }
                138 => {
                    j = j.wrapping_add(1);
                    block_id = 137;
                    continue 'jump;
                }
                139 => {
                    empty = self.i32(
                        (self.i32(data::meshLayout) + self.i32(build + field::MeshTask_layer) * 8)
                            + field::MeshLayer_blocks,
                    ) + (j + (i * self.i32(build + field::MeshTask_width))) * 64;
                    self.put_i32(empty + field::MeshBlock_shape, 10);
                    self.put_i32(empty + field::MeshBlock_flags, 0);
                    self.put_f32(
                        (empty + field::MeshBlock_height) + 0,
                        self.f32((empty + field::MeshBlock_size) + field::Vec4_y),
                    );
                    self.put_f32(
                        (empty + field::MeshBlock_height) + 4,
                        self.f32((empty + field::MeshBlock_size) + field::Vec4_y),
                    );
                    self.put_f32(
                        (empty + field::MeshBlock_height) + 8,
                        self.f32((empty + field::MeshBlock_size) + field::Vec4_y),
                    );
                    self.put_f32(
                        (empty + field::MeshBlock_height) + 12,
                        self.f32((empty + field::MeshBlock_size) + field::Vec4_y),
                    );
                    self.put_f32((empty + field::MeshBlock_size) + field::Vec4_x, 200.0f32);
                    self.put_f32((empty + field::MeshBlock_size) + field::Vec4_y, -400.0f32);
                    self.put_f32((empty + field::MeshBlock_size) + field::Vec4_z, 200.0f32);
                    self.put_f32((empty + field::MeshBlock_size) + field::Vec4_w, 0.0f32);
                    self.put_f32(
                        (empty + field::MeshBlock_origin) + field::Vec4_x,
                        -100.0f32 + (200.0f32 * (j as f32)),
                    );
                    self.put_f32((empty + field::MeshBlock_origin) + field::Vec4_y, 0.0f32);
                    self.put_f32(
                        (empty + field::MeshBlock_origin) + field::Vec4_z,
                        -100.0f32 + (200.0f32 * (i as f32)),
                    );
                    self.put_f32((empty + field::MeshBlock_origin) + field::Vec4_w, 0.0f32);
                    block_id = 138;
                    continue 'jump;
                }
                140 => {
                    j = 0;
                    block_id = 137;
                    continue 'jump;
                }
                141 => {
                    block_id = 140;
                    continue 'jump;
                }
                142 => {
                    i = 0;
                    block_id = 134;
                    continue 'jump;
                }
                143 => {
                    self.put_i32(
                        (self.i32(data::meshLayout) + self.i32(build + field::MeshTask_layer) * 8)
                            + field::MeshLayer_blocks,
                        self.gameAlloc(
                            (self.i32(build + field::MeshTask_depth) as u32).wrapping_mul(
                                (self.i32(build + field::MeshTask_width) as u32).wrapping_mul(64),
                            ) as i32,
                            0,
                        ),
                    );
                    block_id = 142;
                    continue 'jump;
                }
                144 => {
                    self.put_i32(build + field::MeshTask_layer, 0);
                    block_id = 131;
                    continue 'jump;
                }
                145 => {
                    block_id = 144;
                    continue 'jump;
                }
                146 => {
                    self.put_i32(
                        data::meshParts,
                        self.gameAlloc(
                            (self.i32(build + field::MeshTask_objectCount) as u32).wrapping_mul(32)
                                as i32,
                            0,
                        ),
                    );
                    block_id = 145;
                    continue 'jump;
                }
                147 => {
                    self.put_i32(data::meshParts, 0);
                    block_id = 145;
                    continue 'jump;
                }
                148 => {
                    block_id = if self.i32(build + field::MeshTask_objectCount) > 0 {
                        146
                    } else {
                        147
                    };
                }
                149 => {
                    self.put_i32(
                        data::meshNext,
                        self.put_i32(data::meshBuffer, self.gameAlloc(0x3bc000, 2)),
                    );
                    self.put_u32(data::meshUsed, 0);
                    self.put_u32(data::meshCapacity, 0x3bc000);
                    self.resetSurfaces();
                    self.put_i32(
                        data::meshLayout,
                        self.gameAlloc(
                            (self.i32(build + field::MeshTask_totalLayers) as u32).wrapping_mul(8)
                                as i32,
                            0,
                        ),
                    );
                    block_id = 148;
                    continue 'jump;
                }
                150 => {
                    block_id = match self.i32(build + field::MeshTask_step) {
                        3 => 2,
                        2 => 55,
                        1 => 124,
                        0 => 149,
                        _ => 1,
                    };
                }
                151 => {
                    build = task;
                    block_id = 150;
                    continue 'jump;
                }
                _ => unreachable!(),
            }
        }
    }
}
