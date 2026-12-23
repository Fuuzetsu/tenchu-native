//! Passage alignment uses the position and room of the supplied player.
//! The box callback can set a center coordinate for a player outside it.
use super::Terrain;
use crate::host::{Memory, op};
use bytemuck::bytes_of;
use tenchu_assets::{
    Result,
    darkness::{areas::Regions, events::Bounds},
};

fn direction(stage: u32, room: i32, layout: i32, flags: i32) -> i32 {
    let axes: &[i32] = match (stage, room) {
        (0, 14 | 36 | 37 | 40 | 41)
        | (1, 14 | 26 | 33 | 34 | 100..=102 | 104)
        | (2, 3 | 5 | 14)
        | (3, 12 | 14 | 38 | 39 | 42 | 43 | 46 | 47 | 105 | 111)
        | (4, 5 | 7 | 14 | 104)
        | (6, 6 | 7 | 9 | 12 | 14 | 101 | 102 | 106)
        | (17, 14)
        | (29, 40..=43) => return 1,
        (0 | 29, _) if flags & 2 != 0 => return 0,
        (3, 21..=24) | (6, 18) if layout == 2 => return 0,
        (0, _) => &[4, 5, 3, 5],
        (1, _) => &[5, 4, 2, 3, 2, 5, 4, 2],
        (2, _) => &[5, 5],
        (3, _) => &[4, 5, 5, 4, 2, 3, 3, 2, 4, 2, 5, 4, 5, 4, 3, 3],
        (4, _) => &[3, 3, 2, 5, 2, 3],
        (6, _) => &[4, 5, 4, 2, 2, 3],
        (17, _) => &[2, 3, 4, 2, 4, 5],
        (29, _) => &[3, 4, 5, 5],
        _ => return 0,
    };
    axes.get((room - 15) as usize).copied().unwrap_or(0)
}

impl Terrain {
    pub(crate) fn passage(
        &self,
        regions: &Regions,
        ram: &mut Memory<'_>,
        op: u32,
        [player, out, stage, context]: [u32; 4],
    ) -> Result<u32> {
        let stage = if op == op::PlayerBox {
            stage
        } else if let Some(level) = self.scene.passage() {
            level
        } else {
            return Ok(0);
        };
        let p: [f32; 3] = ram.read(player)?;
        if op == op::PlayerBox {
            let bounds = Bounds::from_record(ram.read(out)?);
            return Ok(if bounds.contains(p) { stage } else { 1 });
        }
        let [mut room, layout, flags] = ram.read::<[i32; 3]>(context)?;
        if stage == 3 {
            room = i32::from(self.area(p, usize::from(p[0] >= 10500.)));
        } else if stage == 1 && room == 27 {
            room = 15;
        }
        let axis = direction(stage, room, layout, flags);
        if axis < 2 {
            return Ok(axis as u32);
        }
        let bounds = &regions.alignment[stage as usize][(room - 15) as usize];
        let (offset, center) = if axis == 2 || axis == 3 {
            (8, (bounds.low[2] - bounds.high[2]) / 2. + bounds.high[2])
        } else {
            (0, (bounds.high[0] - bounds.low[0]) / 2. + bounds.low[0])
        };
        ram.write(out + offset, bytes_of(&center))?;
        Ok(if bounds.contains(p) { axis as u32 } else { 1 })
    }
}
