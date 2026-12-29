//! Actor placement and patrol programs in SLPS-25384.
use super::{Assets, episode_index};
use crate::{ReadAt, Result, darkness::float, i16_le, u16_le, u32_le};

#[derive(Debug, Default)]
pub struct Layout {
    pub tail_route: Option<Route>,
    pub talk: Option<Conversation>,
    pub initial: usize,
    pub placements: Vec<Placement>,
}

#[derive(Debug)]
pub struct Conversation {
    pub range: f32,
    pub roles: [Vec<Line>; 2],
}

#[derive(Clone, Copy, Debug)]
pub struct Line {
    pub duration: f32,
    pub sound: i16,
    pub action: i16,
}

#[derive(Debug)]
pub struct Placement {
    pub selector: u8,
    pub guard_mode: u8,
    pub group: u16,
    pub noise_group: u16,
    pub yaw_degrees: i16,
    pub options: u32,
    pub patrol_radius: f32,
    pub position: [f32; 4],
    pub difficulty_mask: u32,
    pub items: [u16; 4],
    pub anchor: [i16; 2],
    pub routes: Vec<Route>,
}

#[derive(Debug)]
pub struct Route {
    pub address: u32,
    pub declared: usize,
    pub commands: Vec<Command>,
}

impl Placement {
    pub fn enabled(&self, level: u8) -> bool {
        self.guard_mode != 0 && level < 3 && self.difficulty_mask & (1 << level) != 0
    }

    pub fn flags(&self) -> u32 {
        let p = self.options;
        (p & 0x7f) | ((p >> 23) & 7) << 7 | ((p >> 7) & 0xffff) << 17
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Command {
    pub code: u16,
    pub angle: u16,
    pub option: i16,
    pub frames: i16,
    pub flags: u32,
    pub x: i16,
    pub z: i16,
}

impl Command {
    fn parse(row: &[u8]) -> Result<Self> {
        Ok(Self {
            code: u16_le(row, 0)?,
            angle: u16_le(row, 2)?,
            option: i16_le(row, 4)?,
            frames: i16_le(row, 6)?,
            flags: u32_le(row, 8)?,
            x: i16_le(row, 12)?,
            z: i16_le(row, 14)?,
        })
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Timing {
    pub alert: [i16; 3],
    pub wait: i16,
    pub confirm: i16,
}

impl<S: ReadAt> Assets<S> {
    pub fn enemy_timing(&self, level: u8) -> Result<Timing> {
        if level > 2 {
            return Err(format!("Invalid Kurenai difficulty {level}"));
        }
        let row = self.table(0x34d340 + usize::from(level) * 10, 10)?;
        Ok(Timing {
            alert: [i16_le(row, 0)?, i16_le(row, 2)?, i16_le(row, 4)?],
            wait: i16_le(row, 6)?,
            confirm: i16_le(row, 8)?,
        })
    }

    fn route(&self, route: usize) -> Result<Route> {
        let mut commands = self
            .object(route, 20)?
            .map(Command::parse)
            .collect::<Result<Vec<_>>>()?;
        let declared = commands.len();
        // PatrolPosNearCheck follows the end flag even beyond the last
        // declared command. Seven arrays reach other ELF data this way.
        if !commands.iter().any(|c| c.flags & 2 != 0) {
            loop {
                let row = self.table(route + 20 * commands.len(), 20)?;
                let command = Command::parse(row)?;
                commands.push(command);
                if command.flags & 2 != 0 {
                    break;
                }
            }
        }
        Ok(Route {
            address: route as u32,
            declared,
            commands,
        })
    }

    fn routes(&self, address: usize) -> Result<Vec<Route>> {
        let mut routes = Vec::new();
        if address != 0 {
            for entry in self.object(address, 4)? {
                let route = u32_le(entry, 0)? as usize;
                if route == 0 {
                    break;
                }
                routes.push(self.route(route)?);
            }
        }
        Ok(routes)
    }

    fn placement(&self, row: &[u8]) -> Result<Placement> {
        Ok(Placement {
            selector: row[0],
            guard_mode: row[1],
            group: u16_le(row, 2)?,
            noise_group: u16_le(row, 4)?,
            yaw_degrees: i16_le(row, 6)?,
            options: u32_le(row, 8)?,
            patrol_radius: float(row, 12)?,
            position: [
                float(row, 16)?,
                float(row, 20)?,
                float(row, 24)?,
                float(row, 28)?,
            ],
            difficulty_mask: u32_le(row, 32)?,
            items: [
                u16_le(row, 36)?,
                u16_le(row, 38)?,
                u16_le(row, 40)?,
                u16_le(row, 42)?,
            ],
            anchor: [i16_le(row, 48)?, i16_le(row, 50)?],
            routes: self.routes(u32_le(row, 52)? as usize)?,
        })
    }

    fn conversation(&self, episode: usize) -> Result<Option<Conversation>> {
        let Some(row) = self.object(0x34c6b0, 12)?.nth(episode) else {
            return Ok(None);
        };
        let mut roles = [Vec::new(), Vec::new()];
        for (index, role) in roles.iter_mut().enumerate() {
            let ptr = u32_le(row, 4 + index * 4)? as usize;
            for entry in self.object(ptr, 8)? {
                role.push(Line {
                    duration: float(entry, 0)?,
                    sound: i16_le(entry, 4)?,
                    action: i16_le(entry, 6)?,
                });
            }
            if role.last().is_none_or(|line| line.action != 3) {
                return Err(format!("Unterminated Kurenai conversation at {ptr:#x}"));
            }
        }
        Ok(Some(Conversation {
            range: float(row, 0)?,
            roles,
        }))
    }

    pub fn enemy_layout(&self, episode: u8, pattern: u8) -> Result<Layout> {
        if pattern >= 3 {
            return Err(format!("Invalid Kurenai enemy pattern {pattern}"));
        }
        let index = episode_index(episode)? * 3 + usize::from(pattern);
        let initial = usize::from(u16_le(self.table(0x3cffe0 + 2 * index, 2)?, 0)?);
        let address = self.pointer(0x3d00e0 + 4 * index)?;
        // Row 19 requests one task with a null placement pointer.
        let placements = if address == 0 {
            Vec::new()
        } else {
            self.object(address, 64)?
                .map(|row| self.placement(row))
                .collect::<Result<_>>()?
        };
        let tail_route = if placements.iter().any(|p| p.guard_mode == 45) {
            Some(self.route(self.pointer(0x36ffc8 + 4 * usize::from(pattern))?)?)
        } else {
            None
        };
        Ok(Layout {
            tail_route,
            talk: self.conversation(index / 3)?,
            initial,
            placements,
        })
    }
}
