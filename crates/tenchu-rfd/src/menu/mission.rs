//! The original map waits one frame after the texture archive has finished
//! loading. Its preview movie opens before the music and advances only once
//! the sliding banner is fully visible.
mod draw;
mod preview;
use super::{Hero, Keys, Record, Selection};
use crate::{
    Pad,
    audio::Song,
    campaign::process::bits,
    graphics::{
        overlay::{FROM_BLACK, TO_BLACK},
        packet::{Sprite, TexturedPacket},
        queue::{Blend, Queue},
    },
    host::{Host, Memory, op},
    tasks::{Spec, Tasks},
};
use bytemuck::{Pod, Zeroable, bytes_of};
pub(crate) use preview::Preview;
use tenchu_assets::{ReadAt, Result, darkness::hud::Missions};

const ARCHIVE: &str = "select_mission_E.con";
const LOADING: u32 = 0x1000000;
const PAL: u32 = 0x8000000;
const CLOSE: u32 = 1;
const OPEN: u32 = 2;
const ADVANCE: u32 = 4;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Input {
    keys: Keys,
    flags: u32,
    records: u32,
    hero: u32,
    mode: u32,
    stage: u32,
    layout: u32,
    movie_rect: u32,
}

#[derive(Default)]
pub(crate) struct Map {
    choice: u32,
    load: u8,
    phase: u8,
    result: u8,
    scroll: i32,
    cursor: Selection,
    fog: [f32; 2],
    labels: [Sprite; 20],
}

impl Map {
    fn collapse(&mut self, art: &Missions) {
        self.labels = art.labels.map(|v| Sprite::from_layout(&v));
        let banner = &mut self.labels[6];
        let length = banner.width;
        banner.corners[0][0] = banner.corners[1][0];
        banner.uv[0][0] = (length + 8) as i16;
        banner.uv[1][0] = (length - 8) as i16;
        for p in &mut self.labels[7].corners {
            p[0] += length;
        }
    }

    fn unfold(&mut self, art: &Missions) {
        self.cursor.old_mission = self.cursor.mission;
        self.cursor.old_layout = self.cursor.layout;
        self.labels[6].corners[0][0] -= 74 << 4;
        self.labels[6].uv[0][0] -= 74 << 4;
        for p in &mut self.labels[7].corners {
            p[0] -= 74 << 4;
        }
        if self.labels[6].uv[0][0] <= 8 {
            for i in 6..=7 {
                self.labels[i] = Sprite::from_layout(&art.labels[i]);
            }
            self.phase = 2;
        }
    }

    fn load(
        &mut self,
        host: &mut Host<impl ReadAt>,
        ram: &mut Memory<'_>,
        input: &Input,
        hero: Hero,
    ) -> Result<u32> {
        if self.load == 0 {
            if host.request(ram, op::LoadSong, [10, 1, 0, 0])? == 0 {
                return Ok(0);
            }
            host.graphics.overlay.fade.finish(TO_BLACK);
            bits(ram, input.flags, 0, LOADING)?;
            self.collapse(&host.files.hud.missions);
            self.load = 1;
        }
        if self.load == 1 {
            if host.load_group(ram, ARCHIVE, false)? {
                self.load = 2;
            }
            return Ok(0);
        }
        let mut movie = 0;
        if self.load == 2 {
            bits(ram, input.flags, 0x1800000, 0)?;
            let list = ram.read::<[Record; 14]>(input.records)?;
            let n = list[..hero.story().len()]
                .iter()
                .position(|v| v.rank[0] >= 0)
                .ok_or("No unlocked RFD mission")?;
            self.cursor = Selection {
                mission: n as i16,
                layout: 0,
                old_layout: -1,
                old_mission: -1,
            };
            self.fog = [0., 0.5];
            movie = OPEN | (u32::from(hero.story()[n]) << 8);
            self.load = 3;
        }
        if host.request(ram, op::PlaySong, [0; 4])? != 0 {
            self.load = 4;
        }
        Ok(movie)
    }

    fn update(
        &mut self,
        host: &mut Host<impl ReadAt>,
        ram: &mut Memory<'_>,
        address: u32,
    ) -> Result<u32> {
        let mut input: Input = ram.read(address)?;
        let hero = *Hero::ALL
            .get(input.hero as usize)
            .ok_or("Invalid RFD mission hero")?;
        if self.load != 4 {
            return self.load(host, ram, &input, hero);
        }
        let mut list = ram.read::<[Record; 14]>(input.records)?;
        let mut movie = 0;
        match self.phase {
            0 | 1 => {
                if self.phase == 0 {
                    host.graphics.overlay.fade.finish(FROM_BLACK);
                    self.phase = 1;
                }
                self.unfold(&host.files.hud.missions);
            }
            2 => {
                let choice = self
                    .cursor
                    .update(&mut list[..hero.story().len()], &mut input.keys);
                ram.write(address, bytes_of(&input.keys))?;
                ram.write(input.records, bytes_of(&list))?;
                let stage = hero.story()[self.cursor.mission as usize];
                if choice.preview {
                    host.audio.stereo(38, Some(1), false, [0x3fff; 2]);
                    movie = CLOSE | OPEN | (u32::from(stage) << 8);
                }
                if choice.result != 0 {
                    let confirm = choice.result == 1;
                    host.audio
                        .stereo(if confirm { 39 } else { 52 }, Some(1), false, [0x3fff; 2]);
                    if confirm {
                        ram.write(input.stage, bytes_of(&i16::from(stage)))?;
                        ram.write(input.layout, bytes_of(&self.cursor.layout))?;
                    }
                    self.result = choice.result;
                    self.phase = 3;
                }
            }
            3 => {
                let pal = ram.read::<u32>(input.flags)? & PAL;
                if host.audio.song() != Song::Playing
                    || host.request(ram, op::FadeMusic, [1100, input.mode, pal, 0])? != 0
                {
                    host.graphics.overlay.fade.start(30, TO_BLACK);
                    self.phase = 4;
                }
            }
            4 if host.graphics.overlay.fade.complete() => {
                host.release_group(ram, ARCHIVE)?;
                ram.write(self.choice, bytes_of(&u32::from(self.result)))?;
                self.phase = 5;
                return Ok(CLOSE);
            }
            _ => {}
        }
        let art = &host.files.hud.missions;
        self.draw(&mut host.graphics.queue, art, hero, &list)?;
        if self.phase > 1 {
            movie |= ADVANCE;
            let m = &art.movie;
            let rect = [
                m.x,
                m.y + 16,
                m.x + i32::from(m.width),
                m.y + i32::from(m.height) + 16,
            ];
            ram.write(input.movie_rect, bytes_of(&rect.map(|v| v as f32)))?;
        }
        Ok(movie)
    }
}

fn scroll(offsets: &mut [f32; 2], speed: [f32; 2]) {
    for (u, step) in offsets.iter_mut().zip(speed) {
        *u -= step;
        if *u <= 0. {
            *u += 1.;
        }
    }
}

pub(crate) fn request(
    host: &mut Host<impl ReadAt>,
    ram: &mut Memory<'_>,
    op: u32,
    [a, b, c, _]: [u32; 4],
) -> Result<u32> {
    match op {
        op::StartMissionMap | op::StartPreview => {
            let map = op == op::StartMissionMap;
            let task = host.tasks.schedule(
                ram,
                &mut host.pool,
                Spec {
                    callback: a,
                    alternate: 0,
                    group: 2,
                    size: c,
                    priority: if map { 30000 } else { 4096 },
                    label: if map { *b"SlMs" } else { *b"Narr" },
                },
            )?;
            if map {
                ram.write(b, &[0; 4])?;
                host.mission_map = Some(Box::new(Map {
                    choice: b,
                    ..Default::default()
                }));
            } else {
                host.preview = Some(Box::new(Preview::new(b)));
            }
            Ok(task)
        }
        op::SelectMission => {
            let mut map = host
                .mission_map
                .take()
                .ok_or("RFD mission menu is closed")?;
            let movie = map.update(host, ram, b)?;
            if map.phase == 5 {
                Tasks::destroy(ram, a)?;
            } else {
                host.mission_map = Some(map);
            }
            Ok(movie)
        }
        _ => {
            let mut preview = host.preview.take().ok_or("RFD preview is closed")?;
            if preview.update(host, ram, b)? {
                Tasks::destroy(ram, a)?;
            } else {
                host.preview = Some(preview);
            }
            Ok(0)
        }
    }
}
