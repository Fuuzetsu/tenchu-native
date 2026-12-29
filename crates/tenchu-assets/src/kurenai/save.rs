//! Unlock conditions, item selection and result tables from Japanese SLPS-25384.
use super::{Assets, items::BASE};
use crate::{ReadAt, Result, i16_le};

#[derive(Debug)]
pub struct Tables {
    pub boss_gallery: [[u8; 2]; 9],
    pub completion_items: [[u8; 25]; 2],
    pub movie_codes: [i16; 32],
    pub cutscene_codes: [u8; 41],
    pub item_menu: ItemMenu,
    pub results: ResultTables,
}

#[derive(Debug)]
pub struct ItemMenu {
    pub cells: [[u8; 36]; 2],
    pub status: [[u8; 36]; 2],
    pub links: [[u8; 4]; 36],
    pub fallback: [[u8; 4]; 36],
    pub diagonal: [[u8; 4]; 36],
    pub limits: [[u8; 2]; 105],
}

impl<S: ReadAt> Assets<S> {
    pub(super) fn save_rows<const N: usize, const WIDTH: usize>(
        &self,
        at: usize,
    ) -> Result<[[u8; WIDTH]; N]> {
        let bytes = self.table(at, N * WIDTH)?;
        Ok(*bytes.as_chunks::<WIDTH>().0.first_chunk().unwrap())
    }

    pub fn save_tables(&self) -> Result<Tables> {
        let mut completion_items = [[0; 25]; 2];
        for (hero, items) in completion_items.iter_mut().enumerate() {
            for (address, group) in [(0x36ce90, 0..9), (0x36cec0, 9..17), (0x36cee0, 17..25)] {
                let size = 2 * group.len();
                let codes = self.table(address + hero * size, size)?;
                for (i, item) in items[group].iter_mut().enumerate() {
                    let code = i16_le(codes, 2 * i)?;
                    if !(BASE..BASE + 100).contains(&code) {
                        return Err("Invalid Kurenai completion item".into());
                    }
                    *item = (code - BASE) as u8;
                }
            }
        }
        let [rin_status, rin, ayame_status, ayame] = self.save_rows(0x3e1310)?;
        Ok(Tables {
            results: self.result_tables()?,
            boss_gallery: self.save_rows(0x36d6c0)?,
            completion_items,
            movie_codes: self.save_rows(0x36d6e0)?.map(i16::from_le_bytes),
            cutscene_codes: self
                .save_rows(0x36d720)?
                .map(|bytes| i16::from_le_bytes(bytes) as u8),
            item_menu: ItemMenu {
                cells: [rin, ayame],
                status: [rin_status, ayame_status],
                links: self.save_rows(0x3e1130)?,
                fallback: self.save_rows(0x3e11d0)?,
                diagonal: self.save_rows(0x3e1270)?,
                limits: self.save_rows(0x3e1050)?,
            },
        })
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CameraFrame {
    pub eye: [f32; 3],
    pub target: [f32; 3],
    pub fov: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct Reward {
    pub item: i16,
    pub count: i16,
    pub condition: i16,
}

fn reward([lo, hi, a, b]: [u8; 4]) -> Reward {
    Reward {
        item: i16::from_le_bytes([lo, hi]),
        count: i16::from_le_bytes([a, b]),
        condition: 1,
    }
}

#[derive(Debug)]
pub struct HeroRewards {
    pub normal: [[Reward; 5]; 3],
    pub special: [Reward; 16],
    pub kaiden: [Reward; 18],
    pub thresholds: [i16; 14],
    pub ability: [u8; 13],
    pub voice: [u8; 13],
    pub camera: Vec<CameraFrame>,
}

#[derive(Debug)]
pub struct ResultTables {
    pub heroes: [HeroRewards; 2],
    pub monzen_camera: Vec<CameraFrame>,
    pub monzen_effects: [super::effects::Recipe; 3],
    pub monzen_origins: [[f32; 3]; 3],
    pub counts: [[u8; 4]; 5],
    pub scroll_points: [i16; 5],
}

impl<S: ReadAt> Assets<S> {
    fn result_camera(&self, address: usize, hero_fov: Option<f32>) -> Result<Vec<CameraFrame>> {
        use crate::{darkness::float, slice, u32_le};
        let def = self.table(address, 8)?;
        let entry = self.disc.find("ARC/RESULTS.BIN")?;
        let bytes = self
            .disc
            .file(&entry)
            .read(u32_le(def, 0)? as u64, u32_le(def, 4)? as usize)?;
        let n = u32_le(&bytes, 0)? as usize;
        if n == 0 || n > bytes.len() / 32 {
            return Err("Invalid Kurenai result camera length".into());
        }
        let (eye, target, fov) = if hero_fov.is_none() {
            (
                u32_le(&bytes, 4)? as usize,
                u32_le(&bytes, 8)? as usize,
                u32_le(&bytes, 12)? as usize,
            )
        } else {
            (16, 16 + n * 16, 0)
        };
        let eye = slice(&bytes, eye, n * 16)?;
        let target = slice(&bytes, target, n * 16)?;
        let fov = slice(&bytes, fov, n * 4)?;
        let vector = |data: &[u8], i| -> Result<_> {
            Ok([float(data, i)?, float(data, i + 4)?, float(data, i + 8)?])
        };
        (0..n)
            .map(|i| {
                Ok(CameraFrame {
                    eye: vector(eye, i * 16)?,
                    target: vector(target, i * 16)?,
                    fov: match hero_fov {
                        Some(fov) => fov,
                        None => float(fov, i * 4)?,
                    },
                })
            })
            .collect()
    }

    fn hero_rewards(&self, hero: usize) -> Result<HeroRewards> {
        let offset = 0x367b10 + hero * 60;
        Ok(HeroRewards {
            normal: [
                self.save_rows(offset)?.map(reward),
                self.save_rows(offset + 20)?.map(reward),
                self.save_rows(offset + 40)?.map(reward),
            ],
            special: self
                .save_rows(0x367b90 + hero * 96)?
                .map(|[a, b, c, d, e, f]| Reward {
                    condition: i16::from_le_bytes([e, f]),
                    ..reward([a, b, c, d])
                }),
            kaiden: self.save_rows(0x367c50 + hero * 72)?.map(reward),
            thresholds: self
                .save_rows(0x368290 + hero * 28)?
                .map(i16::from_le_bytes),
            ability: self.save_rows::<1, 13>(0x368220 + hero * 13)?[0],
            voice: self.save_rows::<1, 13>(0x368200 + hero * 13)?[0],
            camera: self.result_camera(0x3671b0 + hero * 8, Some([60., 50.][hero]))?,
        })
    }

    fn result_tables(&self) -> Result<ResultTables> {
        use crate::darkness::float;
        let mut effects = self.effects()?;
        let fire = effects.swap_remove(214);
        let torch = effects.swap_remove(118);
        let origins = self.table(0x3672c0, 48)?;
        let vector = |i| -> Result<_> {
            Ok([
                float(origins, i)?,
                float(origins, i + 4)?,
                float(origins, i + 8)?,
            ])
        };
        Ok(ResultTables {
            monzen_effects: [effects.swap_remove(62), torch, fire],
            monzen_origins: [vector(0)?, vector(16)?, vector(32)?],
            heroes: [self.hero_rewards(0)?, self.hero_rewards(1)?],
            monzen_camera: self.result_camera(0x3671c0 + 3 * 24, None)?,
            counts: self.save_rows(0x367af0)?,
            scroll_points: self.save_rows(0x368240)?.map(i16::from_le_bytes),
        })
    }
}

#[derive(Debug)]
pub struct RoundTables {
    pub enemy_score: [(u16, u16); 39],
    pub item_score: [(i32, i32); 6],
    pub practice: [[i16; 4]; 11],
    pub groups: [[u8; 2]; 13],
    pub stage_sound: [i16; 12],
    pub max_enemies: [u16; 7],
    pub wave_kills: [u16; 7],
    pub spawn_groups: [[u8; 3]; 6],
    pub spawn_order: [[i16; 21]; 6],
    pub stage_camera: [i16; 6],
}

impl<S: ReadAt> Assets<S> {
    pub fn round_tables(&self) -> Result<RoundTables> {
        let mut practice = [[0; 4]; 11];
        for (i, row) in practice.iter_mut().enumerate() {
            *row = self.save_rows(0x3d3e40 + i * 8)?.map(i16::from_le_bytes);
        }
        let mut spawn_order = [[0; 21]; 6];
        for (i, row) in spawn_order.iter_mut().enumerate() {
            *row = self
                .save_rows(self.pointer(0x37eca0 + 4 * i)?)?
                .map(i16::from_le_bytes);
        }
        Ok(RoundTables {
            enemy_score: self
                .save_rows(0x37ecc0)?
                .map(|[a, b, c, d]| (u16::from_le_bytes([a, b]), u16::from_le_bytes([c, d]))),
            item_score: self.save_rows(0x37ed70)?.map(|[a, b, c, d, e, f, g, h]| {
                (
                    i32::from_le_bytes([a, b, c, d]),
                    i32::from_le_bytes([e, f, g, h]),
                )
            }),
            practice,
            groups: self.save_rows(0x37ea80)?,
            stage_sound: self.save_rows(0x37eb10)?.map(i16::from_le_bytes),
            max_enemies: self.save_rows(0x37eb28)?.map(u16::from_le_bytes),
            wave_kills: self.save_rows(0x37eb38)?.map(u16::from_le_bytes),
            spawn_groups: self.save_rows(0x37eb50)?,
            spawn_order,
            stage_camera: self.save_rows(0x37eb68)?.map(i16::from_le_bytes),
        })
    }
}
