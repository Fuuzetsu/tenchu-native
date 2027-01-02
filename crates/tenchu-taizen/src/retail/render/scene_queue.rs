use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn initSceneQueue(&self) {
        let mut i: i32 = 0;
        self.put_u32(data::queueHead + field::SceneEntry_key, 0);
        self.put_u16(data::queueHead + field::SceneEntry_flags, 0);
        self.put_i32(data::queueHead + field::SceneEntry_prev, 0);
        self.put_i32(data::queueHead + field::SceneEntry_next, data::queueEnd);
        self.put_u32(data::queueEnd + field::SceneEntry_key, 0xffffffff);
        self.put_u16(data::queueEnd + field::SceneEntry_flags, 0);
        self.put_i32(data::queueEnd + field::SceneEntry_prev, data::queueHead);
        self.put_i32(data::queueEnd + field::SceneEntry_next, -1);
        i = 0;
        'cycle1: while i < 9 {
            self.put_u32(
                (data::sortBuckets + i * 16) + field::SceneEntry_key,
                (i as u32).wrapping_shl(28),
            );
            self.put_u16((data::sortBuckets + i * 16) + field::SceneEntry_flags, 1);
            self.put_u16(
                (data::sortBuckets + i * 16) + field::SceneEntry_options,
                i as u16,
            );
            self.insertFromHead(data::sortBuckets + i * 16);
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle2: while i < 8 {
            self.put_f32((data::sceneColors + i * 16) + field::Vec4_w, 1.0f32);
            i = i.wrapping_add(1);
        }
        self.put_i32(data::sceneEntryCount, 0);
        self.put_i32(data::rejectedEntries, 0);
    }
    pub(crate) fn drawSceneQueue(&self) {
        let mut model: i32 = 0;
        let mut unused: i32 = 0;
        let mut entry: i32 = data::queueHead;
        let mut i: i32 = 0;
        self.put_i32(data::sceneCursor, data::sceneWork);
        self.beginObjectList();
        self.geLight0(1);
        self.geLighting(1);
        self.geShadeMode(1);
        self.geFog(1);
        self.geAlphaTesting(1);
        self.geStencilTesting(0);
        self.geDepthTesting(1);
        self.geBlending(1);
        self.geTexturing(1);
        self.geCulling(1);
        self.geFrontFace(1);
        self.geDepthWrite(1);
        self.geDithering(0);
        self.geDepthTest(5);
        self.geTextureFilter(3);
        self.geTextureWrap(5);
        'cycle1: while entry != -1 {
            let mut choice2 = self.u8(entry + field::SceneEntry_type) as i32;
            'cases2: loop {
                match choice2 {
                    0 | 1 | 2 | 5 => {
                        break 'cases2;
                    }
                    8 => {
                        if !(self.i8(data::hideMap) != 0) {
                            self.updateMapDrawing(entry);
                        }
                        break 'cases2;
                    }
                    3 => {
                        model = entry;
                        self.beginObjectList();
                        self.geAlphaTest(7, 240, 255);
                        if !(self.i8(data::hideModels) != 0) {
                            let start = self.i32(data::listCursor) as usize;
                            self.drawSceneModel(
                                model,
                                (self.u16(entry + field::SceneEntry_options) as i32) & 3,
                            );
                            let end = self.i32(data::listCursor) as usize;
                            self.display
                                .models
                                .borrow_mut()
                                .push((start, end, model, false));
                        }
                        if self.i8(data::hideModelDetails) != 0 {
                            self.drawModelDetail(model, 0);
                        }
                        self.geAlphaTest(6, 0, 255);
                        {
                            let place = model + field::ActorModel_flags;
                            self.put_u32(place, self.u32(place) & ((!0x40000000) as u32));
                        };
                        break 'cases2;
                        choice2 = 4;
                        continue 'cases2;
                    }
                    4 => {
                        unused = entry;
                        break 'cases2;
                        choice2 = 6;
                        continue 'cases2;
                    }
                    6 => {
                        if !(i != 0)
                            && ((self.u16(entry + field::ItemModel_resourceIndex) as i32) == 69)
                        {
                            i = 1;
                        }
                        self.beginObjectList();
                        self.geCulling(0);
                        if !(self.i8(data::hideEffects) != 0) {
                            let start = self.i32(data::listCursor) as usize;
                            self.drawSceneEffect(
                                entry,
                                (self.u16(entry + field::SceneEntry_options) as i32) & 3,
                            );
                            let end = self.i32(data::listCursor) as usize;
                            self.display
                                .models
                                .borrow_mut()
                                .push((start, end, entry, true));
                        }
                        self.geCulling(1);
                        break 'cases2;
                    }
                    7 => {
                        if !(self.i8(data::hideEffects) != 0) {
                            self.drawExtraEffect(entry);
                        }
                        break 'cases2;
                    }
                    _ => {}
                }
                break;
            }
            self.put_u16(
                entry + field::SceneEntry_flags,
                self.u8(entry + field::SceneEntry_type) as u16,
            );
            entry = self.i32(entry + field::SceneEntry_next);
        }
        self.endObjectList();
        self.put_i32(data::queueHead + field::SceneEntry_next, data::queueEnd);
        self.put_i32(data::queueEnd + field::SceneEntry_prev, data::queueHead);
        i = 0;
        'cycle3: while i < 9 {
            self.insertFromHead(data::sortBuckets + i * 16);
            i = i.wrapping_add(1);
        }
        self.put_i32(data::sceneEntryCount, 0);
        self.put_i32(data::rejectedEntries, 0);
    }
    pub(crate) fn queueSceneEntry(&self, entry: i32) {
        self.insertSceneEntry(
            entry,
            data::sortBuckets
                + (self.u32(entry + field::SceneEntry_key).wrapping_shr(28) as i32) * 16,
        );
    }
    pub(crate) fn insertSceneEntry(&self, entry: i32, mut at: i32) {
        let mut previous: i32 = 0;
        'cycle1: loop {
            if self.u32(at + field::SceneEntry_key) > self.u32(entry + field::SceneEntry_key) {
                previous = self.i32(at + field::SceneEntry_prev);
                self.put_i32(entry + field::SceneEntry_next, at);
                self.put_i32(entry + field::SceneEntry_prev, previous);
                self.put_i32(at + field::SceneEntry_prev, entry);
                self.put_i32(previous + field::SceneEntry_next, entry);
                {
                    let place = entry + field::SceneEntry_flags;
                    self.put_u16(place, ((self.u16(place) as i32) | 0x8000) as u16);
                };
                break 'cycle1;
            }
            at = self.i32(at + field::SceneEntry_next);
            if !(at != -1) {
                break 'cycle1;
            }
        }
    }
    pub(crate) fn insertFromHead(&self, entry: i32) {
        self.insertSceneEntry(entry, data::queueHead);
    }
    pub(crate) fn sceneCullFlags(&self, position: i32, mode: i32) -> u32 {
        0
    }
}
