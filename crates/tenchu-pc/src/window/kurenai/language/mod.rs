//! Draw translated text in the same field coordinates and render pass as
//! the disc lettering. No window, system fonts or additional input surface.
mod captions;
use super::{
    geometry::{Mesh, Page},
    gpu::Gpu,
};
use ab_glyph::{Font, FontRef, ScaleFont, point};
use std::sync::OnceLock;
use tenchu_assets::{
    kurenai::{
        cutscene::fatal_shadows::Captions,
        ui::{Blend, Quad},
    },
    pixels::Image,
};
use tenchu_kurenai::{
    menu::Label,
    messages::{active_captions, captions_visible},
    world::World,
};

const CELL: usize = 64;
const WIDTH: usize = CELL * 16;
const HEIGHT: usize = CELL * 7;
const EXTRA: [char; 2] = ['é', 'ï'];
const BASE: f32 = 45.;

struct Atlas {
    image: Image,
    advances: [f32; 95 + EXTRA.len()],
    cap: f32,
}

impl Atlas {
    fn build() -> Self {
        let font = FontRef::try_from_slice(include_bytes!(
            "../../../../data/hd-font/TenchuUISans-Regular.ttf"
        ))
        .unwrap();
        let font = font.as_scaled(54.);
        let mut rgba = vec![0; WIDTH * HEIGHT * 4];
        let mut cap = 0.;
        let advances = std::array::from_fn(|i| {
            let ch = if i < 95 {
                (i as u8 + 32) as char
            } else {
                EXTRA[i - 95]
            };
            let id = font.glyph_id(ch);
            let glyph = id.with_scale_and_position(font.scale(), point(8., BASE));
            if let Some(shape) = font.outline_glyph(glyph) {
                let bounds = shape.px_bounds();
                if ch == 'H' {
                    cap = bounds.height();
                }
                let x0 = i % 16 * CELL + bounds.min.x as usize;
                let y0 = i / 16 * CELL + bounds.min.y as usize;
                shape.draw(|x, y, a| {
                    let x = x0 + x as usize;
                    let y = y0 + y as usize;
                    let p = y * WIDTH + x;
                    let ink = (a * 255.).round() as u8;
                    rgba[4 * p..4 * p + 3].fill(ink);
                    // A dark edge keeps captions readable with the bars hidden.
                    for dy in -3isize..=3 {
                        for dx in -3isize..=3 {
                            if dx * dx + dy * dy <= 9 {
                                let (u, v) = (x.wrapping_add_signed(dx), y.wrapping_add_signed(dy));
                                if u / CELL == i % 16 && v / CELL == i / 16 {
                                    let at = 4 * (v * WIDTH + u) + 3;
                                    rgba[at] = rgba[at].max(ink);
                                }
                            }
                        }
                    }
                });
            }
            font.h_advance(id)
        });
        Self {
            image: Image {
                size: [WIDTH as u32, HEIGHT as u32],
                rgba,
            },
            advances,
            cap,
        }
    }

    fn draw(&self, frame: &mut Mesh, page: Page, label: &Label, text: &str) {
        let glyphs = text.chars().map(|c| match c {
            ' '..='~' => c as usize - 32,
            _ => EXTRA
                .iter()
                .position(|&e| e == c)
                .map_or('?' as usize - 32, |i| 95 + i),
        });
        let width = glyphs.clone().map(|i| self.advances[i]).sum::<f32>();
        if width == 0. || label.color[3] == 0 {
            return;
        }
        // A 512 by 224 field fills a 4:3 viewport.
        const ASPECT: f32 = 224. * 4. / (512. * 3.);
        let sx = (label.height / (self.cap * ASPECT)).min(label.width / width);
        let sy = sx * ASPECT;
        let mut x = label.center[0] - (width * 0.5 + 8.) * sx;
        let y = label.center[1] - (BASE - self.cap * 0.5) * sy;
        let cell = CELL as f32;
        for i in glyphs {
            if i != 0 {
                let u = (i % 16 * CELL) as f32;
                let v = (i / 16 * CELL) as f32;
                frame.quad(
                    page,
                    &Quad::rect(
                        page.image,
                        [x, y, x + cell * sx, y + cell * sy],
                        [u, v, u + cell, v + cell],
                        label.color,
                        Blend::Alpha,
                    ),
                );
            }
            x += self.advances[i] * sx;
        }
    }
}

pub(super) fn draw(
    gpu: &mut Gpu,
    frame: &mut Mesh,
    labels: &[Label],
    buttons: crate::settings::MenuButtons,
) {
    if labels.is_empty() {
        return;
    }
    static FONT: OnceLock<Atlas> = OnceLock::new();
    let font = FONT.get_or_init(Atlas::build);
    let image = match gpu.font {
        Some(id) => id,
        None => {
            let id = gpu.upload(std::slice::from_ref(&font.image));
            gpu.font = Some(id);
            id
        }
    };
    let page = Page {
        image,
        size: font.image.size,
        origin: [0; 2],
    };
    for label in labels {
        if label.commands && buttons != crate::settings::MenuButtons::CircleCross {
            let commands = label
                .text
                .split("     ")
                .map(|cmd| buttons.kurenai_prompt(cmd))
                .collect::<Vec<_>>()
                .join("     ");
            font.draw(frame, page, label, &commands);
        } else {
            font.draw(frame, page, label, &label.text);
        }
    }
}

/// Only replace a complete caption. Unknown scenes keep the disc lettering.
pub(super) fn subtitles(
    world: &World,
    enabled: bool,
    imported: Option<&Captions>,
) -> Option<Vec<Label>> {
    let d = &world.story.as_ref()?.director;
    if !captions_visible(d, enabled) {
        return None;
    }
    let episode = world.mission.episode;
    let scene = d.current().definition.id;
    let p = &d.playback;
    if let Some(rows) = imported.and_then(|text| text.rows(episode, scene, p.cut, p.frame)) {
        return Some(
            rows.iter()
                .enumerate()
                .filter(|(_, line)| !line.is_empty())
                .map(|(i, line)| Label::new(line, 256., 195. + 16. * i as f32, 464., 9.))
                .collect(),
        );
    }
    active_captions(d, enabled)
        .map(|cue| {
            let line = captions::lookup(episode, scene, cue.index)?;
            Some(Label::new(line, 256., f32::from(cue.y) + 11., 464., 9.))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tenchu_assets::{Result, kurenai::Assets};

    #[test]
    fn english_dialogue_uses_the_right_branch_and_scene() {
        assert_eq!(captions::lookup(0, 0, 0), Some("Why...?"));
        assert_eq!(captions::lookup(16, 0, 33), Some("Find Manjiro first."));
        assert_eq!(captions::lookup(17, 0, 33), Some("Rin."));
        assert_eq!(captions::lookup(17, 4, 14), Some("Let's go home."));
        assert_eq!(captions::lookup(17, 4, 15), None);
        assert_eq!(captions::lookup(32, 0, 0), None);
    }

    #[test]
    #[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
    fn kurenai_disc_english_caption_coverage() -> Result<()> {
        let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
        let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
        let mut count = 0;
        for ep in 0..18 {
            for scene in assets.cutscenes(ep)?.scenes {
                let id = scene.definition.id;
                for cut in &scene.cuts {
                    for cue in &cut.tracks[0] {
                        if cue.opcode() != 0x74 {
                            continue;
                        }
                        let slot = cue.argument() as u16 as usize;
                        assert!(slot < scene.captions.len());
                        let text = captions::lookup(ep.into(), id, slot)
                            .unwrap_or_else(|| panic!("episode {ep}, scene {id}, cue {slot}"));
                        assert!(text.is_ascii() && !text.is_empty());
                        count += 1;
                    }
                }
            }
        }
        assert_eq!(count, 1087);
        Ok(())
    }
}
