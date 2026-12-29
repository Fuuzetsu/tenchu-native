//! Stage prop tasks and their placement data, in executable table order.
use super::Assets;
use crate::kurenai::Start;
use crate::{
    ReadAt, Result,
    darkness::{collision::point, float},
    i16_le, u32_le,
};

#[derive(Debug, Default)]
pub struct Placements {
    pub doors: Vec<Door>,
    pub walls: Vec<Wall>,
    pub traps: Vec<Trap>,
    pub markers: Vec<Placement>,
    pub spy: Option<[Start; 4]>,
    pub torch_capacity: usize,
    pub torch_hits: Vec<[f32; 3]>,
    pub props: Vec<Prop>,
    /// Indexed by the object ID of each BOH group with bit 7 set.
    pub breakables: Vec<Breakable>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Door {
    pub start_sound: i32,
    pub end_sound: i32,
    pub heading: f32,
    pub distance: f32,
    pub peek_gap: f32,
    pub front_block: u32,
    pub front_facing: u32,
    pub back_block: u32,
    pub back_facing: u32,
    pub visibility: u32,
    pub lock_mask: u32,
    pub min: [f32; 3],
    pub max: [f32; 3],
    pub panels: [Panel; 2],
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Panel {
    pub model: u32,
    pub closed: [f32; 3],
    pub open: [f32; 3],
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Wall {
    pub model: u32,
    pub start_sound: i32,
    pub end_sound: i32,
    pub event: i16,
    pub entry_camera: i8,
    pub exit_camera: i8,
    pub min_x: f32,
    pub max_x: f32,
    pub min_y: f32,
    pub min_z: f32,
    pub max_z: f32,
    pub pivot: [f32; 3],
    pub visibility: u32,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Trap {
    pub model: u32,
    pub sound: i32,
    pub min_x: f32,
    pub max_x: f32,
    pub floor_y: f32,
    pub min_z: f32,
    pub max_z: f32,
    pub position: [f32; 3],
    pub visibility: u32,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Prop {
    pub kind: Kind,
    pub placement: Option<Placement>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Placement {
    pub model: u32,
    pub position: [f32; 3],
    pub heading: f32,
    pub visibility: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Kind {
    #[default]
    Lantern,
    Ship,
    Tatami,
    Wheel,
    Fixed {
        hide_in_cutscene: bool,
        active_step: i16,
    },
    Hit {
        group: u8,
        active_step: i16,
    },
    Disable(u8),
}

#[derive(Debug, Clone, Default)]
pub struct Breakable {
    pub model: u32,
    pub broken_model: Option<u32>,
    pub flags: u32,
    pub radius: f32,
    pub height: f32,
    pub durability: i32,
    pub hit_sound: i16,
    pub break_sound: i16,
    pub noise_range_squared: f32,
    pub fade_rate: f32,
    pub fragments: Vec<Fragment>,
}

#[derive(Debug, Clone, Copy)]
pub struct Fragment {
    pub model: u32,
    pub offset: [f32; 3],
    pub heading: f32,
    pub gravity: f32,
    pub speed: f32,
    pub vertical_speed: f32,
    pub pitch_rate: f32,
    pub yaw_rate: f32,
}

fn door(row: &[u8]) -> Result<Door> {
    let panel = |at| -> Result<Panel> {
        Ok(Panel {
            model: u32_le(row, at)?,
            closed: point(row, at + 16)?,
            open: point(row, at + 32)?,
        })
    };
    Ok(Door {
        start_sound: u32_le(row, 0)? as i32,
        end_sound: u32_le(row, 4)? as i32,
        heading: float(row, 8)?,
        distance: float(row, 12)?,
        peek_gap: float(row, 16)?,
        front_block: u32_le(row, 24)?,
        front_facing: u32_le(row, 28)?,
        back_block: u32_le(row, 32)?,
        back_facing: u32_le(row, 36)?,
        visibility: u32_le(row, 40)?,
        lock_mask: u32_le(row, 44)?,
        min: [float(row, 48)?, float(row, 60)?, float(row, 68)?],
        max: [float(row, 52)?, float(row, 56)?, float(row, 64)?],
        panels: [panel(80)?, panel(128)?],
    })
}

fn trap(row: &[u8]) -> Result<Trap> {
    Ok(Trap {
        model: u32_le(row, 0)?,
        sound: u32_le(row, 4)? as i32,
        min_x: float(row, 8)?,
        max_x: float(row, 12)?,
        floor_y: float(row, 16)?,
        max_z: float(row, 20)?,
        min_z: float(row, 24)?,
        position: point(row, 32)?,
        visibility: u32_le(row, 48)?,
    })
}

fn breakable(row: &[u8]) -> Result<Breakable> {
    let count = u32_le(row, 36)? as usize;
    if count > 8 {
        return Err("Invalid Kurenai break fragment count".into());
    }
    let mut fragments = Vec::with_capacity(count);
    for data in row[48..].chunks_exact(64).take(count) {
        fragments.push(Fragment {
            model: u32_le(data, 0)?,
            offset: point(data, 16)?,
            heading: float(data, 32)?,
            gravity: float(data, 36)?,
            speed: float(data, 40)?,
            vertical_speed: float(data, 44)?,
            pitch_rate: float(data, 48)?,
            yaw_rate: float(data, 52)?,
        });
    }
    let broken = u32_le(row, 4)?;
    Ok(Breakable {
        model: u32_le(row, 0)?,
        broken_model: (broken != u32::MAX).then_some(broken),
        flags: u32_le(row, 8)?,
        radius: float(row, 12)?,
        height: float(row, 16)?,
        durability: u32_le(row, 20)? as i32,
        hit_sound: i16_le(row, 24)?,
        break_sound: i16_le(row, 26)?,
        noise_range_squared: float(row, 28)?,
        fade_rate: float(row, 32)?,
        fragments,
    })
}

impl<S: ReadAt> Assets<S> {
    fn wall_rows(&self, table: usize) -> Result<Vec<Wall>> {
        let mut walls = Vec::new();
        for row in self.object(table, 80)? {
            let model = u32_le(row, 0)?;
            if model == 0 {
                break;
            }
            walls.push(Wall {
                model,
                start_sound: u32_le(row, 4)? as i32,
                end_sound: u32_le(row, 8)? as i32,
                event: i16_le(row, 12)?,
                entry_camera: row[14] as i8,
                exit_camera: row[15] as i8,
                min_x: float(row, 16)?,
                max_x: float(row, 20)?,
                min_y: float(row, 24)?,
                max_z: float(row, 28)?,
                min_z: float(row, 32)?,
                pivot: point(row, 48)?,
                visibility: u32_le(row, 64)?,
            });
        }
        Ok(walls)
    }

    fn prop_rows(&self, table: usize) -> Result<Vec<Placement>> {
        let mut rows = Vec::new();
        for row in self.object(table, 48)? {
            let model = u32_le(row, 0)?;
            if model == u32::MAX {
                break;
            }
            rows.push(Placement {
                model,
                position: point(row, 16)?,
                heading: float(row, 32)?,
                visibility: u32_le(row, 36)?,
            });
        }
        Ok(rows)
    }

    /// Normal stage startup. Preview, gallery and boss-practice skipping is
    /// decided by the task owner, as are BOH group bindings.
    pub fn placements(&self, episode: u8) -> Result<Placements> {
        use Kind::*;
        let procedures = self.pointer(Self::stage_rows(episode)?.1)?;
        if procedures == 0 {
            return Err(format!(
                "Missing Kurenai stage procedures for episode {episode}"
            ));
        }
        let mut p = Placements {
            breakables: self
                .object(0x3d3ea0, 560)?
                .map(breakable)
                .collect::<Result<_>>()?,
            ..Placements::default()
        };
        let mut add = |kind, address| -> Result<()> {
            if address == 0 {
                p.props.push(Prop {
                    kind,
                    placement: None,
                });
            } else {
                for placement in self.prop_rows(address)? {
                    p.props.push(Prop {
                        kind,
                        placement: Some(placement),
                    });
                }
            }
            Ok(())
        };
        let fixed = Fixed {
            hide_in_cutscene: false,
            active_step: -1,
        };
        let hide = |active_step| Fixed {
            hide_in_cutscene: true,
            active_step,
        };
        let hit = |group, active_step| Hit { group, active_step };
        let callback = self.pointer(procedures)?;
        p.torch_capacity = match callback {
            0x19e430 | 0x233020 | 0x284f10 => 0,
            0x2300f0 => 12,
            _ => 16,
        };
        match callback {
            0x17a120 => {
                add(Lantern, 0x345400)?;
                if episode == 0 {
                    add(fixed, 0x3454f0)?;
                    add(hit(5, 1), 0)?;
                } else {
                    add(Ship, 0x345490)?;
                    add(Disable(4), 0)?;
                    add(Disable(5), 0)?;
                }
            }
            0x2300f0 => {
                if episode == 5 {
                    add(fixed, 0x354700)?;
                    for group in 5..=8 {
                        add(Disable(group), 0)?;
                    }
                    add(Disable(4), 0)?;
                } else {
                    add(fixed, 0x3547f0)?;
                    if episode == 6 {
                        add(hit(4, 1), 0)?;
                    }
                }
            }
            0x17af90 => {
                p.torch_hits = self
                    .object(0x346040, 16)?
                    .map(|row| point(row, 0))
                    .collect::<Result<_>>()?;
                p.walls = self.wall_rows(0x345cc0)?;
                p.doors = self
                    .object(0x345ab0, 176)?
                    .map(door)
                    .collect::<Result<_>>()?;
                add(fixed, 0x345d60)?;
                add(Lantern, 0x345ec0)?;
                add(Tatami, 0x345e50)?;
                if episode < 21 {
                    add(hit(4, 2), 0)?;
                }
            }
            0x233020 => {
                add(Lantern, 0x356080)?;
                add(fixed, 0x356320)?;
                p.doors = self
                    .object(0x356380, 176)?
                    .map(door)
                    .collect::<Result<_>>()?;
                p.traps = self
                    .object(0x356640, 64)?
                    .map(trap)
                    .collect::<Result<_>>()?;
                p.walls = self.wall_rows(0x3566c0)?;
                if episode == 9 {
                    for table in [0x356800, 0x356860, 0x356a40] {
                        add(hide(-1), table)?;
                    }
                    add(Disable(5), 0)?;
                    add(Disable(7), 0)?;
                } else if episode == 10 {
                    add(hit(4, 1), 0x356800)?;
                    add(hit(6, 1), 0x356a40)?;
                    add(hide(1), 0x356860)?;
                    add(hide(1), 0x356980)?;
                    add(hit(5, 2), 0x3568c0)?;
                    add(hit(7, 2), 0x356aa0)?;
                    add(hide(2), 0x356920)?;
                    add(hide(2), 0x3569e0)?;
                }
            }
            0x232070 => {
                if episode == 12 {
                    add(hit(4, 0), 0)?;
                }
            }
            0x232550 => add(Wheel, 0x355b50)?,
            0x230850 => {
                if episode == 15 {
                    add(hit(4, 0), 0x3550d0)?;
                    add(hide(0), 0x355130)?;
                }
            }
            0x19e430 | 0x1fd740 | 0x284f10 => (),
            _ => return Err("Unknown Kurenai background task".into()),
        }
        if episode == 14 {
            p.markers = self.prop_rows(0x355bb0)?;
        }
        if episode == 16 {
            let positions = self
                .object(0x3551c0, 16)?
                .map(|row| {
                    Ok(Start {
                        position: point(row, 0)?,
                        yaw: float(row, 12)?,
                    })
                })
                .collect::<Result<Vec<_>>>()?;
            p.spy = Some(
                positions
                    .try_into()
                    .map_err(|_| "Invalid Kurenai spy placements")?,
            );
        }
        Ok(p)
    }
}
