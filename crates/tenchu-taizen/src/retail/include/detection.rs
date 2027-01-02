use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn finishEvent(&self, event: i32) {
        if (self.i32(event + field::DetectionEvent_source) != 0)
            && (self.f32(self.i32(event + field::DetectionEvent_source) + field::Actor_health)
                >= 1.0f32)
        {
            self.put_i8(
                self.i32(event + field::DetectionEvent_source) + field::Actor_eventStatus,
                2,
            );
            self.put_i8(
                self.i32(event + field::DetectionEvent_source) + field::Actor_eventListeners,
                self.i8(event + field::DetectionEvent_listeners),
            );
        }
        if self.i32(event + field::DetectionEvent_next) != 0 {
            self.put_i32(
                self.i32(event + field::DetectionEvent_next) + field::DetectionEvent_prev,
                self.i32(event + field::DetectionEvent_prev),
            );
        }
        if self.i32(event + field::DetectionEvent_prev) != 0 {
            self.put_i32(
                self.i32(event + field::DetectionEvent_prev) + field::DetectionEvent_next,
                self.i32(event + field::DetectionEvent_next),
            );
        }
        self.put_i32(event + field::DetectionEvent_next, 0);
        self.put_i32(event + field::DetectionEvent_prev, 0);
        self.put_i32(event + field::DetectionEvent_next, 0);
        self.put_i32(event + field::DetectionEvent_prev, 0);
    }
    pub(crate) fn resetDetectionPool(&self) {
        let mut event: i32 = 0;
        self.put_i32(
            (data::roster + field::ActorRoster_eventHead) + field::DetectionEvent_next,
            0,
        );
        event = 0;
        'cycle1: while event < 96 {
            self.put_i32(
                ((data::roster + field::ActorRoster_detectionEvents) + event * 64)
                    + field::DetectionEvent_prev,
                0,
            );
            self.put_i32(
                ((data::roster + field::ActorRoster_detectionEvents) + event * 64)
                    + field::DetectionEvent_next,
                0,
            );
            self.put_i16(
                ((data::roster + field::ActorRoster_detectionEvents) + event * 64)
                    + field::DetectionEvent_type,
                0,
            );
            self.put_i32(
                ((data::roster + field::ActorRoster_detectionEvents) + event * 64)
                    + field::DetectionEvent_timer,
                0,
            );
            self.put_i32(
                ((data::roster + field::ActorRoster_detectionEvents) + event * 64)
                    + field::DetectionEvent_source,
                0,
            );
            self.put_i32(
                ((data::roster + field::ActorRoster_detectionEvents) + event * 64)
                    + field::DetectionEvent_target,
                0,
            );
            self.put_f32(
                ((data::roster + field::ActorRoster_detectionEvents) + event * 64)
                    + field::DetectionEvent_rangeSquared,
                0.0f32,
            );
            event = event.wrapping_add(1);
        }
    }
}
