use super::*;
use std::time::Duration;
use tenchu_assets::tenchu2::{
    campaign::{Campaign, Kind},
    equipment::Rules,
    layout::Layout,
};
use tenchu_console::sequel::{Area, hero};
use tenchu_core::{
    clock::GameClock,
    input::{CIRCLE, DOWN, LEFT, RIGHT, SELECT, START, UP},
    tenchu2::{
        campaign::{Destination, Run},
        equipment::{self, Equipment, Outcome},
        mission::Phase,
    },
};

struct Launcher<'a> {
    menu: &'a Menu,
    frame: &'a mut Frame,
    previous: u16,
}

impl Launcher<'_> {
    fn show(&mut self, title: &str, body: &str, footer: &str) {
        self.menu.message(self.frame, title, body, footer);
        display(self.frame);
    }

    fn buttons(&mut self) -> u16 {
        loop {
            unsafe { ps2_wait() };
            let held = sample();
            let pressed = held & !self.previous;
            self.previous = held;
            if pressed != 0 {
                return pressed;
            }
        }
    }

    fn equipment(&mut self, run: &mut Run, rules: &Rules) -> bool {
        let mut kit = Equipment::new(run.progress.stock[run.hero].clone(), false);
        let mut dirty = true;
        while !kit.finished {
            let current = rules.cells[kit.selected].item;
            if dirty {
                let name = equipment::NAMES[current];
                let stock = kit.stock.items[current]
                    .map_or_else(|| "Locked".into(), |n| format!("{n} in stock"));
                let packed = kit
                    .slots
                    .iter()
                    .find(|s| s.item == current)
                    .map_or(0, |s| s.count);
                let spaces = kit.remaining;
                let text = format!(
                    "{name}    /    {stock}\n{packed} packed     {spaces} spaces left\n\nD-pad   Select       Circle   Pack\nX   Return item"
                );
                self.show(
                    "Ninja equipment",
                    &text,
                    "Start   Launch       Select + Start   Back",
                );
            }
            // Menus poll at field rate. Advance the source equipment
            // animation at its nominal tick rate and retain held buttons.
            unsafe {
                ps2_wait();
                ps2_wait();
            }
            self.previous = sample();
            let selected = kit.selected;
            let sounds = kit.step(self.previous.swap_bytes(), rules);
            dirty = selected != kit.selected || !sounds.is_empty();
        }
        if kit.outcome != Some(Outcome::Confirm) {
            return false;
        }
        run.carry.inventory = kit.inventory();
        run.carry.alternate = kit.alternate();
        run.progress.stock[run.hero] = kit.stock;
        true
    }

    fn mission(
        &mut self,
        disc: &Disc<Track<Bin>>,
        length: u64,
        run: &mut Run,
        campaign: &Campaign,
    ) -> Result<Destination> {
        self.show(
            "Loading Tenchu 2",
            &format!("Sequence {}", run.sequence),
            "Reading the disc",
        );
        let mut device = Ps2 {
            gs: Default::default(),
            audio: Audio::new(Disc::detect(Track::buffered(Bin, length))?),
        };
        let mut area = Area::load(disc, run, &mut device.audio)?;
        let mut clock = GameClock::default();
        let mut last = device.time();
        let mut suppressed = sample();
        self.previous = suppressed;
        let mut latched = 0;
        loop {
            let held = sample();
            let pressed = held & !self.previous;
            suppressed &= held;
            self.previous = held;
            if pressed & START != 0 {
                self.show("Paused","R1   Crouch       Circle   Guard\nL1   Look           L2 / R2   Items\nSquare   Attack     Triangle   Use\nX   Jump","Start   Resume       Select   Leave mission");
                loop {
                    let key = self.buttons();
                    if key & SELECT != 0 {
                        return Ok(Destination::Failed);
                    }
                    if key & START != 0 {
                        break;
                    }
                }
                last = device.time();
                clock.discard_host_backlog();
                suppressed = self.previous;
                latched = 0;
                continue;
            }
            latched |= pressed;
            let now = device.time();
            let elapsed = now.saturating_sub(last);
            last = now;
            if elapsed < 1_000_000 {
                clock.elapse(Duration::from_micros(elapsed));
            }
            if clock.step().is_none() {
                device.wait();
                continue;
            }
            loop {
                area.step((held | latched) & !(START | suppressed), &mut device.audio)?;
                device.audio_tick()?;
                latched = 0;
                if let Phase::Finished { outcome, .. } = area.world.mission.phase {
                    let next = run.finish_area(&area.world, campaign)?;
                    if !outcome.success() {
                        self.show(
                            "Mission failed",
                            "Return to the mission list to retry.",
                            "X   Continue",
                        );
                        while self.buttons() & CROSS == 0 {}
                        return Ok(Destination::Failed);
                    }
                    return Ok(next);
                }
                if clock.step().is_none() {
                    break;
                }
            }
            area.map
                .draw(&mut device.gs, &area.assets, &area.world, &area.frame)?;
            device.gs.present();
        }
    }
}

pub(super) fn play(frame: &mut Frame, menu: &mut Menu) -> Result<()> {
    let length = unsafe { ps2_open(1) };
    if length <= 0 {
        return Err("Place tenchu2.bin in mass:/tenchu/ or on the emulator's host: drive.".into());
    }
    let disc = Disc::detect(Track::buffered(Bin, length as u64))?;
    if disc.format() != SectorFormat::Mode2 {
        return Err("Use the Japanese MODE2/2352 Track 1 BIN.".into());
    }
    let campaign = Campaign::load(&disc)?;
    let rules = Rules::load(&disc)?;
    let stages: Vec<_> = Layout::available(&disc)?
        .into_iter()
        .map(|l| l.sequence)
        .collect();
    if stages.is_empty() {
        return Err("No Tenchu 2 areas found".into());
    }
    let mut progress = Bin.load()?;
    let mut launcher = Launcher {
        menu,
        frame,
        previous: sample(),
    };
    let mut index = 0;
    let mut difficulty = 2u8;
    loop {
        let sequence = stages[index];
        let hero = hero(sequence);
        let mission = campaign.mission(hero, sequence).ok_or("Unknown mission")?;
        let title = ["Rikimaru", "Ayame", "Tatsumaru"][hero];
        let mode = ["Easy", "Normal", "Hard"][usize::from(difficulty - 1)];
        let best = progress.records[hero][mission].rank;
        let stage = if mission == 0 {
            "Training".into()
        } else {
            format!("Mission {mission}")
        };
        let text = format!(
            "{title}    /    {stage}    /    {mode}\nSequence {sequence}     Best rank {best}\n\nLeft / Right    Area     Up / Down    Hero\nSelect    Difficulty"
        );
        launcher.show("Tenchu 2", &text, "X   Start");
        let key = launcher.buttons();
        if key & LEFT != 0 {
            index = (index + stages.len() - 1) % stages.len();
        }
        if key & RIGHT != 0 {
            index = (index + 1) % stages.len();
        }
        if key & (UP | DOWN) != 0 {
            let next = (hero + if key & UP != 0 { 2 } else { 1 }) % 3;
            index = stages
                .iter()
                .position(|&id| tenchu_console::sequel::hero(id) == next)
                .unwrap_or(index);
        }
        if key & SELECT != 0 {
            difficulty = difficulty % 3 + 1;
        }
        if key & CROSS == 0 {
            continue;
        }
        let mut run = Run::new(&campaign, hero, sequence, difficulty, 1)?;
        run.progress = progress.clone();
        let mut destination = Destination::Sequence(sequence);
        while let Destination::Sequence(id) = destination {
            let row = *run.descriptor(&campaign)?;
            destination = match row.kind {
                Kind::Gameplay(_) => {
                    if run.prepare_area(&campaign)? {
                        if let Some(loadout) = equipment::training(row.resource) {
                            run.carry.inventory = loadout;
                        } else if !launcher.equipment(&mut run, &rules) {
                            break;
                        }
                    }
                    if let Some(next) = stages.iter().position(|&s| s == id) {
                        index = next;
                    }
                    launcher.mission(&disc, length as u64, &mut run, &campaign)?
                }
                Kind::Results => {
                    let record = run.enter_results(&campaign)?.record;
                    Bin.persist(&run.progress)?;
                    progress.clone_from(&run.progress);
                    launcher.show(
                        "Mission complete",
                        &format!(
                            "Rank {}    Score {}\nStealth kills {}\n\nProgress saved",
                            record.rank, record.score, record.stealth_kills
                        ),
                        "X   Continue      Circle   Mission list",
                    );
                    let mut key = launcher.buttons();
                    while key & (CROSS | CIRCLE) == 0 {
                        key = launcher.buttons();
                    }
                    if key & CIRCLE != 0 {
                        break;
                    }
                    run.advance(&campaign, true)?
                }
                _ => run.advance(&campaign, true)?,
            };
        }
    }
}
