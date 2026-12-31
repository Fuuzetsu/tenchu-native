use super::fixed;
use super::{Art, Blend, Hero, ItemSelect, Projection, Quad, tint};
use crate::{
    math::sin_cos,
    player::View,
    save::{CarryError, ItemFrame},
};
use glam::Vec3;
use tenchu_assets::kurenai::{items::BASE, menu::ItemSprite};

fn part(page: usize, xy: [i32; 4], uv: [i32; 4], color: [u8; 4]) -> Quad {
    let [x, y, w, h] = xy;
    let [u, v, tw, th] = uv;
    Quad::rect(
        page,
        [x, y, x + w - 1, y + ((h - 1) >> 1)].map(|i| i as f32),
        [u, v, u + tw - 1, v + th - 1].map(|i| i as f32 + 0.5),
        color,
        Blend::Alpha,
    )
}

fn icon(out: &mut Vec<Quad>, art: &Art, id: usize, xy: [i32; 4]) {
    let [u, v] = art.items.icons[id].map(i32::from);
    if u != 255 {
        out.push(part(art.page(3), xy, [u, v, 32, 32], [128; 4]));
    }
}

fn digits(out: &mut Vec<Quad>, art: &Art, x: i32, y: i32, n: i32) {
    for (offset, digit) in [(0, n / 10), (11, n % 10)] {
        if digit != 0 || offset != 0 {
            out.push(
                part(
                    art.page(3),
                    [x + offset, y, 13, 16],
                    [digit * 19, 209, 20, 20],
                    [128; 4],
                )
                .glyph(),
            );
        }
    }
}

fn label(out: &mut Vec<Quad>, art: &Art, menu: &ItemSelect) {
    let item = menu.item as usize;
    if item == 0 {
        return;
    }
    let (page, v, height) = if let Some(error) = menu.error {
        let (page, v) = match error {
            CarryError::Capacity => (1, 384),
            CarryError::ItemLimit => (1, 416),
            CarryError::NoSlot => (3, 384),
            CarryError::Unavailable => return,
        };
        (art.extra(page), v, 32)
    } else {
        if !menu.unlocked[menu.cursor] || !art.items.active[menu.loadout.hero as usize][menu.cursor]
        {
            return;
        }
        let [page, v] = art.items.explanations[item];
        match page {
            255 => {
                icon(out, art, item, [33, 171, 38, 48]);
                return;
            }
            20 => (art.page(24), 152, 48),
            _ => (art.extra(page.into()), i32::from(v) * 48, 48),
        }
    };
    icon(out, art, item, [33, 171, 38, 48]);
    out.push(part(page, [81, 171, 410, height], [0, v, 512, height], [128; 4]).glyph());
}

fn cursor(page: usize, s: ItemSprite, art: &Art, hero: Hero, frame: &ItemFrame) -> Quad {
    let [x, y] = art.items.grid[hero as usize]
        .iter()
        .find(|s| s.id == frame.cursor && s.id != 0)
        .map_or([0, 0], |s| {
            let [mut x, mut y] = [s.xy[0] + 25, (s.xy[1] + 25) / 2];
            match s.id {
                1 | 2 | 10 | 56 => y += 8,
                50..=52 => y += 4,
                20 | 80 => x -= 8,
                12 => x += 8,
                32 if hero == Hero::Rin => y += 8,
                40 if hero == Hero::Ayame => y += 4,
                _ => (),
            }
            [x, y]
        })
        .map(|i| i as f32);
    let mut size = 25.;
    if frame.pulse >= 16 {
        size *= 1.4 - 0.1 * f32::from(20 - frame.pulse);
    }
    let (sin, cos) = sin_cos(frame.angle);
    let [u, v] = s.uv.map(|i| f32::from(i) + 0.5);
    let [w, h] = s.size.map(f32::from);
    let mut quad = Quad::rect(
        page,
        [-size, -size, size, size],
        [u, v, u + w, v + h],
        [128; 4],
        Blend::Alpha,
    );
    for p in &mut quad.xy {
        let [dx, dy] = *p;
        *p = [
            1792. + (dx * cos - dy * sin) + x,
            1936. + (dx * sin + dy * cos) / 2. + y,
        ]
        .map(fixed);
        p[0] -= 1792.;
        p[1] -= 1936.;
    }
    quad
}

fn title(out: &mut Vec<Quad>, art: &Art, menu: &ItemSelect, frame: &ItemFrame, english: bool) {
    let hero = menu.loadout.hero;
    let row = hero as usize;
    let submit = |s: ItemSprite, color| {
        let [x, y] = s.xy;
        let [u, v] = s.uv.map(i32::from);
        let [w, h] = s.size.map(i32::from);
        part(art.page(s.page), [x, y / 2, w, h], [u, v, w, h], color)
    };
    for s in art.items.head {
        match s.id {
            1..=3 | 6 if english => (),
            8 if english => out.push(Quad::rect(
                tenchu_assets::kurenai::ui::SOLID,
                [14., 158., 498., 218.],
                [0.; 4],
                [12, 4, 4, 88],
                Blend::Alpha,
            )),
            1 | 2 => out.push(submit(
                s,
                tint(f32::from(menu.title_alpha[usize::from(s.id) - 1])),
            )),
            4 if hero == Hero::Ayame => (),
            5 if hero == Hero::Rin => (),
            7 => out.push(cursor(art.page(s.page), s, art, hero, frame)),
            _ => out.push(submit(s, [128; 4])),
        }
    }
    for s in art.items.grid[row] {
        if s.id == 0 {
            continue;
        }
        let Some(i) = art.items.cells[row].iter().position(|&id| id == s.id) else {
            continue;
        };
        if menu.unlocked[i] && art.items.active[row][i] {
            out.push(submit(
                s,
                if menu.item == s.id {
                    [192, 192, 192, 128]
                } else {
                    [128; 4]
                },
            ));
        }
    }
    if !menu.loadout.unlimited {
        digits(out, art, 300, 44, menu.loadout.remaining.into());
    }
}

fn stock(out: &mut Vec<Quad>, art: &Art, menu: &ItemSelect) {
    let camera = Projection::player(
        View {
            eye: Vec3::new(0., -63.5, -322.),
            target: Vec3::new(0., -13.8, 93.),
            ..Default::default()
        },
        840.,
    );
    for (i, p) in art.items.pos.iter().copied().enumerate() {
        if !menu.unlocked[i] || !art.items.active[menu.loadout.hero as usize][i] {
            continue;
        }
        let n = menu.stock[i];
        let base = Vec3::from_array(p) - Vec3::Y * 2.;
        for (offset, digit) in [(0., n / 10), (3.5, n % 10)] {
            if offset == 0. && n < 10 {
                continue;
            }
            let p = base + Vec3::X * offset;
            let Some(a) = camera.project(p) else { continue };
            let Some(b) = camera.project(p + Vec3::new(3.5, 3.5, 0.)) else {
                continue;
            };
            let u = f32::from(digit) * 19. + 0.5;
            out.push(Quad::rect(
                art.page(3),
                [
                    fixed(a.x) - 1792.,
                    fixed(a.y) - 1936.,
                    fixed(b.x) - 1792.,
                    fixed(b.y) - 1936.,
                ],
                [u, 209.5, u + 18., 227.5],
                [128; 4],
                Blend::Alpha,
            ));
        }
    }
}

pub(super) fn draw(out: &mut Vec<Quad>, art: &Art, menu: &ItemSelect, english: bool) {
    let Some(frame) = &menu.frame else { return };
    let fullscreen = |page, xy, alpha| {
        Quad::rect(
            art.page(page),
            xy,
            [0., 0., 512., 448.],
            tint(alpha),
            Blend::Alpha,
        )
    };
    out.push(fullscreen(8, [0., 0., 512., 224.], 128.));
    for (i, angle) in frame.wave.iter().copied().enumerate() {
        let (sin, cos) = sin_cos(angle);
        let (s, c) = sin_cos(2. * angle);
        let dx = 2. + (sin + s);
        let dy = (2. + (cos + c)) / 2.;
        let [l, t, r, b] = if i == 0 {
            [1791. + dx, 1936., 2305. + dx, 2160.]
        } else {
            [1792. - dx, 1936. - dy, 2304. + dx, 2160. + dy]
        }
        .map(fixed);
        out.push(fullscreen(
            8,
            [l - 1792., t - 1936., r - 1792., b - 1936.],
            64.,
        ));
    }
    for (i, s) in frame.strips.iter().enumerate() {
        let x = (i * 32) as f32;
        let u = x + 0.5;
        let v = f32::from(s.v) + 0.5;
        out.push(Quad::rect(
            art.page(12),
            [x, 0., x + fixed(31. * s.scale), fixed(255. * s.scale)],
            [u, v, u + 31., v + 511.],
            tint(s.alpha.into()),
            Blend::Alpha,
        ));
    }
    out.push(fullscreen(27, [0., 0., 512., 224.], 128.));
    title(out, art, menu, frame, english);
    label(out, art, menu);
    out.push(part(
        art.page(3),
        [464, 194, 26, 32],
        [0, 0, 32, 32],
        [128; 4],
    ));
    for (i, stack) in menu.loadout.chosen[1..].iter().enumerate() {
        if stack.count == 0 {
            continue;
        }
        let x = 438 - i as i32 * 26;
        icon(out, art, (stack.item - BASE) as usize, [x, 194, 26, 32]);
        digits(out, art, x + 4, 204, stack.count.into());
    }
    stock(out, art, menu);
}

impl ItemSelect {
    pub(super) fn guide(&self, next_bag: bool) -> Option<super::Guide> {
        if !self.active() {
            return None;
        }
        let bag = &self.loadout;
        let packed: u16 = bag.chosen[1..].iter().map(|s| u16::from(s.count)).sum();
        let item = match self.error {
            Some(CarryError::Capacity) => "Bag full",
            Some(CarryError::ItemLimit) => "Item limit reached",
            Some(CarryError::NoSlot) => "No free slot",
            Some(CarryError::Unavailable) => "Out of stock",
            None if self.item == 0 => "Choose supplies",
            None => crate::items::NAMES
                .get(usize::from(self.item))
                .filter(|name| !name.is_empty())
                .copied()
                .unwrap_or("Supplies"),
        };
        let controls: &[&str] = if next_bag {
            &[
                "Circle  Pack",
                "Cross  Return item",
                "Triangle  Back",
                "Start  Next bag",
            ]
        } else {
            &[
                "Circle  Pack",
                "Cross  Return item",
                "Triangle  Back",
                "Start  Begin",
            ]
        };
        let mut guide = super::Guide::new(
            format!("{:?}   /   {item}   /   {packed} packed", bag.hero),
            controls,
        );
        let stock = self.stock[self.cursor];
        if self.item != 0 && stock >= 0 && self.error.is_none() {
            let count = bag.chosen[1..]
                .iter()
                .find(|slot| slot.item == BASE + i16::from(self.item))
                .map_or(0, |slot| slot.count);
            let space = if bag.unlimited {
                "No total limit".into()
            } else {
                format!("Room for {}", bag.remaining)
            };
            guide.objective = Some(format!(
                "{count} in bag   /   {stock} in stock   /   {space}"
            ));
        }
        Some(guide)
    }
}
