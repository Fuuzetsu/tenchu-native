use super::*;

pub(super) struct Part {
    task: u32,
    kind: Kind,
}
enum Kind {
    Line(Line),
    Money(money::Money),
}

#[derive(Default)]
struct Line {
    step: usize,
    phase: u8,
    delay: i16,
    index: usize,
    sprites: Vec<Sprite>,
}

impl Screen {
    fn spawn(
        &mut self,
        host: &mut Host<impl ReadAt>,
        ram: &mut Memory<'_>,
        s: &Input,
        kind: Kind,
    ) -> Result<()> {
        let label = match kind {
            Kind::Line(_) => *b"Rite",
            Kind::Money(_) => *b"Mone",
        };
        let task = host.tasks.schedule(
            ram,
            &mut host.pool,
            Spec {
                callback: s.reward,
                alternate: 0,
                group: 2,
                size: s.size,
                priority: 30010,
                label,
            },
        )?;
        self.parts.push(Part { task, kind });
        Ok(())
    }

    fn next(
        &mut self,
        host: &mut Host<impl ReadAt>,
        ram: &mut Memory<'_>,
        s: &Input,
    ) -> Result<()> {
        loop {
            let line = host.files.hud.results.cues[self.step][0];
            let show = match line {
                0 => true,
                1..=3 => self.rows[(line as usize - 1) * 13].item != 0,
                4 => self.master != 0,
                _ => {
                    self.phase = Phase::Choose;
                    return Ok(());
                }
            };
            if show {
                self.spawn(
                    host,
                    ram,
                    s,
                    Kind::Line(Line {
                        step: self.step,
                        ..Default::default()
                    }),
                )?;
                if !self.skip {
                    self.ready = false;
                    self.phase = Phase::WaitLine;
                    return Ok(());
                }
            }
            self.step += 1;
        }
    }

    pub(super) fn rewards(
        &mut self,
        host: &mut Host<impl ReadAt>,
        ram: &mut Memory<'_>,
        s: &Input,
    ) -> Result<u32> {
        use Phase::*;
        match self.phase {
            Rewards => {
                self.step = 0;
                self.skip = false;
                self.phase = if s.stage == 28 {
                    self.labels[0] = Sprite::from_layout(&host.files.hud.results.verdict);
                    bits(ram, s.flags, 0x1800000, 0)?;
                    Verdict
                } else if self.hero == Hero::Tesshu {
                    Payout
                } else {
                    NextLine
                };
            }
            Verdict => self.phase = Choose,
            NextLine | WaitLine => {
                if self.phase == NextLine {
                    self.next(host, ram, s)?;
                }
                if self.phase == WaitLine {
                    if s.skip_pressed() {
                        // The next pass starts again at the current cue.
                        self.skip = true;
                        self.phase = NextLine;
                    } else if self.ready {
                        self.step += 1;
                        self.phase = NextLine;
                    }
                }
            }
            Payout | WaitPayout => {
                if self.phase == Payout {
                    self.spawn(host, ram, s, Kind::Money(money::Money::default()))?;
                    self.ready = false;
                    self.phase = WaitPayout;
                }
                if s.skip_pressed() {
                    self.skip = true;
                }
                if self.ready {
                    self.phase = Choose;
                }
            }
            Choose => {
                if s.pressed & s.confirm != 0 {
                    self.selection = 1;
                }
                if s.pressed & u32::from(Pad::START) != 0 {
                    self.selection = 2;
                }
                if s.pressed & s.cancel != 0 {
                    self.selection = 3;
                }
                if self.selection != 0 {
                    self.phase = Exit;
                }
            }
            Exit => {
                host.audio.stereo(39, Some(1), false, [0x3fff; 2]);
                host.graphics.overlay.fade.start(40, TO_BLACK);
                self.phase = Fade;
            }
            Fade if host.graphics.overlay.fade.complete() => {
                for path in &self.groups {
                    host.release_group(ram, path)?;
                }
                ram.write(self.choice, bytes_of(&self.selection))?;
                Tasks::destroy(ram, self.owner)?;
                self.owner = 0;
                return Ok(7);
            }
            _ => {}
        }
        if s.stage == 28 {
            draw::show(&mut host.graphics.queue, &self.labels[0])?;
        }
        Ok(0)
    }

    pub(super) fn update_line(
        &mut self,
        host: &mut Host<impl ReadAt>,
        ram: &mut Memory<'_>,
        task: u32,
    ) -> Result<()> {
        let i = self
            .parts
            .iter()
            .position(|p| p.task == task)
            .ok_or("Missing RFD reward task")?;
        let mut part = self.parts.swap_remove(i);
        let closed = ram.read::<u32>(self.choice)? != 0;
        match &mut part.kind {
            Kind::Line(line) => {
                line.update(self, host);
                if !closed {
                    for tile in &line.sprites {
                        draw::show(&mut host.graphics.queue, tile)?;
                    }
                }
            }
            Kind::Money(money) => {
                money.update(self, host);
                if closed {
                    money.credit(ram, self.saved)?;
                } else {
                    money.draw(self, &host.files.hud.results, &mut host.graphics.queue)?;
                }
            }
        }
        if closed {
            Tasks::destroy(ram, task)?;
        } else {
            self.parts.push(part);
        }
        Ok(())
    }
}

impl Line {
    fn update(&mut self, menu: &mut Screen, host: &mut Host<impl ReadAt>) {
        let art = &host.files.hud.results;
        let [line, duration] = art.cues[self.step];
        if self.phase == 0 {
            let label = if self.step == 7 && menu.region == 3 {
                12
            } else {
                self.step
            };
            self.sprites.push(Sprite::from_layout(&art.rewards[label]));
            host.audio.stereo(52, Some(1), false, [0x3fff; 2]);
            self.delay = duration;
            self.phase = 1;
        }
        if self.phase == 2 {
            self.sprites
                .push(Sprite::from_layout(&art.rewards[line as usize + 7]));
            self.phase = 3;
        }
        match self.phase {
            1 => {
                self.delay -= 1;
                if self.delay <= 0 || menu.skip {
                    self.phase = match line {
                        0 => {
                            menu.ready = true;
                            5
                        }
                        4 => 10,
                        _ => 2,
                    };
                }
            }
            3 => loop {
                let row = (line as usize - 1) * 13;
                if self.index >= 13 || menu.rows[row + self.index].item == 0 {
                    self.delay = 30;
                    self.phase = 5;
                    break;
                }
                draw::item(
                    self.index,
                    self.step as i32 * 64 + 56,
                    menu.rows[row + self.index],
                    |t| self.sprites.push(t),
                );
                self.index += 1;
                if !menu.skip {
                    host.audio.stereo(21, Some(1), false, [0x3fff; 2]);
                    self.delay = 5;
                    self.phase = 4;
                    break;
                }
            },
            5 => {
                self.delay -= 1;
                if self.delay <= 0 {
                    menu.ready = true;
                    self.phase = 6;
                }
            }
            10 => {
                self.sprites.push(Sprite::from_layout(&art.rewards[11]));
                self.sprites.extend(menu.master_item(art));
                host.audio.stereo(21, Some(1), false, [0x3fff; 2]);
                self.delay = 30;
                self.phase = 5;
            }
            _ => {}
        }
        if self.phase == 4 {
            self.delay -= 1;
            if self.delay <= 0 {
                self.phase = 3;
            }
        }
    }
}
