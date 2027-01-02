use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn setDepthMode(&self, test: i32, write: i32) {
        if test != 0 {
            self.sceGuEnable(1);
        } else {
            self.sceGuDisable(1);
        }
        self.sceGuDepthMask(!(write != 0) as i32);
    }
    pub(crate) fn setBlendMode(&self, mode: i32) {
        match mode {
            0 => {
                self.sceGuDisable(4);
            }
            1 => {
                self.sceGuEnable(4);
                self.sceGuBlendFunc(0, 2, 3, 0, 0);
            }
            2 => {
                self.sceGuEnable(4);
                self.sceGuBlendFunc(0, 2, 10, 0, 0xffffffff);
            }
            3 => {
                self.sceGuEnable(4);
                self.sceGuBlendFunc(2, 2, 10, 0, 0xffffffff);
            }
            4 => {
                self.sceGuEnable(4);
                self.sceGuBlendFunc(0, 0, 10, 0, 0);
            }
            5 => {
                self.sceGuEnable(4);
                self.sceGuBlendFunc(0, 10, 10, 0, 0xffffffff);
            }
            6 => {
                self.sceGuEnable(4);
                self.sceGuBlendFunc(0, 1, 10, 0, 0);
            }
            _ => {}
        }
    }
    pub(crate) fn resetVertices(&self) {
        self.put_i32(data::vertexOffset, 0);
    }
    pub(crate) fn currentVertices(&self) -> i32 {
        (data::vertexPool + self.i32(data::drawBuffer) * 120000) + self.i32(data::vertexOffset) * 4
    }
    pub(crate) fn colorVertices(&self) -> i32 {
        self.currentVertices()
    }
    pub(crate) fn textureVertices(&self) -> i32 {
        self.currentVertices()
    }
    pub(crate) fn screenVertices(&self) -> i32 {
        self.currentVertices()
    }
    pub(crate) fn spriteVertices(&self) -> i32 {
        self.currentVertices()
    }
    pub(crate) fn drawColorPoints(&self, count: i32) {
        self.sceGuDisable(9);
        self.sceGuDrawArray(0, 412, count, 0, self.currentVertices());
        self.sceGuEnable(9);
        {
            let place = data::vertexOffset;
            self.put_i32(place, self.i32(place) + (count * 4));
        };
    }
    pub(crate) fn drawColorLines(&self, count: i32) {
        self.sceGuDisable(9);
        self.sceGuDrawArray(1, 412, count, 0, self.currentVertices());
        self.sceGuEnable(9);
        {
            let place = data::vertexOffset;
            self.put_i32(place, self.i32(place) + (count * 4));
        };
    }
    pub(crate) fn drawColorLineStrip(&self, count: i32) {
        self.sceGuDisable(9);
        self.sceGuDrawArray(2, 412, count, 0, self.currentVertices());
        self.sceGuEnable(9);
        {
            let place = data::vertexOffset;
            self.put_i32(place, self.i32(place) + (count * 4));
        };
    }
    pub(crate) fn drawColorTriangles(&self, count: i32) {
        self.sceGuDisable(9);
        self.sceGuDrawArray(3, 412, count, 0, self.currentVertices());
        self.sceGuEnable(9);
        {
            let place = data::vertexOffset;
            self.put_i32(place, self.i32(place) + (count * 4));
        };
    }
    pub(crate) fn drawColorQuad(&self) {
        self.sceGuDisable(9);
        self.sceGuDrawArray(4, 412, 4, 0, self.currentVertices());
        self.sceGuEnable(9);
        {
            let place = data::vertexOffset;
            self.put_i32(place, self.i32(place) + (4 * 4));
        };
    }
    pub(crate) fn drawColorStrip(&self, count: i32) {
        self.sceGuDisable(9);
        self.sceGuDrawArray(4, 412, count, 0, self.currentVertices());
        self.sceGuEnable(9);
        {
            let place = data::vertexOffset;
            self.put_i32(place, self.i32(place) + (count * 4));
        };
    }
    pub(crate) fn drawScreenLineStrip(&self, count: i32) {
        self.sceGuDisable(9);
        self.sceGuDrawArray(2, 0x80011c, count, 0, self.currentVertices());
        self.sceGuEnable(9);
        {
            let place = data::vertexOffset;
            self.put_i32(place, self.i32(place) + (count * 3));
        };
    }
    pub(crate) fn drawScreenRects(&self, count: i32) {
        self.sceGuDisable(9);
        self.sceGuDrawArray(6, 0x80011c, count, 0, self.currentVertices());
        self.sceGuEnable(9);
        {
            let place = data::vertexOffset;
            self.put_i32(place, self.i32(place) + (count * 3));
        };
    }
    pub(crate) fn drawScreenQuad(&self) {
        self.sceGuDisable(9);
        self.sceGuDrawArray(4, 0x80011c, 4, 0, self.currentVertices());
        self.sceGuEnable(9);
        {
            let place = data::vertexOffset;
            self.put_i32(place, self.i32(place) + (4 * 3));
        };
    }
    pub(crate) fn drawTextureQuad(&self) {
        self.sceGuDrawArray(4, 414, 4, 0, self.currentVertices());
        {
            let place = data::vertexOffset;
            self.put_i32(place, self.i32(place) + 20);
        };
    }
    pub(crate) fn drawTextureStrip(&self, count: i32) {
        self.sceGuDrawArray(4, 414, count, 0, self.currentVertices());
        {
            let place = data::vertexOffset;
            self.put_i32(place, self.i32(place) + (count * 5));
        };
    }
    pub(crate) fn drawSprites(&self, count: i32) {
        self.sceGuDrawArray(6, 0x80011e, count, 0, self.currentVertices());
        {
            let place = data::vertexOffset;
            self.put_i32(place, self.i32(place) + (count * 4));
        };
    }
    pub(crate) fn drawSpriteQuad(&self) {
        self.sceGuDrawArray(4, 0x80011e, 4, 0, self.currentVertices());
        {
            let place = data::vertexOffset;
            self.put_i32(place, self.i32(place) + 16);
        };
    }
    pub(crate) fn bindFrameBuffer(&self, index: i32) {
        let memory: u32 = self.sceGeEdramGetAddr() as u32;
        let offset: i32 = if index == 0 {
            self.i32(data::frameBufferOffset)
        } else {
            self.i32(data::otherBufferOffset)
        };
        self.sceGuTexMode(3, 0, 0, 0);
        self.sceGuTexImage(
            0,
            512,
            512,
            512,
            (offset as u32).wrapping_add(memory) as i32,
        );
        self.invalidateTexture();
    }
    pub(crate) fn drawRectangle(
        &self,
        left: i16,
        top: i16,
        z: i16,
        right: i16,
        bottom: i16,
        color: u32,
    ) {
        let mut next: i32 = self.screenVertices();
        self.setScreenVertex(
            {
                let prior_value = next;
                next = prior_value.wrapping_add(12);
                prior_value
            },
            left,
            top,
            z,
            color,
        );
        self.setScreenVertex(
            {
                let prior_value = next;
                next = prior_value.wrapping_add(12);
                prior_value
            },
            right,
            bottom,
            z,
            color,
        );
        self.sceGuDisable(9);
        self.sceGuDrawArray(6, 0x80011c, 2, 0, self.currentVertices());
        self.sceGuEnable(9);
        {
            let place = data::vertexOffset;
            self.put_i32(place, self.i32(place) + (2 * 3));
        };
    }
    pub(crate) fn drawSprite(
        &self,
        x: i16,
        y: i16,
        z: i16,
        width: i16,
        height: i16,
        u: u16,
        v: u16,
        du: u16,
        dv: u16,
        color: u32,
    ) {
        let vertices: i32 = self.currentVertices();
        self.put_u16((vertices + 0) + field::SpriteVertex_u, u);
        self.put_u16((vertices + 0) + field::SpriteVertex_v, v);
        self.put_u32((vertices + 0) + field::SpriteVertex_color, color);
        self.put_i16((vertices + 0) + field::SpriteVertex_x, x);
        self.put_i16((vertices + 0) + field::SpriteVertex_y, y);
        self.put_i16((vertices + 0) + field::SpriteVertex_z, z);
        self.put_u16(
            (vertices + 16) + field::SpriteVertex_u,
            ((u as i32) + (du as i32)) as u16,
        );
        self.put_u16(
            (vertices + 16) + field::SpriteVertex_v,
            ((v as i32) + (dv as i32)) as u16,
        );
        self.put_u32((vertices + 16) + field::SpriteVertex_color, color);
        self.put_i16(
            (vertices + 16) + field::SpriteVertex_x,
            ((x as i32) + (width as i32)) as i16,
        );
        self.put_i16(
            (vertices + 16) + field::SpriteVertex_y,
            ((y as i32) + (height as i32)) as i16,
        );
        self.put_i16((vertices + 16) + field::SpriteVertex_z, z);
        self.sceGuDrawArray(6, 0x80011e, 2, 0, self.currentVertices());
        {
            let place = data::vertexOffset;
            self.put_i32(place, self.i32(place) + 8);
        };
    }
    pub(crate) fn drawCenteredSprite(
        &self,
        x: i16,
        y: i16,
        z: i16,
        mut width: i16,
        mut height: i16,
        u: u16,
        v: u16,
        du: u16,
        dv: u16,
        color: u32,
    ) {
        let vertices: i32 = self.currentVertices();
        width = (width as i16).wrapping_shr(1);
        height = (height as i16).wrapping_shr(1);
        self.put_u16((vertices + 0) + field::SpriteVertex_u, u);
        self.put_u16((vertices + 0) + field::SpriteVertex_v, v);
        self.put_u32((vertices + 0) + field::SpriteVertex_color, color);
        self.put_i16(
            (vertices + 0) + field::SpriteVertex_x,
            ((x as i32) - (width as i32)) as i16,
        );
        self.put_i16(
            (vertices + 0) + field::SpriteVertex_y,
            ((y as i32) - (height as i32)) as i16,
        );
        self.put_i16((vertices + 0) + field::SpriteVertex_z, z);
        self.put_u16(
            (vertices + 16) + field::SpriteVertex_u,
            ((u as i32) + (du as i32)) as u16,
        );
        self.put_u16(
            (vertices + 16) + field::SpriteVertex_v,
            ((v as i32) + (dv as i32)) as u16,
        );
        self.put_u32((vertices + 16) + field::SpriteVertex_color, color);
        self.put_i16(
            (vertices + 16) + field::SpriteVertex_x,
            ((x as i32) + (width as i32)) as i16,
        );
        self.put_i16(
            (vertices + 16) + field::SpriteVertex_y,
            ((y as i32) + (height as i32)) as i16,
        );
        self.put_i16((vertices + 16) + field::SpriteVertex_z, z);
        self.sceGuDrawArray(6, 0x80011e, 2, 0, self.currentVertices());
        {
            let place = data::vertexOffset;
            self.put_i32(place, self.i32(place) + 8);
        };
    }
    pub(crate) fn drawSpriteList(&self, sprites: i32, mut first: i32, end: i32, textureBase: i32) {
        let mut dst: i32 = 0;
        self.setDepthMode(0, 0);
        'cycle1: while first < end {
            dst = self.spriteVertices();
            self.setSpriteVertex(
                {
                    let prior_value = dst;
                    dst = prior_value.wrapping_add(16);
                    prior_value
                },
                self.f32((sprites + first * 48) + field::Sprite_u) as u16,
                self.f32((sprites + first * 48) + field::Sprite_v) as u16,
                self.u32((sprites + first * 48) + field::Sprite_color),
                self.i32((sprites + first * 48) + field::Sprite_x) as i16,
                self.i32((sprites + first * 48) + field::Sprite_y) as i16,
                0,
            );
            self.setSpriteVertex(
                {
                    let prior_value = dst;
                    dst = prior_value.wrapping_add(16);
                    prior_value
                },
                (self.f32((sprites + first * 48) + field::Sprite_u)
                    + self.f32((sprites + first * 48) + field::Sprite_du)) as u16,
                (self.f32((sprites + first * 48) + field::Sprite_v)
                    + self.f32((sprites + first * 48) + field::Sprite_dv)) as u16,
                self.u32((sprites + first * 48) + field::Sprite_color),
                (self.i32((sprites + first * 48) + field::Sprite_x)
                    + self.i32((sprites + first * 48) + field::Sprite_width))
                    as i16,
                (self.i32((sprites + first * 48) + field::Sprite_y)
                    + self.i32((sprites + first * 48) + field::Sprite_height))
                    as i16,
                0,
            );
            self.bindTexture(
                textureBase + (self.i16((sprites + first * 48) + field::Sprite_texture) as i32),
            );
            self.setBlendMode((self.i16((sprites + first * 48) + field::Sprite_blend) as i32) + 1);
            self.drawSprites(2);
            first = first.wrapping_add(1);
        }
    }
    pub(crate) fn drawSpriteAt(&self, sprite: i32, x: i16, y: i16, textureBase: i32) {
        let mut dst: i32 = self.spriteVertices();
        self.setSpriteVertex(
            {
                let prior_value = dst;
                dst = prior_value.wrapping_add(16);
                prior_value
            },
            self.f32(sprite + field::Sprite_u) as u16,
            self.f32(sprite + field::Sprite_v) as u16,
            self.u32(sprite + field::Sprite_color),
            x,
            y,
            0,
        );
        self.setSpriteVertex(
            {
                let prior_value = dst;
                dst = prior_value.wrapping_add(16);
                prior_value
            },
            (self.f32(sprite + field::Sprite_u) + self.f32(sprite + field::Sprite_du)) as u16,
            (self.f32(sprite + field::Sprite_v) + self.f32(sprite + field::Sprite_dv)) as u16,
            self.u32(sprite + field::Sprite_color),
            ((x as i32) + self.i32(sprite + field::Sprite_width)) as i16,
            ((y as i32) + self.i32(sprite + field::Sprite_height)) as i16,
            0,
        );
        self.setDepthMode(0, 0);
        self.bindTexture((self.i16(sprite + field::Sprite_texture) as i32) + textureBase);
        self.setBlendMode((self.i16(sprite + field::Sprite_blend) as i32) + 1);
        self.drawSprites(2);
    }
    pub(crate) fn drawTintedSprite(
        &self,
        sprite: i32,
        x: i16,
        y: i16,
        color: u32,
        textureBase: i32,
    ) {
        let mut dst: i32 = self.spriteVertices();
        self.setSpriteVertex(
            {
                let prior_value = dst;
                dst = prior_value.wrapping_add(16);
                prior_value
            },
            self.f32(sprite + field::Sprite_u) as u16,
            self.f32(sprite + field::Sprite_v) as u16,
            color,
            x,
            y,
            0,
        );
        self.setSpriteVertex(
            {
                let prior_value = dst;
                dst = prior_value.wrapping_add(16);
                prior_value
            },
            (self.f32(sprite + field::Sprite_u) + self.f32(sprite + field::Sprite_du)) as u16,
            (self.f32(sprite + field::Sprite_v) + self.f32(sprite + field::Sprite_dv)) as u16,
            color,
            ((x as i32) + self.i32(sprite + field::Sprite_width)) as i16,
            ((y as i32) + self.i32(sprite + field::Sprite_height)) as i16,
            0,
        );
        self.setDepthMode(0, 0);
        self.bindTexture((self.i16(sprite + field::Sprite_texture) as i32) + textureBase);
        self.setBlendMode((self.i16(sprite + field::Sprite_blend) as i32) + 1);
        self.drawSprites(2);
    }
    pub(crate) fn drawSpriteUV(&self, sprite: i32, u: u32, v: u32, textureBase: i32) {
        let mut dst: i32 = self.spriteVertices();
        self.setSpriteVertex(
            {
                let prior_value = dst;
                dst = prior_value.wrapping_add(16);
                prior_value
            },
            u as u16,
            v as u16,
            self.u32(sprite + field::Sprite_color),
            self.i32(sprite + field::Sprite_x) as i16,
            self.i32(sprite + field::Sprite_y) as i16,
            0,
        );
        self.setSpriteVertex(
            {
                let prior_value = dst;
                dst = prior_value.wrapping_add(16);
                prior_value
            },
            ((u as f32) + self.f32(sprite + field::Sprite_du)) as u16,
            ((v as f32) + self.f32(sprite + field::Sprite_dv)) as u16,
            self.u32(sprite + field::Sprite_color),
            (self.i32(sprite + field::Sprite_x) + self.i32(sprite + field::Sprite_width)) as i16,
            (self.i32(sprite + field::Sprite_y) + self.i32(sprite + field::Sprite_height)) as i16,
            0,
        );
        self.setDepthMode(0, 0);
        self.bindTexture((self.i16(sprite + field::Sprite_texture) as i32) + textureBase);
        self.setBlendMode((self.i16(sprite + field::Sprite_blend) as i32) + 1);
        self.drawSprites(2);
    }
    pub(crate) fn drawGradientSprite(&self, sprite: i32, color: u32, textureBase: i32) {
        let mut dst: i32 = self.spriteVertices();
        self.setSpriteVertex(
            {
                let prior_value = dst;
                dst = prior_value.wrapping_add(16);
                prior_value
            },
            self.f32(sprite + field::Sprite_u) as u16,
            self.f32(sprite + field::Sprite_v) as u16,
            self.u32(sprite + field::Sprite_color),
            self.i32(sprite + field::Sprite_x) as i16,
            self.i32(sprite + field::Sprite_y) as i16,
            0,
        );
        self.setSpriteVertex(
            {
                let prior_value = dst;
                dst = prior_value.wrapping_add(16);
                prior_value
            },
            (self.f32(sprite + field::Sprite_u) + self.f32(sprite + field::Sprite_du)) as u16,
            (self.f32(sprite + field::Sprite_v) + self.f32(sprite + field::Sprite_dv)) as u16,
            color,
            (self.i32(sprite + field::Sprite_x) + self.i32(sprite + field::Sprite_width)) as i16,
            (self.i32(sprite + field::Sprite_y) + self.i32(sprite + field::Sprite_height)) as i16,
            0,
        );
        self.setDepthMode(0, 0);
        self.bindTexture((self.i16(sprite + field::Sprite_texture) as i32) + textureBase);
        self.setBlendMode((self.i16(sprite + field::Sprite_blend) as i32) + 1);
        self.drawSprites(2);
    }
    pub(crate) fn drawMatrixAxes(&self, matrix: i32, length: f32) {
        let locals = self.locals(16);
        let end = locals.at(0);
        let mut tip: i32 = 0;
        let mut direction: i32 = 0;
        let mut out: i32 = 0;
        let mut origin: i32 = 0;
        let mut tip2: i32 = 0;
        let mut direction2: i32 = 0;
        let mut out2: i32 = 0;
        let mut origin2: i32 = 0;
        let mut tip3: i32 = 0;
        let mut direction3: i32 = 0;
        let mut out3: i32 = 0;
        let mut origin3: i32 = 0;
        let mut vertex: i32 = self.colorVertices();
        'cycle1: loop {
            tip = end;
            direction = (matrix + field::Matrix_column) + 0;
            self.scaleXYZ(tip, length, direction);
            out = end;
            origin = (matrix + field::Matrix_column) + 48;
            self.addXYZ(out, origin, end);
            self.putLineVertex(
                {
                    let prior_value = vertex;
                    vertex = prior_value.wrapping_add(16);
                    prior_value
                },
                self.f32(((matrix + field::Matrix_column) + 48) + field::Vec4_x),
                self.f32(((matrix + field::Matrix_column) + 48) + field::Vec4_y),
                self.f32(((matrix + field::Matrix_column) + 48) + field::Vec4_z),
                0xff0000ff,
            );
            self.putLineVertex(
                {
                    let prior_value = vertex;
                    vertex = prior_value.wrapping_add(16);
                    prior_value
                },
                self.f32(end + 0),
                self.f32(end + 4),
                self.f32(end + 8),
                0xff0000ff,
            );
            if !(0 != 0) {
                break 'cycle1;
            }
        }
        'cycle2: loop {
            tip2 = end;
            direction2 = (matrix + field::Matrix_column) + 16;
            self.scaleXYZ(tip2, length, direction2);
            out2 = end;
            origin2 = (matrix + field::Matrix_column) + 48;
            self.addXYZ(out2, origin2, end);
            self.putLineVertex(
                {
                    let prior_value = vertex;
                    vertex = prior_value.wrapping_add(16);
                    prior_value
                },
                self.f32(((matrix + field::Matrix_column) + 48) + field::Vec4_x),
                self.f32(((matrix + field::Matrix_column) + 48) + field::Vec4_y),
                self.f32(((matrix + field::Matrix_column) + 48) + field::Vec4_z),
                0xff00ff00,
            );
            self.putLineVertex(
                {
                    let prior_value = vertex;
                    vertex = prior_value.wrapping_add(16);
                    prior_value
                },
                self.f32(end + 0),
                self.f32(end + 4),
                self.f32(end + 8),
                0xff00ff00,
            );
            if !(0 != 0) {
                break 'cycle2;
            }
        }
        'cycle3: loop {
            tip3 = end;
            direction3 = (matrix + field::Matrix_column) + 32;
            self.scaleXYZ(tip3, length, direction3);
            out3 = end;
            origin3 = (matrix + field::Matrix_column) + 48;
            self.addXYZ(out3, origin3, end);
            self.putLineVertex(
                {
                    let prior_value = vertex;
                    vertex = prior_value.wrapping_add(16);
                    prior_value
                },
                self.f32(((matrix + field::Matrix_column) + 48) + field::Vec4_x),
                self.f32(((matrix + field::Matrix_column) + 48) + field::Vec4_y),
                self.f32(((matrix + field::Matrix_column) + 48) + field::Vec4_z),
                0xffff0000,
            );
            self.putLineVertex(
                {
                    let prior_value = vertex;
                    vertex = prior_value.wrapping_add(16);
                    prior_value
                },
                self.f32(end + 0),
                self.f32(end + 4),
                self.f32(end + 8),
                0xffff0000,
            );
            if !(0 != 0) {
                break 'cycle3;
            }
        }
        self.drawColorLines(6);
    }
    pub(crate) fn drawAxes(&self, position: i32, rotation: i32, length: f32) {
        let locals = self.locals(64);
        let matrix = locals.at(0);
        self.memset(matrix, 0, 64);
        self.put_f32(matrix + 0, 1.0f32);
        self.put_f32(matrix + 4, 0.0f32);
        self.put_f32(matrix + 8, 0.0f32);
        self.put_f32(matrix + 12, 0.0f32);
        self.put_f32(matrix + 16, 0.0f32);
        self.put_f32(matrix + 20, 1.0f32);
        self.put_f32(matrix + 24, 0.0f32);
        self.put_f32(matrix + 28, 0.0f32);
        self.put_f32(matrix + 32, 0.0f32);
        self.put_f32(matrix + 36, 0.0f32);
        self.put_f32(matrix + 40, 1.0f32);
        self.put_f32(matrix + 44, 0.0f32);
        self.put_f32(matrix + 48, 0.0f32);
        self.put_f32(matrix + 52, 0.0f32);
        self.put_f32(matrix + 56, 0.0f32);
        self.put_f32(matrix + 60, 1.0f32);
        if rotation != 0 {
            self.rotateMatrix(matrix, matrix, rotation);
        }
        self.storeVector((matrix + field::Matrix_column) + 48, position);
        self.drawMatrixAxes(matrix, length);
    }
}
