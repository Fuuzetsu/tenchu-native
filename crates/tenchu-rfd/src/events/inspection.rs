//! Read-only mission scene inspection. Other event indices use the
//! currently loaded room maps, including replacements by stage scripts.
use super::{Context, bonus, triggers::Region};
use crate::Game;
use bytemuck::{Pod, Zeroable};
use tenchu_assets::{
    ReadAt,
    darkness::events::{Bounds, Door, Triggers},
};

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable, serde::Serialize, serde::Deserialize)]
pub struct EventState {
    pub layout: u16,
    pub state: u16,
    pub flags: u16,
    pub requests: u16,
    pub delay: i16,
    pub frame: i16,
    pub index: i8,
    pub count: i8,
    pub area: i8,
    pub(crate) layer: i8,
}

#[derive(Clone, Copy, Debug)]
pub struct EventRegion {
    pub index: i8,
    pub bounds: Bounds,
}

impl EventState {
    pub(crate) fn maps(self, stage: u16) -> std::ops::RangeInclusive<usize> {
        let slot = match stage {
            2 if self.layer != 1 => 2,
            3 => return 0..=1,
            5 => self.layer as usize,
            7 => self.layer.wrapping_sub(4) as usize,
            _ => 0,
        };
        slot..=slot
    }
}

fn door_bounds(zone: Door) -> Bounds {
    let (dx, dz) = if zone.axis == 0 {
        (0., zone.margin)
    } else {
        (zone.margin, 0.)
    };
    Bounds {
        low: [zone.min_x - dx, f32::NEG_INFINITY, zone.min_z - dz],
        high: [zone.max_x + dx, f32::INFINITY, zone.max_z + dz],
    }
}

fn clipped(mut cell: Bounds, limits: Bounds) -> Option<Bounds> {
    for i in 0..3 {
        cell.low[i] = cell.low[i].max(limits.low[i]);
        cell.high[i] = cell.high[i].min(limits.high[i]);
    }
    (cell.low[0] < cell.high[0] && cell.low[1] <= cell.high[1] && cell.low[2] < cell.high[2])
        .then_some(cell)
}

impl Region {
    fn restrict(self, mut cell: Bounds, zones: &Triggers, mut emit: impl FnMut(Bounds)) {
        match self {
            Self::Area(_) => emit(cell),
            Self::Stage3Box => clipped(cell, zones.stage3).into_iter().for_each(emit),
            Self::Stage6Boxes => {
                for value in zones.stage6 {
                    if let Some(bounds) = clipped(cell, value) {
                        emit(bounds);
                    }
                }
            }
            Self::EstateDoor | Self::BonusDoor => {
                let mut door = door_bounds(if matches!(self, Self::EstateDoor) {
                    zones.estate
                } else {
                    zones.bonus
                });
                if matches!(self, Self::EstateDoor) {
                    door.low[1] = -200.;
                }
                if let Some(bounds) = clipped(cell, door) {
                    emit(bounds);
                }
            }
            Self::Stage3Ledge if cell.high[1] >= -500. => {
                cell.low[1] = cell.low[1].max(-500.);
                emit(cell);
            }
            Self::Stage6Floor if cell.low[1] <= -4598. && cell.high[1] >= -4598. => {
                cell.low[1] = -4598.;
                cell.high[1] = -4598.;
                emit(cell);
            }
            _ => {}
        }
    }
}

impl<S: ReadAt> Game<S> {
    pub fn event_state(&self) -> Option<EventState> {
        let info = self.host.tools.event;
        (matches!(self.state.mode, 3 | 5) && info.state != 0 && info.count > 0).then_some(info)
    }

    pub fn event_regions(&self) -> Vec<EventRegion> {
        let Some(info) = self.event_state() else {
            return Vec::new();
        };
        let stage = self.state.stage as u16;
        let layout = info.layout;
        let zones = &self.host.files.events.triggers;
        let mut result = Vec::new();
        for index in 0..info.count {
            let context = Context {
                stage,
                layout,
                index,
                ..Default::default()
            };
            let Some(region) = context.region() else {
                continue;
            };
            // Room zero is the entire unmarked part of the map.
            if matches!(region, Region::Area(0)) {
                continue;
            }
            let mut add = |bounds| result.push(EventRegion { index, bounds });
            if matches!(stage, 29 | 30) {
                if let Region::Area(id) = region
                    && let Some(bounds) = bonus::bounds(stage, id)
                {
                    add(bounds);
                }
                continue;
            }
            for slot in info.maps(stage) {
                let Some(map) = self.host.terrain.room_map(slot) else {
                    continue;
                };
                let rooms = map.regions(|id| {
                    // Stage 3 treats room 82 on the east map as room 51
                    // for Rikimaru's second scene and Ayame's third.
                    region.area(id) || (stage == 3 && slot == 1 && id == 82 && region.area(51))
                });
                for mut cell in rooms {
                    if stage == 3 {
                        if slot == 0 {
                            cell.high[0] = cell.high[0].min(10500.);
                        } else {
                            cell.low[0] = cell.low[0].max(10500.);
                        }
                        if cell.low[0] >= cell.high[0] {
                            continue;
                        }
                    }
                    region.restrict(cell, zones, &mut add);
                }
            }
        }
        result
    }
}
