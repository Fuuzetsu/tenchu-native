use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn recordRouteMarker(
        &self,
        editor: i32,
        layer: i32,
        z: i32,
        x: i32,
        mut direction: i32,
        next: i32,
        flags: i32,
    ) {
        let mut marker: i32 = 0;
        let slot: i16 = (x as u32).wrapping_add(
            (self
                .u32(self.i32(data::mapData) + field::MapData_layerSize)
                .wrapping_mul(layer as u32) as u32)
                .wrapping_add(
                    ((self.u8(self.i32(data::mapData) + field::MapData_width) as i32) * z) as u32,
                ),
        ) as i16;
        let mut found: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: while i < self.i32(editor + field::MapEditor_markerCount) {
            if (slot as i32)
                == (self
                    .i16(((editor + field::MapEditor_markers) + i * 18) + field::RouteMarker_slot)
                    as i32)
            {
                found = 1;
                break 'cycle1;
            }
            i = i.wrapping_add(1);
        }
        marker = (editor + field::MapEditor_markers) + i * 18;
        self.put_i16(marker + field::RouteMarker_slot, slot);
        self.put_i8(marker + field::RouteMarker_layer, layer as i8);
        self.put_i8(marker + field::RouteMarker_z, z as i8);
        self.put_i8(marker + field::RouteMarker_x, x as i8);
        if (flags & 8) != 0 {
            if direction >= 0 {
                {
                    let place = marker + field::RouteMarker_connections;
                    self.put_i8(
                        place,
                        ((self.i8(place) as i32)
                            | ((self.i32(data::routeOutgoing + direction * 4) as i8) as i32))
                            as i8,
                    );
                };
                self.put_i8(marker + field::RouteMarker_direction, direction as i8);
            } else {
                direction = next
            }
            if (flags & 16) != 0 {
                self.put_i8(
                    (marker + field::RouteMarker_actions)
                        + (if (direction + 2) < 0 {
                            (direction + 2) + 4
                        } else if (direction + 2) > 3 {
                            (direction + 2) - 4
                        } else {
                            direction + 2
                        }) * 1,
                    1,
                );
            } else if (flags & 32) != 0 {
                self.put_i8(
                    (marker + field::RouteMarker_actions)
                        + (if (direction + 2) < 0 {
                            (direction + 2) + 4
                        } else if (direction + 2) > 3 {
                            (direction + 2) - 4
                        } else {
                            direction + 2
                        }) * 1,
                    2,
                );
            } else if (flags & 64) != 0 {
                self.put_i8(
                    (marker + field::RouteMarker_actions)
                        + (if (direction + 2) < 0 {
                            (direction + 2) + 4
                        } else if (direction + 2) > 3 {
                            (direction + 2) - 4
                        } else {
                            direction + 2
                        }) * 1,
                    3,
                );
            }
            if (self.i8(marker + field::RouteMarker_kind) as i32) != 1 {
                if found != 0 {
                    self.put_i8(marker + field::RouteMarker_kind, 4);
                } else {
                    self.put_i8(marker + field::RouteMarker_kind, 3);
                }
            }
        } else if (flags & 4) != 0 {
            if ((self.i8(marker + field::RouteMarker_kind) as i32) == 5)
                || ((self.i8(marker + field::RouteMarker_kind) as i32) == 1)
            {
                self.put_i8(marker + field::RouteMarker_kind, 5);
            } else {
                self.put_i8(marker + field::RouteMarker_kind, 2);
            }
        } else if (flags & 2) != 0 {
            self.put_i8(marker + field::RouteMarker_cursorDirection, direction as i8);
            if ((self.i8(marker + field::RouteMarker_kind) as i32) == 5)
                || ((self.i8(marker + field::RouteMarker_kind) as i32) == 2)
            {
                self.put_i8(marker + field::RouteMarker_kind, 5);
            } else {
                self.put_i8(marker + field::RouteMarker_kind, 1);
            }
        } else {
            if direction >= 0 {
                {
                    let place = marker + field::RouteMarker_connections;
                    self.put_i8(
                        place,
                        ((self.i8(place) as i32)
                            | ((self.i32(data::routeOutgoing + direction * 4) as i8) as i32))
                            as i8,
                    );
                };
                self.put_i8(marker + field::RouteMarker_direction, direction as i8);
            }
            if next >= 0 {
                {
                    let place = marker + field::RouteMarker_connections;
                    self.put_i8(
                        place,
                        ((self.i8(place) as i32)
                            | ((self.i32(data::routeIncoming + next * 4) as i8) as i32))
                            as i8,
                    );
                };
            }
            if (self.i8(marker + field::RouteMarker_kind) as i32) != 1 {
                if found != 0 {
                    self.put_i8(marker + field::RouteMarker_kind, 4);
                } else {
                    self.put_i8(marker + field::RouteMarker_kind, 3);
                }
            }
        }
        if (flags & 1) != 0 {
            self.put_i8(marker + field::RouteMarker_kind, 0);
        }
        if (flags & 2) != 0 {
            if ((self.i8(marker + field::RouteMarker_kind) as i32) == 5)
                || ((self.i8(marker + field::RouteMarker_kind) as i32) == 2)
            {
                self.put_i8(marker + field::RouteMarker_kind, 5);
            } else {
                self.put_i8(marker + field::RouteMarker_kind, 1);
            }
        }
        if !(found != 0) {
            self.put_i32(
                editor + field::MapEditor_markerCount,
                self.i32(editor + field::MapEditor_markerCount)
                    .wrapping_add(1),
            );
        }
    }
    pub(crate) fn resolveRouteMarkers(&self, editor: i32) {
        let mut marker: i32 = 0;
        let mut i: i32 = 0;
        'cycle1: loop {
            if i >= self.i32(editor + field::MapEditor_markerCount) {
                break 'cycle1;
            }
            marker = (editor + field::MapEditor_markers) + i * 18;
            self.put_i8(
                marker + field::RouteMarker_sprite,
                self.i8((data::routeSprites
                    + (self.i8(marker + field::RouteMarker_direction) as i32) * 16)
                    + (self.i8(marker + field::RouteMarker_connections) as i32) * 1),
            );
            self.put_i8(
                marker + field::RouteMarker_rotation,
                (if ((self.i8(marker + field::RouteMarker_direction) as i32) + 2) < 0 {
                    ((self.i8(marker + field::RouteMarker_direction) as i32) + 2) + 4
                } else if ((self.i8(marker + field::RouteMarker_direction) as i32) + 2) > 3 {
                    ((self.i8(marker + field::RouteMarker_direction) as i32) + 2) - 4
                } else {
                    (self.i8(marker + field::RouteMarker_direction) as i32) + 2
                }) as i8,
            );
            if (self.i8(marker + field::RouteMarker_kind) as i32) == 5 {
                {
                    let place = marker + field::RouteMarker_sprite;
                    self.put_i8(place, ((self.i8(place) as i32) + 8) as i8);
                };
                if !(self.i8(marker + field::RouteMarker_connections) != 0) {
                    self.put_i8(marker + field::RouteMarker_sprite, 22);
                }
                self.put_i8(marker + field::RouteMarker_overlay, 20);
                self.put_i8(
                    marker + field::RouteMarker_overlayRotation,
                    (if ((self.i8(marker + field::RouteMarker_cursorDirection) as i32) + 2) < 0 {
                        ((self.i8(marker + field::RouteMarker_cursorDirection) as i32) + 2) + 4
                    } else if ((self.i8(marker + field::RouteMarker_cursorDirection) as i32) + 2)
                        > 3
                    {
                        ((self.i8(marker + field::RouteMarker_cursorDirection) as i32) + 2) - 4
                    } else {
                        (self.i8(marker + field::RouteMarker_cursorDirection) as i32) + 2
                    }) as i8,
                );
            } else if (self.i8(marker + field::RouteMarker_kind) as i32) == 2 {
                {
                    let place = marker + field::RouteMarker_sprite;
                    self.put_i8(place, ((self.i8(place) as i32) + 8) as i8);
                };
                if !(self.i8(marker + field::RouteMarker_connections) != 0) {
                    self.put_i8(marker + field::RouteMarker_sprite, 22);
                }
            } else if (self.i8(marker + field::RouteMarker_kind) as i32) == 1 {
                if !(self.i8(marker + field::RouteMarker_connections) != 0) {
                    self.put_i8(marker + field::RouteMarker_sprite, -1);
                }
                self.put_i8(marker + field::RouteMarker_overlay, 20);
                self.put_i8(
                    marker + field::RouteMarker_overlayRotation,
                    (if ((self.i8(marker + field::RouteMarker_cursorDirection) as i32) + 2) < 0 {
                        ((self.i8(marker + field::RouteMarker_cursorDirection) as i32) + 2) + 4
                    } else if ((self.i8(marker + field::RouteMarker_cursorDirection) as i32) + 2)
                        > 3
                    {
                        ((self.i8(marker + field::RouteMarker_cursorDirection) as i32) + 2) - 4
                    } else {
                        (self.i8(marker + field::RouteMarker_cursorDirection) as i32) + 2
                    }) as i8,
                );
            } else if (self.i8(marker + field::RouteMarker_kind) as i32) == 4 {
                self.put_i8(marker + field::RouteMarker_overlay, 21);
                self.put_i8(
                    marker + field::RouteMarker_overlayRotation,
                    (if ((self.i8(marker + field::RouteMarker_direction) as i32) + 2) < 0 {
                        ((self.i8(marker + field::RouteMarker_direction) as i32) + 2) + 4
                    } else if ((self.i8(marker + field::RouteMarker_direction) as i32) + 2) > 3 {
                        ((self.i8(marker + field::RouteMarker_direction) as i32) + 2) - 4
                    } else {
                        (self.i8(marker + field::RouteMarker_direction) as i32) + 2
                    }) as i8,
                );
            } else if (self.i8(marker + field::RouteMarker_kind) as i32) == 0 {
                self.put_i8(marker + field::RouteMarker_sprite, 16);
                self.put_i8(marker + field::RouteMarker_overlay, -1);
            }
            if ((self.i8(marker + field::RouteMarker_overlay) as i32) == 6)
                && ((self.i8(marker + field::RouteMarker_kind) as i32) != 1)
            {
                self.put_i8(marker + field::RouteMarker_overlay, 20);
                self.put_i8(
                    marker + field::RouteMarker_overlayRotation,
                    (if ((self.i8(marker + field::RouteMarker_direction) as i32) + 2) < 0 {
                        ((self.i8(marker + field::RouteMarker_direction) as i32) + 2) + 4
                    } else if ((self.i8(marker + field::RouteMarker_direction) as i32) + 2) > 3 {
                        ((self.i8(marker + field::RouteMarker_direction) as i32) + 2) - 4
                    } else {
                        (self.i8(marker + field::RouteMarker_direction) as i32) + 2
                    }) as i8,
                );
            }
            i = i.wrapping_add(1);
        }
    }
}
