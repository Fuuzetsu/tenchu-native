use super::{Canvas, DiscSource, GameAssets, Image, Language, Result, raster::Sprite};
use crate::settings::MenuButtons;
use tenchu_core::input::{CIRCLE, CROSS, SQUARE, TRIANGLE};

/// The controller legends are part of each localized TIM. Keep its lettering,
/// Start marker and artwork, including any installed replacement background.
pub(super) struct Buttons {
    circle: Image,
    cross: Image,
    triangle: Image,
    square: Image,
}

fn localized<T>(language: Language, [en, fr, it, ja]: [T; 4]) -> T {
    match language {
        Language::English => en,
        Language::French => fr,
        Language::Italian => it,
        Language::Japanese => ja,
    }
}

// Replacement packs can move or omit button names. Draw the disc's entire
// legend over the replacement so icons and lettering share one coordinate system.
pub(super) fn legend(canvas: &mut Canvas, image: &Image, [x, y, w, h]: [usize; 4]) {
    if canvas.frame.is_none() || image.size != [320, 240] {
        return;
    }
    let pixels = image
        .pixels
        .chunks_exact(320)
        .skip(y)
        .take(h)
        .flat_map(|row| {
            row[x..x + w]
                .iter()
                .map(|&word| if word == 0 { 0x8000 } else { word })
        })
        .collect();
    let strip = Image::from_pixels([w, h], pixels);
    canvas.sprite(Sprite::new(
        &strip,
        (x + w / 2) as f32 - 160.,
        (y + h / 2) as f32 - 120.,
    ));
}

impl Buttons {
    pub fn load(assets: &GameAssets<DiscSource>) -> Result<Self> {
        let shop = Image::parse(&assets.asset("DEMO/ITEMSELE.TIM")?)?;
        let menu = assets.asset("DEMO/MENU/MENU_E.ARC")?;
        let select = Image::parse(tenchu_assets::model::arc_entry(&menu, 3)?)?;
        let button = |image: &Image, x: usize, y: usize| -> Result<Image> {
            if x + 10 > image.size[0] || y + 10 > image.size[1] {
                return Err("Incomplete controller legend".into());
            }
            let pixels = image
                .pixels
                .chunks_exact(image.size[0])
                .skip(y)
                .take(10)
                .flat_map(|row| row[x..x + 10].iter().copied())
                .collect();
            Ok(Image::from_pixels([10, 10], pixels))
        };
        let circle = button(&shop, 11, 210)?;
        let cross = button(&shop, 49, 210)?;
        let triangle = button(&select, 59, 6)?;
        // Square returns an item in the port. The original has no Square legend,
        // so keep the same button surround and draw its inset in pink.
        let mut square = button(&shop, 11, 210)?;
        for y in 2..=7 {
            for x in 2..=7 {
                square.pixels[y * 10 + x] = if matches!(x, 2 | 7) || matches!(y, 2 | 7) {
                    24 | (12 << 5) | (19 << 10)
                } else {
                    6 | (6 << 5) | (7 << 10)
                };
            }
        }
        Ok(Self {
            circle,
            cross,
            triangle,
            square,
        })
    }

    fn draw(&self, canvas: &mut Canvas, button: u16, [x, y]: [i16; 2]) {
        let image = match button {
            CIRCLE => &self.circle,
            CROSS => &self.cross,
            TRIANGLE => &self.triangle,
            SQUARE => &self.square,
            _ => unreachable!(),
        };
        canvas.sprite(Sprite::new(image, f32::from(x - 160), f32::from(y - 120)));
    }

    pub fn shop(&self, canvas: &mut Canvas, buttons: MenuButtons, language: Language, rnk: bool) {
        let [add, remove, y] = if rnk {
            [11, 45, 225]
        } else {
            localized(
                language,
                [[16, 54, 215], [14, 61, 215], [15, 75, 215], [14, 51, 216]],
            )
        };
        let (confirm, _) = buttons.buttons();
        if confirm != CIRCLE {
            self.draw(canvas, confirm, [add, y]);
        }
        self.draw(canvas, SQUARE, [remove, y]);
    }

    pub fn training(&self, canvas: &mut Canvas, buttons: MenuButtons, language: Language) {
        let (_, back) = buttons.buttons();
        let quit = localized(language, [[204, 212], [180, 214], [185, 214], [186, 212]]);
        self.draw(canvas, back, quit);
    }

    pub fn results(
        &self,
        canvas: &mut Canvas,
        buttons: MenuButtons,
        language: Language,
        has_next: bool,
    ) {
        if buttons == MenuButtons::CircleCross {
            return;
        }
        let (confirm, back) = buttons.buttons();
        let next = if has_next {
            let [x, quit, y] = localized(
                language,
                [[23, 65, 214], [19, 109, 212], [21, 75, 214], [17, 90, 215]],
            );
            self.draw(canvas, back, [quit, y]);
            [x, y]
        } else {
            localized(language, [[75, 214], [96, 214], [71, 214], [85, 215]])
        };
        self.draw(canvas, confirm, next);
    }
}
