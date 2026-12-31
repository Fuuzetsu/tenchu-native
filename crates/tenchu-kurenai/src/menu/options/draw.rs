use super::{Options, Page, State};
use crate::menu::alpha;
use crate::save::Save;
use tenchu_assets::kurenai::{
    menu::{Art, Definition},
    ui::{Blend, Quad, SOLID},
};

fn offset(mut q: Quad, x: f32) -> Quad {
    for v in &mut q.xy {
        v[0] += x;
    }
    q
}

fn toggle(
    out: &mut Vec<Quad>,
    art: &Art,
    sprites: &[Definition],
    kind: usize,
    left: bool,
    a: u8,
    dx: f32,
) {
    let brackets = art.options.brackets[kind][usize::from(!left)];
    for (i, s) in sprites.iter().take(4).enumerate() {
        let mut q = s.quad(art);
        let mut opacity = a;
        if i >= 2 {
            q = offset(q, brackets[i - 2] as f32 / 16. - 1792. - s.x as f32);
        } else if left == (i == 1) {
            opacity >>= 1;
        }
        out.push(offset(
            alpha(if i < 2 { q.glyph() } else { q }, opacity),
            dx,
        ));
    }
}

fn numbers(out: &mut Vec<Quad>, art: &Art, y: f32, a: u8, scale: f32, digits: &[u8]) {
    let mut x = 232.;
    let w = 8. * scale;
    for &d in digits {
        if d != 255 {
            let u = f32::from(d) * 8. + 0.5;
            out.push(
                Quad::rect(
                    art.page(10),
                    [x, y, x + w, y + 12. * scale],
                    [u, 284.5, u + 7., 307.5],
                    [128, 128, 128, a],
                    Blend::Alpha,
                )
                .glyph(),
            );
        }
        x += w;
    }
}

impl Options {
    fn opacity(&self) -> u8 {
        let t = match self.state {
            State::ShowPage => self.timer - 1,
            State::Hide | State::HidePage | State::SaveLoad if self.row != 2 => self.timer + 1,
            _ => 15,
        }
        .clamp(0, 15);
        (128 - (15 - t) * 128 / 15) as u8
    }

    pub(in crate::menu) fn english(
        &self,
        save: &Save,
        quads: &mut Vec<Quad>,
        labels: &mut Vec<crate::menu::Label>,
    ) {
        use crate::menu::Label;
        if quads.is_empty() {
            return;
        }
        if let Some(card) = &self.card {
            if let Some(guide) = card.guide() {
                quads.truncate(if self.state == State::SaveLoad { 2 } else { 0 });
                Label::prompt(labels, guide);
            }
            return;
        }
        if matches!(
            self.state,
            State::SavePrompt | State::Saving | State::AskTutorial | State::StartTutorial
        ) {
            quads.clear();
            if let Some(guide) = self.guide(save) {
                Label::prompt(labels, guide);
            }
            return;
        }
        let (title, count) = match self.page {
            Page::Top => (
                if self.initial {
                    "Initial setup"
                } else {
                    "Options"
                },
                6,
            ),
            Page::Memory => ("Save data", 3),
            Page::Sound => ("Sound", 4),
            Page::Display => ("Display", 4),
            Page::Config => ("Controls", 11),
            Page::Bright => return,
        };
        // Keep the animated backdrop and the intro's red field.
        let intro = self.state == State::Intro;
        quads.truncate(if intro { 3 } else { 2 });
        if intro && self.timer < 40 {
            return;
        }
        if matches!(self.state, State::Prompt | State::Confirm | State::Defaults) {
            if let Some(guide) = self.guide(save) {
                Label::prompt(labels, guide)
            }
            return;
        }
        let selected = if self.page == Page::Top {
            self.row
        } else {
            self.sub
        };
        let gap = if count > 6 { 14. } else { 21. };
        labels.push(Label::new(title, 256., 24., 340., 12.));
        for i in 0..count {
            if let Some(row) = self.row_text(save, i) {
                let y = 114. + (i as f32 - (count - 1) as f32 * 0.5) * gap;
                let mut label = Label::row(row.selection, y, selected == i);
                if count > 6 {
                    label.height = 7.5;
                }
                labels.push(label);
                if selected == i {
                    labels.push(Label::controls(row.controls));
                }
            }
        }
        if self.page == Page::Memory {
            let (missions, overall) = self.completion;
            labels.push(Label::new(
                format!(
                    "Missions  {:.1}%      Overall  {:.1}%",
                    missions as f32 / 10.,
                    overall as f32 / 10.
                ),
                256.,
                162.,
                400.,
                7.5,
            ));
            let [_, _, minute, hour, _, day, month, year] = save.game.time;
            if year != 255 {
                labels.push(Label::new(
                    format!("Saved  20{year:02x}-{month:02x}-{day:02x}   {hour:02x}:{minute:02x}"),
                    256.,
                    178.,
                    400.,
                    7.5,
                ));
            }
        }
        let opacity = if intro {
            (self.timer - 40).clamp(0, 10) as u8 * 12
        } else {
            self.opacity()
        };
        for label in labels {
            label.color[3] = label.color[3].min(opacity);
        }
    }

    fn top(&self, out: &mut Vec<Quad>, save: &Save, art: &Art) {
        let g = &art.options;
        let intro = self.state == State::Intro;
        let t = if intro { self.timer } else { 61 };
        let a = self.opacity();
        let slide = (50 - t).clamp(0, 10);
        let dx = f32::from(17 * slide);
        let prompt = matches!(self.state, State::Defaults | State::Prompt | State::Confirm);
        let mut rows = g.rows;
        let mut help = g.help[self.row];
        if self.initial {
            rows[0] = g.first[0];
            rows[5] = g.first[1];
            rows[9] = g.first[4];
        }
        if !intro {
            if self.initial && self.row == 4 {
                rows[5] = g.first[2];
                help = g.first[3];
            } else {
                rows[1 + self.row] = g.selected[self.row];
            }
        }
        for (i, s) in rows.iter().enumerate() {
            let mut q = s.quad(art);
            let opacity = match i {
                0 if intro => (128 - (40 - t).clamp(0, 20) * 128 / 20) as u8,
                1..=7 if intro => {
                    if i < 7 {
                        q = offset(q, dx);
                    }
                    (128 - slide * 128 / 10) as u8
                }
                8 | 9 if prompt => {
                    if self.state == State::Defaults {
                        0
                    } else {
                        (self.timer.clamp(0, 10) * 12) as u8
                    }
                }
                8 | 9 if !self.initial => 128,
                _ => a,
            };
            out.push(alpha(q, opacity).glyph());
        }
        let selected = match self.state {
            State::Prompt => g.first[5],
            State::Confirm => g.help[6],
            State::Defaults => g.help[7],
            _ => help,
        };
        out.push(alpha(
            selected.quad(art).glyph(),
            if intro {
                (128 - (60 - t).clamp(0, 10) * 128 / 10) as u8
            } else {
                a
            },
        ));
        if self.initial {
            let tint = if self.row == 4 {
                a
            } else {
                (u16::from(a) * 3 / 4) as u8
            };
            toggle(
                out,
                art,
                &g.first_toggle,
                0,
                save.settings.auto_save,
                (i16::from(tint) - i16::from(tint) * slide / 10) as u8,
                dx,
            );
        }
    }

    fn memory_numbers(&self, out: &mut Vec<Quad>, save: &Save, art: &Art, a: u8) {
        let (mission, overall) = self.completion;
        for (y, n) in [(120., mission), (138., overall)] {
            let v = n as u16;
            numbers(
                out,
                art,
                y,
                a,
                1.25,
                &[
                    if v >= 1000 { (v / 1000) as u8 } else { 255 },
                    if v >= 100 {
                        ((v / 100) % 10) as u8
                    } else {
                        255
                    },
                    ((v / 10) % 10) as u8,
                    13,
                    (v % 10) as u8,
                    11,
                ],
            );
        }
        let [_, _, minute, hour, _, day, month, year] = save.game.time;
        let pair = |v: u8| if v == 255 { [16, 16] } else { [v >> 4, v & 15] };
        let digits = [
            if year == 255 { [16, 16] } else { [2, 0] },
            pair(year),
            [10, pair(month)[0]],
            [pair(month)[1], 10],
            pair(day),
            [255, pair(hour)[0]],
            [pair(hour)[1], 12],
            pair(minute),
        ];
        numbers(out, art, 156., a, 1., digits.as_flattened());
    }

    fn page(&self, out: &mut Vec<Quad>, save: &Save, art: &Art) {
        let g = &art.options;
        let s = &save.settings;
        let a = self.opacity();
        let muted = (u16::from(a) * 3 / 4) as u8;
        let intensity = |i| if i == self.sub { a } else { muted };
        let (rows, selected): (&[Definition], &[Definition]) = match self.page {
            Page::Sound => (&g.sound, &g.sound_selected),
            Page::Display => (&g.display, &g.display_selected),
            Page::Config => (&g.controls, &[]),
            Page::Memory => (&g.memory, &g.memory_selected),
            _ => return,
        };
        for (i, row) in rows.iter().enumerate() {
            let s = if i == self.sub + 1 && self.state == State::Page {
                selected.get(self.sub).unwrap_or(row)
            } else {
                row
            };
            let opacity = if self.page == Page::Config && (1..=11).contains(&i) {
                if i == self.sub + 1 {
                    if self.state == State::Page { 192 } else { a }
                } else {
                    a >> 1
                }
            } else if i >= rows.len() - 2 && self.page != Page::Memory && !self.initial {
                128
            } else {
                a
            };
            out.push(alpha(s.quad(art), opacity).glyph());
        }
        match self.page {
            Page::Sound => {
                for (i, v) in [s.music_volume, s.effects_volume].into_iter().enumerate() {
                    let dx = (i32::from(v as i8) * 141 * 16 / 100) as f32 / 16.;
                    out.push(offset(alpha(g.sound_toggle[i].quad(art), a), dx));
                }
                toggle(
                    out,
                    art,
                    &g.sound_toggle[2..],
                    1,
                    !s.surround,
                    intensity(2),
                    0.,
                );
            }
            Page::Display => {
                for (i, v) in [s.subtitles, s.restricted_content, s.stealth_kills]
                    .into_iter()
                    .enumerate()
                {
                    toggle(out, art, &g.display_toggle[4 * i..], 0, v, intensity(i), 0.);
                }
            }
            Page::Config => {
                let buttons = &g.controls_toggle;
                let assigned = s.controls().mapping.buttons_by_action();
                for (i, row) in buttons.iter().enumerate().take(8) {
                    let mut source = *row;
                    let changed = self.mapping.filter(|_| self.sub == i);
                    let index = changed.unwrap_or(assigned[i]);
                    source.uv[0] = buttons[index].uv[0];
                    source.uv[2] = buttons[index].uv[2];
                    let opacity = if changed.is_some() {
                        192
                    } else if i == self.sub {
                        a
                    } else {
                        a >> 1
                    };
                    out.push(alpha(source.quad(art), opacity));
                }
                if self.mapping.is_some() {
                    for arrow in &buttons[8..10] {
                        out.push(arrow.at(art, arrow.x, buttons[self.sub].y));
                    }
                }
                toggle(out, art, &buttons[10..], 2, s.vibration, intensity(8), 0.);
                toggle(
                    out,
                    art,
                    &buttons[14..],
                    2,
                    !s.toggle_lock,
                    intensity(9),
                    0.,
                );
            }
            Page::Memory => {
                toggle(out, art, &g.memory_toggle, 0, s.auto_save, intensity(2), 0.);
                self.memory_numbers(out, save, art, a);
            }
            _ => (),
        }
    }

    pub(in crate::menu) fn draw(&self, out: &mut Vec<Quad>, save: &Save, art: &Art) {
        let g = &art.options;
        if let Some(card) = &self.card {
            if self.state == State::SaveLoad {
                out.extend(g.backdrop.iter().map(|s| s.quad(art)));
                out.push(g.memory[0].quad(art));
            }
            card.draw(out, art);
            return;
        }
        match self.state {
            State::SavePrompt | State::Saving if self.initial => {
                out.extend(g.save.iter().map(|s| s.quad(art)));
                return;
            }
            State::AskTutorial | State::StartTutorial => {
                out.extend(g.tutorial.iter().map(|s| s.quad(art)));
                return;
            }
            State::Load
            | State::Start
            | State::Fade
            | State::Tutorial
            | State::Done
            | State::SavePrompt => return,
            _ => (),
        }
        if self.page == Page::Bright {
            out.push(g.brightness.quad(art));
            return;
        }
        let mut dx = 0.;
        if self.state == State::Intro {
            out.push(Quad::rect(
                SOLID,
                [0., 0., 512., 224.],
                [0.; 4],
                [128, 0, 0, 128],
                Blend::Alpha,
            ));
            if self.timer == 0 {
                return;
            }
            dx = (i32::from((20 - self.timer).max(0)) * 4096 / 20) as f32 / 16.;
        }
        out.push(offset(g.backdrop[0].quad(art), -dx));
        out.push(offset(g.backdrop[1].quad(art), dx));
        if self.page == Page::Top {
            self.top(out, save, art);
        } else {
            self.page(out, save, art);
        }
    }
}
