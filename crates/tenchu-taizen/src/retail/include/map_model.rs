use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn linkModel(&self, model: i32, data: i32) {
        let mut face: i32 = 0;
        let mut count: i32 = 0;
        let mut packets: i32 = 0;
        let mut packet: i32 = 0;
        self.put_i32(model + field::TileModel_header, data);
        self.put_i32(model + field::TileModel_batches, data + 16);
        self.put_i32(
            model + field::TileModel_packets,
            self.i32(model + field::TileModel_batches) + 48,
        );
        count = 6;
        packets = self.i32(model + field::TileModel_packets);
        face = 0;
        'cycle1: while face < count {
            if (self.u16(
                (self.i32(model + field::TileModel_batches) + face * 8) + field::DrawBatch_count,
            ) as i32)
                != 0
            {
                {
                    let place = (self.i32(model + field::TileModel_batches) + face * 8)
                        + field::DrawBatch_data;
                    self.put_i32(place, self.i32(place) + ((packets as u32) as i32) * 1);
                };
                packet = self.i32(
                    (self.i32(model + field::TileModel_batches) + face * 8) + field::DrawBatch_data,
                );
                self.put_u32(
                    packet + 4,
                    ((((packet + 16) as u32) & 0xff000000) as u32).wrapping_shr(8) | 0x10000000,
                );
                self.put_u32(packet + 8, (((packet + 16) as u32) & 0xffffff) | 0x1000000);
            } else {
                self.put_i32(
                    (self.i32(model + field::TileModel_batches) + face * 8) + field::DrawBatch_data,
                    -1,
                );
            }
            face = face.wrapping_add(1);
        }
    }
}
