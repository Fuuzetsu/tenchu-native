//! Stage 3 streams two map halves. Ten entrances share three sets of bindings.
use super::*;

fn transition(area: i8, y: f32, facing: u8, low: bool) -> Option<(u32, u32)> {
    let (group, entry) = match area {
        40 if y >= -1100. && facing == 2 => (0, 0),
        41 if y >= -1050. && facing == 1 => (0, 1),
        42 if low => (0, 2),
        43 if low => (0, 3),
        44 if y >= -500. && facing == 0 => (1, 4),
        45 if y >= -500. && facing == 3 => (1, 5),
        46 => (1, 6),
        47 => (1, 7),
        38 if low => (1, 8),
        39 if low => (2, 9),
        _ => return None,
    };
    Some((group, 0x10 << entry))
}

fn camera(set: u32, [x, y, z]: [f32; 3], raised: &[[f32; 5]; 3]) -> Option<(u16, u16)> {
    Some(match set {
        0..=19 | 23 => (1, 0),
        21 => (u16::from(y > -1000.), 0),
        25 => (u16::from(y > -880.), 0),
        24 if y >= raised[0][2] => {
            // A miss on the upper level leaves the previous camera active.
            let zone = raised.iter().rposition(|&[left, right, _, near, far]| {
                left <= x && x <= right && near >= z && z >= far
            })?;
            (1, zone as u16)
        }
        _ => (0, 0),
    })
}

impl<S: ReadAt> Room<'_, '_, S> {
    pub(super) fn shift_bindings(&mut self, index: u32) -> Result<u32> {
        let f = self.frame;
        let count = *self
            .host
            .files
            .regions
            .stage3_shifts
            .get(index as usize)
            .ok_or("Invalid RFD stage 3 area change")?;
        self.put(f.loaded, [super::super::EMPTY; 8])?;
        for i in 1..count {
            let previous = self.get::<u32>(f.bindings + 8 * (i - 1) + 4)?;
            let next = self.get::<u32>(f.bindings + 8 * i + 4)?;
            let entries = self.get::<[u32; 64]>(previous)?;
            self.put(next, entries)?;
        }
        self.put(f.mission, self.flags | HEIGHT)?;
        Ok(DONE)
    }
    pub(super) fn stage3_arrive(&mut self) -> Result<u32> {
        let flags = self.get::<u16>(self.frame.flags)? & !15;
        let entry = (flags >> 4).trailing_zeros();
        if flags.is_power_of_two() && entry < 10 {
            self.place(entry as usize)?;
            self.frame.args[0] = u32::from(matches!(entry, 0 | 1 | 4 | 5));
            self.frame.args[1] = u32::from(entry == 1);
        } else {
            self.frame.args[0] = 0;
            self.frame.args[1] = 0;
        }
        self.frame.args[2] = if self.frame.pal != 0 { 25 } else { 30 };
        Ok(6)
    }
    fn stage3_pass(&mut self, mask: u32, special: u32) -> Result<u32> {
        for i in 0..6 {
            let mode = match self.get::<u16>(self.frame.modes + 2 * i)? {
                0 => 0,
                3 => special,
                _ => 0x7000,
            };
            self.slots(mask, &[(i, mode)])?;
        }
        Ok(DONE)
    }
    pub(super) fn stage3_scene(&mut self) -> Result<u32> {
        let f = self.frame;
        let (base, hidden) = match f.layout {
            0 => (0, 1),
            1 => (4, 2),
            _ => (7, 0),
        };
        let mask = self
            .host
            .files
            .regions
            .stage3_draw
            .get((base + f.event) as usize)
            .copied()
            .unwrap_or(0);
        self.put(f.mask, if f.event == hidden { 0u32 } else { 0x400 })?;
        self.flames()?;
        self.stage3_pass(mask, 1)
    }
    pub(super) fn stage3_select(&mut self) -> Result<u32> {
        let f = self.frame;
        let half = u32::from(self.get::<f32>(f.focus)? >= 10500.);
        let mut area = self.lookup(f.focus, half)?;
        if half == 1 && area == 82 && matches!((f.layout, f.event), (0, 1) | (1, 2)) {
            area = 51;
        }
        self.put(f.area, area)?;
        let set = self.lookup(f.focus, half + 2)? as u32;
        let pos = self.get::<[f32; 3]>(f.leader + 32)?;
        if let Some((view, zone)) = camera(set, pos, &self.host.files.patches.raised) {
            self.put(f.view, view)?;
            self.put(f.zone, zone)?;
        }
        self.masks(set)?;
        let facing = actors::facing(self.get(f.player + 52)?);
        let low = self.get::<u32>(f.player + 800)? & 0x20000000 != 0;
        if let Some((index, flag)) = transition(area, pos[1], facing, low) {
            self.frame.args = [30, index, flag, 0, 0, 0];
            return Ok(BEGIN);
        }
        Ok(self.stream(Some(area), Some(area.wrapping_sub(1))))
    }
    pub(super) fn stage3_render(&mut self) -> Result<u32> {
        self.light(true)?;
        let f = self.frame;
        let mut mask = f.visible;
        if f.suspended != 0 {
            mask = 0x1b;
            self.put(f.mask, 0x6300000u32)?;
        } else {
            let y = self.get::<f32>(f.focus + 4)?;
            match f.selector {
                16 if y <= -1100. => mask &= !2,
                24 if y >= -1470. => mask &= !1,
                _ => {}
            }
        }
        self.flames()?;
        self.stage3_pass(mask, SPECIAL)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crossings_respect_posture_direction_height_and_arrival_flags() {
        let cases = [
            (40, -1100., 2, false, 0),
            (41, -1050., 1, false, 0),
            (42, -1300., 3, true, 0),
            (43, -1300., 0, true, 0),
            (44, -500., 0, false, 1),
            (45, -500., 3, false, 1),
            (46, -600., 3, false, 1),
            (47, -600., 0, false, 1),
            (38, -850., 1, true, 1),
            (39, -850., 2, true, 2),
        ];
        for (entry, (area, y, dir, low, group)) in cases.into_iter().enumerate() {
            assert_eq!(transition(area, y, dir, low), Some((group, 0x10 << entry)));
            if low {
                assert_eq!(transition(area, y, dir, false), None);
            } else if area < 46 {
                assert_eq!(transition(area, y - 0.5, dir, false), None);
                assert_eq!(transition(area, y, (dir + 1) % 4, false), None);
            }
        }
    }
    #[test]
    fn elevated_camera_keeps_the_previous_zone_on_a_miss() {
        let raised = [
            [1., 10., -500., 2., -10.],
            [5., 15., -500., 0., -10.],
            [20., 30., -500., 0., -10.],
        ];
        assert_eq!(camera(24, [6., -500., 0.], &raised), Some((1, 1)));
        assert_eq!(camera(24, [19., -500., 0.], &raised), None);
        assert_eq!(camera(24, [19., -501., 0.], &raised), Some((0, 0)));
    }
}
