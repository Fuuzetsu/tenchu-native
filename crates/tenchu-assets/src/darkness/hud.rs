//! HUD atlas rectangles and the versus character substitutions from DEFAULT.XBE.
use super::data_offset;
use crate::{Result, i16_le, slice, u16_le, u32_le};

pub struct Abilities {
    pub title: Vec<u8>,
    pub cursor: Vec<u8>,
    pub state: [Vec<u8>; 2],
    pub names: [Vec<Vec<u8>>; 3],
}

pub struct Font {
    pub widths: [[i8; 192]; 2],
    pub rows: [[u16; 2]; 8],
}

impl Font {
    fn read(executable: &[u8]) -> Result<Self> {
        let mut widths = [[0; 192]; 2];
        let start = data_offset(0x478a50)?;
        for (target, &width) in widths
            .iter_mut()
            .flatten()
            .zip(slice(executable, start, 384)?)
        {
            *target = width as i8;
        }
        let start = data_offset(0x478bd0)?;
        let mut rows = [[0; 2]; 8];
        for (i, word) in rows.iter_mut().flatten().enumerate() {
            *word = u16_le(executable, start + 2 * i)?;
        }
        Ok(Self { widths, rows })
    }
}

#[derive(Clone, Copy, Default)]
pub struct SpriteLayout {
    pub x: i32,
    pub y: i32,
    pub depth: i32,
    pub u: i16,
    pub v: i16,
    pub width: i16,
    pub height: i16,
    pub texture: u32,
    pub rgba: u32,
    pub flags: u32,
}

impl SpriteLayout {
    pub fn read(exe: &[u8], offset: usize) -> Result<Self> {
        let bytes = slice(exe, offset, 32)?;
        Ok(Self {
            x: u32_le(bytes, 0)? as i32,
            y: u32_le(bytes, 4)? as i32,
            depth: u32_le(bytes, 8)? as i32,
            u: i16_le(bytes, 12)?,
            v: i16_le(bytes, 14)?,
            width: i16_le(bytes, 16)?,
            height: i16_le(bytes, 18)?,
            texture: u32_le(bytes, 20)?,
            rgba: u32_le(bytes, 24)?,
            flags: u32_le(bytes, 28)?,
        })
    }
}

pub struct Banners {
    pub versus: [SpriteLayout; 8],
    pub mission: [SpriteLayout; 7],
    pub round: [SpriteLayout; 6],
    pub online_win: [SpriteLayout; 2],
    // The remaining session result callbacks read the two adjacent arrays.
    pub online: [u8; 18 * 32],
}

fn layouts<const N: usize>(exe: &[u8], address: u32) -> Result<[SpriteLayout; N]> {
    let mut out = [SpriteLayout::default(); N];
    let at = data_offset(address)?;
    for (i, layout) in out.iter_mut().enumerate() {
        *layout = SpriteLayout::read(exe, at + 32 * i)?;
    }
    Ok(out)
}

impl Banners {
    fn read(exe: &[u8]) -> Result<Self> {
        let mut online = [0; 18 * 32];
        online.copy_from_slice(slice(exe, data_offset(0x4cbc58)?, 18 * 32)?);
        Ok(Self {
            versus: layouts(exe, 0x4cb998)?,
            mission: layouts(exe, 0x4cba98)?,
            round: layouts(exe, 0x4cbb78)?,
            online_win: layouts(exe, 0x4cbc58)?,
            online,
        })
    }
}

#[derive(Clone, Copy)]
pub struct XRay {
    pub width: f32,
    pub height: f32,
    pub u: i16,
    pub v: i16,
    pub scale: f32,
}

fn xrays(exe: &[u8]) -> Result<[XRay; 7]> {
    let table = slice(exe, data_offset(0x482c08)?, 35 * 4)?;
    let mut layouts = [XRay {
        width: 0.,
        height: 0.,
        u: 0,
        v: 0,
        scale: 0.,
    }; 7];
    for (i, layout) in layouts.iter_mut().enumerate() {
        let word = |column: usize| u32_le(table, (column * 7 + i) * 4);
        *layout = XRay {
            width: f32::from_bits(word(0)?),
            height: f32::from_bits(word(1)?),
            u: word(2)? as i16,
            v: word(3)? as i16,
            scale: f32::from_bits(word(4)?),
        };
    }
    Ok(layouts)
}

pub struct Accounts {
    pub background: [SpriteLayout; 3],
    pub heading: SpriteLayout,
    pub prompts: [SpriteLayout; 32],
    pub panels: [SpriteLayout; 33],
}

pub struct Title {
    pub accounts: Box<Accounts>,
    pub japanese: [SpriteLayout; 33],
    pub localized: [SpriteLayout; 18],
    pub cursor: [i32; 2],
}

#[derive(Clone, Copy, Default)]
pub struct Route {
    pub from: i16,
    pub start: [f32; 2],
    pub end: [f32; 2],
    pub duration: f32,
}

fn routes(exe: &[u8]) -> Result<[[Route; 12]; 3]> {
    let mut routes = [[Route::default(); 12]; 3];
    for (layout, row) in routes.iter_mut().enumerate() {
        for (mission, route) in row.iter_mut().enumerate() {
            let pointer = if mission < 10 {
                data_offset(0x4c4040)? + (layout * 10 + mission) * 4
            } else {
                data_offset(0x4c41d8)? + (layout * 2 + mission - 10) * 4
            };
            let at = data_offset(u32_le(exe, pointer)?)?;
            // Every retail route consists of SetOrigin, Travel, End.
            if [
                i16_le(exe, at)?,
                i16_le(exe, at + 16)?,
                i16_le(exe, at + 32)?,
            ] != [0, 1, 3]
            {
                return Err("Invalid RFD loading route".into());
            }
            let value = |i| super::float(exe, at + i);
            *route = Route {
                from: i16_le(exe, at + 2)?,
                start: [value(4)?, value(8)?],
                end: [value(20)?, value(24)?],
                duration: value(28)?,
            };
        }
    }
    Ok(routes)
}

pub struct Missions {
    pub labels: [SpriteLayout; 20],
    pub movie: SpriteLayout,
    pub numbers: [SpriteLayout; 12],
    pub names: [[SpriteLayout; 12]; 3],
    pub ranks: [[SpriteLayout; 6]; 4],
    pub paths: [[SpriteLayout; 10]; 3],
    pub markers: [[i16; 2]; 31],
    pub sheets: [[SpriteLayout; 5]; 2],
    pub audio: [[[u16; 2]; 13]; 3],
    pub timing: [[[[i16; 2]; 13]; 3]; 6],
}

impl Missions {
    fn read(exe: &[u8]) -> Result<Self> {
        fn rows<const N: usize, const M: usize>(
            exe: &[u8],
            address: u32,
        ) -> Result<[[SpriteLayout; N]; M]> {
            let mut rows = [[SpriteLayout::default(); N]; M];
            for (i, row) in rows.iter_mut().enumerate() {
                *row = layouts(exe, address + (32 * N * i) as u32)?;
            }
            Ok(rows)
        }
        let mut markers = [[0; 2]; 31];
        for (i, val) in markers.as_flattened_mut().iter_mut().enumerate() {
            *val = i16_le(exe, data_offset(0x4f6fd8)? + 2 * i)?;
        }
        let mut audio = [[[0; 2]; 13]; 3];
        for (i, val) in audio
            .as_flattened_mut()
            .as_flattened_mut()
            .iter_mut()
            .enumerate()
        {
            *val = u16_le(exe, data_offset(0x4c4330)? + 2 * i)?;
        }
        let mut timing = [[[[0; 2]; 13]; 3]; 6];
        let base = data_offset(0x4c43d0)?;
        for (i, row) in timing.iter_mut().flatten().flatten().enumerate() {
            *row = [i16_le(exe, base + 4 * i)?, i16_le(exe, base + 4 * i + 2)?];
        }
        Ok(Self {
            labels: layouts(exe, 0x4f6098)?,
            movie: SpriteLayout::read(exe, data_offset(0x4f6074)?)?,
            numbers: layouts(exe, 0x4f6318)?,
            names: rows(exe, 0x4f6498)?,
            ranks: rows(exe, 0x4f6918)?,
            paths: rows(exe, 0x4f6c18)?,
            markers,
            sheets: rows(exe, 0x4c41f0)?,
            audio,
            timing,
        })
    }
}

fn scene_files<const N: usize>(exe: &[u8], address: u32) -> Result<[(String, u32); N]> {
    let mut archives = std::array::from_fn(|_| (String::new(), 0));
    let files = data_offset(address)?;
    for (i, pair) in archives.iter_mut().enumerate() {
        let at = files + i * 8;
        let path = super::xbox_address(exe, u32_le(exe, at)? as usize, 32)?;
        let end = path
            .iter()
            .position(|&c| c == 0)
            .ok_or("Unterminated RFD scene path")?;
        *pair = (
            std::str::from_utf8(&path[..end])
                .map_err(|_| "Invalid RFD scene path")?
                .into(),
            u32_le(exe, at + 4)?,
        );
    }
    Ok(archives)
}

pub struct FlowerKey {
    pub radius: f32,
    pub angle: f32,
    pub height: f32,
    pub frames: i32,
}

pub struct Defeat {
    pub paths: Vec<Vec<FlowerKey>>,
    pub waves: [[u32; 5]; 8],
    pub rikimaru: [(String, u32); 8],
    pub tesshu: [(String, u32); 6],
    pub entries: [[[u32; 4]; 9]; 6],
    pub crows: [[f32; 4]; 7],
    pub vortices: [[f32; 4]; 3],
    pub leaf_speed: [[f32; 2]; 24],
    pub leaf_points: [[f32; 4]; 5],
}

impl Defeat {
    fn read(exe: &[u8]) -> Result<Self> {
        let mut entries = [[[0; 4]; 9]; 6];
        let table = data_offset(0x4a8c60)?;
        for (i, word) in entries.iter_mut().flatten().flatten().enumerate() {
            *word = u32_le(exe, table + 4 * i)?;
        }
        fn vectors<const N: usize, const D: usize>(
            exe: &[u8],
            address: u32,
        ) -> Result<[[f32; D]; N]> {
            let mut table = [[0.; D]; N];
            let base = data_offset(address)?;
            for (i, v) in table.iter_mut().flatten().enumerate() {
                *v = f32::from_bits(u32_le(exe, base + 4 * i)?);
            }
            Ok(table)
        }
        Ok(Self {
            rikimaru: scene_files(exe, 0x4a6f80)?,
            tesshu: scene_files(exe, 0x4a8c30)?,
            entries,
            paths: (0..10)
                .map(|i| -> Result<Vec<FlowerKey>> {
                    let address = u32_le(exe, data_offset(0x4a8980)? + 4 * i)?;
                    let count = u32_le(exe, data_offset(0x4a89a8)? + 4 * i)?;
                    if count > 53 || address < 0x4a70e0 || address > 0x4a8980 - count * 16 {
                        return Err("Invalid RFD flower path".into());
                    }
                    let start = data_offset(address)?;
                    (0..count as usize)
                        .map(|key| {
                            let offset = start + 16 * key;
                            Ok(FlowerKey {
                                radius: f32::from_bits(u32_le(exe, offset)?),
                                angle: f32::from_bits(u32_le(exe, offset + 4)?),
                                height: f32::from_bits(u32_le(exe, offset + 8)?),
                                frames: u32_le(exe, offset + 12)? as i32,
                            })
                        })
                        .collect()
                })
                .collect::<Result<_>>()?,
            waves: {
                let mut rows = [[0; 5]; 8];
                let base = data_offset(0x4a8b90)?;
                for (i, v) in rows.iter_mut().flatten().enumerate() {
                    *v = u32_le(exe, base + 4 * i)?;
                }
                rows
            },
            crows: vectors(exe, 0x4a8fc0)?,
            vortices: vectors(exe, 0x4a94a8)?,
            leaf_speed: vectors(exe, 0x4a9548)?,
            leaf_points: vectors(exe, 0x4a94e8)?,
        })
    }
}

pub struct ItemRoom {
    pub archives: [(String, u32); 6],
    pub entries: [[[u32; 4]; 4]; 7],
    pub meshes: [u32; 66],
    pub trees: [u32; 31],
    pub labels: [SpriteLayout; 9],
    pub descriptions: [SpriteLayout; 60],
    pub messages: [SpriteLayout; 5],
    pub targets: [f32; 32],
    pub positions: [[[f32; 4]; 32]; 3],
}

impl ItemRoom {
    fn read(exe: &[u8]) -> Result<Self> {
        let archives = scene_files(exe, 0x4f3c10)?;
        let mut entries = [[[0; 4]; 4]; 7];
        let pages = data_offset(0x4f3c40)?;
        for (i, page) in entries.iter_mut().enumerate() {
            for (entry, j) in page.iter_mut().zip([11, 12, 18, 19]) {
                for (k, word) in entry.iter_mut().enumerate() {
                    *word = u32_le(exe, pages + (i * 23 + j) * 16 + 4 * k)?;
                }
            }
        }
        let mut meshes = [0; 66];
        for (i, v) in meshes.iter_mut().enumerate() {
            *v = u32_le(exe, data_offset(0x4f39a0)? + 4 * i)?;
        }
        // The later stages index back into the last directory page.
        let mut trees = [0; 31];
        let base = pages + 7 * 23 * 16;
        for (i, tree) in trees.iter_mut().enumerate() {
            let at = if i > 10 { base - 19 * 4 } else { base };
            let index = u32_le(exe, at + 4 * i)? as usize;
            if index > 9 {
                continue;
            }
            *tree = u32_le(exe, base + 4 * (6 + index))?;
        }
        let mut targets = [0.; 32];
        for (i, x) in targets.iter_mut().enumerate() {
            *x = super::float(exe, data_offset(0x4f47b0)? + 16 * i + 12)?;
        }
        let mut positions = [[[0.; 4]; 32]; 3];
        for (i, v) in positions.iter_mut().flatten().flatten().enumerate() {
            *v = super::float(exe, data_offset(0x4f55c0)? + 4 * i)?;
        }
        Ok(Self {
            archives,
            entries,
            meshes,
            trees,
            targets,
            positions,
            labels: layouts(exe, 0x4f4690)?,
            descriptions: layouts(exe, 0x4f4cb0)?,
            messages: layouts(exe, 0x4f5430)?,
        })
    }
}

pub struct CharacterSelect {
    pub archives: [(String, u32); 6],
    pub motion: [[u32; 4]; 6],
    pub tiles: [[i16; 8]; 7],
    pub names: [[i16; 8]; 3],
    pub colors: [u32; 7],
    pub selected: [u32; 7],
    pub heading: [[i16; 5]; 2],
    pub glow: [[i16; 5]; 2],
    pub anchor: [f32; 4],
    pub shadows: [[i16; 5]; 2],
    pub sizes: [[i32; 4]; 2],
}

impl CharacterSelect {
    fn read(exe: &[u8]) -> Result<Self> {
        fn tiles<const N: usize, const M: usize>(
            exe: &[u8],
            address: u32,
        ) -> Result<[[i16; N]; M]> {
            let mut rows = [[0; N]; M];
            let start = data_offset(address)?;
            for (i, row) in rows.iter_mut().enumerate() {
                for (j, v) in row.iter_mut().enumerate() {
                    *v = i16_le(exe, start + i * 16 + j * 2)?;
                }
            }
            Ok(rows)
        }
        let colors = |address| -> Result<[u32; 7]> {
            let mut row = [0; 7];
            let start = data_offset(address)?;
            for (i, value) in row.iter_mut().enumerate() {
                *value = u32_le(exe, start + 4 * i)?;
            }
            Ok(row)
        };
        let mut anchor = [0.; 4];
        for (i, value) in anchor.iter_mut().enumerate() {
            *value = super::float(exe, data_offset(0x4f3990)? + 4 * i)?;
        }
        let mut motion = [[0; 4]; 6];
        for (i, page) in motion.iter_mut().enumerate() {
            for (j, value) in page.iter_mut().enumerate() {
                *value = u32_le(exe, data_offset(0x4f32d8)? + i * 128 + 7 * 16 + j * 4)?;
            }
        }
        let mut sizes = [[0; 4]; 2];
        for (i, size) in sizes.iter_mut().enumerate() {
            for (j, value) in size.iter_mut().enumerate() {
                *value = u32_le(exe, data_offset(0x4f386c)? + 28 * i + 4 * j)? as i32;
            }
        }
        Ok(Self {
            archives: scene_files(exe, 0x4f32a8)?,
            motion,
            tiles: tiles(exe, 0x4f35d8)?,
            names: tiles(exe, 0x4f3648)?,
            colors: colors(0x4f3678)?,
            selected: colors(0x4f3694)?,
            heading: tiles(exe, 0x4f36b0)?,
            glow: tiles(exe, 0x4f36d0)?,
            anchor,
            shadows: tiles(exe, 0x4f382c)?,
            sizes,
        })
    }
}

mod multiplayer;
pub use multiplayer::{Multiplayer, RosterEntry};
mod options;
pub use options::{OptionPage, Options};
mod tutorial;
pub use tutorial::Tutorial;
mod results;
pub use results::Results;
pub struct Atlas {
    pub multiplayer: Box<Multiplayer>,
    pub options: Box<Options>,
    pub tutorial: Box<Tutorial>,
    pub results: Box<Results>,
    pub characters: Box<CharacterSelect>,
    pub shop: Box<ItemRoom>,
    pub missions: Missions,
    pub routes: [[Route; 12]; 3],
    pub xrays: [XRay; 7],
    pub title: Title,
    pub warnings: [u8; 320],
    pub prompts: [SpriteLayout; 6],
    pub banners: Banners,
    pub pause: [SpriteLayout; 5],
    pub pause_positions: [[i16; 2]; 4],
    pub continue_message: SpriteLayout,
    pub defeat: Box<Defeat>,
    pub game_over: [[[SpriteLayout; 7]; 3]; 2],
    pub font: Font,
    pub abilities: Abilities,
    pub save_messages: [SpriteLayout; 19],
    pub maps: super::map::Maps,
    pub explosives: [Vec<u8>; 5],
    pub items: [[i16; 4]; 66],
    pub digits: [[i16; 4]; 20],
    pub versus: [i16; 20],
}

impl Atlas {
    pub fn read(executable: &[u8]) -> Result<Self> {
        // Pickup and ability labels in the Xbox executable’s .rdata section.
        let label = |offset| -> Result<Vec<u8>> {
            let bytes = slice(executable, offset, 24)?;
            let len = bytes
                .iter()
                .position(|&b| b == 0)
                .ok_or("Unterminated RFD HUD label")?;
            Ok(bytes[..len].to_vec())
        };
        let ninja = |first| -> Result<Vec<Vec<u8>>> {
            [
                first, 0x3fa190, 0x3fa180, 0x3fa170, 0x3fa15c, 0x3fa150, 0x3fa144, 0x3fa130,
                0x3fa120, 0x3fa118, 0x3fa108,
            ]
            .into_iter()
            .map(label)
            .collect()
        };
        let abilities = Abilities {
            title: label(0x3fa09c)?,
            cursor: label(0x3f9eb8)?,
            state: [label(0x3fa0b0)?, label(0x3fa0b4)?],
            names: [
                ninja(0x3fa1a8)?,
                ninja(0x3fa0f4)?,
                [
                    0x3fa0dc, 0x3fa0cc, 0x3fa0c0, 0x3fa15c, 0x3fa150, 0x3fa120, 0x3fa118, 0x3fa0b8,
                ]
                .into_iter()
                .map(label)
                .collect::<Result<_>>()?,
            ],
        };
        let explosives = [
            label(0x3fb300)?,
            label(0x3fb2ec)?,
            label(0x3fb2a8)?,
            label(0x3fb2d8)?,
            label(0x3fb2c0)?,
        ];
        let mut items = [[0; 4]; 66];
        let mut digits = [[0; 4]; 20];
        // The two digit tables follow the last item tile.
        let start = data_offset(0x4f2c68)?;
        for (i, word) in items.iter_mut().chain(&mut digits).flatten().enumerate() {
            *word = u32_le(executable, start + 4 * i)? as i16;
        }
        let mut versus = [0; 20];
        let start = data_offset(0x4f3280)?;
        for (i, tile) in versus.iter_mut().enumerate() {
            *tile = i16_le(executable, start + 2 * i)?;
        }
        let start = data_offset(0x4a6a40)?;
        let mut game_over = [[[SpriteLayout::default(); 7]; 3]; 2];
        for (i, layout) in game_over.iter_mut().flatten().flatten().enumerate() {
            *layout = SpriteLayout::read(executable, start + 32 * i)?;
        }
        let mut pause_positions = [[0; 2]; 4];
        let start = data_offset(0x45a1c0)?;
        for (i, n) in pause_positions.iter_mut().flatten().enumerate() {
            *n = i16_le(executable, start + 2 * i)?;
        }
        Ok(Self {
            multiplayer: Box::new(Multiplayer::read(executable)?),
            options: Box::new(Options::read(executable)?),
            tutorial: Box::new(Tutorial::read(executable)?),
            results: Box::new(Results::read(executable)?),
            characters: Box::new(CharacterSelect::read(executable)?),
            shop: Box::new(ItemRoom::read(executable)?),
            missions: Missions::read(executable)?,
            routes: routes(executable)?,
            xrays: xrays(executable)?,
            title: Title {
                accounts: Box::new(Accounts {
                    background: layouts(executable, 0x456058)?,
                    heading: layouts::<1>(executable, 0x4560b8)?[0],
                    prompts: layouts(executable, 0x4565d8)?,
                    panels: layouts(executable, 0x456af8)?,
                }),
                japanese: layouts(executable, 0x4f7760)?,
                localized: layouts(executable, 0x4f7ba0)?,
                cursor: [
                    u32_le(executable, data_offset(0x4f7b98)?)? as i32,
                    u32_le(executable, data_offset(0x4f7b9c)?)? as i32,
                ],
            },
            pause: layouts(executable, 0x45a120)?,
            pause_positions,
            banners: Banners::read(executable)?,
            warnings: slice(executable, data_offset(0x454da8)?, 320)?
                .try_into()
                .unwrap(),
            prompts: layouts(executable, 0x45a1d0)?,
            continue_message: SpriteLayout::read(executable, data_offset(0x45a100)?)?,
            game_over,
            defeat: Box::new(Defeat::read(executable)?),
            font: Font::read(executable)?,
            maps: super::map::Maps::read(executable)?,
            explosives,
            abilities,
            save_messages: layouts(executable, 0x459e00)?,
            items,
            digits,
            versus,
        })
    }
}
