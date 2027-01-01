use super::{
    Action, Campaign, Canvas, Frontend, Image, Title,
    raster::{Blend, Sprite},
};
#[cfg(not(target_arch = "wasm32"))]
use crate::tenchu1::MenuArt;
use egui::Color32;
use std::collections::BTreeMap;

pub(super) struct UsTitle {
    pub images: Vec<Image>,
    pub labels: Vec<Image>,
}

pub(super) struct Items {
    pub room: Image,
    pub numbers: Image,
}

pub(super) struct Options {
    pub sunset: Image,
    boards: Image,
    values: Image,
}

#[derive(Default)]
pub(super) struct Artwork {
    #[cfg(not(target_arch = "wasm32"))]
    selected: MenuArt,
    pub title: Option<UsTitle>,
    pub hints: BTreeMap<usize, Image>,
    pub items: Option<Items>,
    pub options: Option<Options>,
}

#[cfg(not(target_arch = "wasm32"))]
mod load {
    use super::*;
    use crate::tenchu1::discs::resource;
    use tenchu_assets::{
        ReadAt, Result,
        model::arc_entry,
        tenchu1::{Edition, Resources},
    };

    fn image(bytes: &[u8], size: [usize; 2]) -> Result<Image> {
        let image = Image::parse(bytes)?;
        if image.size != size {
            return Err(format!("Unexpected regional picture size {:?}", image.size));
        }
        Ok(image)
    }

    fn sprites(bytes: &[u8], sizes: &[[usize; 2]]) -> Result<Vec<Image>> {
        sizes
            .iter()
            .enumerate()
            .map(|(i, &size)| image(arc_entry(bytes, i)?, size))
            .collect()
    }

    fn title(res: &Resources<'_, impl ReadAt>) -> Result<UsTitle> {
        // SLUS-00706 MENU.EXE 80018e30. The last two TTL_N entries are meshes.
        let images = sprites(
            &res.asset("DEMO/OPEN/TITLE.ARC")?,
            &[
                [320, 240],
                [240, 88],
                [196, 88],
                [228, 34],
                [32, 160],
                [32, 128],
                [24, 32],
                [48, 68],
                [16, 16],
                [16, 16],
            ],
        )?;
        let labels = sprites(
            &res.asset("DEMO/OPEN/TTL_N.ARC")?,
            &[[152, 52], [152, 52], [112, 96], [112, 96]],
        )?;
        Ok(UsTitle { images, labels })
    }

    fn items(res: &Resources<'_, impl ReadAt>) -> Result<Items> {
        Ok(Items {
            room: image(&res.asset("DEMO/SEL_ITEM.TIM")?, [320, 240])?,
            numbers: image(&res.asset("DEMO/NUMBER.TIM")?, [192, 16])?,
        })
    }

    fn options(res: &Resources<'_, impl ReadAt>) -> Result<Options> {
        let archive = res.asset("DEMO/OPEN04.ARC")?;
        Ok(Options {
            sunset: image(arc_entry(&archive, 0)?, [320, 240])?,
            boards: image(arc_entry(&archive, 2)?, [92, 161])?,
            values: image(arc_entry(&archive, 6)?, [64, 96])?,
        })
    }

    impl Artwork {
        pub(super) fn load(selected: MenuArt, campaign: &Campaign) -> Self {
            let mut art = Self {
                selected,
                ..Self::default()
            };
            if selected.us_title {
                art.title = resource(Edition::StealthAssassinsUs, title);
            }
            if selected.rnk_hints || selected.rnk_items || selected.rnk_options {
                resource(Edition::Rittai, |res| {
                    if selected.rnk_items {
                        art.items = items(res).ok();
                    }
                    if selected.rnk_options {
                        art.options = options(res).ok();
                    }
                    if selected.rnk_hints {
                        for stage in &campaign.stages {
                            if matches!(stage.order, 4 | 5) {
                                continue;
                            }
                            let path = format!("STAGE/{}/TITLE.TIM", stage.directory);
                            if let Ok(panel) =
                                res.asset(&path).and_then(|data| image(&data, [256, 137]))
                            {
                                art.hints.insert(stage.order as usize, panel);
                            }
                        }
                    }
                    Ok(())
                });
            }
            art
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Frontend {
    pub(crate) fn invalidate_regional_art(&mut self) {
        if self.option_selection == EXIT {
            self.option_selection = 0;
        }
        self.regional = Artwork::default();
        self.dirty = true;
    }

    pub(super) fn regional_art(&mut self, selected: MenuArt, campaign: &Campaign) {
        if self.regional.selected != selected {
            let options = self.regional.options.is_some();
            self.regional = Artwork::load(selected, campaign);
            if self.regional.options.is_some() != options
                && matches!(self.option_selection, 0 | 1 | EXIT)
            {
                self.option_selection = usize::from(self.regional.options.is_some());
            }
            self.dirty = true;
        }
    }
}

// Keep the three US actions in disc order and let the carousel reach the editor too.
const US_ORDER: [usize; 4] = [0, 1, 3, 2];

pub(super) fn title_delta(selection: Option<usize>, direction: i32) -> i32 {
    let Some(current) = selection else {
        return direction;
    };
    let row = US_ORDER.iter().position(|&i| i == current).unwrap();
    US_ORDER[(row as i32 + direction).rem_euclid(4) as usize] as i32 - current as i32
}

impl UsTitle {
    pub(super) fn recolor(&mut self, title: &Title, mut random: tenchu_core::random::Random) {
        let blood = if title.selection.is_some() {
            42
        } else {
            title.clock as i32 - 650
        };
        if blood >= 0 {
            // CLUT write order from SLUS-00706 MENU.EXE 8004ee50.
            let order = [7, 12, 11, 3, 4, 8, 5, 9, 10, 13, 0, 1, 6, 2];
            let mut palette = [0; 16];
            for i in order.into_iter().take(blood as usize / 3) {
                palette[i] = (random.next15() as u16 & 15) | 16;
            }
            for (i, color) in palette.into_iter().enumerate() {
                self.images[7].recolor(i, color);
            }
        }
    }

    pub(super) fn paint(&self, canvas: &mut Canvas, title: &Title) {
        let images = &self.images;
        // MENU.EXE 80019ebc. Use the frontend clock even when presentation skips ticks.
        let phase = |start: i32| {
            if title.selection.is_some() {
                128
            } else {
                (title.clock as i32 - start + 1).min(128)
            }
        };
        let logo = phase(400);
        if logo >= 0 {
            let remaining = (128 - logo) as f32;
            let scale = 1.0 + remaining / 128.0;
            canvas.sprite(
                Sprite::new(&images[1], 0.0, remaining - 60.0)
                    .light(logo)
                    .scale(scale, scale)
                    .blend(Blend::Subtract),
            );
        }
        let subtitle = phase(500);
        if subtitle > 0 {
            canvas.sprite(
                Sprite::new(&images[2], 0.0, 60.0)
                    .light(subtitle)
                    .blend(Blend::Subtract),
            );
            canvas.sprite(
                Sprite::new(&images[3], 0.0, 2.0)
                    .light(subtitle)
                    .scale(subtitle as f32 / 128.0, 1.0)
                    .blend(Blend::Subtract),
            );
        }
        if title.selection.is_some() || title.clock >= 650 {
            canvas.sprite(Sprite::new(&images[6], -85.0, 45.0));
            canvas.sprite(Sprite::new(&images[7], -89.0, 9.0));
        }
        let copyright = phase(700);
        if copyright >= 0 {
            for (i, x) in [-76.0, 76.0].into_iter().enumerate() {
                canvas.sprite(
                    Sprite::new(&self.labels[i], x, 82.0)
                        .light(copyright)
                        .blend(Blend::Add),
                );
            }
        }
        if let Some(selection) = title.selection {
            let row = US_ORDER.iter().position(|&i| i == selection).unwrap();
            if row == 3 {
                canvas.text_label(
                    Sprite::new(&self.labels[2], 0.0, 44.0).row(0, 3),
                    "MISSION EDITOR",
                    Color32::WHITE,
                );
            } else {
                for i in [3, 2] {
                    canvas.sprite(
                        Sprite::new(&self.labels[i], 0.0, 44.0)
                            .row(row, 3)
                            .scale(1.0, 0.75)
                            .blend(if i == 3 { Blend::Add } else { Blend::Opaque }),
                    );
                }
            }
            for (y, flip) in [(28.0, 1.0), (60.0, -1.0)] {
                for image in &images[8..10] {
                    canvas.sprite(
                        Sprite::new(image, 0.0, y)
                            .scale(1.0, flip)
                            .blend(Blend::Average),
                    );
                }
            }
        }
    }
}

// OPEN04's seven left-hand plaques, followed by Gaisen's four additional choices.
pub(super) const EXIT: usize = 10;
const OPTIONS: [(usize, [i16; 2]); 11] = [
    (1, [-100, -90]),
    (2, [-100, -60]),
    (3, [-100, -30]),
    (4, [-100, 0]),
    (7, [-100, 30]),
    (6, [-100, 60]),
    (EXIT, [-100, 90]),
    (0, [96, -30]),
    (5, [96, 0]),
    (8, [96, 30]),
    (9, [96, 90]),
];

pub(super) fn option_at(x: f32, y: f32) -> Option<usize> {
    OPTIONS.into_iter().find_map(|(id, [cx, cy])| {
        ((x - f32::from(cx)).abs() <= 46.0 && (y - f32::from(cy)).abs() <= 12.0).then_some(id)
    })
}

pub(super) fn move_option(current: usize, action: Action) -> usize {
    let direction = match action {
        Action::Up => [0, -1],
        Action::Down => [0, 1],
        Action::Left => [-1, 0],
        Action::Right => [1, 0],
        _ => return current,
    };
    let row = OPTIONS.iter().position(|&(id, _)| id == current).unwrap();
    OPTIONS[super::preparation::navigate(&OPTIONS.map(|(_, p)| p), row, direction)].0
}

impl Frontend {
    pub(super) fn paint_rnk_options(&mut self, campaign: &Campaign, labels: &[&str; 10]) {
        let art = self.regional.options.as_ref().unwrap();
        let boards = &art.boards;
        let english = self.canvas.sharp_text && self.language == super::Language::English;
        for (row, (id, [x, y])) in OPTIONS.into_iter().enumerate() {
            let selected = id == self.option_selection;
            let x = f32::from(x) - if selected { 2.0 } else { 0.0 };
            let y = f32::from(y);
            let blend = if selected {
                Blend::Opaque
            } else {
                Blend::Average
            };
            if row < 7 && !english {
                self.canvas
                    .sprite(Sprite::new(boards, x, y).row(row, 7).blend(blend));
                continue;
            }
            // Fill the lettering area with the unprinted wood beside the inscription.
            for (offset, u, width, scale) in
                [(-42.0, 0, 8, 1.0), (0.0, 7, 4, 19.0), (42.0, 84, 8, 1.0)]
            {
                self.canvas.sprite(
                    Sprite::new(boards, x + offset, y)
                        .region([u, 0, width, 23])
                        .scale(scale, 1.0)
                        .blend(blend),
                );
            }
            if self.canvas.sharp_text {
                self.canvas.text_label(
                    Sprite::new(boards, x, y).region([0, 0, 82, 17]),
                    if id == EXIT { "Exit" } else { labels[id] },
                    if selected {
                        Color32::WHITE
                    } else {
                        Color32::from_gray(210)
                    },
                );
            } else {
                // Gaisen's menu labels are left aligned. Center just the ink on each sign.
                let labels = &self.option_images[9];
                let height = labels.size[1] / 10;
                let width = if id == 5 { 72 } else { 54 };
                self.canvas.sprite(
                    Sprite::new(labels, x, y)
                        .region([0, id * height, width, height])
                        .blend(Blend::Subtract),
                );
            }
        }
        let values = &art.values;
        use tenchu_core::ai::Difficulty;
        for (first, y, right, names) in [
            (
                0,
                -90.0,
                campaign.options.difficulty == Difficulty::Hard,
                ["Easy", "Hard"],
            ),
            (2, -60.0, !self.preferences.stereo, ["Stereo", "Mono"]),
            (4, 60.0, !self.preferences.rumble, ["On", "Off"]),
        ] {
            if first == 0 && campaign.options.difficulty == Difficulty::Normal {
                let normal = &self.option_images[13];
                if self.canvas.sharp_text {
                    self.canvas.text_label(
                        Sprite::new(normal, 60.0, y).row(1, 7),
                        if english { "Normal" } else { "普通" },
                        Color32::WHITE,
                    );
                } else {
                    option_value(&mut self.canvas, normal, [1, 7], 60.0, y, true);
                }
                continue;
            }
            for (i, name) in names.into_iter().enumerate() {
                let selected = usize::from(right) == i;
                let x = 24.0 + 72.0 * i as f32;
                let value = Sprite::new(values, x, y).row(first + i, 6);
                if english {
                    self.canvas.text_label(
                        value,
                        name,
                        if selected {
                            Color32::WHITE
                        } else {
                            Color32::GRAY
                        },
                    );
                } else {
                    option_value(&mut self.canvas, values, [first + i, 6], x, y, selected);
                }
            }
        }
    }
}

fn option_value(
    canvas: &mut Canvas,
    image: &Image,
    [row, count]: [usize; 2],
    x: f32,
    y: f32,
    selected: bool,
) {
    for (dx, dy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        canvas.sprite(
            Sprite::new(image, x + dx, y + dy)
                .row(row, count)
                .blend(Blend::Subtract),
        );
    }
    canvas.sprite(
        Sprite::new(image, x, y)
            .row(row, count)
            .light(if selected { 128 } else { 40 }),
    );
}
