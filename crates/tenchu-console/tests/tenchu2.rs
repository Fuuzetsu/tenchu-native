use std::{cell::RefCell, path::PathBuf};
use tenchu_assets::{
    Result,
    disc::Disc,
    tenchu2::{campaign::Campaign, layout::Layout},
};
use tenchu_console::{
    audio::Audio,
    render::Frame,
    sequel::{self, Area},
    storage::{Checkpoints, Track},
};
use tenchu_core::tenchu2::{campaign::Run, equipment, progress::Progress};

#[derive(Default)]
struct Memory(RefCell<[Option<Vec<u8>>; 2]>);

impl Checkpoints<Progress> for Memory {
    fn read_bytes(&self, backup: bool, bytes: &mut [u8]) -> i32 {
        let data = self.0.borrow();
        let Some(data) = &data[usize::from(backup)] else {
            return 0;
        };
        let n = data.len().min(bytes.len());
        bytes[..n].copy_from_slice(&data[..n]);
        n as i32
    }
    fn write_bytes(&self, backup: bool, data: &[u8]) -> bool {
        self.0.borrow_mut()[usize::from(backup)] = Some(data.to_vec());
        true
    }
}

#[test]
fn lost_tenchu2_write_preserves_the_last_good_record() -> Result<()> {
    let storage = Memory::default();
    let mut first = storage.load()?;
    first.records[1][3].rank = 5;
    first.stock[1].items[4] = Some(7);
    storage.persist(&first)?;
    let mut next = first.clone();
    next.records[1][3].rank = 6;
    storage.persist(&next)?;
    assert_eq!(storage.load()?, next);
    storage.0.borrow_mut()[0].as_mut().unwrap().truncate(64);
    assert_eq!(storage.load()?, first);
    storage.persist(&next)?;
    assert_eq!(storage.load()?, next);
    assert_eq!(storage.read(true)?, Some(first));
    Ok(())
}

#[test]
#[ignore = "requires TENCHU2_BIN, the raw Japanese SLPS-030.40 first track"]
fn japanese_area_openings() -> Result<()> {
    let path = PathBuf::from(std::env::var_os("TENCHU2_BIN").expect("TENCHU2_BIN"));
    let open = || Disc::detect(Track::open(&path)?);
    let disc = open()?;
    let campaign = Campaign::load(&disc)?;
    let stages = Layout::available(&disc)?;
    assert_eq!(stages.len(), 56);
    let mut frame = Frame::default();
    let mut samples = [[0; 2]; 1600];
    for layout in stages {
        let id = layout.sequence;
        let mut run = Run::new(&campaign, sequel::hero(id), id, 2, 1)?;
        run.prepare_area(&campaign)?;
        if let Some(items) = equipment::training(run.descriptor(&campaign)?.resource) {
            run.carry.inventory = items;
        } else {
            run.carry.inventory[0] = 1;
        }
        let mut audio = Audio::new(open()?);
        let mut area = Area::load(&disc, &run, &mut audio)?;
        let mut audible = false;
        for _ in 0..90 {
            area.step(0, &mut audio)?;
            audio.fill(&mut samples)?;
            audible |= samples.iter().flatten().any(|&sample| sample != 0);
        }
        area.map
            .draw(&mut frame, &area.assets, &area.world, &area.frame)?;
        // Quiet openings can have no ambient cue during the first
        // three seconds. Exercise their bank with the confirmation tone.
        if !audible {
            audio.effect(tenchu_core::tenchu2::audio::Sound {
                slot: 4,
                id: 2,
                note: 36,
                volume: [127; 2],
            });
            audio.fill(&mut samples)?;
            assert!(
                samples.iter().flatten().any(|&sample| sample != 0),
                "silent bank for sequence {id}"
            );
        }
        let middle = &frame.pixels[tenchu_console::WIDTH * 80..tenchu_console::WIDTH * 180];
        assert!(
            middle.iter().any(|&v| v != middle[0]),
            "sequence {id} has no visible scene"
        );
    }
    Ok(())
}
