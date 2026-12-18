use super::{Hero, Progress, Stats};
use crate::{
    host::{Memory, op},
    items::rewards,
    random::Random,
};
use bytemuck::bytes_of;
use tenchu_assets::Result;

pub(crate) fn request(
    rng: &mut Random,
    ram: &mut Memory<'_>,
    op: u32,
    args: [u32; 4],
) -> Result<u32> {
    if op == op::Award {
        return rewards::award(rng, ram, args);
    }
    let [a, b, c, d] = args;
    let stats: Stats = ram.read(a)?;
    let score = stats.score();
    if op == op::Score {
        return Ok(score.total as u32);
    }
    let mut context: [i32; 5] = ram.read(d)?;
    let [mission, layout, difficulty, flags, training] = context;
    if !(0..14).contains(&mission) || !(0..3).contains(&layout) {
        return Err("Invalid RFD results record".into());
    }
    let hero = *Hero::ALL
        .get(stats.character as usize)
        .ok_or("Invalid RFD results hero")?;
    let mut progress: Progress = ram.read(c)?;
    let mut flags = flags as u16;
    score.record(
        &mut progress.missions[hero as usize][mission as usize],
        layout as usize,
    );
    if training == 0 {
        progress.unlock(
            hero,
            mission as usize,
            layout as usize,
            difficulty as i8,
            &mut flags,
        );
    }
    context[3] = flags.into();
    ram.write(b, bytes_of(&score))?;
    ram.write(c, bytes_of(&progress))?;
    ram.write(d, bytes_of(&context))?;
    Ok(score.rank() as u32)
}
