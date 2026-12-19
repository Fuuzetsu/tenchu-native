use super::*;

pub(super) fn show(q: &mut Queue, tile: &Sprite) -> Result<()> {
    q.select(tile.texture as u32)?;
    q.sprite(tile);
    Ok(())
}

fn tile(depth: i32) -> Sprite {
    Sprite {
        rgba: 0x80808080,
        flags: 0x40,
        corners: [[0, 0, depth, 0], [0; 4]],
        texture: 3,
        ..Default::default()
    }
}

fn clock(q: &mut Queue, time: i32) {
    let mut digit = tile(0xfff100);
    let mut x = 116;
    for d in [
        time / 36000,
        time / 3600 % 10,
        10,
        time % 3600 / 600,
        time % 3600 / 60 % 10,
        11,
        time % 60 / 6,
    ] {
        let u = 66 + 16 * d.max(0) as i16;
        digit.bounds(x + 1728, 1936 + 49, 13, 12);
        digit.region([u, 60, u + 12, 83].map(|v| v * 16 + 8));
        q.sprite(&digit);
        x += if d >= 10 { 8 } else { 13 };
    }
}

fn number(q: &mut Queue, mut x: i32, y: i32, score: i32) {
    let mut digit = tile(0xfff100);
    let mut put = |left, u: i16| {
        digit.bounds(left + 1728, (y >> 1) + 1936, 16, 16);
        digit.region([u, 232, u + 12, 255].map(|v| v * 16 + 8));
        q.sprite(&digit);
    };
    let value = score.unsigned_abs().min(9999);
    let mut minus = score < 0;
    for decimal in [1000, 100, 10, 1] {
        if value >= decimal || decimal == 1 {
            if minus {
                put(x, 160);
                minus = false;
            }
            put(x + 16, (value / decimal % 10) as i16 * 16);
        }
        x += 16;
    }
}

impl Screen {
    pub(super) fn draw_scores(&self, q: &mut Queue) -> Result<()> {
        let [first, last, start, end] = self.visible;
        for k in first..=last {
            show(q, &self.labels[k as usize])?;
        }
        q.select(50)?;
        let stats = self.stats;
        let score = self.score;
        let rows = [
            (stats.stealth_kills, score.stealth_kills),
            (stats.kills, score.kills),
            (stats.sightings, score.stealth),
            (stats.innocents, score.innocent),
        ];
        for k in start..=end {
            match k {
                0 => clock(q, score.time),
                1..=4 => {
                    let (count, points) = rows[k as usize - 1];
                    let y = 146 + 46 * i32::from(k - 1);
                    number(q, 378, y, count.into());
                    number(q, 466, y, points);
                }
                5 => number(q, 466, 322, score.total),
                _ => {}
            }
        }
        Ok(())
    }

    pub(super) fn master_item(&self, art: &Results) -> [Sprite; 3] {
        let i = self.master as usize;
        [
            icon(84, 330, Reward::icon(self.master)),
            Sprite::from_layout(&art.awards[2 * i]),
            Sprite::from_layout(&art.awards[2 * i + 1]),
        ]
    }
}

fn icon(x: i32, y: i32, cell: [i8; 2]) -> Sprite {
    let mut sprite = tile(0xfffc00);
    let [u, v] = cell.map(|x| i16::from(x) * 512);
    sprite.bounds(x + 1728, (y >> 1) + 1936, 32, 16);
    sprite.region([u, v, u + 512, v + 512]);
    sprite
}

pub(super) fn item(i: usize, y: i32, prize: Reward, mut push: impl FnMut(Sprite)) {
    let x = i as i32 * 42;
    push(icon(x + 48, y, Reward::icon(prize.item)));
    let mut count = |left, digit| {
        let mut digit_tile = tile(0xfffe00);
        let u = i16::from(digit) * 19;
        digit_tile.bounds(x + left + 1728, (y >> 1) + 1944, 16, 8);
        digit_tile.region([u, 209, u + 18, 227].map(|v| v.wrapping_mul(16).wrapping_add(8)));
        push(digit_tile);
    };
    if prize.count >= 10 {
        count(62, prize.count / 10);
    }
    count(78, prize.count % 10);
}
