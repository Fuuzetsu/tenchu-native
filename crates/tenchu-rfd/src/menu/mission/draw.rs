use super::*;

fn label(q: &mut Queue, sprite: &Sprite) -> Result<()> {
    q.select(sprite.texture as u32)?;
    q.sprite(sprite);
    Ok(())
}

fn shift(sprite: &mut Sprite, axis: usize, offset: i32) {
    for p in &mut sprite.corners {
        p[axis] += offset;
    }
}

impl Map {
    fn markers(&mut self, [x, y]: [i16; 2]) {
        let x = (i32::from(x) + 1728) << 4;
        let y = (i32::from(y >> 1) + 1936) << 4;
        let [_, _, _, _, ref mut drop, ref mut pin, ..] = self.labels;
        if self.cursor.mission != self.cursor.old_mission {
            pin.corners[0][0] = x + (120 << 4);
            pin.corners[0][1] = y - (120 << 4);
            drop.corners[0][0] = x + (240 << 4);
            drop.corners[0][1] = y + (4 << 4);
            drop.rgba = 0x00808080;
        }
        pin.corners[0][0] -= 15 << 4;
        pin.corners[0][1] += 15 << 4;
        drop.corners[0][0] -= 30 << 4;
        drop.corners[0][1] += 3 << 4;
        drop.rgba = drop.rgba.wrapping_add(0x0c000000);
        if pin.corners[0][0] < x {
            pin.corners[0][0] = x;
            pin.corners[0][1] = y;
            drop.corners[0][0] = x;
            drop.corners[0][1] = y + (28 << 4);
            drop.rgba = 0x80808080;
        }
        for sprite in [drop, pin] {
            sprite.corners[1][0] = sprite.corners[0][0] + sprite.width;
            sprite.corners[1][1] = sprite.corners[0][1] + sprite.height;
        }
    }

    fn mist(&mut self, q: &mut Queue) -> Result<()> {
        q.select(43)?;
        let clear = 0x00808080;
        for (blend, depth, edge, top, bottom) in [
            (Blend::Subtractive, 0xfff800, 0x30808080, -0.1, 1.1),
            (Blend::Translucent, 0xfff900, 0x50808080, 0., 1.2),
        ] {
            q.blend = blend;
            for (x, colors) in [
                (0x6c00, [edge, clear, edge, clear]),
                (0x8800, [clear, edge, clear, edge]),
            ] {
                let mut fog =
                    TexturedPacket::rectangle([x, 0x7900, x + 0xc00, 0x8900], [0; 4], depth, 0);
                fog.shade(colors);
                for u in self.fog {
                    let [l, r] = if x == 0x6c00 {
                        [u, u + 0.1]
                    } else {
                        [u + 0.1, u + 0.2]
                    };
                    fog.coordinates([l, top, r, bottom]);
                    q.textured(&fog, true);
                }
            }
        }
        scroll(&mut self.fog, [0.0003, 0.00012]);
        Ok(())
    }

    fn summary(
        &self,
        q: &mut Queue,
        art: &Missions,
        hero: Hero,
        list: &[Record; 14],
    ) -> Result<()> {
        let n = self.cursor.mission as usize;
        let layout = self.cursor.layout as usize;
        for i in 7..16 {
            let mut s = self.labels[i];
            match i {
                8 => shift(&mut s, 0, (layout as i32) << 11),
                13 if list[n].skill != 0 => s.rgba = 0x80808080,
                14 if n == 0 => s.rgba = 0x80404040,
                15 if n + 1 == hero.story().len() || list[n + 1].rank[0] < 0 => s.rgba = 0x80404040,
                _ => {}
            }
            label(q, &s)?;
        }
        label(q, &Sprite::from_layout(&art.numbers[n]))?;
        q.blend = Blend::Clamped;
        label(q, &Sprite::from_layout(&art.names[hero as usize][n]))?;
        for (i, rank) in list[n].rank.iter().enumerate() {
            if *rank < 0 {
                break;
            }
            let table = usize::from(hero == Hero::Tesshu) * 2 + usize::from(layout != i);
            let row = art.ranks[table]
                .get(*rank as usize)
                .ok_or("Invalid RFD mission rank")?;
            let mut s = Sprite::from_layout(row);
            shift(&mut s, 0, (i as i32) << 11);
            q.blend = Blend::Translucent;
            label(q, &s)?;
        }
        let m = &art.movie;
        q.rectangle(
            [
                [(m.x + 1728) << 4, (m.y / 2 + 1936) << 4, 0xffffff, 0],
                [
                    (m.x + i32::from(m.width) + 1728) << 4,
                    ((m.y + i32::from(m.height)) / 2 + 1936) << 4,
                    0,
                    0,
                ],
            ],
            0x80040404,
            0,
        );
        Ok(())
    }

    pub(super) fn draw(
        &mut self,
        q: &mut Queue,
        art: &Missions,
        hero: Hero,
        list: &[Record; 14],
    ) -> Result<()> {
        let n = self.cursor.mission as usize;
        self.scroll = (self.scroll + if n < 10 { -16 } else { 16 }).clamp(0, 128);
        let dy = -((self.scroll >> 1) << 4);
        self.labels[1] = Sprite::from_layout(&art.labels[1]);
        shift(&mut self.labels[1], 1, dy);
        self.markers(art.markers[hero.story()[n] as usize]);
        q.blend = Blend::Translucent;
        for s in &self.labels[..2] {
            label(q, s)?;
        }
        for (i, path) in art.paths[hero as usize].iter().enumerate() {
            if list[i + 1].rank[0] < 0 {
                break;
            }
            let mut s = Sprite::from_layout(path);
            shift(&mut s, 1, dy);
            label(q, &s)?;
        }
        for s in &self.labels[2..6] {
            label(q, s)?;
        }
        self.mist(q)?;
        label(q, &self.labels[6])?;
        if self.phase > 1 {
            self.summary(q, art, hero, list)?;
        } else {
            label(q, &self.labels[7])?;
        }
        q.blend = Blend::Translucent;
        q.select(7)?;
        for s in &self.labels[18..] {
            q.sprite(s);
        }
        Ok(())
    }
}
