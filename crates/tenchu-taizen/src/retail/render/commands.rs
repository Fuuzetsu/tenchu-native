use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn emitCommand(&self, word: u32) {
        self.put_u32(self.i32(data::listCursor), word);
        {
            let place = data::listCursor;
            let prior_value = self.i32(place);
            self.put_i32(place, prior_value.wrapping_add(4));
        };
    }
    pub(crate) fn beginFrameLists(&self) {
        let mut i: i32 = 0;
        let mut alpha: u32 = 0;
        self.invalidateListTexture();
        self.invalidateListRotation();
        i = 0;
        'cycle1: while i < 4 {
            self.put_i32((data::commandLists + i * 28) + field::CommandList_base, 0);
            self.put_i32((data::commandLists + i * 28) + field::CommandList_cursor, 0);
            i = i.wrapping_add(1);
        }
        self.put_i32(data::mapVertexCount, 0);
        self.put_i32(data::currentList, -1);
        self.put_u32(
            (data::objectCommands + self.i32(data::drawBuffer) * 57344) + 0,
            0xb000000,
        );
        self.put_u32(
            self.i32(data::sceneLists + self.i32(data::drawBuffer) * 4) + 0,
            0xb000000,
        );
        self.put_i32(
            data::cameraCursor,
            data::cameraCommands + self.i32(data::drawBuffer) * 1024,
        );
        alpha = 255;
        self.geAmbientColor(
            alpha,
            self.u8(data::mapColors + 0) as u32,
            self.u8(data::mapColors + 1) as u32,
            self.u8(data::mapColors + 2) as u32,
        );
    }
    pub(crate) fn initFrameState(&self) {
        self.sceGuStart(0, data::frameCommands, 4096);
        self.sceGuDrawBuffer(3, 0, 512);
        self.sceGuDispBuffer(480, 272, 0x88000, 512);
        self.sceGuDepthBuffer(0x110000, 512);
        self.sceGuOffset(2048 - 240, 2048 - 136);
        self.sceGuViewport(2048, 2048, 480, 272);
        self.sceGuScissor(0, 0, 480, 272);
        self.sceGuEnable(2);
        self.sceGuDepthRange(1, 0xffff);
        self.sceGuColorFunc(3, 0, 0xffffff);
        self.sceGuAlphaFunc(6, 0, 255);
        self.sceGuStencilOp(0, 0, 4);
        self.sceGuStencilFunc(1, 1, 255);
        self.sceGuDepthFunc(5);
        self.sceGuDepthMask(1);
        self.sceGuDisable(4);
        self.sceGuBlendFunc(0, 10, 10, 0, 0xffffffff);
        self.sceGuBlendFunc(0, 2, 3, 0, 0);
        self.sceGuBlendFunc(2, 2, 10, 0, 0xffffffff);
        self.sceGuBlendFunc(0, 0, 10, 0, 0);
        self.sceGuBlendFunc(0, 2, 10, 0, 0xffffffff);
        self.sceGuLogicalOp(6);
        self.sceGuTexWrap(1, 1);
        self.sceGuTexFilter(1, 1);
        self.sceGuTexFunc(0, 1);
        self.sceGuEnable(9);
        self.sceGuShadeModel(0);
        self.sceGuClearColor(0);
        self.sceGuClearStencil(0);
        self.sceGuClearDepth(0xffff);
        self.sceGuClear(23);
        self.sceGuTexOffset(0.0f32, 0.0f32);
        self.sceGuFinish();
    }
    pub(crate) fn callList(&self, commands: i32) {
        let mut address: u32 = commands as u32;
        address = (address & 0xfffffff) | 0x40000000;
        self.sceGuCallList(address);
    }
    pub(crate) fn submitFrame(&self) {
        let mut commands: i32 = 0;
        self.sceKernelDcacheWritebackAll();
        commands = data::frameCommands;
        self.sceGuStart(0, commands, 4096);
        self.sceGuClear(23);
        self.callList(data::cameraCommands + self.i32(data::drawBuffer) * 1024);
        if !(self.i8(data::hideSceneList) != 0) {
            self.callList(self.i32(data::sceneLists + self.i32(data::drawBuffer) * 4));
        }
        if (self.i8(data::hideMap) as i32) == 0 {
            self.callList(self.i32(data::mapStartLists + self.i32(data::drawBuffer) * 4));
            self.callMapStart(self.i32(data::drawBuffer));
            if self.hasExtraMap() != 0 {
                self.callList(self.i32(data::extraMapLists + self.i32(data::drawBuffer) * 4));
                self.callExtraMap(self.i32(data::drawBuffer));
            }
            self.callList(self.i32(data::mapDetailLists + self.i32(data::drawBuffer) * 4));
            self.callMapDetails(self.i32(data::drawBuffer));
            self.callList(self.i32(data::mapEndLists + self.i32(data::drawBuffer) * 4));
        }
        self.callList(data::objectCommands + self.i32(data::drawBuffer) * 57344);
        self.callList(data::overlayCommands + self.i32(data::drawBuffer) * 114688);
        self.sceGuFinish();
    }
    pub(crate) fn finishSceneList(&self) -> i32 {
        let size: i32 = self.sceGuFinish();
        self.put_u32(self.i32(data::cameraCursor), 0xb000000);
        {
            let place = data::cameraCursor;
            let prior_value = self.i32(place);
            self.put_i32(place, prior_value.wrapping_add(4));
        };
        self.finishCommandList(1, 1);
        size
    }
    pub(crate) fn beginOverlayList(&self) {
        let commands: i32 = data::overlayCommands + self.i32(data::drawBuffer) * 114688;
        self.sceGuStart(1, commands, 0x1c000);
        self.sceGuDisable(17);
        self.sceGuDisable(0);
        self.sceGuDisable(3);
        self.sceGuDisable(18);
        self.sceGuTexWrap(1, 1);
        self.sceGuTexFilter(1, 1);
        self.sceGuTexFunc(0, 1);
        self.sceGuEnable(9);
        self.sceGuShadeModel(0);
        self.sceGuDisable(10);
        self.sceGuDisable(7);
        self.sceGuDisable(5);
        self.sceGuDisable(8);
    }
    pub(crate) fn initDisplayLists(&self) {
        let edram: i32 = self.sceGeEdramGetAddr();
        self.put_i32(data::sceneLists, edram + 0x1e5000 * 1);
        self.put_i32(data::sceneLists + 4, edram + 0x1e5400 * 1);
        self.put_i32(data::mapEndLists, edram + 0x1e5800 * 1);
        self.put_i32(data::mapEndLists + 4, edram + 0x1e7800 * 1);
        self.put_i32(data::mapStartLists, edram + 0x1e9800 * 1);
        self.put_i32(data::mapStartLists + 4, edram + 0x1ea800 * 1);
        self.put_i32(data::mapDetailLists, edram + 0x1eb800 * 1);
        self.put_i32(data::mapDetailLists + 4, edram + 0x1ec800 * 1);
        self.put_i32(data::extraMapLists, edram + 0x1ed800 * 1);
        self.put_i32(data::extraMapLists + 4, edram + 0x1ee800 * 1);
        self.initFrameState();
        self.put_i32(data::listMark, 0);
        self.put_i32(data::listCursor, 0);
        self.put_i32(data::currentList, -1);
        self.clearCommandLists();
        self.initMapDrawing();
    }
    pub(crate) fn prepareSceneList(&self) {}
    pub(crate) fn resetListState(&self) {
        self.put_i32(data::listTexture, -1);
        self.invalidateListRotation();
    }
    pub(crate) fn invalidateListTexture(&self) {
        self.put_i32(data::listTexture, -1);
    }
    pub(crate) fn finishCommandList(&self, slot: i32, emitReturn: i32) -> u32 {
        let mut list: i32 = 0;
        let mut used: u32 = 0;
        let mut previous: i32 = -1;
        self.invalidateTexture();
        if self.i32(data::currentList) != slot {
            list = data::commandLists + slot * 28;
            if self.i32(list + field::CommandList_base) != 0 {
                if self.i32(data::currentList) != -1 {
                    previous = self.i32(data::currentList);
                    self.saveCommandList();
                }
                self.restoreCommandList(slot);
                if emitReturn != 0 {
                    self.emitCommand(0xb000000);
                    self.emitCommand(0);
                }
                used = ((self.i32(data::listCursor) as u32)
                    .wrapping_sub(self.i32(data::listBase) as u32) as u32)
                    .wrapping_shr(2);
                self.put_u32(data::listUsed, used);
                self.clearCommandList(list);
                if previous != -1 {
                    self.restoreCommandList(previous);
                }
            }
        } else {
            self.put_i32(data::currentList, -1);
            if emitReturn != 0 {
                self.emitCommand(0xb000000);
                self.emitCommand(0);
            }
            used = ((self.i32(data::listCursor) as u32)
                .wrapping_sub(self.i32(data::listBase) as u32) as u32)
                .wrapping_shr(2);
            self.put_u32(data::listUsed, used);
        }
        used
    }
    pub(crate) fn beginCommandList(&self, start: i32, capacity: i32, slot: i32) {
        if ((slot != self.i32(data::currentList)) || (slot == 3))
            && (self.i32(data::currentList) != -1)
        {
            self.saveCommandList();
        }
        self.put_i32(data::listBase, start);
        self.put_i32(data::listCapacity, capacity);
        self.put_i32(data::listCursor, start);
        self.put_i32(data::currentList, slot);
    }
    pub(crate) fn selectCommandList(&self, slot: i32) {
        let mut start: i32 = 0;
        let mut capacity: i32 = 0;
        let mut selected: i32 = 0;
        match slot {
            0 => {
                start = data::cameraCommands + self.i32(data::drawBuffer) * 1024;
                capacity = 256;
            }
            2 => {
                start = data::objectCommands + self.i32(data::drawBuffer) * 57344;
                capacity = 0x3800;
            }
            1 => {
                start = self.i32(data::sceneLists + self.i32(data::drawBuffer) * 4);
                capacity = 256;
            }
            3 => {}
            _ => {}
        }
        if slot == self.i32(data::currentList) {
            return;
        }
        if self.i32((data::commandLists + slot * 28) + field::CommandList_base) != 0 {
            self.restoreCommandList(slot);
        } else {
            selected = slot;
            self.beginCommandList(start, capacity, selected);
        }
    }
    pub(crate) fn clearCommandLists(&self) {
        self.memset(data::commandLists, 0, 112);
    }
    pub(crate) fn clearCommandList(&self, list: i32) {
        self.memset(list, 0, 28);
    }
    pub(crate) fn restoreCommandList(&self, slot: i32) {
        let mut list: i32 = 0;
        if slot == -1 {
            return;
        }
        if slot != 3 {
            list = data::commandLists + slot * 28;
            self.put_i32(data::listBase, self.i32(list + field::CommandList_base));
            self.put_i32(
                data::listCapacity,
                self.i32(list + field::CommandList_capacity),
            );
            self.put_u32(data::listUsed, self.u32(list + field::CommandList_used));
            self.put_i32(data::listMark, self.i32(list + field::CommandList_mark));
            self.put_i32(data::listCursor, self.i32(list + field::CommandList_cursor));
            self.put_i32(
                data::listTexture,
                self.i32(list + field::CommandList_texture),
            );
            self.put_i32(
                data::listRotation,
                self.i32(list + field::CommandList_rotation),
            );
            self.clearCommandList(list);
            self.put_i32(data::currentList, slot);
            return;
        }
    }
    pub(crate) fn saveCommandList(&self) {
        let mut list: i32 = 0;
        if self.i32(data::currentList) == 3 {
            return;
        }
        if self.i32(data::currentList) != -1 {
            list = data::commandLists + self.i32(data::currentList) * 28;
            self.put_i32(list + field::CommandList_base, self.i32(data::listBase));
            self.put_i32(
                list + field::CommandList_capacity,
                self.i32(data::listCapacity),
            );
            self.put_u32(list + field::CommandList_used, self.u32(data::listUsed));
            self.put_i32(list + field::CommandList_mark, self.i32(data::listMark));
            self.put_i32(list + field::CommandList_cursor, self.i32(data::listCursor));
            self.put_i32(
                list + field::CommandList_texture,
                self.i32(data::listTexture),
            );
            self.put_i32(
                list + field::CommandList_rotation,
                self.i32(data::listRotation),
            );
            return;
        }
    }
    pub(crate) fn reserveCommands(&self, words: u32) -> i32 {
        let start: i32 = self.i32(data::listCursor);
        {
            let place = data::listCursor;
            self.put_i32(place, self.i32(place) + (words as i32) * 4);
        };
        start
    }
    pub(crate) fn geShadeMode(&self, value: u32) {
        self.emitCommand(value | (80 as u32).wrapping_shl(24));
    }
    pub(crate) fn geDepthTest(&self, value: u32) {
        self.emitCommand(value | (222 as u32).wrapping_shl(24));
    }
    pub(crate) fn geLighting(&self, value: u32) {
        self.emitCommand(value | (23 as u32).wrapping_shl(24));
    }
    pub(crate) fn geLight0(&self, value: u32) {
        self.emitCommand(value | (24 as u32).wrapping_shl(24));
    }
    pub(crate) fn geClipping(&self, value: u32) {
        self.emitCommand(value | (28 as u32).wrapping_shl(24));
    }
    pub(crate) fn geCulling(&self, value: u32) {
        self.emitCommand(value | (29 as u32).wrapping_shl(24));
    }
    pub(crate) fn geTexturing(&self, value: u32) {
        self.emitCommand(value | (30 as u32).wrapping_shl(24));
    }
    pub(crate) fn geFog(&self, value: u32) {
        self.emitCommand(value | (31 as u32).wrapping_shl(24));
    }
    pub(crate) fn geDithering(&self, value: u32) {
        self.emitCommand(value | (32 as u32).wrapping_shl(24));
    }
    pub(crate) fn geBlending(&self, value: u32) {
        self.emitCommand(value | (33 as u32).wrapping_shl(24));
    }
    pub(crate) fn geAlphaTesting(&self, value: u32) {
        self.emitCommand(value | (34 as u32).wrapping_shl(24));
    }
    pub(crate) fn geDepthTesting(&self, value: u32) {
        self.emitCommand(value | (35 as u32).wrapping_shl(24));
    }
    pub(crate) fn geStencilTesting(&self, value: u32) {
        self.emitCommand(value | (36 as u32).wrapping_shl(24));
    }
    pub(crate) fn geTextureWrap(&self, value: u32) {
        self.emitCommand(value | (195 as u32).wrapping_shl(24));
    }
    pub(crate) fn geFrontFace(&self, value: u32) {
        self.emitCommand(value | (155 as u32).wrapping_shl(24));
    }
    pub(crate) fn geAlphaTest(&self, test: u32, reference: u32, mask: u32) {
        self.emitCommand(
            test | ((0xdb000000 | (mask as u32).wrapping_shl(16))
                | (reference as u32).wrapping_shl(8)),
        );
    }
    pub(crate) fn geDepthWrite(&self, enable: u32) {
        self.emitCommand(((1 as u32).wrapping_sub(enable) & 1) | 0xe7000000);
    }
    pub(crate) fn geTextureFilter(&self, filter: u32) {
        self.emitCommand(filter | 0xc500ff00);
        self.emitCommand(0xc2000001);
    }
    pub(crate) fn geTextureFunction(&self, function: u32, alpha: u32) {
        self.emitCommand(((alpha as u32).wrapping_shl(8) | 0xc7000000) | function);
    }
    pub(crate) fn geTextureOffset(&self, arg_u: f32, arg_v: f32) {
        let locals = self.locals(32);
        let u = locals.at(0);
        self.put_f32(u, arg_u);
        let v = locals.at(16);
        self.put_f32(v, arg_v);
        let x: i32 = u;
        let y: i32 = v;
        self.emitCommand(self.u32(x).wrapping_shr(8) | 0x4a000000);
        self.emitCommand(self.u32(y).wrapping_shr(8) | 0x4b000000);
    }
    pub(crate) fn emitBlend(&self, blend: u32, dst: u32) {
        self.emitCommand(0x21000001);
        self.emitCommand(0xdf000000 | blend);
        self.emitCommand(0xe0000000);
        self.emitCommand(0xe1000000 | dst);
    }
    pub(crate) fn geBlendMode(&self, mode: i32) {
        match mode {
            0 => {
                self.geBlending(0);
            }
            1 => {
                self.emitBlend(50, 0);
            }
            2 => {
                self.emitBlend(162, 0xffffff);
            }
            3 => {
                self.emitBlend(674, 0xffffff);
            }
            4 => {
                self.emitBlend(160, 0);
            }
            5 => {
                self.emitBlend(170, 0xffffff);
            }
            _ => {}
        }
    }
    pub(crate) fn emitCamera(&self, word: u32) {
        self.put_u32(self.i32(data::cameraCursor), word);
        {
            let place = data::cameraCursor;
            let prior_value = self.i32(place);
            self.put_i32(place, prior_value.wrapping_add(4));
        };
    }
    pub(crate) fn geViewMatrix(&self, view: i32) {
        self.emitCamera(0x3c000000);
        'cycle1: loop {
            'cycle2: loop {
                self.emitCamera(
                    self.u32((view + field::Matrix_bits) + 0).wrapping_shr(8) | 0x3d000000,
                );
                self.emitCamera(
                    self.u32((view + field::Matrix_bits) + 4).wrapping_shr(8) | 0x3d000000,
                );
                self.emitCamera(
                    self.u32((view + field::Matrix_bits) + 8).wrapping_shr(8) | 0x3d000000,
                );
                if !(0 != 0) {
                    break 'cycle2;
                }
            }
            'cycle3: loop {
                self.emitCamera(
                    self.u32(((view + field::Matrix_bits) + 16) + 0)
                        .wrapping_shr(8)
                        | 0x3d000000,
                );
                self.emitCamera(
                    self.u32(((view + field::Matrix_bits) + 16) + 4)
                        .wrapping_shr(8)
                        | 0x3d000000,
                );
                self.emitCamera(
                    self.u32(((view + field::Matrix_bits) + 16) + 8)
                        .wrapping_shr(8)
                        | 0x3d000000,
                );
                if !(0 != 0) {
                    break 'cycle3;
                }
            }
            'cycle4: loop {
                self.emitCamera(
                    self.u32(((view + field::Matrix_bits) + 32) + 0)
                        .wrapping_shr(8)
                        | 0x3d000000,
                );
                self.emitCamera(
                    self.u32(((view + field::Matrix_bits) + 32) + 4)
                        .wrapping_shr(8)
                        | 0x3d000000,
                );
                self.emitCamera(
                    self.u32(((view + field::Matrix_bits) + 32) + 8)
                        .wrapping_shr(8)
                        | 0x3d000000,
                );
                if !(0 != 0) {
                    break 'cycle4;
                }
            }
            'cycle5: loop {
                self.emitCamera(
                    self.u32(((view + field::Matrix_bits) + 48) + 0)
                        .wrapping_shr(8)
                        | 0x3d000000,
                );
                self.emitCamera(
                    self.u32(((view + field::Matrix_bits) + 48) + 4)
                        .wrapping_shr(8)
                        | 0x3d000000,
                );
                self.emitCamera(
                    self.u32(((view + field::Matrix_bits) + 48) + 8)
                        .wrapping_shr(8)
                        | 0x3d000000,
                );
                if !(0 != 0) {
                    break 'cycle5;
                }
            }
            if !(0 != 0) {
                break 'cycle1;
            }
        }
    }
    pub(crate) fn geProjectionMatrix(&self, projection: i32) {
        let mut i: u32 = 0;
        self.emitCamera(0x3e000000);
        i = 0;
        'cycle1: while i < 16 {
            self.emitCamera(
                self.u32((projection + field::Matrix_bits) + (i as i32) * 4)
                    .wrapping_shr(8)
                    | 0x3f000000,
            );
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn geAmbientColor(&self, alpha: u32, red: u32, blue: u32, green: u32) {
        self.emitCamera(
            (red & 255)
                | ((((blue & 255) as u32).wrapping_shl(16) | 0x5c000000)
                    | ((green & 255) as u32).wrapping_shl(8)),
        );
        self.emitCamera((alpha & 255) | 0x5d000000);
    }
    pub(crate) fn geFogRange(&self, nearZ: f32, arg_farZ: f32, color: u32) {
        self.display.fog.set((nearZ, arg_farZ, color));
        let locals = self.locals(32);
        let farZ = locals.at(0);
        self.put_f32(farZ, arg_farZ);
        let scale = locals.at(16);
        self.put_f32(scale, 1.0f32 / (self.f32(farZ) - nearZ));
        self.emitCamera((color & 0xffffff) | 0xcf000000);
        self.emitCamera(self.u32(farZ).wrapping_shr(8) | 0xcd000000);
        self.emitCamera(self.u32(scale).wrapping_shr(8) | 0xce000000);
    }
    pub(crate) fn geWorldMatrix(&self, world: i32) {
        self.emitCommand(0x3a000000);
        'cycle1: loop {
            'cycle2: loop {
                self.emitCommand(
                    self.u32((world + field::Matrix_bits) + 0).wrapping_shr(8) | 0x3b000000,
                );
                self.emitCommand(
                    self.u32((world + field::Matrix_bits) + 4).wrapping_shr(8) | 0x3b000000,
                );
                self.emitCommand(
                    self.u32((world + field::Matrix_bits) + 8).wrapping_shr(8) | 0x3b000000,
                );
                if !(0 != 0) {
                    break 'cycle2;
                }
            }
            'cycle3: loop {
                self.emitCommand(
                    self.u32(((world + field::Matrix_bits) + 16) + 0)
                        .wrapping_shr(8)
                        | 0x3b000000,
                );
                self.emitCommand(
                    self.u32(((world + field::Matrix_bits) + 16) + 4)
                        .wrapping_shr(8)
                        | 0x3b000000,
                );
                self.emitCommand(
                    self.u32(((world + field::Matrix_bits) + 16) + 8)
                        .wrapping_shr(8)
                        | 0x3b000000,
                );
                if !(0 != 0) {
                    break 'cycle3;
                }
            }
            'cycle4: loop {
                self.emitCommand(
                    self.u32(((world + field::Matrix_bits) + 32) + 0)
                        .wrapping_shr(8)
                        | 0x3b000000,
                );
                self.emitCommand(
                    self.u32(((world + field::Matrix_bits) + 32) + 4)
                        .wrapping_shr(8)
                        | 0x3b000000,
                );
                self.emitCommand(
                    self.u32(((world + field::Matrix_bits) + 32) + 8)
                        .wrapping_shr(8)
                        | 0x3b000000,
                );
                if !(0 != 0) {
                    break 'cycle4;
                }
            }
            'cycle5: loop {
                self.emitCommand(
                    self.u32(((world + field::Matrix_bits) + 48) + 0)
                        .wrapping_shr(8)
                        | 0x3b000000,
                );
                self.emitCommand(
                    self.u32(((world + field::Matrix_bits) + 48) + 4)
                        .wrapping_shr(8)
                        | 0x3b000000,
                );
                self.emitCommand(
                    self.u32(((world + field::Matrix_bits) + 48) + 8)
                        .wrapping_shr(8)
                        | 0x3b000000,
                );
                if !(0 != 0) {
                    break 'cycle5;
                }
            }
            if !(0 != 0) {
                break 'cycle1;
            }
        }
    }
    pub(crate) fn geWorldTranslation(&self, position: i32) {
        self.emitCommand(0x3a000009);
        'cycle1: loop {
            self.emitCommand(self.u32(position + 0).wrapping_shr(8) | 0x3b000000);
            self.emitCommand(self.u32(position + 4).wrapping_shr(8) | 0x3b000000);
            self.emitCommand(self.u32(position + 8).wrapping_shr(8) | 0x3b000000);
            if !(0 != 0) {
                break 'cycle1;
            }
        }
    }
    pub(crate) fn appendTranslation(&self, commands: i32) {
        self.memcpy(self.i32(data::listCursor), commands, 16);
        {
            let place = data::listCursor;
            self.put_i32(place, self.i32(place) + 16);
        };
    }
    pub(crate) fn geWorldX(&self, command: u32) {
        self.emitCommand(0x3a000009);
        self.emitCommand(command);
    }
    pub(crate) fn geWorldY(&self, height: i32) {
        self.emitCommand(0x3a00000a);
        self.emitCommand(self.u32(height).wrapping_shr(8) | 0x3b000000);
    }
    pub(crate) fn geWorldZ(&self, command: u32) {
        self.emitCommand(0x3a00000b);
        self.emitCommand(command);
    }
    pub(crate) fn makeTranslation(&self, commands: i32, position: i32) {
        self.put_u32(commands + 0, 0x3a000009);
        self.put_u32(
            commands + 4,
            self.u32(position + 0).wrapping_shr(8) | 0x3b000000,
        );
        self.put_u32(
            commands + 8,
            self.u32(position + 4).wrapping_shr(8) | 0x3b000000,
        );
        self.put_u32(
            commands + 12,
            self.u32(position + 8).wrapping_shr(8) | 0x3b000000,
        );
    }
    pub(crate) fn makeBoneMatrix(&self, mut commands: i32, matrix: i32) {
        'cycle1: loop {
            'cycle2: loop {
                self.put_u32(
                    {
                        let prior_value = commands;
                        commands = prior_value.wrapping_add(4);
                        prior_value
                    },
                    self.u32((matrix + field::Matrix_bits) + 0).wrapping_shr(8) | 0x2b000000,
                );
                self.put_u32(
                    {
                        let prior_value = commands;
                        commands = prior_value.wrapping_add(4);
                        prior_value
                    },
                    self.u32((matrix + field::Matrix_bits) + 4).wrapping_shr(8) | 0x2b000000,
                );
                self.put_u32(
                    {
                        let prior_value = commands;
                        commands = prior_value.wrapping_add(4);
                        prior_value
                    },
                    self.u32((matrix + field::Matrix_bits) + 8).wrapping_shr(8) | 0x2b000000,
                );
                if !(0 != 0) {
                    break 'cycle2;
                }
            }
            'cycle3: loop {
                self.put_u32(
                    {
                        let prior_value = commands;
                        commands = prior_value.wrapping_add(4);
                        prior_value
                    },
                    self.u32(((matrix + field::Matrix_bits) + 16) + 0)
                        .wrapping_shr(8)
                        | 0x2b000000,
                );
                self.put_u32(
                    {
                        let prior_value = commands;
                        commands = prior_value.wrapping_add(4);
                        prior_value
                    },
                    self.u32(((matrix + field::Matrix_bits) + 16) + 4)
                        .wrapping_shr(8)
                        | 0x2b000000,
                );
                self.put_u32(
                    {
                        let prior_value = commands;
                        commands = prior_value.wrapping_add(4);
                        prior_value
                    },
                    self.u32(((matrix + field::Matrix_bits) + 16) + 8)
                        .wrapping_shr(8)
                        | 0x2b000000,
                );
                if !(0 != 0) {
                    break 'cycle3;
                }
            }
            'cycle4: loop {
                self.put_u32(
                    {
                        let prior_value = commands;
                        commands = prior_value.wrapping_add(4);
                        prior_value
                    },
                    self.u32(((matrix + field::Matrix_bits) + 32) + 0)
                        .wrapping_shr(8)
                        | 0x2b000000,
                );
                self.put_u32(
                    {
                        let prior_value = commands;
                        commands = prior_value.wrapping_add(4);
                        prior_value
                    },
                    self.u32(((matrix + field::Matrix_bits) + 32) + 4)
                        .wrapping_shr(8)
                        | 0x2b000000,
                );
                self.put_u32(
                    {
                        let prior_value = commands;
                        commands = prior_value.wrapping_add(4);
                        prior_value
                    },
                    self.u32(((matrix + field::Matrix_bits) + 32) + 8)
                        .wrapping_shr(8)
                        | 0x2b000000,
                );
                if !(0 != 0) {
                    break 'cycle4;
                }
            }
            'cycle5: loop {
                self.put_u32(
                    {
                        let prior_value = commands;
                        commands = prior_value.wrapping_add(4);
                        prior_value
                    },
                    self.u32(((matrix + field::Matrix_bits) + 48) + 0)
                        .wrapping_shr(8)
                        | 0x2b000000,
                );
                self.put_u32(
                    {
                        let prior_value = commands;
                        commands = prior_value.wrapping_add(4);
                        prior_value
                    },
                    self.u32(((matrix + field::Matrix_bits) + 48) + 4)
                        .wrapping_shr(8)
                        | 0x2b000000,
                );
                self.put_u32(
                    {
                        let prior_value = commands;
                        commands = prior_value.wrapping_add(4);
                        prior_value
                    },
                    self.u32(((matrix + field::Matrix_bits) + 48) + 8)
                        .wrapping_shr(8)
                        | 0x2b000000,
                );
                if !(0 != 0) {
                    break 'cycle5;
                }
            }
            if !(0 != 0) {
                break 'cycle1;
            }
        }
        self.put_u32(commands, 0xb000000);
    }
    pub(crate) fn geMaterialDiffuse(&self, color: u32) {
        self.emitCommand((color & 0xffffff) | 0x56000000);
    }
    pub(crate) fn geMaterialAmbient(&self, color: u32) {
        self.emitCommand((color & 0xffffff) | 0x55000000);
        self.emitCommand((color as u32).wrapping_shr(24) | 0x58000000);
    }
    pub(crate) fn geMaterialAlpha(&self, alpha: u32) {
        self.emitCommand((alpha & 255) | 0x58000000);
    }
    pub(crate) fn geSpecularPower(&self, arg_power: f32) {
        let locals = self.locals(16);
        let power = locals.at(0);
        self.put_f32(power, arg_power);
        self.emitCommand(self.u32(power) | 0x5b000000);
    }
    pub(crate) fn geDrawIndexed(
        &self,
        vertices: i32,
        indices: i32,
        count: u16,
        primitive: u32,
        format: u32,
    ) -> i32 {
        self.emitCommand((format & 0xffffff) | 0x12000000);
        self.emitCommand((((vertices as u32) & 0xff000000) as u32).wrapping_shr(8) | 0x10000000);
        self.emitCommand(((vertices as u32) & 0xffffff) | 0x1000000);
        self.emitCommand((((indices as u32) & 0xff000000) as u32).wrapping_shr(8) | 0x10000000);
        self.emitCommand(((indices as u32) & 0xffffff) | 0x2000000);
        self.emitCommand(((primitive as u32).wrapping_shl(16) | (count as u32)) | 0x4000000);
        count as i32
    }
    pub(crate) fn geDraw(&self, vertices: i32, count: u16, primitive: u32, format: u32) -> i32 {
        self.emitCommand((format & 0xffffff) | 0x12000000);
        self.emitCommand((((vertices as u32) & 0xff000000) as u32).wrapping_shr(8) | 0x10000000);
        self.emitCommand(((vertices as u32) & 0xffffff) | 0x1000000);
        self.emitCommand(((primitive as u32).wrapping_shl(16) | (count as u32)) | 0x4000000);
        self.emitCommand(0xff000000);
        count as i32
    }
    pub(crate) fn geDrawTriangles(&self, packet: i32, count: u16) -> i32 {
        let mut draw: u32 = 0;
        self.memcpy(self.i32(data::listCursor), packet, 16);
        draw = ((3 as i32).wrapping_shl(16) | (count as i32)) as u32;
        self.put_u32(self.i32(data::listCursor) + 12, draw | 0x4000000);
        {
            let place = data::listCursor;
            self.put_i32(place, self.i32(place) + 16);
        };
        count as i32
    }
    pub(crate) fn geDrawTriangleRange(&self, packet: i32, count: u16, offset: u16) -> i32 {
        let mut draw: u32 = 0;
        self.memcpy(self.i32(data::listCursor), packet, 16);
        self.put_u32(
            self.i32(data::listCursor) + 4,
            (((((packet + (offset as i32) * 1) + 16) as u32) & 0xff000000) as u32).wrapping_shr(8)
                | 0x10000000,
        );
        self.put_u32(
            self.i32(data::listCursor) + 8,
            ((((packet + (offset as i32) * 1) + 16) as u32) & 0xffffff) | 0x1000000,
        );
        draw = ((3 as i32).wrapping_shl(16) | (count as i32)) as u32;
        self.put_u32(self.i32(data::listCursor) + 12, draw | 0x4000000);
        {
            let place = data::listCursor;
            self.put_i32(place, self.i32(place) + 16);
        };
        count as i32
    }
    pub(crate) fn geDrawGroups(&self, packet: i32, groups: u16, count: u32, stride: u32) -> i32 {
        let mut i: i32 = 0;
        let mut groupSize: u32 = 0;
        let mut primitive: u32 = 0;
        self.memcpy(self.i32(data::listCursor), packet, 16);
        primitive = self.u32(self.i32(data::listCursor) + 12).wrapping_shr(16);
        {
            let place = data::listCursor;
            let prior_value = self.i32(place);
            self.put_i32(place, prior_value.wrapping_add(4));
        };
        groupSize = (stride as u32).wrapping_mul(count);
        i = 0;
        'cycle1: while i < (groups as i32) {
            self.put_u32(
                self.i32(data::listCursor) + 0,
                ((((packet + 16) as u32) & 0xff000000) as u32).wrapping_shr(8) | 0x10000000,
            );
            self.put_u32(
                self.i32(data::listCursor) + 4,
                (((packet + 16) as u32).wrapping_add((groupSize as u32).wrapping_mul(i as u32))
                    & 0xffffff)
                    | 0x1000000,
            );
            self.put_u32(
                self.i32(data::listCursor) + 8,
                ((primitive as u32).wrapping_shl(16) | count) | 0x4000000,
            );
            {
                let place = data::listCursor;
                self.put_i32(place, self.i32(place) + 12);
            };
            i = i.wrapping_add(1);
        }
        groups as i32
    }
    pub(crate) fn geTileTexture(&self, id: i32) {
        if self.i32(data::listTexture) != id {
            self.emitCommand(
                ((((self.i32(data::tileTextureLists) + (id - 587) * 32) as u32) & 0xff000000)
                    as u32)
                    .wrapping_shr(8)
                    | 0x10000000,
            );
            self.emitCommand(
                (((self.i32(data::tileTextureLists) + (id - 587) * 32) as u32) & 0xffffff)
                    | 0xa000000,
            );
            self.put_i32(data::listTexture, id);
            return;
        }
    }
    pub(crate) fn geObjectTexture(&self, id: i32) {
        if self.i32(data::listTexture) != id {
            self.emitCommand(
                ((((self.i32(data::objectTextureLists) + (id - 287) * 32) as u32) & 0xff000000)
                    as u32)
                    .wrapping_shr(8)
                    | 0x10000000,
            );
            self.emitCommand(
                (((self.i32(data::objectTextureLists) + (id - 287) * 32) as u32) & 0xffffff)
                    | 0xa000000,
            );
            self.put_i32(data::listTexture, id);
            return;
        }
    }
    pub(crate) fn geBindTexture(&self, id: i32) {
        let mut texture: i32 = 0;
        let mut palette: i32 = 0;
        let mut pixels: i32 = 0;
        if self.i32(data::listTexture) != id {
            texture = self.model_texture(id);
            palette = texture + self.i32(texture + field::Texture_paletteOffset) * 1;
            pixels = texture + self.i32(texture + field::Texture_pixelOffset) * 1;
            self.emitCommand(((palette as u32) & 0xffffff) | 0xb0000000);
            self.emitCommand((((palette as u32) & 0xff000000) as u32).wrapping_shr(8) | 0xb1000000);
            self.emitCommand(0xc4000020);
            self.emitCommand(((pixels as u32) & 0xffffff) | 0xa0000000);
            self.emitCommand(
                ((((pixels as u32) & 0xff000000) as u32).wrapping_shr(8)
                    | (self.u16(texture + field::Texture_width) as u32))
                    | 0xa8000000,
            );
            self.emitCommand(
                (((self.u8(texture + field::Texture_heightShift) as i32).wrapping_shl(8) as u32)
                    | 0xb8000000)
                    | (self.u8(texture + field::Texture_widthShift) as u32),
            );
            self.emitCommand(0xcb000000);
            self.put_i32(data::listTexture, id);
            return;
        }
    }
    pub(crate) fn buildTextureLists(&self) {
        let mut i: i32 = 0;
        let mut texture: i32 = 0;
        let mut list: i32 = 0;
        let mut size: u32 = 0;
        let mut shift: u32 = 0;
        let mut width: u32 = 0;
        let mut height: u32 = 0;
        let mut palette: i32 = 0;
        let mut pixels: i32 = 0;
        let edram: i32 = self.sceGeEdramGetAddr();
        self.put_i32(data::tileTextureLists, edram + 0x1f0000 * 1);
        i = 587;
        'cycle1: while i < 843 {
            texture = self.getTexture(i);
            if texture != 0 {
                'cycle2: loop {
                    list = self.i32(data::tileTextureLists) + (i - 587) * 32;
                    palette = texture + self.i32(texture + field::Texture_paletteOffset) * 1;
                    pixels = texture + self.i32(texture + field::Texture_pixelOffset) * 1;
                    size = self.u16(texture + field::Texture_width) as u32;
                    shift = 0;
                    'cycle3: while !((size & 1) != 0) {
                        size = (size as u32).wrapping_shr(1);
                        shift = shift.wrapping_add(1);
                    }
                    width = shift;
                    size = self.u16(texture + field::Texture_height) as u32;
                    shift = 0;
                    'cycle4: while !((size & 1) != 0) {
                        size = (size as u32).wrapping_shr(1);
                        shift = shift.wrapping_add(1);
                    }
                    height = shift;
                    self.put_u32(list + 0, ((palette as u32) & 0xffffff) | 0xb0000000);
                    self.put_u32(
                        list + 4,
                        (((palette as u32) & 0xff000000) as u32).wrapping_shr(8) | 0xb1000000,
                    );
                    self.put_u32(list + 8, 0xc4000020);
                    self.put_u32(list + 12, ((pixels as u32) & 0xffffff) | 0xa0000000);
                    self.put_u32(
                        list + 16,
                        ((((pixels as u32) & 0xff000000) as u32).wrapping_shr(8)
                            | (self.u16(texture + field::Texture_width) as u32))
                            | 0xa8000000,
                    );
                    self.put_u32(
                        list + 20,
                        ((height as u32).wrapping_shl(8) | 0xb8000000) | width,
                    );
                    self.put_u32(list + 24, 0xcb000000);
                    self.put_u32(list + 28, 0xb000000);
                    if !(0 != 0) {
                        break 'cycle2;
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        self.put_i32(data::objectTextureLists, edram + 0x1f2000 * 1);
        i = 287;
        'cycle5: while i < 587 {
            texture = self.getTexture(i);
            if texture != 0 {
                'cycle6: loop {
                    list = self.i32(data::objectTextureLists) + (i - 287) * 32;
                    palette = texture + self.i32(texture + field::Texture_paletteOffset) * 1;
                    pixels = texture + self.i32(texture + field::Texture_pixelOffset) * 1;
                    size = self.u16(texture + field::Texture_width) as u32;
                    shift = 0;
                    'cycle7: while !((size & 1) != 0) {
                        size = (size as u32).wrapping_shr(1);
                        shift = shift.wrapping_add(1);
                    }
                    width = shift;
                    size = self.u16(texture + field::Texture_height) as u32;
                    shift = 0;
                    'cycle8: while !((size & 1) != 0) {
                        size = (size as u32).wrapping_shr(1);
                        shift = shift.wrapping_add(1);
                    }
                    height = shift;
                    self.put_u32(list + 0, ((palette as u32) & 0xffffff) | 0xb0000000);
                    self.put_u32(
                        list + 4,
                        (((palette as u32) & 0xff000000) as u32).wrapping_shr(8) | 0xb1000000,
                    );
                    self.put_u32(list + 8, 0xc4000020);
                    self.put_u32(list + 12, ((pixels as u32) & 0xffffff) | 0xa0000000);
                    self.put_u32(
                        list + 16,
                        ((((pixels as u32) & 0xff000000) as u32).wrapping_shr(8)
                            | (self.u16(texture + field::Texture_width) as u32))
                            | 0xa8000000,
                    );
                    self.put_u32(
                        list + 20,
                        ((height as u32).wrapping_shl(8) | 0xb8000000) | width,
                    );
                    self.put_u32(list + 24, 0xcb000000);
                    self.put_u32(list + 28, 0xb000000);
                    if !(0 != 0) {
                        break 'cycle6;
                    }
                }
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn buildRotationLists(&self) {
        let locals = self.locals(16);
        let mut edram: i32 = 0;
        let rotation = locals.at(0);
        let mut i: i32 = 0;
        let mut n: i32 = 0;
        let mut values: i32 = 0;
        edram = self.sceGeEdramGetAddr();
        self.put_i32(data::partialRotationLists, edram + 0x1f5200 * 1);
        self.put_i32(data::partialRotationLists + 4, edram + 0x1f5240 * 1);
        self.put_i32(data::partialRotationLists + 8, edram + 0x1f5280 * 1);
        self.put_i32(data::partialRotationLists + 12, edram + 0x1f52c0 * 1);
        self.put_i32(data::rotationLists, edram + 0x1f5300 * 1);
        self.put_i32(data::rotationLists + 4, edram + 0x1f5340 * 1);
        self.put_i32(data::rotationLists + 8, edram + 0x1f5380 * 1);
        self.put_i32(data::rotationLists + 12, edram + 0x1f53c0 * 1);
        values = rotation;
        i = 0;
        'cycle1: while i < 4 {
            self.put_f32(
                rotation + 0,
                (((3.1415927410125732f32 * (i as f32)) / 2.0f32) as f32).cos(),
            );
            self.put_f32(
                rotation + 4,
                -(((3.1415927410125732f32 * (i as f32)) / 2.0f32) as f32).sin(),
            );
            self.put_f32(rotation + 8, self.f32(rotation + 0));
            self.put_f32(rotation + 12, -1.0f32 * self.f32(rotation + 4));
            n = 0;
            self.put_u32(
                self.i32(data::partialRotationLists + i * 4) + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3a000000,
            );
            self.put_u32(
                self.i32(data::partialRotationLists + i * 4) + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                self.u32(values + 0).wrapping_shr(8) | 0x3b000000,
            );
            self.put_u32(
                self.i32(data::partialRotationLists + i * 4) + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b000000,
            );
            self.put_u32(
                self.i32(data::partialRotationLists + i * 4) + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                self.u32(values + 4).wrapping_shr(8) | 0x3b000000,
            );
            self.put_u32(
                self.i32(data::partialRotationLists + i * 4) + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3a000006,
            );
            self.put_u32(
                self.i32(data::partialRotationLists + i * 4) + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                self.u32(values + 12).wrapping_shr(8) | 0x3b000000,
            );
            self.put_u32(
                self.i32(data::partialRotationLists + i * 4) + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b000000,
            );
            self.put_u32(
                self.i32(data::partialRotationLists + i * 4) + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                self.u32(values + 8).wrapping_shr(8) | 0x3b000000,
            );
            self.put_u32(
                self.i32(data::partialRotationLists + i * 4) + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0xb000000,
            );
            n = 0;
            self.put_u32(
                self.i32(data::rotationLists + i * 4) + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3a000000,
            );
            self.put_u32(
                self.i32(data::rotationLists + i * 4) + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                self.u32(values + 0).wrapping_shr(8) | 0x3b000000,
            );
            self.put_u32(
                self.i32(data::rotationLists + i * 4) + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b000000,
            );
            self.put_u32(
                self.i32(data::rotationLists + i * 4) + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                self.u32(values + 4).wrapping_shr(8) | 0x3b000000,
            );
            self.put_u32(
                self.i32(data::rotationLists + i * 4) + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b000000,
            );
            self.put_u32(
                self.i32(data::rotationLists + i * 4) + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b3f8000,
            );
            self.put_u32(
                self.i32(data::rotationLists + i * 4) + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b000000,
            );
            self.put_u32(
                self.i32(data::rotationLists + i * 4) + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                self.u32(values + 12).wrapping_shr(8) | 0x3b000000,
            );
            self.put_u32(
                self.i32(data::rotationLists + i * 4) + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0x3b000000,
            );
            self.put_u32(
                self.i32(data::rotationLists + i * 4) + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                self.u32(values + 8).wrapping_shr(8) | 0x3b000000,
            );
            self.put_u32(
                self.i32(data::rotationLists + i * 4) + {
                    let prior_value = n;
                    n = prior_value.wrapping_add(1);
                    prior_value
                } * 4,
                0xb000000,
            );
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn geTileRotation(&self, rotation: i32) {
        self.geRotation(rotation);
    }
    pub(crate) fn geRotation(&self, rotation: i32) {
        self.emitCommand(
            (((self.i32(data::rotationLists + rotation * 4) as u32) & 0xff000000) as u32)
                .wrapping_shr(8)
                | 0x10000000,
        );
        self.emitCommand(
            ((self.i32(data::rotationLists + rotation * 4) as u32) & 0xffffff) | 0xa000000,
        );
        self.put_i32(data::listRotation, rotation);
    }
    pub(crate) fn invalidateListRotation(&self) {
        self.put_i32(data::listRotation, -1);
    }
    pub(crate) fn beginObjectList(&self) {
        self.selectCommandList(2);
    }
    pub(crate) fn endObjectList(&self) {
        self.finishCommandList(2, 1);
    }
    pub(crate) fn clearBoneIds(&self) {
        let mut i: i32 = 0;
        'cycle1: while i < 8 {
            self.put_i32(data::boneIds + i * 4, -1);
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn geBone(&self, slot: i32, id: i32, commands: i32) {
        if id != self.i32(data::boneIds + slot * 4) {
            self.emitCommand((((slot * 12) & 0xffffff) | 0x2a000000) as u32);
            self.emitCommand(
                (((commands as u32) & 0xff000000) as u32).wrapping_shr(8) | 0x10000000,
            );
            self.emitCommand(((commands as u32) & 0xffffff) | 0xa000000);
            self.put_i32(data::boneIds + slot * 4, id);
            return;
        }
    }
    pub(crate) fn buildMapLists(&self) {
        self.buildTextureLists();
        self.buildRotationLists();
    }
}
