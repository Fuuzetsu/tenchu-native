use super::Objects;
use std::mem::swap;

impl Objects {
    pub(crate) fn compatible(&self, old: &Self) -> bool {
        self.spy.is_some() == old.spy.is_some()
            && self.torches.is_some() == old.torches.is_some()
            && self.doors.len() == old.doors.len()
            && self.walls.len() == old.walls.len()
            && self.traps.len() == old.traps.len()
            && self.props.len() == old.props.len()
            && self.markers.len() == old.markers.len()
            && self.breakables.len() == old.breakables.len()
            && self
                .doors
                .iter()
                .zip(&old.doors)
                .all(|(a, b)| a.group == b.group)
            && self
                .traps
                .iter()
                .zip(&old.traps)
                .all(|(a, b)| a.group == b.group)
            && self
                .props
                .iter()
                .zip(&old.props)
                .all(|(a, b)| a.group == b.group)
            && self
                .breakables
                .iter()
                .zip(&old.breakables)
                .all(|(a, b)| a.compatible(b))
    }

    /// A stage's task list keeps its original placement order. Carry
    /// immutable placement tables and the spy's two motions across loads.
    pub(crate) fn reuse(&mut self, old: &mut Self) {
        if let (Some(spy), Some(current)) = (&mut self.spy, &mut old.spy) {
            spy.placements = current.placements;
            swap(&mut spy.idle, &mut current.idle);
            swap(&mut spy.reaction, &mut current.reaction);
        }
        if let (Some(lights), Some(current)) = (&mut self.torches, &mut old.torches) {
            swap(&mut lights.extra, &mut current.extra);
        }
        for (door, current) in self.doors.iter_mut().zip(&old.doors) {
            door.data = current.data;
        }
        for (wall, current) in self.walls.iter_mut().zip(&old.walls) {
            wall.data = current.data;
        }
        for (trap, current) in self.traps.iter_mut().zip(&old.traps) {
            trap.data = current.data;
        }
        for (prop, current) in self.props.iter_mut().zip(&old.props) {
            prop.data = current.data;
        }
        for (marker, current) in self.markers.iter_mut().zip(&old.markers) {
            marker.row = current.row;
        }
        for (object, current) in self.breakables.iter_mut().zip(&mut old.breakables) {
            swap(&mut object.data, &mut current.data);
        }
    }
}
