//! Guards are selected by placement response ID, independently of model and skin.
use crate::{Result, darkness::data_offset, slice};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Guard {
    Em00Sentry,
    Em00Type47,
    Em00Type48,
    Em00Type49,
    Em00Type50,
    Em00Type51,
    Em02Type52,
    Em02Type53,
    Em03,
    Em04Type55,
    Em04Type56,
    Em05Type57,
    Em05Type58,
    Em06,
    Em07,
    Em08,
    Em09,
    Em10,
    Em11Type65,
    Em11Type66,
    Em12Type67,
    Em12Type68,
    Em15,
    Em28,
    Em17,
    Em18Type73,
    Em18Type74,
    Em18Type75,
    Em22,
    Em23,
    Em24,
    Em25,
    Em00Variant,
    Em02Variant52,
    Em02Variant53,
    Em04Variant55,
    Em04Variant56,
    Em03Variant,
    Em28Variant,
    Em29,
    Em00Type109,
    Em00Type110,
    Em30,
}

pub struct Guards([Option<(Guard, [u8; 180])>; 77]);

impl Guards {
    pub fn read(exe: &[u8]) -> Result<Self> {
        use Guard::*;
        let mut tables = [None; 77];
        for (id, slot) in tables.iter_mut().enumerate() {
            let (kind, address) = match id {
                23 => (Em00Sentry, 0x499a48),
                24 => (Em00Type47, 0x499b00),
                25 => (Em00Type48, 0x499bb8),
                26 => (Em00Type49, 0x499f48),
                27 => (Em00Type50, 0x49a000),
                28 => (Em00Type51, 0x49a0b8),
                29 => (Em02Type52, 0x49a170),
                30 => (Em02Type53, 0x49a2e0),
                31 => (Em03, 0x49a450),
                32 => (Em04Type55, 0x49a608),
                33 => (Em04Type56, 0x49a778),
                34 => (Em05Type57, 0x49a938),
                35 => (Em05Type58, 0x49a9f0),
                36 => (Em06, 0x49aaa8),
                37 => (Em07, 0x49ab60),
                38 => (Em08, 0x49acd0),
                39 => (Em09, 0x49ad88),
                40 => (Em10, 0x49ae40),
                41 => (Em11Type65, 0x49af10),
                42 => (Em11Type66, 0x49afc8),
                43 | 63 => (Em12Type67, 0x49b080),
                44 => (Em12Type68, 0x49b180),
                45 => (Em15, 0x49b270),
                46 => (Em28, 0x49b328),
                47 => (Em17, 0x49ac18),
                48 => (Em18Type73, 0x49b4b0),
                49 => (Em18Type74, 0x49b568),
                50 => (Em18Type75, 0x49b620),
                51 => (Em22, 0x49b6d8),
                52 => (Em23, 0x49b790),
                53 => (Em24, 0x49b868),
                54 => (Em25, 0x49b920),
                61 => (Em00Variant, 0x499c70),
                64 => (Em02Variant52, 0x49a228),
                65 => (Em02Variant53, 0x49a398),
                66 => (Em04Variant55, 0x49a6c0),
                67 => (Em04Variant56, 0x49a830),
                68 => (Em03Variant, 0x49a508),
                69 => (Em28Variant, 0x49b3e0),
                73 => (Em29, 0x49b9d8),
                74 => (Em00Type109, 0x49ba90),
                75 => (Em00Type110, 0x49bb48),
                76 => (Em30, 0x49bc10),

                _ => continue,
            };
            *slot = Some((
                kind,
                slice(exe, data_offset(address)?, 180)?.try_into().unwrap(),
            ));
        }
        Ok(Self(tables))
    }

    pub fn get(&self, id: u16) -> Result<&(Guard, [u8; 180])> {
        self.0
            .get(usize::from(id))
            .and_then(Option::as_ref)
            .ok_or_else(|| format!("Invalid RFD guard response {id}"))
    }
}
