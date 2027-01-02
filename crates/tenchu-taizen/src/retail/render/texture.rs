use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn initTextures(&self) {
        let mut i: i32 = 0;
        'cycle1: while i < 868 {
            self.put_i32(data::textures + i * 4, 0);
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn resetTextureCache(&self) {
        self.put_i32(data::boundTexture, -1);
    }
    pub(crate) fn invalidateTexture(&self) {
        self.put_i32(data::boundTexture, -1);
    }
    pub(crate) fn loadTexture(
        &self,
        id: i32,
        file: i32,
        offset: i32,
        size: i32,
        type_: i32,
        done: i32,
    ) {
        let mut load: i32 = 0;
        if id >= 868 {
            return;
        }
        if self.i32(data::textures + id * 4) != 0 {
            self.put_i32(done, 1);
            return;
        }
        load = self.createTask(
            data::updateTextureLoad,
            0x7fbc,
            100,
            0,
            2,
            data::textureTaskName,
            0,
            0,
            0,
        );
        self.put_i32(load + field::TextureLoad_step, 0);
        self.put_i32(load + field::TextureLoad_id, id);
        self.put_i32(load + field::TextureLoad_file, file);
        self.put_i32(load + field::TextureLoad_offset, offset);
        self.put_i32(load + field::TextureLoad_size, (size + 63) & !63);
        self.put_i32(load + field::TextureLoad_type, type_);
        self.put_i32(load + field::TextureLoad_done, done);
        self.put_i32(self.i32(load + field::TextureLoad_done), 0);
        self.put_i32(load + field::TextureLoad_ready, 0);
        self.put_i32(
            load + field::TextureLoad_buffer,
            self.gameAlloc(self.i32(load + field::TextureLoad_size), 2),
        );
    }
    pub(crate) fn updateTextureLoad(&self, task: i32) {
        let load: i32 = task;
        match self.i32(load + field::TextureLoad_step) {
            0 => {
                if 0 < self.requestRead(
                    self.i32(load + field::TextureLoad_file),
                    self.i32(load + field::TextureLoad_buffer),
                    self.i32(load + field::TextureLoad_offset),
                    self.i32(load + field::TextureLoad_size),
                    load + field::TextureLoad_ready,
                ) {
                    self.put_i32(
                        load + field::TextureLoad_step,
                        self.i32(load + field::TextureLoad_step).wrapping_add(1),
                    );
                }
            }
            1 => {
                if self.i32(load + field::TextureLoad_ready) != 0 {
                    self.put_i32(
                        data::textures + self.i32(load + field::TextureLoad_id) * 4,
                        self.i32(load + field::TextureLoad_buffer),
                    );
                    self.put_u8(
                        self.i32(data::textures + self.i32(load + field::TextureLoad_id) * 4)
                            + field::Texture_storage,
                        1,
                    );
                    self.put_i32(self.i32(load + field::TextureLoad_done), 1);
                    self.endTask(load + field::TextureLoad_task);
                }
            }
            _ => {}
        }
    }
    pub(crate) fn loadTextureGroup(&self, entries: i32, file: i32, done: i32) {
        let mut i: i32 = 0;
        let mut load: i32 = 0;
        if self.i32(data::textures + self.i32(entries + field::TextureEntry_id) * 4) != 0 {
            self.put_i32(done, 1);
            return;
        }
        load = self.createTask(
            data::updateTextureGroup,
            0x7fbc,
            92,
            0,
            2,
            data::groupTaskName,
            0,
            0,
            0,
        );
        self.put_i32(load + field::TextureGroupLoad_step, 0);
        self.put_i32(load + field::TextureGroupLoad_entries, entries);
        self.put_i32(load + field::TextureGroupLoad_file, file);
        self.put_i32(load + field::TextureGroupLoad_done, done);
        self.put_i32(self.i32(load + field::TextureGroupLoad_done), 0);
        self.put_i32(load + field::TextureGroupLoad_ready, 0);
        self.put_i32(load + field::TextureGroupLoad_buffer, 0);
        self.put_i32(load + field::TextureGroupLoad_size, 0);
        i = 0;
        'cycle1: while self.i32(
            (self.i32(load + field::TextureGroupLoad_entries) + i * 16) + field::TextureEntry_type,
        ) != -1
        {
            {
                let place = load + field::TextureGroupLoad_size;
                self.put_i32(
                    place,
                    self.i32(place) + self.i32((entries + i * 16) + field::TextureEntry_size),
                );
            };
            i = i.wrapping_add(1);
        }
        self.put_i32(
            load + field::TextureGroupLoad_buffer,
            self.gameAlloc(self.i32(load + field::TextureGroupLoad_size), 2),
        );
    }
    pub(crate) fn updateTextureGroup(&self, task: i32) {
        let mut i: i32 = 0;
        let load: i32 = task;
        match self.i32(load + field::TextureGroupLoad_step) {
            0 => {
                if 0 < self.requestRead(
                    self.i32(load + field::TextureGroupLoad_file),
                    self.i32(load + field::TextureGroupLoad_buffer),
                    self.i32(
                        self.i32(load + field::TextureGroupLoad_entries)
                            + field::TextureEntry_offset,
                    ),
                    self.i32(load + field::TextureGroupLoad_size),
                    load + field::TextureGroupLoad_ready,
                ) {
                    self.put_i32(
                        load + field::TextureGroupLoad_step,
                        self.i32(load + field::TextureGroupLoad_step)
                            .wrapping_add(1),
                    );
                }
            }
            1 => {
                if self.i32(load + field::TextureGroupLoad_ready) != 0 {
                    i = 0;
                    'cycle2: while self.i32(
                        (self.i32(load + field::TextureGroupLoad_entries) + i * 16)
                            + field::TextureEntry_type,
                    ) != -1
                    {
                        if self.i32(
                            data::textures
                                + self.i32(
                                    (self.i32(load + field::TextureGroupLoad_entries) + i * 16)
                                        + field::TextureEntry_id,
                                ) * 4,
                        ) == 0
                        {
                            self.put_i32(
                                data::textures
                                    + self.i32(
                                        (self.i32(load + field::TextureGroupLoad_entries) + i * 16)
                                            + field::TextureEntry_id,
                                    ) * 4,
                                (self.i32(load + field::TextureGroupLoad_buffer)
                                    + self.i32(
                                        (self.i32(load + field::TextureGroupLoad_entries) + i * 16)
                                            + field::TextureEntry_offset,
                                    ) * 1)
                                    - self.i32(
                                        self.i32(load + field::TextureGroupLoad_entries)
                                            + field::TextureEntry_offset,
                                    ) * 1,
                            );
                            self.put_u8(
                                self.i32(
                                    data::textures
                                        + self.i32(
                                            (self.i32(load + field::TextureGroupLoad_entries)
                                                + i * 16)
                                                + field::TextureEntry_id,
                                        ) * 4,
                                ) + field::Texture_storage,
                                3,
                            );
                        }
                        i = i.wrapping_add(1);
                    }
                    self.put_i32(self.i32(load + field::TextureGroupLoad_done), 1);
                    self.endTask(load + field::TextureGroupLoad_task);
                }
            }
            _ => {}
        }
    }
    pub(crate) fn freeTexture(&self, id: i32) {
        if (id < 868) && (self.i32(data::textures + id * 4) != 0) {
            self.gameFree(self.i32(data::textures + id * 4));
            self.put_i32(data::textures + id * 4, 0);
        }
    }
    pub(crate) fn freeTextureGroup(&self, entries: i32) {
        let mut i: i32 = 0;
        if self.i32(data::textures + self.i32(entries + field::TextureEntry_id) * 4) != 0 {
            self.gameFree(
                self.i32(data::textures + self.i32(entries + field::TextureEntry_id) * 4),
            );
            i = 0;
            'cycle1: while self.i32((entries + i * 16) + field::TextureEntry_type) != -1 {
                if self
                    .i32(data::textures + self.i32((entries + i * 16) + field::TextureEntry_id) * 4)
                    != 0
                {
                    self.put_i32(
                        data::textures + self.i32((entries + i * 16) + field::TextureEntry_id) * 4,
                        0,
                    );
                }
                i = i.wrapping_add(1);
            }
        }
    }
    pub(crate) fn bindBlank(&self) {
        self.sceGuClutMode(3, 0, 255, 0);
        self.sceGuClutLoad(1, data::blankColors);
        self.sceGuTexMode(5, 0, 0, 1);
        self.sceGuTexImage(0, 1, 1, 16, data::blankPixels);
    }
    pub(crate) fn bindImage(&self, texture: i32, format: i32) {
        self.sceGuTexMode(format, 0, 0, 1);
        self.sceGuTexImage(
            0,
            self.u16(texture + field::Texture_width) as i32,
            self.u16(texture + field::Texture_height) as i32,
            self.u16(texture + field::Texture_width) as i32,
            texture + self.i32(texture + field::Texture_pixelOffset) * 1,
        );
    }
    pub(crate) fn bindTexture(&self, id: i32) {
        let texture: i32 = self.i32(data::textures + id * 4);
        if self.i32(data::boundTexture) == id {
            return;
        }
        self.put_i32(data::boundTexture, id);
        if id >= 868 {
            self.bindBlank();
            return;
        }
        if !(texture != 0) {
            self.bindBlank();
            return;
        }
        if (self.u8(texture + field::Texture_format) as i32) == 4 {
            self.sceGuClutMode(3, 0, 255, 0);
            self.sceGuClutLoad(
                2,
                texture + self.i32(texture + field::Texture_paletteOffset) * 1,
            );
            self.bindImage(texture, 4);
        } else if (self.u8(texture + field::Texture_format) as i32) == 5 {
            self.sceGuClutMode(3, 0, 255, 0);
            self.sceGuClutLoad(
                32,
                texture + self.i32(texture + field::Texture_paletteOffset) * 1,
            );
            self.bindImage(texture, 5);
        } else if (self.u8(texture + field::Texture_format) as i32) == 3 {
            self.bindImage(texture, 3);
        }
    }
    pub(crate) fn getTexture(&self, id: i32) -> i32 {
        if id >= 868 {
            return 0;
        }
        if self.i32(data::textures + id * 4) == 0 {
            0
        } else {
            self.i32(data::textures + id * 4)
        }
    }
    pub(crate) fn initFont(&self) {
        let mut i: i32 = 0;
        let source: i32 = data::embeddedFont;
        self.put_i32(data::font, data::embeddedFont);
        i = 0;
        'cycle1: while (i as u32) < self.u32(source + field::Font_count) {
            self.put_i32(
                data::glyphs + i * 4,
                (source + field::Font_pairs) + (i / 2) * 256,
            );
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn bindGlyph(&self, index: i32) {
        let source: i32 = self.i32(data::font);
        let pixels: i32 = self.i32(data::glyphs + index * 4);
        if !(source != 0) {
            self.bindBlank();
            return;
        }
        self.put_i32(data::boundTexture, -1);
        self.sceGuClutMode(3, 0, 255, 0);
        self.sceGuClutLoad(1, source + field::Font_colors);
        self.sceGuTexMode(4, 0, 0, 0);
        self.sceGuTexImage(0, 32, 16, 32, pixels);
    }
}
