//! The mission screen records progress before the archive completes. Its
//! reward tasks run after input and can survive their parent for one tick.
mod backdrop;
mod draw;
mod lines;
mod money;
mod monzen;

use super::{Hero, Progress, Score, Stats};
use crate::{
    Pad,
    campaign::process::bits,
    graphics::{
        overlay::{FROM_BLACK, TO_BLACK},
        packet::Sprite,
        queue::{Blend, Queue},
    },
    host::{Host, Memory, op},
    items::rewards::{self, Reward},
    tasks::{Spec, Tasks},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{ReadAt, Result, darkness::hud::Results};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Input {
    stats: u32,
    save: u32,
    flags: u32,
    progress: u32,
    bag: u32,
    stock: u32,
    saved: u32,
    stage: u32,
    mission: u32,
    layout: u32,
    difficulty: u32,
    skills: u32,
    language: u32,
    region: u32,
    pressed: u32,
    confirm: u32,
    cancel: u32,
    ready: u32,
    skip: u32,
    reward: u32,
    background: u32,
    size: u32,
    background_size: u32,
    monzen: u32,
    monzen_size: u32,
}

impl Input {
    fn skip_pressed(&self) -> bool {
        self.pressed & u32::from(Pad::A | Pad::B) != 0
    }
}

#[derive(Default, PartialEq, Eq)]
enum Phase {
    #[default]
    Open,
    Load,
    Backdrop,
    Song,
    Cue,
    Count,
    Confirm,
    EndScore,
    Rewards,
    NextLine,
    WaitLine,
    Payout,
    WaitPayout,
    Verdict,
    Choose,
    Exit,
    Fade,
}

#[derive(Default)]
pub(crate) struct Screen {
    owner: u32,
    choice: u32,
    backdrop: Option<backdrop::Backdrop>,
    monzen: Option<monzen::Scene>,
    phase: Phase,
    archive: u32,
    groups: Vec<String>,
    stats: Stats,
    score: Score,
    hero: Hero,
    rank: usize,
    region: u32,
    labels: [Sprite; 12],
    visible: [i16; 4],
    step: usize,
    delay: i16,
    skip: bool,
    ready: bool,
    selection: u32,
    rows: Vec<Reward>,
    master: i16,
    saved: u32,
    parts: Vec<lines::Part>,
}

impl Screen {
    fn textures(&self, stage: u32) -> Vec<String> {
        let tesshu = self.hero == Hero::Tesshu;
        let mut groups = Vec::new();
        let training = stage == 28;
        if self.rank == 1 || self.rank == 5 {
            let scene = if self.rank == 1 { "monzen" } else { "master" };
            let suffix = if tesshu && !training { "_tetu" } else { "" };
            groups.push(format!("result_{scene}{suffix}_E.con"));
        } else {
            groups.push("result_moji_E.con".into());
            if matches!(stage,0..=9|17|28..=30) {
                groups.push(format!(
                    "result_back_ST{:02}.con",
                    if training { 0 } else { stage }
                ));
            }
            groups.push(
                match self.hero {
                    _ if training => "result_rikimaru.con",
                    Hero::Rikimaru => "result_rikimaru.con",
                    Hero::Ayame => "result_ayame.con",
                    Hero::Tesshu => "result_tetusyuu_E.con",
                }
                .into(),
            );
        }
        groups.push(
            if tesshu {
                "result_tetu_hoju_E.con"
            } else {
                "result_hoju_E.con"
            }
            .into(),
        );
        if training {
            let grade = match self.rank {
                1 => "monzen",
                5 => "kaiden",
                4 => "jounin",
                3 if self.stats.sightings <= 2 => "chuunin1",
                3 => "chuunin2",
                _ if self.stats.sightings <= 5 => "genin1",
                _ => "genin2",
            };
            groups.push(format!("rt_{grade}_E.con"));
        }
        groups
    }

    fn open(
        &mut self,
        host: &mut Host<impl ReadAt>,
        ram: &mut Memory<'_>,
        s: &Input,
    ) -> Result<()> {
        host.graphics.overlay.fade.finish(TO_BLACK);
        self.stats = ram.read(s.stats)?;
        self.score = self.stats.score();
        self.hero = *Hero::ALL
            .get(self.stats.character as usize)
            .ok_or("Invalid RFD results hero")?;
        self.rank = self.score.rank() as usize;
        self.region = s.region;
        self.saved = s.saved;
        if s.mission >= 14 || s.layout >= 3 || s.language >= 6 || s.stage > 30 {
            return Err("Invalid RFD results record".into());
        }
        let hero = self.hero as usize;
        let mission = s.mission as usize;
        let layout = s.layout as usize;
        host.request(
            ram,
            op::SaveSkills,
            [self.hero as u32, s.stage, s.progress, s.skills],
        )?;
        let mut progress: Progress = ram.read(s.progress)?;
        self.score
            .record(&mut progress.missions[hero][mission], layout);
        if s.stage != 28 {
            let mut flags = ram.read::<u16>(s.save)?;
            progress.unlock(self.hero, mission, layout, s.difficulty as i8, &mut flags);
            ram.write(s.save, bytes_of(&flags))?;
        }
        ram.write(s.progress, bytes_of(&progress))?;
        let index = match self.rank {
            1 => 12,
            5 => 11,
            _ => match s.stage {
                17 => 10,
                28 => 0,
                v => v as usize,
            },
        };
        let art = &host.files.hud.results;
        let language = s.language as usize;
        let range = art.groups[(language * 3 + hero) * 13 + index];
        self.archive = host.pool.buffer(ram, range[1])?;
        ram.write(s.ready, &[0])?;
        let path = art.paths[language].clone();
        host.files
            .read_results(ram, &path, self.archive, range, s.ready)?;
        self.groups = self.textures(s.stage);
        for name in &self.groups {
            host.load_group(ram, name, true)?;
        }
        let art = &host.files.hud.results;
        let bank = usize::from(self.hero == Hero::Tesshu);
        self.labels = std::array::from_fn(|i| {
            let label = match i {
                10 => &art.ranks[bank][self.rank - 1],
                3..=6 if s.region == 0 => &art.labels[i + 9],
                0 if s.region == 0 && bank == 1 => &art.labels[16],
                _ => &art.labels[i],
            };
            Sprite::from_layout(label)
        });
        if s.stage != 28 {
            let (master, rows) = rewards::award(
                &mut host.rng,
                ram,
                s.bag,
                s.stock,
                self.hero,
                mission,
                self.rank,
            )?;
            self.rows = rows.into();
            self.master = master;
            host.request(ram, op::SaveInventory, [s.stock, s.saved, 0, 0])?;
        }
        self.phase = Phase::Load;
        Ok(())
    }

    fn load(
        &mut self,
        host: &mut Host<impl ReadAt>,
        ram: &mut Memory<'_>,
        s: &Input,
    ) -> Result<u32> {
        let art = &host.files.hud.results;
        let language = s.language as usize;
        let hero = self.hero as usize;
        let mut unpack = |entry| crate::files::unpack(ram, &mut host.pool, self.archive, entry);
        if self.rank == 5 {
            let page = unpack(art.master[if s.region == 6 { 6 } else { language }][hero])?;
            host.pool.release(page);
        } else if self.rank == 1 && self.hero != Hero::Tesshu {
            let entries = &art.monzen[language][hero];
            let page = unpack(entries[0])?;
            host.pool.release(page);
            let mut data = [0; 5];
            for (slot, entry) in data.iter_mut().zip(&entries[1..]) {
                *slot = crate::files::unpack(ram, &mut host.pool, self.archive, *entry)?;
            }
            self.monzen = Some(monzen::Scene::start(host, ram, s, data)?);
        }
        if self.monzen.is_none() {
            let task = host.tasks.schedule(
                ram,
                &mut host.pool,
                Spec {
                    callback: s.background,
                    alternate: 0,
                    group: 2,
                    size: s.background_size,
                    priority: 29990,
                    label: *b"resb",
                },
            )?;
            self.backdrop = Some(backdrop::Backdrop::new(
                task,
                self.rank,
                &host.files.hud.results,
            ));
        }
        host.pool.release(self.archive);
        self.phase = Phase::Backdrop;
        Ok(0)
    }

    fn scores(
        &mut self,
        host: &mut Host<impl ReadAt>,
        ram: &mut Memory<'_>,
        s: &Input,
    ) -> Result<()> {
        use Phase::*;
        if self.phase == Song && host.request(ram, op::PlaySong, [0; 4])? != 0 {
            host.graphics.overlay.fade.finish(FROM_BLACK);
            bits(ram, s.flags, 0x1800000, 0)?;
            self.phase = Cue;
        }
        match self.phase {
            Cue => {
                let [duration, first, last, start, end] =
                    host.files.hud.results.sequence[self.step];
                if duration < 0 {
                    self.phase = EndScore;
                } else {
                    self.visible = [first, last, start, end];
                    self.delay = duration;
                    match self.step {
                        7 => host.audio.stereo(39, Some(2), false, [0x3fff; 2]),
                        1..=6 => host.audio.stereo(52, Some(1), false, [0x3fff; 2]),
                        _ => {}
                    }
                    if duration == 0 {
                        self.phase = Confirm;
                    } else {
                        self.skip = false;
                        self.phase = Count;
                    }
                }
            }
            Confirm if s.pressed & s.confirm != 0 => {
                host.audio.stereo(39, Some(2), false, [0x3fff; 2]);
                self.step += 1;
                self.phase = Cue;
            }
            EndScore => {
                self.skip = false;
                self.phase = Rewards;
            }
            _ => {}
        }
        if self.phase == Count {
            if s.skip_pressed() {
                self.skip = true;
                if self.step < 7 {
                    self.step = 7;
                    self.phase = Cue;
                } else {
                    self.visible = [0, -1, 0, -1];
                    self.phase = EndScore;
                }
            } else {
                self.delay -= 1;
                if self.delay <= 0 {
                    self.step += 1;
                    self.phase = Cue;
                }
            }
        }
        self.draw_scores(&mut host.graphics.queue)
    }

    fn update(
        &mut self,
        host: &mut Host<impl ReadAt>,
        ram: &mut Memory<'_>,
        s: &Input,
    ) -> Result<u32> {
        use Phase::*;
        match self.phase {
            Open => self.open(host, ram, s)?,
            Load if ram.read::<u8>(s.ready)? != 0 => return self.load(host, ram, s),
            Backdrop if ram.read::<u8>(s.ready)? != 0 => {
                host.graphics.queue.blend = Blend::Translucent;
                self.phase = Song;
            }
            Load | Backdrop => {}
            Song | Cue | Count | Confirm | EndScore => self.scores(host, ram, s)?,
            _ => return self.rewards(host, ram, s),
        }
        Ok(0)
    }
}

pub(crate) fn request(
    host: &mut Host<impl ReadAt>,
    ram: &mut Memory<'_>,
    service: u32,
    [a, b, c, _]: [u32; 4],
) -> Result<u32> {
    if service == op::Score {
        return Ok(ram.read::<Stats>(a)?.score().total as u32);
    }
    if service == op::StartResults {
        let owner = host.tasks.schedule(
            ram,
            &mut host.pool,
            Spec {
                callback: a,
                alternate: 0,
                group: 2,
                size: c,
                priority: 30000,
                label: *b"rslt",
            },
        )?;
        host.results = Some(Box::new(Screen {
            owner,
            choice: b,
            ..Default::default()
        }));
        return Ok(owner);
    }
    let mut menu = host.results.take().ok_or("Missing RFD result screen")?;
    let scene = if service == op::StepReward {
        menu.update_line(host, ram, a)?;
        0
    } else if service == op::StepMonzen {
        let mut stage = menu
            .monzen
            .take()
            .filter(|s| s.task == a)
            .ok_or("Missing RFD results stage")?;
        let bindings = ram.read(b)?;
        if stage.step(host, ram, bindings, &menu)? {
            menu.monzen = Some(stage);
        }
        0
    } else if service == op::StepBackdrop {
        if ram.read::<u32>(menu.choice)? != 0 {
            Tasks::destroy(ram, a)?;
            menu.backdrop = None;
        } else {
            let bg = menu
                .backdrop
                .as_mut()
                .filter(|bg| bg.task == a)
                .ok_or("Missing RFD results backdrop")?;
            bg.show(host, menu.skip)?;
        }
        0
    } else if service == op::StepResults {
        let input: Input = ram.read(b)?;
        let scene = menu.update(host, ram, &input)?;
        ram.write(input.skip, &[u8::from(menu.skip)])?;
        scene
    } else {
        return Err("Unknown RFD results callback".into());
    };
    if menu.backdrop.is_some() || menu.monzen.is_some() || menu.owner != 0 || !menu.parts.is_empty()
    {
        host.results = Some(menu);
    }
    Ok(scene)
}
