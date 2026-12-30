use super::Assets;
use crate::{
    ReadAt, Result,
    darkness::{float, read},
    i16_le, slice, u32_le,
};

#[derive(Debug, Default)]
pub struct ItemMap {
    pub choices: [i16; 4],
    pub records: Vec<Placement>,
}

#[derive(Debug, Clone, Copy)]
pub struct Placement {
    pub code: i16,
    pub stored: i16,
    pub minimum: i8,
    pub maximum: i8,
    pub facing: u8,
    pub position: [f32; 3],
}

impl ItemMap {
    fn parse(data: &[u8], episode: u8, route: u8) -> Result<Self> {
        let index = match episode {
            20 => 18,
            99.. => episode - 80,
            _ => episode,
        };
        if index >= 50 || route >= 3 {
            return Err("Invalid Kurenai item layout".into());
        }
        let offset = u32_le(data, (usize::from(index) * 3 + usize::from(route)) * 4)? as usize;
        if offset == 0 {
            return Ok(Self::default());
        }
        if offset < 600 {
            return Err("Invalid Kurenai item layout offset".into());
        }
        let header = slice(data, offset, 12)?;
        let count =
            usize::try_from(i16_le(header, 0)?).map_err(|_| "Negative Kurenai item count")?;
        let mut choices = [0; 4];
        for (i, item) in choices.iter_mut().enumerate() {
            *item = i16_le(header, 2 + i * 2)?;
        }
        let mut records = Vec::with_capacity(count);
        for row in slice(data, offset + 12, count * 20)?.chunks_exact(20) {
            let facing = i16_le(row, 6)?;
            let code = i16_le(row, 0)?;
            let position = [float(row, 8)?, float(row, 12)?, float(row, 16)?];
            if !(0..8).contains(&facing)
                || !(10000..10114).contains(&code)
                || !position.into_iter().all(f32::is_finite)
            {
                return Err("Invalid Kurenai item placement".into());
            }
            records.push(Placement {
                code,
                stored: i16_le(row, 2)?,
                minimum: row[4] as i8,
                maximum: row[5] as i8,
                facing: facing as u8,
                position,
            });
        }
        Ok(Self { choices, records })
    }
}

impl<S: ReadAt> Assets<S> {
    pub fn item_map(&self, episode: u8, route: u8) -> Result<ItemMap> {
        let data = read(&self.disc, "ARC/IHAITI.BIN", 65536)?;
        ItemMap::parse(&data, episode, route)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selectors_share_the_consecutive_index_and_reject_short_records() {
        let mut data = vec![0; 632];
        data[216..220].copy_from_slice(&600u32.to_le_bytes());
        data[600] = 1;
        data[612..614].copy_from_slice(&10001i16.to_le_bytes());
        assert_eq!(ItemMap::parse(&data, 20, 0).unwrap().records[0].code, 10001);
        assert!(ItemMap::parse(&data, 20, 1).unwrap().records.is_empty());
        assert!(ItemMap::parse(&data[..631], 18, 0).is_err());
        data[618] = 8;
        assert!(ItemMap::parse(&data, 20, 0).is_err());
    }
}
