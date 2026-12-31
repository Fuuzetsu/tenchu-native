//! Game-control messages precede the screen fade. Pause and the shared
//! Japanese glyph list are submitted afterwards, even when the HUD is off.
use crate::{
    cutscene::{Caption, Director, Phase},
    game::Screen,
    menu::sprite,
    pause::{Pause, entries},
    world::World,
};
use tenchu_assets::kurenai::{
    menu::Sprite,
    messages::Messages,
    player::Hero,
    ui::{Blend, Quad, SOLID},
};

const WHITE: [u8; 4] = [128; 4];
const PAUSE: usize = 200;

fn tint(alpha: f32) -> [u8; 4] {
    [128, 128, 128, alpha as u8]
}

/// Draw a line of episode-local glyph codes. Input coordinates are those
/// passed to kanji_printf, before converting 640-wide NTSC text to 512.
pub fn kanji(line: &[u16], x: i16, y: i16, size: u8) -> impl Iterator<Item = Quad> + '_ {
    let height = match size {
        1 => 32.,
        2 => 8.,
        3 => 12.,
        4 => 10.,
        5 => 24.,
        6 => 20.,
        _ => 16.,
    };
    let advance = match size {
        3 => 10.,
        5 => 20.,
        7 => 15.,
        8 => 13. * (5. / 6.),
        _ => height * (5. / 6.),
    };
    let step = ((advance * 16.) as i32) * 2;
    let y = f32::from(y);
    // DBFIX_WORDS minus header and list terminator, ten words per glyph.
    line.iter()
        .take((5120 - 18 - 2) / 10)
        .enumerate()
        .map(move |(index, &glyph)| {
            let (page, cell, top) = if glyph < 190 {
                (34, glyph, 48.)
            } else {
                (35, glyph - 190, 0.)
            };
            let u = f32::from(cell % 10) * 24.;
            let v = f32::from(cell / 10) * 24. + top;
            let left = (i32::from(x) * 16 + index as i32 * step) as f32 * 0.0625;
            let fixed = |x: f32| (x * 16.) as i32 as f32 * 0.0625 - 1792.;
            let l = fixed(0.5 + (1792. + 0.8 * left));
            let r = fixed((1792. + 0.8 * (left + 2. * height)) - 0.5);
            Quad::rect(
                page,
                [l, y + 0.5, r, y + height - 0.5],
                [u + 0.5, v + 0.5, u + 23.5, v + 23.5],
                WHITE,
                Blend::Add,
            )
            .glyph()
        })
}

/// _TcdTextDisp is reached only after the system commands for this tick.
pub fn captions_visible(director: &Director, enabled: bool) -> bool {
    enabled
        && director.playback.show_captions
        && matches!(director.phase, Phase::Playing | Phase::Finish)
}

pub fn active_captions(director: &Director, enabled: bool) -> impl Iterator<Item = &Caption> {
    let show = captions_visible(director, enabled);
    director
        .playback
        .captions
        .iter()
        .flatten()
        .filter(move |_| show)
}

pub fn subtitles(director: &Director, enabled: bool) -> Vec<Quad> {
    active_captions(director, enabled)
        .filter_map(|caption| {
            Some(kanji(
                director.current().captions.get(caption.index)?,
                caption.x,
                caption.y,
                3,
            ))
        })
        .flatten()
        .collect()
}

/// The game-over sheet occupies slot 100. Episode-specific messages
/// use the ordinary cockpit pages, including the restored slot 9.
pub fn prompts(world: &World, data: &Messages) -> Vec<Quad> {
    prompts_for(world, data, 0)
}

/// Screen sprites before the filters use the game Z buffer. The
/// narration sheet and HUD queue on GIF priority 1 after the filters.
pub struct Prompts {
    pub board: bool,
    pub stealth_trim: bool,
    pub front: Vec<Quad>,
}

const SCREEN: [f32; 4] = [0., 0., 512., 224.];

pub fn prompts_for(world: &World, data: &Messages, index: usize) -> Vec<Quad> {
    let Prompts {
        board,
        stealth_trim,
        mut front,
    } = layers_for(world, data, index);
    if stealth_trim {
        front.splice(..0, trim());
    }
    if board {
        front.insert(
            0,
            Quad::rect(SOLID, SCREEN, [0.; 4], [0, 0, 0, 255], Blend::Opaque),
        );
    }
    front
}

/// scEffectTrim is independent of the two scripted curtain tasks.
pub fn trim() -> [Quad; 2] {
    [(0., 24.), (184., 250.)].map(|(top, bottom)| {
        Quad::rect(
            SOLID,
            [0., top, 512., bottom],
            [0.; 4],
            [0, 0, 0, 255],
            Blend::Opaque,
        )
    })
}

pub fn layers_for(world: &World, data: &Messages, index: usize) -> Prompts {
    layers_with_options(world, data, index, true, None)
}

pub fn layers_with_options(
    world: &World,
    data: &Messages,
    index: usize,
    curtains: bool,
    english: Option<&mut Vec<crate::menu::Label>>,
) -> Prompts {
    let mut out = Vec::new();
    let m = &world.mission;
    let g = &m.game;
    let mut board = false;
    if let Some(story) = &world.story {
        let d = &story.director;
        let narration = matches!(m.episode, 16 | 17)
            && g.cutscene_status & 0x80 != 0
            && matches!(d.phase, Phase::Playing | Phase::Finish);
        board = d.black_board() || narration || g.cutscene_status & 0x40 != 0;
        if narration {
            out.push(Quad::rect(
                27,
                SCREEN,
                [0., 0., 512., 448.],
                WHITE,
                Blend::Alpha,
            ));
        }
    }
    let stealth = match index {
        0 => Some(&m.stealth),
        1 => world.partner.as_deref().map(|p| &p.stealth),
        _ => None,
    }
    .filter(|_| !g.event_active);
    m.particles
        .scene_quads(&world.data.effects, g.paused, &mut out);
    if let Some(s) = stealth {
        s.draw_stealth(m.episode, index, g.paused, &mut out);
    }
    if let Some(tutorial) = &world.tutorial {
        out.extend_from_slice(tutorial.menu_quads(english));
        tutorial.coop_markers(world, index, &mut out);
    } else {
        game_messages(world, data, &mut out);
    }
    if let Some(s) = stealth {
        s.draw_cuts(
            m.episode,
            index,
            world.show_hud && g.cutscene_status & 1 == 0,
            curtains,
            &mut out,
        );
    }
    Prompts {
        board,
        stealth_trim: curtains && !g.paused && stealth.is_some_and(|s| s.letterbox()),
        front: out,
    }
}

fn game_messages(world: &World, data: &Messages, out: &mut Vec<Quad>) {
    let m = &world.mission;
    let g = &m.game;
    if g.screen == Screen::GameOver {
        out.extend_from_slice(m.particles.stage.game_over());
    }
    let mut draw = |page, s: Sprite, alpha| out.push(sprite(page, s, s.pos, tint(alpha)));
    match g.screen {
        Screen::Continue => {
            for &s in &data.game_over[..2] {
                draw(100, s, g.prompt_alpha);
            }
        }
        Screen::GameOver => {
            let hero = usize::from(world.data.definition.hero == Hero::Ayame);
            draw(100, data.game_over[2], g.prompt_alpha);
            draw(100, data.game_over[3], g.message_alpha);
            draw(100, data.game_over[4 + hero], g.message_alpha);
        }
        Screen::Playing if !g.continuing && m.episode == 3 && g.episode_step == 4 => {
            for (i, alpha) in [g.prompt_alpha, g.message_alpha].into_iter().enumerate() {
                if g.prompt_flags & (1 << i) != 0 {
                    draw(31, data.pursuit[i], alpha);
                }
            }
        }
        Screen::Playing if !g.continuing && m.episode == 2 && g.cutscene_status & 0x31 == 0 => {
            let e = &g.elimination;
            if g.episode_step >= 4 {
                for s in data.elimination {
                    draw(0, s, e.alpha);
                }
            } else if world.show_hud {
                let parts = [(4, 82), (usize::from(e.frame), 66)];
                for (tile, y) in parts {
                    for i in 0..e.flames {
                        out.push(sprite(5, data.flames[tile], [i as i16 * 16 + 16, y], WHITE));
                    }
                }
                if let Some(i) = e.fading {
                    for (tile, y) in parts {
                        out.push(sprite(
                            5,
                            data.flames[tile],
                            [i as i16 * 16 + 16, y],
                            tint(e.alpha),
                        ));
                    }
                }
            }
        }
        _ => (),
    }
}

fn pause_label(s: Sprite, alpha: u8) -> Quad {
    let mut quad = sprite(PAUSE, s, s.pos, [128, 128, 128, alpha]).glyph();
    // setSprPauseStrings omits the half-texel bias on the first corner.
    quad.uv[0][0] -= 0.5;
    quad.uv[0][1] -= 0.5;
    quad.uv[1][1] -= 0.5;
    quad.uv[2][0] -= 0.5;
    quad
}

fn confirmation(out: &mut Vec<Quad>) {
    for (row, [t, b]) in [[144., 152.], [152., 176.], [176., 184.]]
        .into_iter()
        .enumerate()
    {
        for (column, [l, r]) in [[48., 64.], [64., 448.], [448., 464.]]
            .into_iter()
            .enumerate()
        {
            let u = 304. + column as f32 * 16.;
            let v = row as f32 * 16.;
            out.push(Quad::rect(
                PAUSE,
                [l, t, r, b],
                [u, v, u + 15., v + 15.],
                WHITE,
                Blend::Alpha,
            ));
        }
    }
}

// dbfix_printf uses the 8×16 ASCII cells above the Japanese glyphs. The
// original score display sets both size registers to eight for these lines.
fn debug_line(out: &mut Vec<Quad>, y: f32, text: &str) {
    for (column, byte) in text.bytes().enumerate() {
        let cell = byte - 0x20;
        let u = f32::from(cell % 32) * 8.;
        let v = f32::from(cell / 32) * 16.;
        let x = 16. + column as f32 * 8.;
        out.push(
            Quad::rect(
                34,
                [x, y, x + 7., y + 7.],
                [u + 0.5, v + 0.5, u + 7.5, v + 15.5],
                WHITE,
                Blend::Add,
            )
            .glyph(),
        );
    }
}

/// Paused menu, loading indicator and glyph list. Page numbers 100 and
/// higher (except SOLID) refer to upload slots instead of resident pages.
pub fn overlay(world: &World, data: &Messages, pause: &Pause, enabled: bool) -> Vec<Quad> {
    overlay_localized(world, data, pause, enabled, None)
}

pub fn overlay_localized(
    world: &World,
    data: &Messages,
    pause: &Pause,
    enabled: bool,
    mut english: Option<(&mut Vec<crate::menu::Label>, bool)>,
) -> Vec<Quad> {
    let mut out = Vec::new();
    let menu = pause.visible && !world.streaming.load_pause && world.mission.game.paused;
    if menu {
        if pause.tone != 0 {
            // 0x46 subtracts a fraction of destination RGB.
            out.push(Quad::rect(
                SOLID,
                [0., 0., 512., 224.],
                [0.; 4],
                [0, 0, 0, pause.tone],
                Blend::Alpha,
            ));
        }
        if let Some((ref mut labels, online)) = english {
            crate::menu::pause_text(world, pause, online, labels);
        } else if pause.confirming {
            confirmation(&mut out);
            out.push(pause_label(data.pause[6], 128));
        } else {
            for (i, &(label, _)) in entries(world.mission.mode).iter().enumerate() {
                out.push(pause_label(
                    data.pause[label],
                    if i == pause.line { 128 } else { 64 },
                ));
            }
        }
        if pause.blink && english.is_none() {
            out.push(
                Quad::rect(
                    PAUSE,
                    [128., 24., 383., 48.],
                    [0.5, 0.5, 255.5, 47.5],
                    WHITE,
                    Blend::Alpha,
                )
                .glyph(),
            );
        }
    }
    if let Some(alpha) = pause.loading {
        out.push(
            Quad::rect(
                201,
                [318., 135., 512., 199.],
                [0.5, 0.5, 194.5, 128.5],
                [128, 128, 128, alpha],
                Blend::Alpha,
            )
            .glyph(),
        );
    }
    if let Some((score, ticks)) = world.score_display {
        debug_line(&mut out, 148., &format!("SCORE:{score}"));
        debug_line(
            &mut out,
            156.,
            &format!("TIME {:03}:{:02}", ticks / 3600, ticks % 3600 / 60),
        );
    }
    if let Some(story) = &world.story {
        out.extend(subtitles(&story.director, enabled));
    }
    if menu && english.is_none() {
        for (index, line) in data.objectives.iter().enumerate() {
            let y = [43, 72, 90, 108][index / 2];
            out.extend(kanji(line, 20, y, if index < 2 { 0 } else { 3 }));
        }
    }
    out
}

pub fn quads(world: &World, data: &Messages, pause: &Pause, enabled: bool) -> Vec<Quad> {
    let mut out = prompts(world, data);
    out.extend(overlay(world, data, pause, enabled));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kanji_changes_pages_after_the_last_cell_and_truncates_each_endpoint() {
        let row: Vec<_> = kanji(&[189, 190], 20, 43, 0).collect();
        assert_eq!(row[0].page, 34);
        assert_eq!(row[0].uv[0], [216.5, 480.5]);
        assert_eq!(row[1].page, 35);
        assert_eq!(row[1].uv[0], [0.5, 0.5]);
        assert_eq!(row[0].xy[0], [16.5, 43.5]);
        assert_eq!(row[0].xy[3], [41.0625, 58.5]);
        assert_eq!(row[1].xy[0], [37.75, 43.5]);
    }
}
