use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn insertRouteCommand(
        &self,
        index: i32,
        after: i32,
        action: i32,
        direction: i32,
    ) -> i32 {
        let locals = self.locals(32);
        let mut placement: i32 = 0;
        let mut command: i32 = 0;
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let move_ = locals.at(0);
        let saved = locals.at(16);
        let mut remaining: i32 = 0;
        placement = (self.i32(data::mapData) + field::MapData_placements) + index * 432;
        if (self.i8(placement + field::Placement_routeLength) as i32) >= 100 {
            return 0;
        }
        i = if after < 0 { 0 } else { after };
        if (action >= 3) && (action <= 6) {
            remaining = ((self.i8(placement + field::Placement_routeLength) as i32) - after) - 1;
            i = 0;
            'cycle1: while i < remaining {
                self.memcpy(
                    (placement + field::Placement_route)
                        + ((self.i8(placement + field::Placement_routeLength) as i32) - i) * 4,
                    (placement + field::Placement_route)
                        + (((self.i8(placement + field::Placement_routeLength) as i32) - i) - 1)
                            * 4,
                    4,
                );
                i = i.wrapping_add(1);
            }
            command = (placement + field::Placement_route) + (after + 1) * 4;
            self.put_i8(command + field::RouteCommand_action, action as i8);
            self.put_i8(command + field::RouteCommand_direction, direction as i8);
            self.put_i8(
                placement + field::Placement_routeLength,
                self.i8(placement + field::Placement_routeLength)
                    .wrapping_add(1),
            );
            return 1;
        } else {
            command = self.lastRouteMove(index);
            if !(command != 0) {
                return 0;
            }
            self.memcpy(move_, command, 4);
            if !(self.canAppendRoute(
                index,
                (self.i8(placement + field::Placement_routeLength) as i32) - 1,
                self.i8(command + field::RouteCommand_action) as i32,
                self.i8(command + field::RouteCommand_direction) as i32,
            ) != 0)
            {
                return 0;
            }
            i = self.i8(placement + field::Placement_routeLength) as i32;
            'cycle2: while i >= (if after < 0 { 0 } else { after }) {
                command = (placement + field::Placement_route) + i * 4;
                if ((self.i8(command + field::RouteCommand_action) as i32) >= 3)
                    && ((self.i8(command + field::RouteCommand_action) as i32) <= 6)
                {
                    self.memcpy(saved, command, 4);
                    j = i + 1;
                    'cycle3: while j < (self.i8(placement + field::Placement_routeLength) as i32) {
                        command = (placement + field::Placement_route) + j * 4;
                        self.memcpy((placement + field::Placement_route) + i * 4, command, 4);
                        if !(((self.i8(command + field::RouteCommand_action) as i32) >= 3)
                            && ((self.i8(command + field::RouteCommand_action) as i32) <= 6))
                        {
                            break 'cycle3;
                        }
                        j = j.wrapping_add(1);
                    }
                    self.memcpy(command, saved, 4);
                }
                i = i.wrapping_sub(1);
            }
            command = (placement + field::Placement_route)
                + (self.i8(placement + field::Placement_routeLength) as i32) * 4;
            self.put_i8(
                command + field::RouteCommand_action,
                self.i8(move_ + field::RouteCommand_action),
            );
            self.put_i8(
                command + field::RouteCommand_direction,
                self.i8(move_ + field::RouteCommand_direction),
            );
        }
        self.put_i8(
            placement + field::Placement_routeLength,
            self.i8(placement + field::Placement_routeLength)
                .wrapping_add(1),
        );
        1
    }
    pub(crate) fn deleteRouteCommand(&self, index: i32, mut step: i32) -> i32 {
        let locals = self.locals(16);
        let mut placement: i32 = 0;
        let mut command: i32 = 0;
        let mut i: i32 = 0;
        let mut j: i32 = 0;
        let saved = locals.at(0);
        if step < 0 {
            step = 0;
        }
        placement = (self.i32(data::mapData) + field::MapData_placements) + index * 432;
        command = (placement + field::Placement_route) + step * 4;
        if ((self.i8(command + field::RouteCommand_action) as i32) >= 3)
            && ((self.i8(command + field::RouteCommand_action) as i32) <= 6)
        {
            self.memcpy(
                (placement + field::Placement_route) + step * 4,
                (placement + field::Placement_route) + (step + 1) * 4,
                ((((self.i8(placement + field::Placement_routeLength) as i32) - step) - 1) as u32)
                    .wrapping_mul(4),
            );
        } else {
            i = step;
            'cycle1: while i < (self.i8(placement + field::Placement_routeLength) as i32) {
                command = (placement + field::Placement_route) + i * 4;
                if ((self.i8(command + field::RouteCommand_action) as i32) >= 3)
                    && ((self.i8(command + field::RouteCommand_action) as i32) <= 6)
                {
                    self.memcpy(saved, command, 4);
                    j = i - 1;
                    'cycle2: while j >= 0 {
                        command = (placement + field::Placement_route) + j * 4;
                        self.memcpy((placement + field::Placement_route) + i * 4, command, 4);
                        if !(((self.i8(command + field::RouteCommand_action) as i32) >= 3)
                            && ((self.i8(command + field::RouteCommand_action) as i32) <= 6))
                        {
                            break 'cycle2;
                        }
                        j = j.wrapping_sub(1);
                    }
                    self.memcpy(command, saved, 4);
                }
                i = i.wrapping_add(1);
            }
        }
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
}
