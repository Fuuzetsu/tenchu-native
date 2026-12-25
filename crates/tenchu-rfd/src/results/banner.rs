//! Match introductions, win labels, round changes and time-up screens.
//! Alternate task callbacks draw the current labels without advancing them.
mod panel;
use crate::{
    graphics::{
        packet::{Rectangle, Sprite},
        queue::{Blend, Queue},
    },
    host::{Host, Memory, op},
    tasks::{Spec, Tasks},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{
    ReadAt, Result,
    darkness::hud::{Banners, SpriteLayout},
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Intro,
    Win,
    OnlineWin,
    Mission,
    Round,
    Timeout,
    Score,
    Verdict,
    NetworkScore,
    NetworkVerdict,
}
use Kind::*;

impl Kind {
    fn decode(value: u32) -> Result<Self> {
        [
            Intro,
            Win,
            OnlineWin,
            Mission,
            Round,
            Timeout,
            Score,
            Verdict,
            NetworkScore,
            NetworkVerdict,
        ]
        .get(value as usize)
        .copied()
        .ok_or_else(|| "Invalid RFD match panel".into())
    }

    fn start<S>(
        self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        result: u32,
        param: u32,
        init: u32,
    ) -> Result<u32> {
        let [callback, online_versus, online_mission]: [u32; 3] = ram.read(init)?;
        let network = matches!(self, NetworkScore | NetworkVerdict);
        if network {
            let (versus, mission) = host.files.hud.banners.online.split_at(11 * 32);
            ram.write(online_versus, versus)?;
            ram.write(online_mission, mission)?;
        }
        let label = match self {
            Intro => *b"MltS",
            Win | OnlineWin => *b"MltE",
            Score | NetworkScore => *b"MRsl",
            Mission => *b"MMSt",
            Verdict | NetworkVerdict => *b"MMCl",
            Round => *b"MMBt",
            Timeout => *b"TimU",
        };
        let task = host.tasks.schedule(
            ram,
            &mut host.pool,
            Spec {
                callback,
                alternate: 0,
                label,
                priority: if matches!(self, OnlineWin | Score | NetworkScore) {
                    30000
                } else {
                    23000
                },
                size: if network { 864 } else { 352 },
                group: if matches!(self, Score | NetworkScore) {
                    3
                } else {
                    2
                },
            },
        )?;
        ram.write(task + 32, bytes_of(&result))?;
        ram.write(task + 40, &[0; 4])?;
        if matches!(self, Mission | Verdict | NetworkVerdict | Round | Timeout) {
            ram.write(result, &[0; 4])?;
        }
        if matches!(self, Verdict | NetworkVerdict) {
            ram.write(task + 36, bytes_of(&param))?;
        }
        if self == Round {
            ram.write(task + 46, &[param as u8])?;
        }
        Ok(task)
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Scene {
    signals: u32,
    interrupted: u32,
    host: u32,
    pal: u32,
    record: u32,
    overlay: u32,
    keys: u32,
    game: u32,
    confirm: u32,
    cancel: u32,
    ready: u32,
    debug: u32,
    japanese: u32,
    alternate: u32,
    results: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Banner {
    result: u32,
    hold: i32,
    phase: i32,
    frames: i16,
    round: i8,
    unused: u8,
    shade: Rectangle,
    labels: [Sprite; 4],
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Action {
    Show,
    Skip,
    Finish,
    Remove,
    Results,
    Open,
    Close,
}

fn slide(sprite: &mut Sprite, amount: i32) {
    for p in &mut sprite.corners {
        p[0] += amount;
    }
}

impl Banner {
    fn shade(&mut self) {
        self.shade.corners[0][..3].copy_from_slice(&[0x6c00, 0x7900, 0xfff000]);
        self.shade.corners[1][..2].copy_from_slice(&[0x9400, 0x8900]);
        self.shade.rgba = 0x30000000;
        self.shade.flags = 0x40;
    }

    fn pair(&mut self, art: &[SpriteLayout], index: usize) {
        for (i, sign) in [-1, 1].into_iter().enumerate() {
            self.labels[i] = Sprite::from_layout(&art[index + i]);
            slide(&mut self.labels[i], sign * i32::from(self.frames) * 512);
        }
    }

    fn intro(&mut self, art: &[SpriteLayout; 8]) -> Action {
        let label = &mut self.labels[0];
        match self.phase {
            0 => {
                *label = Sprite::from_layout(&art[0]);
                self.frames = 50;
                self.phase = 1;
                return Action::Skip;
            }
            1 | 3 | 5 | 6 => {
                let hide = matches!(self.phase, 1 | 5);
                self.frames -= 1;
                if self.frames < 0 {
                    if self.phase == 5 {
                        self.frames = 50;
                    }
                    self.phase += 1;
                }
                if hide {
                    return Action::Skip;
                }
            }
            2 => {
                label.rgba = label.rgba.wrapping_add(0x04000000);
                if label.rgba == 0x80808080 {
                    self.frames = 90;
                    self.phase = 3;
                }
            }
            4 => {
                label.rgba = label.rgba.wrapping_sub(0x04000000);
                if label.rgba == 0x00808080 {
                    *label = Sprite::from_layout(&art[1]);
                    self.frames = 10;
                    self.phase = 5;
                    return Action::Skip;
                }
            }
            7 => {
                label.rgba = label.rgba.wrapping_sub(0x08000000);
                if label.rgba == 0x00808080 {
                    return Action::Finish;
                }
            }
            _ => {}
        }
        Action::Show
    }

    fn win(&mut self, art: &Banners, winner: u8, online: bool, host: bool) -> Action {
        let side = if host { 1 } else { -1 };
        match self.phase {
            0 => {
                if online {
                    let lost = winner != if host { 1 } else { 2 };
                    self.labels[0] = Sprite::from_layout(&art.online_win[usize::from(lost)]);
                    self.labels[0].corners[0][0] = (art.online_win[0].x + 1728) << 4;
                    self.labels[0].corners[1][0] =
                        self.labels[0].corners[0][0] + self.labels[0].width;
                    slide(&mut self.labels[0], -side * 0x1800);
                } else {
                    for i in 0..2 {
                        let index = if usize::from(winner) == i + 1 { 2 } else { 3 };
                        let label = &mut self.labels[i];
                        *label = Sprite::from_layout(&art.versus[index]);
                        label.corners[0][0] = (art.versus[2 + i].x + 1728) << 4;
                        label.corners[1][0] = label.corners[0][0] + label.width;
                        slide(label, if i == 0 { -0x1800 } else { 0x1800 });
                    }
                }
                self.frames = 12;
                self.phase = 1;
                return Action::Skip;
            }
            1 => {
                if online {
                    slide(&mut self.labels[0], side * 512);
                } else {
                    slide(&mut self.labels[0], 512);
                    slide(&mut self.labels[1], -512);
                }
                self.frames -= 1;
                if self.frames <= 0 {
                    self.frames = 150;
                    self.phase = 2;
                }
            }
            2 => {
                self.frames -= 1;
                if self.frames < 0 {
                    return Action::Finish;
                }
            }
            _ => {}
        }
        Action::Show
    }

    fn mission(&mut self, art: &Banners) -> Action {
        match self.phase {
            0 => {
                self.frames = 24;
                self.phase = 1;
            }
            1 if self.frames > 0 => self.frames -= 1,
            1 => {
                self.hold = 120;
                self.phase = 2;
            }
            2 => {
                self.hold -= 1;
                if self.hold < 0 {
                    return Action::Finish;
                }
            }
            _ => {}
        }
        self.pair(&art.mission, 4);
        Action::Show
    }

    fn round(&mut self, art: Option<&Banners>, tasks: &mut Tasks, pal: bool) -> Result<Action> {
        match self.phase {
            0 => {
                if let Some(art) = art {
                    let label = art
                        .round
                        .get(self.round as usize)
                        .ok_or("Invalid RFD round label")?;
                    self.labels[0] = Sprite::from_layout(label);
                    self.labels[1] = Sprite::from_layout(&art.round[5]);
                }
                tasks.suspend_actors(1);
                self.frames = if pal { 50 } else { 60 };
                self.phase = 1;
            }
            1 if self.frames > 0 => self.frames -= 1,
            1 => self.phase = 2,
            2 => {
                tasks.suspend_actors(0);
                return Ok(Action::Finish);
            }
            _ => {}
        }
        Ok(Action::Show)
    }

    fn timeout<S>(
        &mut self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        scene: Scene,
    ) -> Result<Action> {
        match self.phase {
            0 => {
                self.labels[0] = Sprite::from_layout(&host.files.hud.banners.mission[6]);
                self.shade();
                ram.write(scene.overlay, &[1])?;
                host.tasks.suspend_actors(1);
                self.frames = 120;
                self.phase = 1;
                return Ok(Action::Results);
            }
            1 => {
                self.frames -= 1;
                if self.frames < 0 {
                    self.phase = 2;
                }
            }
            2 => return Ok(Action::Finish),
            _ => {}
        }
        Ok(Action::Show)
    }

    fn dim(&self, q: &mut Queue) {
        q.rectangle(self.shade.corners, self.shade.rgba, self.shade.flags);
    }

    fn show<S>(
        &mut self,
        host: &mut Host<S>,
        ram: &mut Memory<'_>,
        scene: Scene,
        kind: Kind,
    ) -> Result<()> {
        if scene.signals & 2 != 0 && kind != Timeout {
            return Ok(());
        }
        if matches!(kind, Win | OnlineWin) && ram.read::<u8>(scene.record + 3)? == 0 {
            return Ok(());
        }
        if kind == Score {
            self.draw_score(host, ram, scene)?;
        }
        let q = &mut host.graphics.queue;
        if kind != OnlineWin {
            q.blend = Blend::Translucent;
        }
        if kind == Timeout {
            self.dim(q);
        }
        q.select(self.labels[0].texture as u32)?;
        if matches!(kind, Verdict | Score) {
            self.dim(q);
        }
        let count = match kind {
            Score => 4,
            Win | Mission | Round | Verdict => 2,
            _ => 1,
        };
        for label in &self.labels[..count] {
            q.sprite(label);
        }
        if kind == Verdict {
            q.select(self.labels[2].texture as u32)?;
            self.dim(q);
            q.sprite(&self.labels[2]);
        }
        Ok(())
    }
}

pub(crate) fn request<S: ReadAt>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    op: u32,
    [a, b, c, d]: [u32; 4],
) -> Result<u32> {
    if op == op::StartBanner {
        return Kind::decode(a)?.start(host, ram, b, c, d);
    }
    let (task, kind, scene) = (a, Kind::decode(b)?, ram.read::<Scene>(c)?);
    let draw = d == 1;
    let init = d == 2;
    let stop = if init {
        false
    } else if draw {
        kind != Timeout
    } else {
        kind != OnlineWin
    };
    if (stop && scene.signals & 2 != 0)
        || (!draw && scene.interrupted != 0 && matches!(kind, Intro | Mission))
    {
        Tasks::destroy(ram, task)?;
        return Ok(0);
    }
    let mut banner = ram.read::<Banner>(task + 32)?;
    let action = if draw {
        Action::Show
    } else {
        if banner.phase == 0 && kind != Score {
            ram.write(task + 4, bytes_of(&scene.alternate))?;
        }
        let art = &host.files.hud.banners;
        match kind {
            Intro => banner.intro(&art.versus),
            Win | OnlineWin => banner.win(
                art,
                ram.read(scene.record + 3)?,
                kind == OnlineWin,
                scene.host != 0,
            ),
            Mission => banner.mission(art),
            Round => banner.round(
                host.tools.waves.is_none().then_some(art),
                &mut host.tasks,
                scene.pal != 0,
            )?,
            Timeout => banner.timeout(host, ram, scene)?,
            Score if init => banner.init(host, ram, scene, task)?,
            Score | Verdict => banner.panel(host, ram, scene, kind)?,
            _ => return Err("Invalid RFD banner task".into()),
        }
    };
    match action {
        Action::Finish | Action::Remove => {
            if kind == Round
                && let Some(active) = &mut host.tools.waves
            {
                active.intro = false;
            }
            if action == Action::Finish {
                ram.write(banner.result, bytes_of(&1i32))?;
            }
            Tasks::destroy(ram, task)?;
        }
        Action::Skip => {}
        _ => {
            if kind == OnlineWin && scene.signals & 2 != 0 {
                Tasks::destroy(ram, task)?;
            }
            if host.tools.waves.is_none() || !matches!(kind, Round | Mission) {
                banner.show(host, ram, scene, kind)?;
            }
        }
    }
    ram.write(task + 32, bytes_of(&banner))?;
    Ok(match action {
        Action::Results => 1,
        Action::Open => 2,
        Action::Close => 3,
        _ => 0,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versus_intro_hides_the_replacement_label_through_the_gap() {
        let mut art = [SpriteLayout::default(); 8];
        art[0].rgba = 0x00808080;
        art[1].rgba = 0x80808080;
        let mut banner = Banner::zeroed();
        let mut visible = Vec::new();
        for tick in 0..=284 {
            match banner.intro(&art) {
                Action::Show => visible.push((tick, banner.labels[0].rgba >> 24)),
                Action::Skip => {}
                Action::Finish => assert_eq!(tick, 284),
                _ => unreachable!(),
            }
        }
        assert_eq!(visible.first(), Some(&(52, 4)));
        assert_eq!(visible.last(), Some(&(283, 8)));
        assert!(
            visible
                .windows(2)
                .any(|pair| pair == [(205, 4), (218, 128)])
        );
        assert_eq!(banner.labels[0].rgba, 0x00808080);
    }
}
