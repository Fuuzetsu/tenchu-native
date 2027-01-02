use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn initMapDrawing(&self) {
        self.buildRotationLists();
        self.clearMapLists(0);
    }
    pub(crate) fn clearMapLists(&self, buffer: i32) {
        let mut i: i32 = 0;
        'cycle1: while i < 256 {
            self.put_i32(data::chunkLists + i * 4, 0);
            self.put_i32((data::chunkLists + 1024) + i * 4, 0);
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle2: while i < 128 {
            self.put_i32(data::detailLists + i * 4, 0);
            self.put_i32((data::detailLists + 512) + i * 4, 0);
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle3: while i < 100 {
            self.put_i32(data::extraLists + i * 4, 0);
            self.put_i32((data::extraLists + 400) + i * 4, 0);
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle4: while i < 416 {
            self.put_i32(data::objectLists + i * 4, 0);
            self.put_i32((data::objectLists + 1664) + i * 4, 0);
            self.put_i32(data::objectTransformLists + i * 4, 0);
            self.put_i32((data::objectTransformLists + 1664) + i * 4, 0);
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn freeMapLists(&self, mode: i32) {
        let mut i: i32 = 0;
        'cycle1: while i < 256 {
            'cycle2: loop {
                if self.i32(data::chunkLists + i * 4) != self.i32((data::chunkLists + 1024) + i * 4)
                {
                    if self.i32(data::chunkLists + i * 4) != 0 {
                        self.freeChunkList(self.i32(data::chunkLists + i * 4));
                        self.put_i32(data::chunkLists + i * 4, 0);
                    }
                    if self.i32((data::chunkLists + 1024) + i * 4) != 0 {
                        self.freeChunkList(self.i32((data::chunkLists + 1024) + i * 4));
                        self.put_i32((data::chunkLists + 1024) + i * 4, 0);
                    }
                } else {
                    if self.i32(data::chunkLists + i * 4) != 0 {
                        self.freeChunkList(self.i32(data::chunkLists + i * 4));
                        self.put_i32(data::chunkLists + i * 4, 0);
                    }
                    self.put_i32((data::chunkLists + 1024) + i * 4, 0);
                }
                if !(0 != 0) {
                    break 'cycle2;
                }
            }
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle3: while i < 128 {
            'cycle4: loop {
                if self.i32(data::detailLists + i * 4)
                    != self.i32((data::detailLists + 512) + i * 4)
                {
                    if self.i32(data::detailLists + i * 4) != 0 {
                        self.freeDetailList(self.i32(data::detailLists + i * 4));
                        self.put_i32(data::detailLists + i * 4, 0);
                    }
                    if self.i32((data::detailLists + 512) + i * 4) != 0 {
                        self.freeDetailList(self.i32((data::detailLists + 512) + i * 4));
                        self.put_i32((data::detailLists + 512) + i * 4, 0);
                    }
                } else {
                    if self.i32(data::detailLists + i * 4) != 0 {
                        self.freeDetailList(self.i32(data::detailLists + i * 4));
                        self.put_i32(data::detailLists + i * 4, 0);
                    }
                    self.put_i32((data::detailLists + 512) + i * 4, 0);
                }
                if !(0 != 0) {
                    break 'cycle4;
                }
            }
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle5: while i < 100 {
            'cycle6: loop {
                if self.i32(data::extraLists + i * 4) != self.i32((data::extraLists + 400) + i * 4)
                {
                    if self.i32(data::extraLists + i * 4) != 0 {
                        self.freeExtraList(self.i32(data::extraLists + i * 4));
                        self.put_i32(data::extraLists + i * 4, 0);
                    }
                    if self.i32((data::extraLists + 400) + i * 4) != 0 {
                        self.freeExtraList(self.i32((data::extraLists + 400) + i * 4));
                        self.put_i32((data::extraLists + 400) + i * 4, 0);
                    }
                } else {
                    if self.i32(data::extraLists + i * 4) != 0 {
                        self.freeExtraList(self.i32(data::extraLists + i * 4));
                        self.put_i32(data::extraLists + i * 4, 0);
                    }
                    self.put_i32((data::extraLists + 400) + i * 4, 0);
                }
                if !(0 != 0) {
                    break 'cycle6;
                }
            }
            i = i.wrapping_add(1);
        }
        i = 0;
        'cycle7: while i < 416 {
            if self.i32(data::objectLists + i * 4) != 0 {
                self.gameFree(self.i32(data::objectLists + i * 4));
                self.put_i32(data::objectLists + i * 4, 0);
            }
            if self.i32((data::objectLists + 1664) + i * 4) != 0 {
                self.gameFree(self.i32((data::objectLists + 1664) + i * 4));
                self.put_i32((data::objectLists + 1664) + i * 4, 0);
            }
            if self.i32(data::objectTransformLists + i * 4) != 0 {
                self.gameFree(self.i32(data::objectTransformLists + i * 4));
                self.put_i32(data::objectTransformLists + i * 4, 0);
            }
            if self.i32((data::objectTransformLists + 1664) + i * 4) != 0 {
                self.gameFree(self.i32((data::objectTransformLists + 1664) + i * 4));
                self.put_i32((data::objectTransformLists + 1664) + i * 4, 0);
            }
            i = i.wrapping_add(1);
        }
    }
    pub(crate) fn freeChunkList(&self, list: i32) {
        self.gameFree(list);
    }
    pub(crate) fn freeExtraList(&self, list: i32) {
        self.gameFree(list);
    }
    pub(crate) fn freeDetailList(&self, list: i32) {
        self.gameFree(list);
    }
}
