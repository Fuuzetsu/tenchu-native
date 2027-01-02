use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn actor00KillFront(&self, actor: i32) {
        self.updateAlignedKill(actor, 156, 0, 0, 1);
    }
    pub(crate) fn actor00KillBack(&self, actor: i32) {
        self.updateAlignedKill(actor, 154, 0, 1, 0);
    }
    pub(crate) fn actor00KillSideA(&self, actor: i32) {
        self.updateAlignedKill(actor, 158, 0, 2, 0);
    }
    pub(crate) fn actor00KillSideB(&self, actor: i32) {
        self.updateAlignedKill(actor, 160, 0, 3, 0);
    }
    pub(crate) fn actor00KillSlope(&self, actor: i32) {
        self.updateAlignedKill(actor, 164, 0, 4, 1);
    }
    pub(crate) fn actor00KillDrop(&self, actor: i32) {
        self.updateAlignedKill(actor, 162, 0, 5, 1);
    }
    pub(crate) fn actor00DieFront(&self, actor: i32) {
        self.reactTurnPair(actor, 0.0f32, 157, 244, 182);
    }
    pub(crate) fn actor00DieBack(&self, actor: i32) {
        self.reactTurn(actor, 0.0f32, 155, 183);
    }
    pub(crate) fn actor00DieSideA(&self, actor: i32) {
        self.reactTurn(actor, 1.5707963705062866f32, 159, 182);
    }
    pub(crate) fn actor00DieSideB(&self, actor: i32) {
        self.reactTurn(actor, -1.5707963705062866f32, 161, 183);
    }
    pub(crate) fn actor00DieSlope(&self, actor: i32) {
        self.reactSlope(actor, 165);
    }
    pub(crate) fn actor00DieDrop(&self, actor: i32) {
        self.reactDrop(actor, 163, 183);
    }
    pub(crate) fn actor01KillFront(&self, actor: i32) {
        self.updateAlignedKill(actor, 156, 0, 14, 1);
    }
    pub(crate) fn actor01KillBack(&self, actor: i32) {
        self.updateAlignedKill(actor, 154, 0, 15, 0);
    }
    pub(crate) fn actor01KillSideA(&self, actor: i32) {
        self.updateAlignedKill(actor, 158, 0, 16, 0);
    }
    pub(crate) fn actor01KillSideB(&self, actor: i32) {
        if (self.i16(actor + field::Actor_actionStep) as i32) == 0 {
            {
                let place = (actor + field::Actor_weapon) + field::WeaponState_flags;
                self.put_i16(place, ((self.i16(place) as i32) | 16) as i16);
            };
        }
        self.updateAlignedKill(actor, 160, 0, 17, 0);
    }
    pub(crate) fn actor01KillSlope(&self, actor: i32) {
        self.updateAlignedKill(actor, 164, 0, 18, 1);
    }
    pub(crate) fn actor01KillDrop(&self, actor: i32) {
        self.updateAlignedKill(actor, 162, 0, 19, 1);
    }
    pub(crate) fn actor01DieFront(&self, actor: i32) {
        self.reactTurnPair(actor, 0.0f32, 157, 244, -1);
    }
    pub(crate) fn actor01DieBack(&self, actor: i32) {
        self.reactTurnPair(actor, 3.1415927410125732f32, 155, 243, 182);
    }
    pub(crate) fn actor01DieSideA(&self, actor: i32) {
        self.reactTurnPair(actor, 1.5707963705062866f32, 159, 245, -1);
    }
    pub(crate) fn actor01DieSideB(&self, actor: i32) {
        self.reactTurn(actor, -1.5707963705062866f32, 161, 182);
    }
    pub(crate) fn actor01DieSlope(&self, actor: i32) {
        self.reactSlope(actor, 165);
    }
    pub(crate) fn actor01DieDrop(&self, actor: i32) {
        self.reactDropPair(actor, 163, 247, -1);
    }
    pub(crate) fn actor02KillBack(&self, actor: i32) {
        self.updateAlignedKill(actor, 154, 0, -1, 0);
    }
    pub(crate) fn actor02KillDrop(&self, actor: i32) {
        self.updateAlignedKill(actor, 162, 0, -1, 1);
    }
    pub(crate) fn actor02KillFront(&self, actor: i32) {
        self.updateAlignedKill(actor, 156, 0, -1, 0);
    }
    pub(crate) fn actor02KillSideA(&self, actor: i32) {
        self.updateAlignedKill(actor, 158, 0, -1, 0);
    }
    pub(crate) fn actor02KillSideB(&self, actor: i32) {
        self.updateAlignedKill(actor, 160, 0, -1, 0);
    }
    pub(crate) fn actor02KillSlope(&self, actor: i32) {
        self.updateAlignedKill(actor, 164, 0, -1, 1);
    }
    pub(crate) fn actor02DieFront(&self, actor: i32) {
        self.reactTurnPair(actor, 0.0f32, 157, 244, -1);
    }
    pub(crate) fn actor02DieBack(&self, actor: i32) {
        self.reactTurnPair(actor, 3.1415927410125732f32, 155, 243, 182);
    }
    pub(crate) fn actor02DieSideA(&self, actor: i32) {
        self.reactTurnPair(actor, 1.5707963705062866f32, 159, 245, -1);
    }
    pub(crate) fn actor02DieSideB(&self, actor: i32) {
        self.reactTurnPair(actor, -1.5707963705062866f32, 161, 246, -1);
    }
    pub(crate) fn actor02DieSlope(&self, actor: i32) {
        self.reactSlope(actor, 165);
    }
    pub(crate) fn actor02DieDrop(&self, actor: i32) {
        self.reactDropPair(actor, 163, 247, -1);
    }
    pub(crate) fn actor03KillBack(&self, actor: i32) {
        self.updateAlignedKill(actor, 154, 0, -1, 0);
    }
    pub(crate) fn actor03KillDrop(&self, actor: i32) {
        self.updateAlignedKill(actor, 162, 0, -1, 1);
    }
    pub(crate) fn actor03KillFront(&self, actor: i32) {
        self.updateAlignedKill(actor, 156, 0, -1, 0);
    }
    pub(crate) fn actor03KillSideA(&self, actor: i32) {
        self.updateAlignedKill(actor, 158, 0, -1, 0);
    }
    pub(crate) fn actor03KillSideB(&self, actor: i32) {
        self.updateAlignedKill(actor, 160, 0, -1, 0);
    }
    pub(crate) fn actor03KillSlope(&self, actor: i32) {
        self.updateAlignedKill(actor, 164, 0, -1, 1);
    }
    pub(crate) fn actor03DieFront(&self, actor: i32) {
        self.reactTurnPair(actor, 0.0f32, 157, 244, -1);
    }
    pub(crate) fn actor03DieBack(&self, actor: i32) {
        self.reactTurnPair(actor, 3.1415927410125732f32, 155, 243, 182);
    }
    pub(crate) fn actor03DieSideA(&self, actor: i32) {
        self.reactTurnPair(actor, 1.5707963705062866f32, 159, 245, -1);
    }
    pub(crate) fn actor03DieSideB(&self, actor: i32) {
        self.reactTurnPair(actor, 1.5707963705062866f32, 161, 246, -1);
    }
    pub(crate) fn actor03DieSlope(&self, actor: i32) {
        self.reactSlope(actor, 165);
    }
    pub(crate) fn actor03DieDrop(&self, actor: i32) {
        self.reactDrop(actor, 163, -1);
    }
    pub(crate) fn actor04KillBack(&self, actor: i32) {
        self.updateAlignedKill(actor, 154, 0, -1, 0);
    }
    pub(crate) fn actor04KillDrop(&self, actor: i32) {
        self.updateAlignedKill(actor, 162, 0, -1, 1);
    }
    pub(crate) fn actor04KillFront(&self, actor: i32) {
        self.updateAlignedKill(actor, 156, 0, -1, 0);
    }
    pub(crate) fn actor04KillSideA(&self, actor: i32) {
        self.updateAlignedKill(actor, 158, 0, -1, 0);
    }
    pub(crate) fn actor04KillSideB(&self, actor: i32) {
        self.updateAlignedKill(actor, 160, 0, -1, 0);
    }
    pub(crate) fn actor04KillSlope(&self, actor: i32) {
        self.updateAlignedKill(actor, 164, 0, -1, 1);
    }
    pub(crate) fn actor04DieFront(&self, actor: i32) {
        self.reactTurn(actor, 0.0f32, 157, 63);
    }
    pub(crate) fn actor04DieBack(&self, actor: i32) {
        self.reactTurn(actor, 3.1415927410125732f32, 155, 61);
    }
    pub(crate) fn actor04DieSideA(&self, actor: i32) {
        self.reactTurn(actor, 1.5707963705062866f32, 159, 61);
    }
    pub(crate) fn actor04DieSideB(&self, actor: i32) {
        self.reactTurnDirect(actor, -1.5707963705062866f32, 161, 61);
    }
    pub(crate) fn actor04DieSlope(&self, actor: i32) {
        self.reactSlope(actor, 165);
    }
    pub(crate) fn actor04DieDrop(&self, actor: i32) {
        self.reactDropDirect(actor, 163, -1);
    }
    pub(crate) fn actor05KillBack(&self, actor: i32) {
        self.updateAlignedKill(actor, 154, 0, -1, 0);
    }
    pub(crate) fn actor05KillDrop(&self, actor: i32) {
        self.updateAlignedKill(actor, 162, 0, -1, 1);
    }
    pub(crate) fn actor05KillFront(&self, actor: i32) {
        self.updateAlignedKill(actor, 156, 0, -1, 0);
    }
    pub(crate) fn actor05KillSideA(&self, actor: i32) {
        self.updateAlignedKill(actor, 158, 0, -1, 0);
    }
    pub(crate) fn actor05KillSideB(&self, actor: i32) {
        self.updateAlignedKill(actor, 160, 0, -1, 0);
    }
    pub(crate) fn actor05KillSlope(&self, actor: i32) {
        self.updateAlignedKill(actor, 164, 0, -1, 1);
    }
    pub(crate) fn actor05DieFront(&self, actor: i32) {
        self.reactTurnPair(actor, 0.0f32, 157, 244, -1);
    }
    pub(crate) fn actor05DieBack(&self, actor: i32) {
        self.reactTurn(actor, 3.1415927410125732f32, 155, -1);
    }
    pub(crate) fn actor05DieSideA(&self, actor: i32) {
        self.reactTurnDirect(actor, 1.5707963705062866f32, 159, -1);
    }
    pub(crate) fn actor05DieSideB(&self, actor: i32) {
        self.reactTurn(actor, -1.5707963705062866f32, 161, -1);
    }
    pub(crate) fn actor05DieSlope(&self, actor: i32) {
        self.reactSlope(actor, 165);
    }
    pub(crate) fn actor05DieDrop(&self, actor: i32) {
        self.reactDrop(actor, 163, -1);
    }
    pub(crate) fn actor29KillFront(&self, actor: i32) {
        self.updateAlignedKill(actor, 156, 0, -1, 0);
    }
    pub(crate) fn actor29KillBack(&self, actor: i32) {
        self.updateAlignedKill(actor, 154, 0, -1, 1);
    }
    pub(crate) fn actor29KillSideA(&self, actor: i32) {
        self.updateAlignedKill(actor, 158, 0, -1, 0);
    }
    pub(crate) fn actor29KillSideB(&self, actor: i32) {
        self.updateAlignedKill(actor, 160, 0, -1, 1);
    }
    pub(crate) fn actor29KillSlope(&self, actor: i32) {
        self.updateAlignedKill(actor, 164, 0, -1, 1);
    }
    pub(crate) fn actor29KillDrop(&self, actor: i32) {
        self.updateAlignedKill(actor, 162, 0, -1, 1);
    }
    pub(crate) fn actor29DieFront(&self, actor: i32) {
        self.reactTurnPair(actor, 0.0f32, 157, 244, -1);
    }
    pub(crate) fn actor29DieBack(&self, actor: i32) {
        self.reactTurnDirect(actor, 3.1415927410125732f32, 155, -1);
    }
    pub(crate) fn actor29DieSideA(&self, actor: i32) {
        self.reactTurnDirect(actor, 0.0f32, 159, -1);
    }
    pub(crate) fn actor29DieSideB(&self, actor: i32) {
        self.reactTurn(actor, -1.5707963705062866f32, 161, -1);
    }
    pub(crate) fn actor29DieSlope(&self, actor: i32) {
        self.reactDropPair(actor, 165, 248, -1);
    }
    pub(crate) fn actor29DieDrop(&self, actor: i32) {
        self.reactDropPair(actor, 163, 247, -1);
    }
    pub(crate) fn actor06DieBack(&self, actor: i32) {
        self.reactTurn(actor, 3.1415927410125732f32, 155, 182);
    }
    pub(crate) fn actor06DieDrop(&self, actor: i32) {
        self.reactDropPair(actor, 163, 182, -1);
    }
    pub(crate) fn actor06DieFront(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor06DieSideA(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor06DieSideB(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor06DieSlope(&self, actor: i32) {
        self.reactSlope(actor, 165);
    }
    pub(crate) fn actor06KillBack(&self, actor: i32) {
        self.updateAlignedKill(actor, 154, 0, -1, 0);
    }
    pub(crate) fn actor06KillDrop(&self, actor: i32) {
        self.updateAlignedKill(actor, 162, 0, -1, 1);
    }
    pub(crate) fn actor06KillFront(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor06KillSideA(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor06KillSideB(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor06KillSlope(&self, actor: i32) {
        self.updateAlignedKill(actor, 164, 0, -1, 1);
    }
    pub(crate) fn actor07DieBack(&self, actor: i32) {
        self.reactTurnPair(actor, 3.1415927410125732f32, 155, 243, -1);
    }
    pub(crate) fn actor07DieDrop(&self, actor: i32) {
        self.reactDropPair(actor, 163, 182, -1);
    }
    pub(crate) fn actor07DieFront(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor07DieSideA(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor07DieSideB(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor07DieSlope(&self, actor: i32) {
        self.reactSlope(actor, 165);
    }
    pub(crate) fn actor07KillBack(&self, actor: i32) {
        self.updateAlignedKill(actor, 154, 0, -1, 0);
    }
    pub(crate) fn actor07KillDrop(&self, actor: i32) {
        self.updateAlignedKill(actor, 162, 0, -1, 1);
    }
    pub(crate) fn actor07KillFront(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor07KillSideA(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor07KillSideB(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor07KillSlope(&self, actor: i32) {
        self.updateAlignedKill(actor, 164, 0, -1, 1);
    }
    pub(crate) fn actor08DieBack(&self, actor: i32) {
        self.reactTurnPair(actor, 3.1415927410125732f32, 155, 243, 61);
    }
    pub(crate) fn actor08DieDrop(&self, actor: i32) {
        self.reactDropPair(actor, 163, 182, -1);
    }
    pub(crate) fn actor08DieFront(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor08DieSideA(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor08DieSideB(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor08DieSlope(&self, actor: i32) {
        self.reactSlope(actor, 165);
    }
    pub(crate) fn actor08KillBack(&self, actor: i32) {
        self.updateAlignedKill(actor, 154, 0, -1, 0);
    }
    pub(crate) fn actor08KillDrop(&self, actor: i32) {
        self.updateAlignedKill(actor, 162, 0, -1, 1);
    }
    pub(crate) fn actor08KillFront(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor08KillSideA(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor08KillSideB(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor08KillSlope(&self, actor: i32) {
        self.updateAlignedKill(actor, 164, 0, -1, 1);
    }
    pub(crate) fn actor09DieBack(&self, actor: i32) {
        self.reactTurnPair(actor, 3.1415927410125732f32, 155, 243, -1);
    }
    pub(crate) fn actor09DieDrop(&self, actor: i32) {
        self.reactDrop(actor, 163, -1);
    }
    pub(crate) fn actor09DieFront(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor09DieSideA(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor09DieSideB(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor09DieSlope(&self, actor: i32) {
        self.reactSlope(actor, 165);
    }
    pub(crate) fn actor09KillBack(&self, actor: i32) {
        self.updateAlignedKill(actor, 154, 0, -1, 0);
    }
    pub(crate) fn actor09KillDrop(&self, actor: i32) {
        self.updateAlignedKill(actor, 162, 0, -1, 1);
    }
    pub(crate) fn actor09KillFront(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor09KillSideA(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor09KillSideB(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor09KillSlope(&self, actor: i32) {
        self.updateAlignedKill(actor, 164, 0, -1, 1);
    }
    pub(crate) fn actor10DieBack(&self, actor: i32) {
        self.reactTurnPair(actor, 3.1415927410125732f32, 155, 243, -1);
    }
    pub(crate) fn actor10DieDrop(&self, actor: i32) {
        self.reactDropPair(actor, 163, 182, -1);
    }
    pub(crate) fn actor10DieFront(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor10DieSideA(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor10DieSideB(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor10DieSlope(&self, actor: i32) {
        self.reactSlope(actor, 165);
    }
    pub(crate) fn actor10KillBack(&self, actor: i32) {
        self.updateAlignedKill(actor, 154, 0, -1, 0);
    }
    pub(crate) fn actor10KillDrop(&self, actor: i32) {
        self.updateAlignedKill(actor, 162, 0, -1, 1);
    }
    pub(crate) fn actor10KillFront(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor10KillSideA(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor10KillSideB(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor10KillSlope(&self, actor: i32) {
        self.updateAlignedKill(actor, 164, 0, -1, 1);
    }
    pub(crate) fn actor11DieBack(&self, actor: i32) {
        self.reactTurnDirectPair(actor, 3.1415927410125732f32, 155, 243, 182);
    }
    pub(crate) fn actor11DieDrop(&self, actor: i32) {
        self.reactDropPair(actor, 163, 182, -1);
    }
    pub(crate) fn actor11DieFront(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor11DieSideA(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor11DieSideB(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor11DieSlope(&self, actor: i32) {
        self.reactSlope(actor, 165);
    }
    pub(crate) fn actor11KillBack(&self, actor: i32) {
        self.updateAlignedKill(actor, 154, 0, -1, 0);
    }
    pub(crate) fn actor11KillDrop(&self, actor: i32) {
        self.updateAlignedKill(actor, 162, 0, -1, 1);
    }
    pub(crate) fn actor11KillFront(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor11KillSideA(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor11KillSideB(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor11KillSlope(&self, actor: i32) {
        self.updateAlignedKill(actor, 164, 0, -1, 1);
    }
    pub(crate) fn actor12DieBack(&self, actor: i32) {
        self.reactTurn(actor, 3.1415927410125732f32, 155, -1);
    }
    pub(crate) fn actor12DieDrop(&self, actor: i32) {
        self.reactDropPair(actor, 163, 182, -1);
    }
    pub(crate) fn actor12DieFront(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor12DieSideA(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor12DieSideB(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor12DieSlope(&self, actor: i32) {
        self.reactSlope(actor, 165);
    }
    pub(crate) fn actor12KillBack(&self, actor: i32) {
        self.updateAlignedKill(actor, 154, 0, -1, 0);
    }
    pub(crate) fn actor12KillDrop(&self, actor: i32) {
        self.updateAlignedKill(actor, 162, 0, -1, 1);
    }
    pub(crate) fn actor12KillFront(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor12KillSideA(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor12KillSideB(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor12KillSlope(&self, actor: i32) {
        self.updateAlignedKill(actor, 164, 0, -1, 1);
    }
    pub(crate) fn actor13DieBack(&self, actor: i32) {
        self.reactTurnDirect(actor, 3.1415927410125732f32, 155, 61);
    }
    pub(crate) fn actor13DieDrop(&self, actor: i32) {
        self.reactDropPair(actor, 163, 182, -1);
    }
    pub(crate) fn actor13DieFront(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor13DieSideA(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor13DieSideB(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor13DieSlope(&self, actor: i32) {
        self.reactSlope(actor, 165);
    }
    pub(crate) fn actor13KillBack(&self, actor: i32) {
        self.updateAlignedKill(actor, 154, 0, -1, 0);
    }
    pub(crate) fn actor13KillDrop(&self, actor: i32) {
        self.updateAlignedKill(actor, 162, 0, -1, 1);
    }
    pub(crate) fn actor13KillFront(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor13KillSideA(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor13KillSideB(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor13KillSlope(&self, actor: i32) {
        self.updateAlignedKill(actor, 164, 0, -1, 1);
    }
    pub(crate) fn actor14DieBack(&self, actor: i32) {
        self.reactTurnPair(actor, 3.1415927410125732f32, 155, 243, -1);
    }
    pub(crate) fn actor14DieDrop(&self, actor: i32) {
        self.reactDropPair(actor, 163, 182, -1);
    }
    pub(crate) fn actor14DieFront(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor14DieSideA(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor14DieSideB(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor14DieSlope(&self, actor: i32) {
        self.reactSlope(actor, 165);
    }
    pub(crate) fn actor14KillBack(&self, actor: i32) {
        self.updateAlignedKill(actor, 154, 0, -1, 0);
    }
    pub(crate) fn actor14KillDrop(&self, actor: i32) {
        self.updateAlignedKill(actor, 162, 0, -1, 1);
    }
    pub(crate) fn actor14KillFront(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor14KillSideA(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor14KillSideB(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor14KillSlope(&self, actor: i32) {
        self.updateAlignedKill(actor, 164, 0, -1, 1);
    }
    pub(crate) fn actor15DieBack(&self, actor: i32) {
        self.reactTurnPair(actor, 3.1415927410125732f32, 155, 243, 182);
    }
    pub(crate) fn actor15DieDrop(&self, actor: i32) {
        self.reactDropPair(actor, 163, 182, -1);
    }
    pub(crate) fn actor15DieFront(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor15DieSideA(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor15DieSideB(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor15DieSlope(&self, actor: i32) {
        self.reactSlope(actor, 165);
    }
    pub(crate) fn actor15KillBack(&self, actor: i32) {
        self.updateAlignedKill(actor, 154, 0, -1, 0);
    }
    pub(crate) fn actor15KillDrop(&self, actor: i32) {
        self.updateAlignedKill(actor, 162, 0, -1, 1);
    }
    pub(crate) fn actor15KillFront(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor15KillSideA(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor15KillSideB(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor15KillSlope(&self, actor: i32) {
        self.updateAlignedKill(actor, 164, 0, -1, 1);
    }
    pub(crate) fn actor16DieBack(&self, actor: i32) {
        self.reactTurnPair(actor, 3.1415927410125732f32, 155, 243, 182);
    }
    pub(crate) fn actor16DieDrop(&self, actor: i32) {
        self.reactDropPair(actor, 163, 182, -1);
    }
    pub(crate) fn actor16DieFront(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor16DieSideA(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor16DieSideB(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor16DieSlope(&self, actor: i32) {
        self.reactSlope(actor, 165);
    }
    pub(crate) fn actor16KillBack(&self, actor: i32) {
        self.updateAlignedKill(actor, 154, 0, -1, 0);
    }
    pub(crate) fn actor16KillDrop(&self, actor: i32) {
        self.updateAlignedKill(actor, 162, 0, -1, 1);
    }
    pub(crate) fn actor16KillFront(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor16KillSideA(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor16KillSideB(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor16KillSlope(&self, actor: i32) {
        self.updateAlignedKill(actor, 164, 0, -1, 1);
    }
    pub(crate) fn actor17DieBack(&self, actor: i32) {
        self.reactTurnPair(actor, 3.1415927410125732f32, 155, 243, 182);
    }
    pub(crate) fn actor17DieDrop(&self, actor: i32) {
        self.reactDropPair(actor, 163, 182, -1);
    }
    pub(crate) fn actor17DieFront(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor17DieSideA(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor17DieSideB(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor17DieSlope(&self, actor: i32) {
        self.reactSlope(actor, 165);
    }
    pub(crate) fn actor17KillBack(&self, actor: i32) {
        self.updateAlignedKill(actor, 154, 0, -1, 0);
    }
    pub(crate) fn actor17KillDrop(&self, actor: i32) {
        self.updateAlignedKill(actor, 162, 0, -1, 1);
    }
    pub(crate) fn actor17KillFront(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor17KillSideA(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor17KillSideB(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor17KillSlope(&self, actor: i32) {
        self.updateAlignedKill(actor, 164, 0, -1, 1);
    }
    pub(crate) fn actor18DieBack(&self, actor: i32) {
        self.reactTurnPair(actor, 3.1415927410125732f32, 155, 243, -1);
    }
    pub(crate) fn actor18DieDrop(&self, actor: i32) {
        self.reactDropPair(actor, 163, 247, -1);
    }
    pub(crate) fn actor18DieFront(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor18DieSideA(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor18DieSideB(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor18DieSlope(&self, actor: i32) {
        self.reactSlope(actor, 165);
    }
    pub(crate) fn actor18KillBack(&self, actor: i32) {
        self.updateAlignedKill(actor, 154, 0, -1, 0);
    }
    pub(crate) fn actor18KillDrop(&self, actor: i32) {
        self.updateAlignedKill(actor, 162, 0, -1, 1);
    }
    pub(crate) fn actor18KillFront(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor18KillSideA(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor18KillSideB(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor18KillSlope(&self, actor: i32) {
        self.updateAlignedKill(actor, 164, 0, -1, 1);
    }
    pub(crate) fn actor19DieBack(&self, actor: i32) {
        self.reactTurnPair(actor, 3.1415927410125732f32, 155, 243, 182);
    }
    pub(crate) fn actor19DieDrop(&self, actor: i32) {
        self.reactDropPair(actor, 163, 182, -1);
    }
    pub(crate) fn actor19DieFront(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor19DieSideA(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor19DieSideB(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor19DieSlope(&self, actor: i32) {
        self.reactSlope(actor, 165);
    }
    pub(crate) fn actor19KillBack(&self, actor: i32) {
        self.updateAlignedKill(actor, 154, 0, -1, 0);
    }
    pub(crate) fn actor19KillDrop(&self, actor: i32) {
        self.updateAlignedKill(actor, 162, 0, -1, 1);
    }
    pub(crate) fn actor19KillFront(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor19KillSideA(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor19KillSideB(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor19KillSlope(&self, actor: i32) {
        self.updateAlignedKill(actor, 164, 0, -1, 1);
    }
    pub(crate) fn actor20DieBack(&self, actor: i32) {
        self.reactTurnPair(actor, 3.1415927410125732f32, 155, 243, -1);
    }
    pub(crate) fn actor20DieDrop(&self, actor: i32) {
        self.reactDropPair(actor, 163, 247, -1);
    }
    pub(crate) fn actor20DieFront(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor20DieSideA(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor20DieSideB(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor20DieSlope(&self, actor: i32) {
        self.reactSlope(actor, 165);
    }
    pub(crate) fn actor20KillBack(&self, actor: i32) {
        self.updateAlignedKill(actor, 154, 0, -1, 0);
    }
    pub(crate) fn actor20KillDrop(&self, actor: i32) {
        self.updateAlignedKill(actor, 162, 0, -1, 1);
    }
    pub(crate) fn actor20KillFront(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor20KillSideA(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor20KillSideB(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor20KillSlope(&self, actor: i32) {
        self.updateAlignedKill(actor, 164, 0, -1, 1);
    }
    pub(crate) fn actor21DieBack(&self, actor: i32) {
        self.reactTurn(actor, 3.1415927410125732f32, 155, 182);
    }
    pub(crate) fn actor21DieDrop(&self, actor: i32) {
        self.reactDropPair(actor, 163, 182, -1);
    }
    pub(crate) fn actor21DieFront(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor21DieSideA(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor21DieSideB(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor21DieSlope(&self, actor: i32) {
        self.reactSlope(actor, 165);
    }
    pub(crate) fn actor21KillBack(&self, actor: i32) {
        self.updateAlignedKill(actor, 154, 0, -1, 0);
    }
    pub(crate) fn actor21KillDrop(&self, actor: i32) {
        self.updateAlignedKill(actor, 162, 0, -1, 1);
    }
    pub(crate) fn actor21KillFront(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor21KillSideA(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor21KillSideB(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor21KillSlope(&self, actor: i32) {
        self.updateAlignedKill(actor, 164, 0, -1, 1);
    }
    pub(crate) fn actor22DieBack(&self, actor: i32) {
        self.reactTurnPair(actor, 3.1415927410125732f32, 155, 243, -1);
    }
    pub(crate) fn actor22DieDrop(&self, actor: i32) {
        self.reactDropPair(actor, 163, 182, -1);
    }
    pub(crate) fn actor22DieFront(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor22DieSideA(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor22DieSideB(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor22DieSlope(&self, actor: i32) {
        self.reactSlope(actor, 165);
    }
    pub(crate) fn actor22KillBack(&self, actor: i32) {
        self.updateAlignedKill(actor, 154, 0, -1, 0);
    }
    pub(crate) fn actor22KillDrop(&self, actor: i32) {
        self.updateAlignedKill(actor, 162, 0, -1, 1);
    }
    pub(crate) fn actor22KillFront(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor22KillSideA(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor22KillSideB(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor22KillSlope(&self, actor: i32) {
        self.updateAlignedKill(actor, 164, 0, -1, 1);
    }
    pub(crate) fn actor23DieBack(&self, actor: i32) {
        self.reactTurn(actor, 3.1415927410125732f32, 155, 184);
    }
    pub(crate) fn actor23DieDrop(&self, actor: i32) {
        self.reactDropPair(actor, 163, 182, -1);
    }
    pub(crate) fn actor23DieFront(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor23DieSideA(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor23DieSideB(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor23DieSlope(&self, actor: i32) {
        self.reactSlope(actor, 165);
    }
    pub(crate) fn actor23KillBack(&self, actor: i32) {
        self.updateAlignedKill(actor, 154, 0, -1, 0);
    }
    pub(crate) fn actor23KillDrop(&self, actor: i32) {
        self.updateAlignedKill(actor, 162, 0, -1, 1);
    }
    pub(crate) fn actor23KillFront(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor23KillSideA(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor23KillSideB(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor23KillSlope(&self, actor: i32) {
        self.updateAlignedKill(actor, 164, 0, -1, 1);
    }
    pub(crate) fn actor24DieBack(&self, actor: i32) {
        self.reactTurn(actor, 3.1415927410125732f32, 155, 182);
    }
    pub(crate) fn actor24DieDrop(&self, actor: i32) {
        self.reactDropPair(actor, 163, 247, -1);
    }
    pub(crate) fn actor24DieFront(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor24DieSideA(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor24DieSideB(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor24DieSlope(&self, actor: i32) {
        self.reactSlope(actor, 165);
    }
    pub(crate) fn actor24KillBack(&self, actor: i32) {
        self.updateAlignedKill(actor, 154, 0, -1, 0);
    }
    pub(crate) fn actor24KillDrop(&self, actor: i32) {
        self.updateAlignedKill(actor, 162, 0, -1, 1);
    }
    pub(crate) fn actor24KillFront(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor24KillSideA(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor24KillSideB(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor24KillSlope(&self, actor: i32) {
        self.updateAlignedKill(actor, 164, 0, -1, 1);
    }
    pub(crate) fn actor25DieBack(&self, actor: i32) {
        self.reactTurn(actor, 3.1415927410125732f32, 155, 182);
    }
    pub(crate) fn actor25DieDrop(&self, actor: i32) {
        self.reactDropPair(actor, 163, 182, -1);
    }
    pub(crate) fn actor25DieFront(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor25DieSideA(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor25DieSideB(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor25DieSlope(&self, actor: i32) {
        self.reactSlope(actor, 165);
    }
    pub(crate) fn actor25KillBack(&self, actor: i32) {
        self.updateAlignedKill(actor, 154, 0, -1, 0);
    }
    pub(crate) fn actor25KillDrop(&self, actor: i32) {
        self.updateAlignedKill(actor, 162, 0, -1, 1);
    }
    pub(crate) fn actor25KillFront(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor25KillSideA(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor25KillSideB(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor25KillSlope(&self, actor: i32) {
        self.updateAlignedKill(actor, 164, 0, -1, 1);
    }
    pub(crate) fn actor26DieBack(&self, actor: i32) {
        self.reactTurn(actor, 3.1415927410125732f32, 155, 182);
    }
    pub(crate) fn actor26DieDrop(&self, actor: i32) {
        self.reactDropPair(actor, 163, 182, -1);
    }
    pub(crate) fn actor26DieFront(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor26DieSideA(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor26DieSideB(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor26DieSlope(&self, actor: i32) {
        self.reactSlope(actor, 165);
    }
    pub(crate) fn actor26KillBack(&self, actor: i32) {
        self.updateAlignedKill(actor, 154, 0, -1, 0);
    }
    pub(crate) fn actor26KillDrop(&self, actor: i32) {
        self.updateAlignedKill(actor, 162, 0, -1, 1);
    }
    pub(crate) fn actor26KillFront(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor26KillSideA(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor26KillSideB(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor26KillSlope(&self, actor: i32) {
        self.updateAlignedKill(actor, 164, 0, -1, 1);
    }
    pub(crate) fn actor27DieBack(&self, actor: i32) {
        self.reactTurnPair(actor, 3.1415927410125732f32, 155, 243, 182);
    }
    pub(crate) fn actor27DieDrop(&self, actor: i32) {
        self.reactDropPair(actor, 163, 182, -1);
    }
    pub(crate) fn actor27DieFront(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor27DieSideA(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor27DieSideB(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor27DieSlope(&self, actor: i32) {
        self.reactSlope(actor, 165);
    }
    pub(crate) fn actor27KillBack(&self, actor: i32) {
        self.updateAlignedKill(actor, 154, 0, -1, 0);
    }
    pub(crate) fn actor27KillDrop(&self, actor: i32) {
        self.updateAlignedKill(actor, 162, 0, -1, 1);
    }
    pub(crate) fn actor27KillFront(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor27KillSideA(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor27KillSideB(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor27KillSlope(&self, actor: i32) {
        self.updateAlignedKill(actor, 164, 0, -1, 1);
    }
    pub(crate) fn actor28DieBack(&self, actor: i32) {
        self.reactTurn(actor, 3.1415927410125732f32, 155, 182);
    }
    pub(crate) fn actor28DieDrop(&self, actor: i32) {
        self.reactDropPair(actor, 163, 182, -1);
    }
    pub(crate) fn actor28DieFront(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor28DieSideA(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor28DieSideB(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor28DieSlope(&self, actor: i32) {
        self.reactSlope(actor, 165);
    }
    pub(crate) fn actor28KillBack(&self, actor: i32) {
        self.updateAlignedKill(actor, 154, 0, -1, 0);
    }
    pub(crate) fn actor28KillDrop(&self, actor: i32) {
        self.updateAlignedKill(actor, 162, 0, -1, 1);
    }
    pub(crate) fn actor28KillFront(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor28KillSideA(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor28KillSideB(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor28KillSlope(&self, actor: i32) {
        self.updateAlignedKill(actor, 164, 0, -1, 1);
    }
    pub(crate) fn actor30DieBack(&self, actor: i32) {
        self.reactTurnDirect(actor, 3.1415927410125732f32, 155, -1);
    }
    pub(crate) fn actor30DieDrop(&self, actor: i32) {
        self.reactDropPair(actor, 163, 182, -1);
    }
    pub(crate) fn actor30DieFront(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor30DieSideA(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor30DieSideB(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor30DieSlope(&self, actor: i32) {
        self.reactSlope(actor, 165);
    }
    pub(crate) fn actor30KillBack(&self, actor: i32) {
        self.updateAlignedKill(actor, 154, 0, -1, 0);
    }
    pub(crate) fn actor30KillDrop(&self, actor: i32) {
        self.updateAlignedKill(actor, 162, 0, -1, 1);
    }
    pub(crate) fn actor30KillFront(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor30KillSideA(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor30KillSideB(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor30KillSlope(&self, actor: i32) {
        self.updateAlignedKill(actor, 164, 0, -1, 1);
    }
    pub(crate) fn actor31DieBack(&self, actor: i32) {
        self.reactTurn(actor, 3.1415927410125732f32, 155, 182);
    }
    pub(crate) fn actor31DieDrop(&self, actor: i32) {
        self.reactDropPair(actor, 163, 182, -1);
    }
    pub(crate) fn actor31DieFront(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor31DieSideA(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor31DieSideB(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor31DieSlope(&self, actor: i32) {
        self.reactSlope(actor, 165);
    }
    pub(crate) fn actor31KillBack(&self, actor: i32) {
        self.updateAlignedKill(actor, 154, 0, -1, 0);
    }
    pub(crate) fn actor31KillDrop(&self, actor: i32) {
        self.updateAlignedKill(actor, 162, 0, -1, 1);
    }
    pub(crate) fn actor31KillFront(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor31KillSideA(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor31KillSideB(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor31KillSlope(&self, actor: i32) {
        self.updateAlignedKill(actor, 164, 0, -1, 1);
    }
    pub(crate) fn actor32DieBack(&self, actor: i32) {
        self.reactTurnPair(actor, 3.1415927410125732f32, 155, 243, 182);
    }
    pub(crate) fn actor32DieDrop(&self, actor: i32) {
        self.reactDropPair(actor, 163, 182, -1);
    }
    pub(crate) fn actor32DieFront(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor32DieSideA(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor32DieSideB(&self, actor: i32) {
        self.reactGeneric(actor);
    }
    pub(crate) fn actor32DieSlope(&self, actor: i32) {
        self.reactSlope(actor, 165);
    }
    pub(crate) fn actor32KillBack(&self, actor: i32) {
        self.updateAlignedKill(actor, 154, 0, -1, 0);
    }
    pub(crate) fn actor32KillDrop(&self, actor: i32) {
        self.updateAlignedKill(actor, 162, 0, -1, 1);
    }
    pub(crate) fn actor32KillFront(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor32KillSideA(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor32KillSideB(&self, actor: i32) {
        self.updateStealthKill(actor, 84, 0, -1, 0);
    }
    pub(crate) fn actor32KillSlope(&self, actor: i32) {
        self.updateAlignedKill(actor, 164, 0, -1, 1);
    }
}
