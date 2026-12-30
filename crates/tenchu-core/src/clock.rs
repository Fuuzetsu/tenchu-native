use crate::TICKS_PER_SECOND;
use std::time::Duration;

const SECOND: u128 = 1_000_000_000;

fn interval(hz: u32) -> u128 {
    SECOND * u128::from(TICKS_PER_SECOND) / u128::from(hz)
}

#[derive(Default)]
pub struct GameClock {
    phase: u128,
    ticks: u64,
}

impl GameClock {
    pub fn elapse(&mut self, elapsed: Duration) {
        self.phase = self
            .phase
            .saturating_add(elapsed.as_nanos() * u128::from(TICKS_PER_SECOND));
    }

    /// Limit catch-up to a window of host time without dropping game steps.
    pub fn elapse_bounded(&mut self, elapsed: Duration, window: Duration) {
        self.elapse(elapsed.min(window));
        self.phase = self
            .phase
            .min(window.as_nanos() * u128::from(TICKS_PER_SECOND));
    }

    pub fn step(&mut self) -> Option<u64> {
        self.step_at_rate(TICKS_PER_SECOND)
    }

    pub fn step_at_rate(&mut self, hz: u32) -> Option<u64> {
        let interval = interval(hz);
        if self.phase < interval {
            return None;
        }
        self.phase -= interval;
        Some(self.step_unpaced())
    }

    /// Count one requested game tick without consuming host time.
    pub fn step_unpaced(&mut self) -> u64 {
        let tick = self.ticks;
        self.ticks += 1;
        tick
    }

    pub fn interpolation(&self) -> f32 {
        self.interpolation_at_rate(TICKS_PER_SECOND)
    }

    pub fn interpolation_at_rate(&self, hz: u32) -> f32 {
        let interval = interval(hz);
        (self.phase.min(interval) as f64 / interval as f64) as f32
    }

    pub fn ticks(&self) -> u64 {
        self.ticks
    }

    pub fn discard_host_backlog(&mut self) {
        self.phase = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(frame_times: impl IntoIterator<Item = u64>) -> (u64, i32) {
        let mut clock = GameClock::default();
        let mut position = 0i32;
        for elapsed in frame_times {
            clock.elapse(Duration::from_nanos(elapsed));
            while let Some(tick) = clock.step() {
                position = position.wrapping_add(if tick % 17 < 9 { 71 } else { -53 });
            }
        }
        (clock.ticks(), position)
    }

    #[test]
    fn display_cadence_and_stalls_do_not_change_tick_sequence() {
        let expected = run([10_000_000_000]);
        assert_eq!(expected.0, 300);
        for fps in [24, 30, 60, 75, 144, 240] {
            let frames =
                (0..fps * 10).map(|i| (i + 1) * 1_000_000_000 / fps - i * 1_000_000_000 / fps);
            assert_eq!(run(frames), expected);
        }
        assert_eq!(
            run([1, 999_999_999, 4_000_000_000, 5_000_000_000]),
            expected
        );
    }

    #[test]
    fn accelerated_catch_up_keeps_partial_intervals_and_limits_host_debt() {
        let mut clock = GameClock::default();
        let window = Duration::from_millis(250);
        clock.elapse_bounded(Duration::from_millis(7), window);
        clock.elapse_bounded(Duration::from_millis(2), window);
        assert_eq!(clock.step_at_rate(120), Some(0));
        clock.elapse_bounded(window, window);
        assert_eq!(clock.step_at_rate(120), Some(1));
        clock.elapse_bounded(Duration::from_secs(1), window);
        let ticks = std::iter::from_fn(|| clock.step_at_rate(120)).collect::<Vec<_>>();
        assert_eq!(ticks, (2..32).collect::<Vec<_>>());
    }

    #[test]
    fn unpaced_ticks_keep_the_fraction_of_a_timed_tick() {
        let mut clock = GameClock::default();
        clock.elapse(Duration::from_millis(9));
        for _ in 0..20 {
            clock.step_unpaced();
        }
        assert_eq!(clock.step_at_rate(60), None);
        clock.elapse(Duration::from_millis(8));
        assert_eq!(clock.step_at_rate(60), Some(20));
        assert_eq!(clock.step_at_rate(60), None);
    }

    #[test]
    fn pause_discards_wall_time_without_advancing_game_state() {
        let mut clock = GameClock::default();
        clock.elapse(Duration::from_secs(5));
        assert_eq!(clock.step(), Some(0));
        clock.discard_host_backlog();
        assert_eq!(clock.step(), None);
        clock.elapse(Duration::from_nanos(33_333_334));
        assert_eq!(clock.step(), Some(1));
    }
}
