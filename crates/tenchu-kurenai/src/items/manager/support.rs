use super::{GROUND, Item, State, Update, Vec3};

impl Item {
    /// The first eligible item to probe a support blocks even the other
    /// items' counters for the remainder of the current manager pass.
    pub(super) fn support_broke(&mut self, ctx: &mut Update, next: State) -> bool {
        if self.body.flags & 0x20000 == 0 || *ctx.break_probe_used {
            return false;
        }
        self.break_frames += 1;
        if self.break_frames <= 20 {
            return false;
        }
        *ctx.break_probe_used = true;
        self.break_frames = 0;
        let velocity = self.body.velocity;
        self.body.velocity = Vec3::Y * 40.;
        let hit = self.body.sweep(ctx.stage);
        self.body.velocity = velocity;
        if hit & GROUND != 0 {
            return false;
        }
        self.state = next;
        self.step = 0;
        self.mode = 10;
        self.body.flags &= !4;
        self.aim_point = None;
        true
    }
}
