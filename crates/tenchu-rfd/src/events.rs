//! Mission scene selection and handoff to the cutscene player.
use bytemuck::{Pod, Zeroable};
use tenchu_assets::{
    Result,
    darkness::events::{Events, Triggers},
};

mod bonus;
mod bridge;
mod door;
pub(crate) mod handoff;
mod inspection;
mod loader;
pub(crate) mod playback;
mod score;
pub use inspection::{EventRegion, EventState};
mod triggers;

pub(crate) use loader::Director;

#[repr(C)]
#[derive(Clone, Copy, Default, Pod, Zeroable, Debug)]
struct Context {
    position: [f32; 3],
    yaw: f32,
    stage: u16,
    layout: u16,
    flags: u16,
    state: u16,
    delay: i16,
    index: i8,
    area: i8,
    swaps: i8,
    wall: u8,
    pending: u8,
    cutscene: u8,
    pal: u8,
    effects: u8,
    transition: u16,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Trigger {
    Wait,
    Fade,
    Immediate,
}

#[derive(Debug, PartialEq, Eq)]
#[repr(u32)]
enum Entry {
    Wait,
    Fade,
    Immediate,
    Resume,
}

impl Director {
    fn resolve(
        &self,
        tables: &Events,
        trigger: u32,
        eligibility: u32,
        requests: &mut u16,
    ) -> Result<Entry> {
        if *requests & 1 != 0 {
            if eligibility == 1 {
                *requests = 0;
                return Ok(Entry::Resume);
            }
            return Ok(Entry::Wait);
        }
        match eligibility {
            4..=8 => {
                *requests |= 1;
                Ok(Entry::Wait)
            }
            2 if !self.can_start_on_death(tables)? => Ok(Entry::Wait),
            _ if trigger == Trigger::Fade as u32 => Ok(Entry::Fade),
            _ => Ok(Entry::Immediate),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{loader::Action, *};

    #[test]
    #[ignore = "requires a user-supplied Xbox disc"]
    fn voice_banks_follow_the_story_branch_and_restore_stage_variants() -> Result<()> {
        let files = crate::tests::files_from_disc()?;
        let events = &files.events;
        for (stage, layout) in [(8, 0), (8, 1), (9, 0), (9, 1)] {
            let mut branches = Vec::new();
            for route in [1, 2] {
                let scenes = events.scenes(stage, layout, Some(route))?;
                let mut banks = Vec::new();
                for scene in &scenes.files {
                    let bank = scene.voice_bank.unwrap();
                    files.sounds.scene(layout, stage, bank.into())?;
                    banks.push(bank);
                }
                branches.push(banks);
            }
            assert_ne!(branches[0], branches[1]);
        }
        assert_eq!(events.resume_bank(0, 1, 3), Some(2));
        assert_eq!(events.resume_bank(0, 1, 4), Some(0));
        assert_eq!(events.resume_bank(30, 1, 1), None);
        Ok(())
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc"]
    fn cancelled_scene_drains_both_reads() -> Result<()> {
        let tables = crate::tests::event_tables()?;
        let mut director = Director::default();
        assert!(director.start(&tables, 3, 0, 0, [1, 1])?);
        let mut step = |area, ready, end| director.load(&tables, 0, area, ready, end);
        assert!(matches!(
            step(false, false, false)?,
            Action::Prepare { count: 4, .. }
        ));
        assert!(matches!(step(true, false, true)?, Action::Wait));
        assert!(matches!(step(true, false, false)?, Action::Wait));
        assert!(matches!(step(false, false, false)?, Action::Wait));
        assert!(matches!(
            step(false, false, false)?,
            Action::Captions { .. }
        ));
        assert!(matches!(step(false, false, false)?, Action::Wait));
        assert!(matches!(
            step(false, true, false)?,
            Action::Scene { captions: true, .. }
        ));
        assert!(matches!(step(false, false, false)?, Action::Wait));
        assert!(matches!(
            step(false, true, false)?,
            Action::Loaded { cancel: true }
        ));
        Ok(())
    }

    #[test]
    #[ignore = "requires a user-supplied Xbox disc"]
    fn blocked_fade_is_retried_without_a_second_signal() -> Result<()> {
        let tables = crate::tests::event_tables()?;
        let mut director = Director::default();
        assert!(director.start(&tables, 8, 1, 1, [1, 1])?);
        let mut requests = 2;
        assert_eq!(
            director.resolve(&tables, Trigger::Fade as u32, 7, &mut requests)?,
            Entry::Wait
        );
        assert_eq!(requests, 3);
        assert_eq!(director.resolve(&tables, 0, 2, &mut requests)?, Entry::Wait);
        assert_eq!(
            director.resolve(&tables, 0, 1, &mut requests)?,
            Entry::Resume
        );
        assert_eq!(requests, 0);
        Ok(())
    }
}
