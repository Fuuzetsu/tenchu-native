use crate::{
    HEIGHT, WIDTH,
    campaign::{Campaign, Screen},
    render::Frame,
};
use ab_glyph::{Font, FontRef, ScaleFont, point};
use tenchu_assets::{
    ReadAt, Result,
    frontend::Image,
    shop::{ITEM_NAMES, RANKS},
    texture::rgba8,
};
use tenchu_core::progress::{LOCKED, Loadout};

const PAPER: [u8; 3] = [248, 242, 221];
const GOLD: [u8; 3] = [238, 184, 108];
const MUTED: [u8; 3] = [178, 190, 199];
const RED: [u8; 3] = [156, 40, 32];
const INK: [u8; 3] = [14, 17, 24];

pub struct Menu {
    font: FontRef<'static>,
    backdrop: Vec<u32>,
}

impl Default for Menu {
    fn default() -> Self {
        Self {
            font: FontRef::try_from_slice(include_bytes!(
                "../../tenchu-pc/data/hd-font/TenchuUISans-Regular.ttf"
            ))
            .unwrap(),
            backdrop: vec![u32::from_le_bytes([14, 17, 24, 255]); WIDTH * HEIGHT],
        }
    }
}

impl Menu {
    pub fn load(&mut self, campaign: &Campaign<impl ReadAt>) -> Result<()> {
        let images = Image::archive(&campaign.assets.asset("DEMO/OPEN/TITLE.ARC")?)?;
        let source = images.first().ok_or("Missing title background")?;
        let [w, h] = source.size;
        for (i, dest) in self.backdrop.iter_mut().enumerate() {
            let x = (i % WIDTH) * w / WIDTH;
            let y = (i / WIDTH) * h / HEIGHT;
            let [r, g, b, _] = rgba8(source.pixels[y * w + x]);
            *dest = u32::from_le_bytes([r / 3 + 8, g / 3 + 10, b / 3 + 15, 255]);
        }
        Ok(())
    }

    pub fn message(&self, frame: &mut Frame, heading: &str, text: &str, action: &str) {
        let mut canvas = self.begin(frame, heading);
        let mut y = 89;
        for line in text.lines() {
            let mut row = String::new();
            for word in line.split_whitespace() {
                if row.len() + word.len() > 40 && !row.is_empty() {
                    canvas.text(19, y, 16.0, PAPER, &row);
                    row.clear();
                    y += 20;
                }
                if !row.is_empty() {
                    row.push(' ');
                }
                row.push_str(word);
            }
            canvas.text(19, y, 16.0, PAPER, &row);
            y += 20;
        }
        canvas.footer(action);
    }

    fn begin<'a>(&'a self, frame: &'a mut Frame, title: &str) -> Canvas<'a> {
        frame.pixels.copy_from_slice(&self.backdrop);
        let mut c = Canvas {
            frame,
            font: &self.font,
        };
        c.rect(18, 17, 4, 22, RED);
        c.text(30, 35, 25.0, PAPER, title);
        c.text(283, 32, 13.0, GOLD, env!("CARGO_PKG_VERSION"));
        c.rect(18, 47, 324, 1, GOLD);
        c
    }

    pub fn draw(&self, frame: &mut Frame, campaign: &Campaign<impl ReadAt>) {
        let sel = campaign.save.selection;
        let stage = campaign.stage();
        let hero = ["Rikimaru", "Ayame"][usize::from(sel.character)];
        let cursor = campaign.cursor;
        match &campaign.screen {
            Screen::Missions => {
                let mut c = self.begin(frame, "Tenchu  /  Shinobi Gaisen");
                c.text(19, 70, 17.0, GOLD, &stage.name);
                let rows = [
                    (
                        "Mission",
                        if stage.order == 0 {
                            "Training".into()
                        } else {
                            format!("{} / 10", stage.order)
                        },
                    ),
                    ("Character", hero.into()),
                    ("Difficulty", format!("{:?}", sel.difficulty)),
                    (
                        "Layout",
                        if sel.layout == 255 {
                            "Random".into()
                        } else {
                            (sel.layout + 1).to_string()
                        },
                    ),
                    ("Language", format!("{:?}", sel.language)),
                ];
                for (i, (key, value)) in rows.iter().enumerate() {
                    c.row(95 + 27 * i, cursor == i, key, value);
                }
                c.footer("Up / Down   Select       Left / Right   Change       X   Equip");
            }
            Screen::Inventory(items) => {
                let mut c = self.begin(frame, "Equipment");
                c.text(
                    19,
                    68,
                    16.0,
                    GOLD,
                    &format!("{hero}     /     {}", stage.name),
                );
                if stage.order == 0 {
                    c.text(19, 112, 18.0, PAPER, "Training kit");
                    c.text(19, 143, 16.0, PAPER, "Grappling hook and five shuriken");
                    c.footer("X   Begin training                         Circle   Back");
                    return;
                }
                c.inventory(campaign, items);
            }
            Screen::Paused => {
                let mut c = self.begin(frame, "Paused");
                c.text(18, 72, 18.0, GOLD, &stage.name);
                for (i, label) in ["Resume", "Choose equipment and retry", "Mission select"]
                    .iter()
                    .enumerate()
                {
                    c.row(101 + 26 * i, i == cursor, label, "");
                }
                c.text(
                    19,
                    193,
                    15.0,
                    PAPER,
                    "Left stick or D-pad   Move       Right stick   Items",
                );
                c.text(
                    19,
                    214,
                    15.0,
                    PAPER,
                    "L   Look       R   Crouch       Hold Select   Map",
                );
                c.footer("X   Choose                                Start   Resume");
            }
            Screen::Defeat => self.message(
                frame,
                "Mission failed",
                "Return to equipment to try again.",
                "X   Retry                                 Circle   Missions",
            ),
            Screen::Results(results) => {
                let mut c = self.begin(frame, "Mission complete");
                let record = results.record;
                c.text(18, 87, 25.0, GOLD, RANKS[results.score.grade as usize]);
                c.row(116, false, "Score", &results.score.total.to_string());
                c.row(142, false, "Stealth kills", &record.criticals.to_string());
                c.row(168, false, "Spotted", &record.found.to_string());
                c.row(
                    194,
                    false,
                    "Time",
                    &format!("{}:{:02}", record.clock / 1800, record.clock / 30 % 60),
                );
                c.text(19, 226, 15.0, GOLD, &format!("Saved   /   {}", stage.name));
                c.footer("X   Equipment                             Circle   Missions");
            }
            Screen::Playing => (),
        }
    }
}

struct Canvas<'a> {
    frame: &'a mut Frame,
    font: &'a FontRef<'static>,
}

impl Canvas<'_> {
    fn rect(&mut self, x: usize, y: usize, w: usize, h: usize, [r, g, b]: [u8; 3]) {
        for row in y..y + h {
            let start = row * WIDTH + x;
            self.frame.pixels[start..start + w].fill(u32::from_le_bytes([r, g, b, 255]));
        }
    }

    fn text(&mut self, x: usize, y: usize, size: f32, color: [u8; 3], text: &str) {
        let font = self.font.as_scaled(size);
        let mut pen = point(x as f32, y as f32);
        for ch in text.chars() {
            let id = font.glyph_id(ch);
            if let Some(glyph) = self
                .font
                .outline_glyph(id.with_scale_and_position(size, pen))
            {
                let min = glyph.px_bounds().min;
                glyph.draw(|dx, dy, coverage| {
                    let x = (min.x as i32 + dx as i32) as usize;
                    let y = (min.y as i32 + dy as i32) as usize;
                    if x >= WIDTH - 10 || y >= HEIGHT {
                        return;
                    }
                    let pixel = &mut self.frame.pixels[y * WIDTH + x];
                    let mut rgba = pixel.to_le_bytes();
                    for i in 0..3 {
                        rgba[i] = (f32::from(rgba[i]) * (1.0 - coverage)
                            + f32::from(color[i]) * coverage)
                            as u8;
                    }
                    *pixel = u32::from_le_bytes(rgba);
                });
            }
            pen.x += font.h_advance(id);
        }
    }

    fn row(&mut self, y: usize, selected: bool, key: &str, value: &str) {
        self.rect(18, y - 16, 324, 23, if selected { RED } else { INK });
        self.text(26, y, 17.0, if selected { PAPER } else { MUTED }, key);
        self.text(218, y, 17.0, PAPER, value);
    }

    fn inventory(&mut self, campaign: &Campaign<impl ReadAt>, items: &Loadout) {
        let available: Vec<_> = campaign
            .shop
            .order
            .iter()
            .copied()
            .filter(|&id| items.stock[id] != LOCKED)
            .collect();
        let current = campaign.shop.order[campaign.cursor];
        let cursor = available.iter().position(|&id| id == current).unwrap_or(0);
        let scroll = cursor
            .saturating_sub(2)
            .min(available.len().saturating_sub(5));
        self.text(
            19,
            89,
            14.0,
            MUTED,
            &format!("Hook equipped     /     {} of 15 taken", items.taken),
        );
        self.text(215, 89, 14.0, GOLD, "Bag      Stock");
        for (i, &id) in available.iter().skip(scroll).take(5).enumerate() {
            self.row(
                111 + 25 * i,
                id == current,
                ITEM_NAMES[id],
                &format!("{:<3}       {}", items.selected[id], items.stock[id]),
            );
        }
        self.text(
            18,
            231,
            13.0,
            MUTED,
            &format!(
                "Item {} / {}      Up / Down   Browse",
                cursor + 1,
                available.len()
            ),
        );
        self.footer("Left / Right   Pack       X   Begin mission       Circle   Back");
    }

    fn footer(&mut self, text: &str) {
        self.rect(18, 239, 324, 1, GOLD);
        self.text(18, 258, 14.0, PAPER, text);
    }
}
