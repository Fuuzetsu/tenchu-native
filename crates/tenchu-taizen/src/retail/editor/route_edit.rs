use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn appendRouteCommand(&self, index: i32, action: i32, direction: i32) -> i32 {
        let mut command: i32 = 0;
        let placement: i32 = (self.i32(data::mapData) + field::MapData_placements) + index * 432;
        if (self.i8(placement + field::Placement_routeLength) as i32) >= 100 {
            return 0;
        }
        if !(self.i8(placement + field::Placement_routeLength) != 0) {
            self.put_u8(
                placement + field::Placement_startDirection,
                self.i8(placement + field::Placement_direction) as u8,
            );
        }
        if !(self.canAppendRoute(
            index,
            (self.i8(placement + field::Placement_routeLength) as i32) - 1,
            action,
            direction,
        ) != 0)
        {
            return 0;
        }
        command = (placement + field::Placement_route)
            + (self.i8(placement + field::Placement_routeLength) as i32) * 4;
        self.put_i8(command + field::RouteCommand_action, action as i8);
        self.put_i8(command + field::RouteCommand_direction, direction as i8);
        self.put_i8(
            placement + field::Placement_routeLength,
            self.i8(placement + field::Placement_routeLength)
                .wrapping_add(1),
        );
        1
    }
    pub(crate) fn popRouteCommand(&self, index: i32) -> i32 {
        let placement: i32 = (self.i32(data::mapData) + field::MapData_placements) + index * 432;
        self.put_i8(
            placement + field::Placement_routeLength,
            self.i8(placement + field::Placement_routeLength)
                .wrapping_sub(1),
        );
        self.put_i8(
            ((placement + field::Placement_route)
                + (self.i8(placement + field::Placement_routeLength) as i32) * 4)
                + field::RouteCommand_action,
            0,
        );
        self.i8(placement + field::Placement_routeLength) as i32
    }
    pub(crate) fn getRouteCommand(&self, index: i32, step: i32) -> i32 {
        let placement: i32 = (self.i32(data::mapData) + field::MapData_placements) + index * 432;
        if !(self.i8(placement + field::Placement_routeLength) != 0) {
            return 0;
        }
        (placement + field::Placement_route) + step * 4
    }
    pub(crate) fn lastRouteCommand(&self, index: i32) -> i32 {
        let placement: i32 = (self.i32(data::mapData) + field::MapData_placements) + index * 432;
        if !(self.i8(placement + field::Placement_routeLength) != 0) {
            return 0;
        }
        (placement + field::Placement_route)
            + ((self.i8(placement + field::Placement_routeLength) as i32) - 1) * 4
    }
    pub(crate) fn lastRouteMove(&self, index: i32) -> i32 {
        let placement: i32 = (self.i32(data::mapData) + field::MapData_placements) + index * 432;
        let mut i: i32 = (self.i8(placement + field::Placement_routeLength) as i32) - 1;
        'cycle1: while i >= 0 {
            if (self.i8(((placement + field::Placement_route) + i * 4) + field::RouteCommand_action)
                as i32)
                == 1
            {
                return (placement + field::Placement_route) + i * 4;
            }
            i = i.wrapping_sub(1);
        }
        0
    }
    pub(crate) fn routeDirection(&self, index: i32) -> i32 {
        let mut direction: i32 = 0;
        let mut command: i32 = 0;
        let placement: i32 = (self.i32(data::mapData) + field::MapData_placements) + index * 432;
        let mut i: i32 = (self.i8(placement + field::Placement_routeLength) as i32) - 1;
        'cycle1: while i >= 0 {
            if (self.i8(((placement + field::Placement_route) + i * 4) + field::RouteCommand_action)
                as i32)
                == 1
            {
                break 'cycle1;
            }
            i = i.wrapping_sub(1);
        }
        if i < 0 {
            direction = self.u8(placement + field::Placement_startDirection) as i32;
            i = 0;
        } else {
            direction = self
                .i8(((placement + field::Placement_route) + i * 4) + field::RouteCommand_direction)
                as i32
        }
        'cycle2: while i < (self.i8(placement + field::Placement_routeLength) as i32) {
            command = (placement + field::Placement_route) + i * 4;
            if (self.i8(command + field::RouteCommand_action) as i32) == 2 {
                direction = if (direction + 2) < 0 {
                    (direction + 2) + 4
                } else if (direction + 2) > 3 {
                    (direction + 2) - 4
                } else {
                    direction + 2
                };
            } else if (self.i8(command + field::RouteCommand_action) as i32) == 7 {
                if (self.i8(command + field::RouteCommand_direction) as i32) == 1 {
                    direction = if (direction - 1) < 0 {
                        (direction - 1) + 4
                    } else if (direction - 1) > 3 {
                        (direction - 1) - 4
                    } else {
                        direction - 1
                    };
                } else {
                    direction = if (direction + 1) < 0 {
                        (direction + 1) + 4
                    } else if (direction + 1) > 3 {
                        (direction + 1) - 4
                    } else {
                        direction + 1
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        direction
    }
}
