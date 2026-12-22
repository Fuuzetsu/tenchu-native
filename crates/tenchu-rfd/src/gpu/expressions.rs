use crate::Draw;

impl Draw {
    pub(super) fn resting_eyes(&self, enabled: bool) -> Option<Self> {
        if !enabled || self.resting_eyes.is_empty() {
            return None;
        }
        let mut draw = self.clone();
        draw.streams[0].clone_from(&self.resting_eyes);
        draw.streams[2].clone_from(&self.resting_eyes);
        draw.device.constants[17] = [1., 0., 0., 0.];
        Some(draw)
    }
}
