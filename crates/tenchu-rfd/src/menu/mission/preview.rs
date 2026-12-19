//! Japanese text advances horizontally. Localized pages rise vertically
//! in half scanlines. Voice and text can use different language rows.
use super::*;
use tenchu_assets::darkness::hud::SpriteLayout;

const SCENE_BANK: u32 = 4;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Input {
    flags: u32,
    mode: u32,
    stage: u32,
    hero: u32,
    number: u32,
    text: u32,
    voice: u32,
    japanese: u32,
    pressed: u32,
}

#[derive(Default)]
pub(crate) struct Preview {
    choice: u32,
    phase: u8,
    fog: [f32; 2],
    sheets: Vec<Sprite>,
    duration: i32,
    frame: i32,
}

fn language(id: u32) -> Result<usize> {
    match id {
        0..=5 => Ok(id as usize),
        6 => Ok(1),
        _ => Err("Invalid RFD preview language".into()),
    }
}

impl Preview {
    pub(super) fn new(choice: u32) -> Self {
        Self {
            choice,
            ..Default::default()
        }
    }
    fn advance(&mut self, layouts: &[SpriteLayout; 5], line: i32, japanese: bool) -> bool {
        let (travel, end) = if japanese {
            (line + 576, line + 640)
        } else {
            ((line + 384) / 2, (line + 448) / 2)
        };
        let offset = ((travel * self.frame) << 4) / self.duration + 1;
        self.frame += 1;
        for (s, layout) in self.sheets.iter_mut().zip(layouts).skip(1) {
            *s = Sprite::from_layout(layout);
            if japanese {
                s.corners[0][0] += offset;
                s.corners[1][0] = s.corners[0][0] + s.width;
            } else {
                s.corners[0][1] -= offset;
                s.corners[1][1] = s.corners[0][1] + s.height;
            }
        }
        offset > end << 4
    }

    pub(super) fn update(
        &mut self,
        host: &mut Host<impl ReadAt>,
        ram: &mut Memory<'_>,
        address: u32,
    ) -> Result<bool> {
        let input: Input = ram.read(address)?;
        let hero = input.hero as usize;
        let n = input.number as usize;
        let art = &host.files.hud.missions;
        let &[music, voice] = art
            .audio
            .get(hero)
            .and_then(|v| v.get(n))
            .ok_or("Invalid RFD mission preview")?;
        let line = i32::from(art.timing[language(input.text)?][hero][n][1]);
        let japanese = input.japanese != 0;
        let pal = ram.read::<u32>(input.flags)? & PAL;
        if self.phase == 0 {
            bits(ram, input.flags, 0, LOADING)?;
            self.phase = 100;
        }
        if self.phase == 100 {
            if host.request(ram, op::LoadSong, [music.into(), 1, 0, 0])? == 0 {
                return Ok(false);
            }
            let art = &host.files.hud.missions;
            let width = if japanese { 640 } else { 448 };
            let count = (line + width - 1) / width + 1;
            let layouts = art.sheets[usize::from(japanese)]
                .get(..count as usize)
                .ok_or("Invalid RFD preview sheet count")?;
            self.sheets = layouts.iter().map(Sprite::from_layout).collect();
            self.fog = [0., 0.5];
            let frames = i32::from(art.timing[language(input.voice)?][hero][n][0]);
            self.duration = if pal != 0 {
                frames * 50 / 60 + 1
            } else {
                frames
            };
            if self.duration <= 0 {
                return Err("Invalid RFD preview duration".into());
            }
            host.request(
                ram,
                op::SceneBank,
                [0, input.stage, input.hero, input.voice],
            )?;
            self.phase = 1;
        }
        if self.phase == 1 {
            if host.request(ram, op::PollBank, [SCENE_BANK, 0, 0, 0])? == 0 {
                return Ok(false);
            }
            self.phase = 2;
        }
        if self.phase == 2 {
            if host.request(ram, op::PlaySong, [0; 4])? != 0 {
                host.graphics.overlay.fade.start(100, FROM_BLACK);
                self.phase = 3;
                bits(ram, input.flags, 0x1800000, 0)?;
            }
            return Ok(false);
        }
        if self.phase == 3 && host.graphics.overlay.fade.complete() {
            if voice != 0 {
                host.audio.stereo(voice, Some(1), false, [0x3fff; 2]);
            }
            self.phase = 4;
        }
        if self.phase == 4 {
            let layout = &host.files.hud.missions.sheets[usize::from(japanese)];
            if self.advance(layout, line, japanese) || input.pressed as u16 & Pad::START != 0 {
                host.graphics.overlay.fade.start(10, TO_BLACK);
                self.phase = 10;
            }
        } else if self.phase == 10
            && host.request(ram, op::FadeMusic, [550, input.mode, pal, 0])? != 0
        {
            bits(ram, input.flags, 0, LOADING)?;
            self.phase = 11;
        }
        if self.phase == 11 && host.graphics.overlay.fade.complete() {
            match host.audio.song() {
                Song::Fading => return Ok(false),
                Song::Playing | Song::Stopped => {
                    host.request(ram, op::CloseSong, [0; 4])?;
                    return Ok(false);
                }
                _ => {}
            }
            host.request(ram, op::StopChannel, [1, 0, 0, 0])?;
            host.request(ram, op::CloseBank, [SCENE_BANK, 0, 0, 0])?;
            ram.write(self.choice, bytes_of(&1u32))?;
            return Ok(true);
        }
        self.draw(&mut host.graphics.queue)?;
        Ok(false)
    }

    fn draw(&mut self, q: &mut Queue) -> Result<()> {
        q.blend = Blend::Translucent;
        q.select(43)?;
        let mut fog = TexturedPacket::rectangle(
            [1728 << 4, 1936 << 4, (1728 + 640) << 4, (1936 + 256) << 4],
            [0; 4],
            0xfff000,
            0x0c808080,
        );
        fog.shade([0x0c808080; 4]);
        for u in self.fog {
            fog.coordinates([u, 0., u + 0.3, 1.2]);
            q.textured(&fog, true);
        }
        scroll(&mut self.fog, [0.0072, 0.00288]);
        for sheet in &self.sheets {
            q.select(sheet.texture as u32)?;
            q.sprite(sheet);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_clears_the_screen_after_the_voice() {
        let layouts = [SpriteLayout {
            width: 640,
            height: 448,
            y: 448,
            x: -640,
            ..Default::default()
        }; 5];
        for japanese in [true, false] {
            let mut preview = Preview {
                duration: 1024,
                frame: 1024,
                sheets: vec![Sprite::from_layout(&layouts[0]); 2],
                ..Default::default()
            };
            let line = if japanese { 448 } else { 640 };
            let origin = preview.sheets[0].corners;
            assert!(!preview.advance(&layouts, line, japanese));
            assert_eq!(preview.sheets[0].corners, origin);
            let p = preview.sheets[1].corners;
            if japanese {
                assert_eq!(p[0][0] - origin[0][0], 1024 * 16 + 1);
                assert_eq!(p[0][1], origin[0][1]);
            } else {
                assert_eq!(p[0][1] - origin[0][1], -512 * 16 - 1);
                assert_eq!(p[0][0], origin[0][0]);
            }
            preview.frame = 1087;
            assert!(!preview.advance(&layouts, line, japanese));
            assert!(preview.advance(&layouts, line, japanese));
        }
    }
}
