use super::{Pad, Port, START};
use tenchu_assets::kurenai::input::InputTables;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Context {
    Paused,
    Gameplay,
    Title,
    ItemSelect,
    MissionSelect,
    Other,
}

impl Context {
    fn accepts(self, code: u8) -> bool {
        matches!(
            (self, code),
            (Self::Paused, 1 | 2)
                | (Self::Gameplay, 4 | 5)
                | (Self::Title, 7)
                | (Self::ItemSelect, 8)
                | (Self::MissionSelect, 10)
        )
    }
}

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Pads {
    pub ports: [Port; 2],
    pub show_score: bool,
    steps: [usize; 15],
}

impl Pads {
    /// The offline host suppressed every held control while its own
    /// menu had focus. A button present in the first new sample has
    /// been pressed again, even when no game field saw the release.
    pub fn rearm_after_suppression(&mut self, samples: [Option<Pad>; 2]) {
        for (port, sample) in self.ports.iter_mut().zip(samples) {
            if let Some(pad) = sample {
                // Retain other old bits for g_padUpNow and leave both
                // six-field buffers, command progress and motors alone.
                port.digital.held &= !pad.buttons;
                port.analog.held = 0;
            }
        }
    }

    /// A suspended stage read or cutscene skips command checks without resetting progress.
    pub fn read(
        &mut self,
        samples: [Option<Pad>; 2],
        context: Option<Context>,
        tables: &InputTables,
    ) -> u16 {
        for (port, sample) in self.ports.iter_mut().zip(samples) {
            if let Some(pad) = sample {
                port.update(pad);
            } else {
                port.disconnect();
            }
        }
        // PadDataClear keeps g_padRepeat and both press rings. The JP
        // game pauses on primary loss. Co-op keeps running on partner
        // loss, so stop the item repeat and age old presses as in idle play.
        if samples[1].is_none() {
            let p = &mut self.ports[1];
            p.repeat = 0;
            if p.digital_history != [0; 6] || p.analog_history != [0; 6] {
                p.digital_history[p.cursor] = 0;
                p.analog_history[p.cursor] = 0;
                p.advance_history();
            }
        }
        let Some(context) = context else {
            return 0;
        };
        let mut matched = 0;
        for (index, (sequence, next)) in tables.cheats.iter().zip(&mut self.steps).enumerate() {
            let Some(command) = sequence.get(*next) else {
                continue;
            };
            if !context.accepts(command.context) {
                *next = 0;
                continue;
            }
            let [a, b] = self.ports.each_ref().map(|port| port.digital);
            let (pressed, held) = match command.port {
                0 => (a.pressed, a.held),
                1 => (b.pressed, b.held),
                _ => (a.pressed | b.pressed, a.held | b.held),
            };
            if pressed == 0 {
                continue;
            }
            if pressed != command.pressed
                || held & command.held != command.held
                || held & !command.held.wrapping_add(command.pressed) != 0
            {
                *next = 0;
            } else if *next + 1 == sequence.len() {
                matched |= 1 << index;
                *next = 0;
            } else {
                *next += 1;
            }
        }
        if matched & 0x10 != 0 {
            self.show_score = !self.show_score;
            if samples[0].is_some() {
                self.ports[0].digital.pressed |= START;
            }
        }
        matched
    }
}
