pub mod audio;
pub mod campaign;
pub mod menu;
pub mod render;
pub mod sequel;
pub mod storage;

pub const WIDTH: usize = 360;
pub const HEIGHT: usize = 270;

use audio::Command;
use campaign::{Campaign, Screen};
use menu::Menu;
use render::Frame;
use std::time::Duration;
use tenchu_assets::{ReadAt, Result};
use tenchu_core::{clock::GameClock, input::START, progress::save::Save};

pub trait Device {
    fn sample(&self) -> u16;
    fn time(&self) -> u64;
    fn wait(&self);
    fn show(&mut self, frame: &Frame);
    fn send(&mut self, command: Command);

    fn draw(&mut self, frame: &mut Frame, game: &tenchu_core::game::Game) -> Result<()> {
        frame.draw(game)?;
        self.show(frame);
        Ok(())
    }

    // The Vita drains commands on its audio thread. Single-threaded devices
    // produce one tick's worth of sound here, even on catch-up updates.
    fn audio_tick(&mut self) -> Result<()> {
        Ok(())
    }
}

pub fn play(
    device: &mut impl Device,
    campaign: &mut Campaign<impl ReadAt>,
    frame: &mut Frame,
    menu: &Menu,
    persist: impl Fn(&Save) -> Result<()>,
) -> Result<()> {
    let mut previous = device.sample();
    let mut clock = GameClock::default();
    let mut last = device.time();
    let mut redraw = true;
    let mut latched = 0;
    let mut suppress = 0;
    loop {
        let now = device.time();
        let held = device.sample();
        let pressed = held & !previous;
        previous = held;
        suppress &= held;
        let playing = matches!(campaign.screen, Screen::Playing);
        if pressed != 0 {
            let paused = matches!(campaign.screen, Screen::Paused);
            if campaign.menu(pressed) {
                menu.message(
                    frame,
                    "Loading mission",
                    &campaign.stage().name,
                    "Reading the disc",
                );
                device.show(frame);
                device.send(Command::Bank(campaign.launch(&persist)?));
            }
            let active = matches!(campaign.screen, Screen::Playing);
            if playing != active {
                if active {
                    device.send(Command::Pause(false));
                    clock.discard_host_backlog();
                    last = device.time();
                    // A held menu confirmation should not become a jump.
                    suppress = held;
                    latched = 0;
                    continue;
                }
                device.send(Command::Pause(true));
            } else if paused && campaign.game.is_none() {
                device.send(Command::Stop);
            }
            redraw = true;
        }
        if matches!(campaign.screen, Screen::Playing) {
            latched |= pressed;
            let elapsed = now.saturating_sub(last);
            last = now;
            // A system suspend must not become hours of unattended play.
            if elapsed < 1_000_000 {
                clock.elapse(Duration::from_micros(elapsed));
            }
            if clock.step().is_none() {
                device.wait();
                continue;
            }
            loop {
                campaign.tick((held | latched) & !(START | suppress), &persist, |cmd| {
                    device.send(cmd)
                })?;
                device.audio_tick()?;
                latched = 0;
                if campaign.game.is_none() || clock.step().is_none() {
                    break;
                }
            }
            if let Some(game) = &campaign.game {
                device.draw(frame, game)?;
                continue;
            }
            redraw = true;
        }
        if redraw {
            menu.draw(frame, campaign);
            device.show(frame);
            redraw = false;
        } else {
            device.wait();
        }
    }
}

pub fn controls(state: u32) -> u16 {
    use tenchu_core::input::{DOWN, LEFT, RIGHT, UP};

    // PS2 libpad and the DualShock 4 report directions in the low byte. Ignore L3/R3.
    let mut buttons = (state as u16 & 0xfff9).swap_bytes();
    let [_, _, x, y] = state.to_le_bytes();
    for (value, lo, hi) in [(x, LEFT, RIGHT), (y, UP, DOWN)] {
        if value < 64 {
            buttons |= lo;
        } else if value > 191 {
            buttons |= hi;
        }
    }
    buttons
}

#[test]
fn both_shoulders_and_face_buttons_survive_analog_input() {
    use tenchu_core::input::*;
    assert_eq!(controls(0x8080_0006), 0);
    assert_eq!(
        controls(0x00ff_4f01),
        UP | RIGHT | CROSS | SELECT | L1 | R1 | L2 | R2
    );
    assert_eq!(controls(0x8080_20c8), CIRCLE | START | DOWN | LEFT);
}
