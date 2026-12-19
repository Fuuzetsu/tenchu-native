//! Caption numbers follow the voice track's commands. Keep that clock
//! and the original text pointers intact when the display language changes.
use super::*;
use crate::graphics::text::{self, Style};
use tenchu_assets::darkness::events::{CaptionGroup, Subtitles};

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
struct Cue {
    id: usize,
    original: Caption,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Captions {
    group: u32,
    lines: u32,
    cues: Vec<Cue>,
    translation: Option<(usize, Option<CaptionGroup>)>,
}

impl Captions {
    pub(super) fn begin(
        &mut self,
        ram: &Memory<'_>,
        scene: u32,
        table: u32,
        count: u32,
    ) -> Result<()> {
        *self = Self::default();
        if table != 0 && scene < count {
            self.group = table + ram.read::<u32>(table + 16 + scene * 4)?;
            self.lines = ram.read(self.group)?;
        }
        Ok(())
    }
    pub(super) fn clear(&mut self) {
        self.cues.clear();
    }

    pub(super) fn show(
        &mut self,
        ram: &Memory<'_>,
        lines: &mut [Caption; 2],
        id: u16,
        xy: u32,
        japanese: bool,
    ) -> Result<()> {
        let mut cue = Caption {
            x: (xy >> 16) as i16,
            y: xy as i16,
            address: 0,
        };
        if u32::from(id) < self.lines {
            let addr = self.group + ram.read::<u32>(self.group + 4 + u32::from(id) * 4)?;
            // The wide-text path compares the first signed byte with
            // 65535. Even the two-byte terminator leaves a non-null line.
            if japanese || ram.read::<u8>(addr)? != 0 {
                cue.address = addr;
            }
            let slot = usize::from(lines[0].address != 0);
            lines[slot] = cue;
        }
        self.cues.push(Cue {
            id: id.into(),
            original: cue,
        });
        Ok(())
    }

    pub(super) fn draw<S: ReadAt>(
        &mut self,
        host: &mut Host<S>,
        ram: &Memory<'_>,
        m: &Manager,
        japanese: bool,
        held: bool,
    ) -> Result<()> {
        let selected = host.tools.tweaks.subtitles;
        let graphics = &mut host.graphics;
        if !japanese {
            graphics.text.page = 0;
        }
        if selected == Subtitles::Off {
            return Ok(());
        }
        let style = |line: Caption, bottom: bool| Style {
            x: i32::from(line.x) + if held { 0 } else { 8 },
            y: i32::from(line.y) - if !held && bottom { 2 } else { 0 },
            size: if held { 0 } else { 9 },
            color: 0x80808080,
        };
        let mut translated = None;
        if let Some(lang) = selected.language()
            && lang != host.events.text
        {
            if self
                .translation
                .as_ref()
                .is_none_or(|(saved, _)| *saved != lang)
            {
                let e = &host.events;
                let row = super::super::loader::caption_row(e.stage, e.route);
                let group = host.files.caption_group(lang, row, e.layout, e.index)?;
                self.translation = Some((lang, group));
            }
            translated = self
                .translation
                .as_ref()
                .and_then(|(_, group)| group.as_ref());
        }
        let mut display = [None; 2];
        if let Some(group) = translated {
            // A translation can fill an empty first line, or leave a
            // deliberate blank where the original has a second line.
            for cue in &self.cues {
                let line = group.line(cue.id);
                let slot = usize::from(display[0].is_some());
                display[slot] = if line.map_or(cue.original.address != 0, |v| !v.is_empty()) {
                    Some((cue.original, line))
                } else {
                    None
                };
            }
        } else {
            display = m.captions.map(|c| (c.address != 0).then_some((c, None)));
        }
        for (i, line) in display.into_iter().enumerate() {
            let Some((line, bytes)) = line else {
                continue;
            };
            let mut style = style(line, i == 1);
            if japanese && bytes.is_none() {
                let mut addr = line.address;
                style.size = 3;
                graphics
                    .text
                    .wide(&mut graphics.queue, ram, &mut addr, style, true)?;
            } else {
                let original;
                let value = if let Some(bytes) = bytes {
                    bytes
                } else {
                    original = text::line(ram, line.address)?;
                    &original
                };
                graphics.text.page = 0;
                graphics.text.colored(
                    &mut graphics.queue,
                    &host.files.hud.font,
                    value,
                    style,
                    false,
                    false,
                )?;
            }
        }
        Ok(())
    }
}
