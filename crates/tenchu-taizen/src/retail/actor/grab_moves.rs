use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn actor04Grab66(&self, actor: i32) {
        self.updateGrab(actor, 186, 0, 67);
    }
    pub(crate) fn actor06Grab66(&self, actor: i32) {
        self.updateGrab(actor, 186, 0, 67);
    }
    pub(crate) fn actor06Grab70(&self, actor: i32) {
        self.updateGrab(actor, 186, 0, 71);
    }
    pub(crate) fn actor07Grab66(&self, actor: i32) {
        self.updateGrab(actor, 186, 0, 67);
    }
    pub(crate) fn actor08Grab66(&self, actor: i32) {
        self.updateGrab(actor, 186, 4, 67);
    }
    pub(crate) fn actor09Grab66(&self, actor: i32) {
        self.updateGrab(actor, 186, 0, 67);
    }
    pub(crate) fn actor09Grab68(&self, actor: i32) {
        self.updateGrab(actor, 148, 0, 69);
    }
    pub(crate) fn actor10Grab66(&self, actor: i32) {
        self.updateGrab(actor, 186, 0, 67);
    }
    pub(crate) fn actor10Grab68(&self, actor: i32) {
        self.updateGrab(actor, 144, 0, 69);
    }
    pub(crate) fn actor12Grab66(&self, actor: i32) {
        self.updateGrab(actor, 186, 0, 67);
    }
    pub(crate) fn actor13Grab66(&self, actor: i32) {
        self.updateGrab(actor, 186, 0, 67);
    }
    pub(crate) fn actor14Grab66(&self, actor: i32) {
        self.updateGrab(actor, 186, 0, 67);
    }
    pub(crate) fn actor23Grab68(&self, actor: i32) {
        self.updateGrab(actor, 186, 4, 69);
    }
    pub(crate) fn actor50Grab66(&self, actor: i32) {
        self.updateGrab(actor, 186, 0, 67);
    }
    pub(crate) fn actor51Grab66(&self, actor: i32) {
        self.updateGrab(actor, 186, 0, 67);
    }
    pub(crate) fn actor54Grab66(&self, actor: i32) {
        self.updateGrab(actor, 186, 0, 67);
    }
    pub(crate) fn actor75Grab68(&self, actor: i32) {
        self.updateGrab(actor, 186, 4, 69);
    }
    pub(crate) fn actor102Grab66(&self, actor: i32) {
        self.updateGrab(actor, 186, 0, 67);
    }
    pub(crate) fn actor102Grab70(&self, actor: i32) {
        self.updateGrab(actor, 186, 0, 71);
    }
    pub(crate) fn actor105Grab66(&self, actor: i32) {
        self.updateGrab(actor, 186, 0, 67);
    }
    pub(crate) fn actor105Grab68(&self, actor: i32) {
        self.updateGrab(actor, 156, 0, 69);
    }
    pub(crate) fn actor106Grab66(&self, actor: i32) {
        self.updateGrab(actor, 186, 0, 67);
    }
    pub(crate) fn actor106Grab68(&self, actor: i32) {
        self.updateGrab(actor, 169, 0, 69);
    }
    pub(crate) fn actor109Grab66(&self, actor: i32) {
        self.updateGrab(actor, 186, 0, 67);
    }
    pub(crate) fn actor08Grabbed67(&self, actor: i32) {
        self.actor15Grabbed67(actor);
    }
    pub(crate) fn actor09Grabbed67(&self, actor: i32) {
        self.updateGrabVictim(actor, 187, 0, 48);
    }
    pub(crate) fn actor10Grabbed67(&self, actor: i32) {
        self.updateGrabVictim(actor, 187, 0, -1);
    }
    pub(crate) fn actor14Grabbed67(&self, actor: i32) {
        self.updateGrabVictim(actor, 187, 4, -1);
    }
    pub(crate) fn actor15Grabbed67(&self, actor: i32) {
        self.updateGrabVictim(actor, 187, 4, 33);
    }
    pub(crate) fn actor26Grabbed67(&self, actor: i32) {
        self.updateGrabVictim(actor, 187, 4, 33);
    }
    pub(crate) fn actor54Grabbed67(&self, actor: i32) {
        self.updateGrabVictim(actor, 187, 4, -1);
    }
    pub(crate) fn actor78Grabbed67(&self, actor: i32) {
        self.updateGrabVictim(actor, 187, 4, 33);
    }
    pub(crate) fn actor79Grabbed67(&self, actor: i32) {
        self.updateGrabVictim(actor, 187, 4, 33);
    }
    pub(crate) fn actor81Grabbed67(&self, actor: i32) {
        self.updateGrabVictim(actor, 187, 4, 33);
    }
    pub(crate) fn actor105Grabbed69(&self, actor: i32) {
        self.updateGrabVictim(actor, 187, 0, 48);
    }
    pub(crate) fn actor106Grabbed67(&self, actor: i32) {
        self.updateGrabVictim(actor, 187, 0, -1);
    }
    pub(crate) fn grabEffect(&self, actor: i32) {
        match self.i16(actor + field::Actor_actionStep) as i32 {
            2 => {
                if ((self.i8(actor + field::Actor_motionEvents) as i32) & 1) != 0 {
                    self.createEffect(109, 0, 0, actor, 0);
                    {
                        let place = actor + field::Actor_motionEvents;
                        self.put_i8(place, ((self.i8(place) as i32) & !1) as i8);
                    };
                }
            }
            _ => {}
        }
    }
    pub(crate) fn actor13Grab68(&self, actor: i32) {
        self.grabEffect(actor);
        self.updateGrab(actor, 144, 0, 69);
    }
    pub(crate) fn actor109Grab68(&self, actor: i32) {
        self.grabEffect(actor);
        self.updateGrab(actor, 169, 0, 69);
    }
    pub(crate) fn actor19Grab68(&self, actor: i32) {
        if !(self.i16(actor + field::Actor_actionStep) != 0) {
            self.put_i32(
                actor + field::Actor_heldObject,
                self.createHeldObject(
                    actor,
                    0x2769,
                    6,
                    7,
                    self.i32(actor + field::Actor_action) as i16,
                ),
            );
        }
        self.updateGrab(actor, 188, 0, 69);
        if ((self.i32(actor + field::Actor_heldObject) != 0)
            && (self.i32(actor + field::Actor_partner) != 0))
            && (self.i32((actor + field::Actor_model) + field::ActorModel_frame) > 26)
        {
            self.attachGrabObject(
                self.i32(actor + field::Actor_heldObject),
                self.i32(actor + field::Actor_partner),
                11,
                69,
            );
            self.put_i8(
                actor + field::Actor_objectCount,
                self.i8(actor + field::Actor_objectCount).wrapping_sub(1),
            );
            self.put_i32(actor + field::Actor_heldObject, 0);
        }
    }
    pub(crate) fn actor70Grab68(&self, actor: i32) {
        if !(self.i16(actor + field::Actor_actionStep) != 0) {
            self.put_i32(
                actor + field::Actor_heldObject,
                self.createHeldObject(
                    actor,
                    0x2769,
                    6,
                    7,
                    self.i32(actor + field::Actor_action) as i16,
                ),
            );
        }
        self.updateGrab(actor, 188, 0, 69);
        if ((self.i32(actor + field::Actor_heldObject) != 0)
            && (self.i32(actor + field::Actor_partner) != 0))
            && (self.i32((actor + field::Actor_model) + field::ActorModel_frame) > 26)
        {
            self.attachGrabObject(
                self.i32(actor + field::Actor_heldObject),
                self.i32(actor + field::Actor_partner),
                11,
                69,
            );
            self.put_i32(actor + field::Actor_heldObject, 0);
        }
    }
    pub(crate) fn actor07Grabbed67(&self, actor: i32) {
        self.landAfterGrab(actor, 187, 4, 185, 0, 45, 66);
    }
    pub(crate) fn actor09Grabbed69(&self, actor: i32) {
        self.landAfterGrab(actor, 149, 0, 185, 30, 49, 68);
    }
    pub(crate) fn actor19Grabbed69(&self, actor: i32) {
        self.landAfterGrab(actor, 189, 0, 184, 30, 63, 68);
    }
    pub(crate) fn actor24Grabbed67(&self, actor: i32) {
        self.landAfterGrab(actor, 187, 4, 184, 20, 69, 66);
    }
    pub(crate) fn actor70Grabbed69(&self, actor: i32) {
        self.landAfterGrab(actor, 189, 0, 184, 30, 63, 68);
    }
    pub(crate) fn actor76Grabbed67(&self, actor: i32) {
        self.landAfterGrab(actor, 187, 4, 184, 20, 69, 66);
    }
    pub(crate) fn actor103Grabbed67(&self, actor: i32) {
        self.landAfterGrab(actor, 187, 4, 185, 0, 45, 66);
    }
    pub(crate) fn actor104Grabbed67(&self, actor: i32) {
        self.landAfterGrab(actor, 187, 4, 184, 100, 47, 66);
    }
    pub(crate) fn actor04Grabbed67(&self, actor: i32) {
        self.fallAfterGrab(actor, 187, 189, 4, 185, 0, 45, 1, 66);
    }
    pub(crate) fn actor07Grabbed69(&self, actor: i32) {
        self.fallAfterGrab(actor, 146, 147, 0, 184, 2, 46, 0, 68);
    }
    pub(crate) fn actor10Grabbed69(&self, actor: i32) {
        self.fallAfterGrab(actor, 145, 146, 0, 185, 60, -1, 1, 68);
    }
    pub(crate) fn actor12Grabbed67(&self, actor: i32) {
        self.fallAfterGrab(actor, 187, 189, 4, 185, 60, -1, 1, 66);
    }
    pub(crate) fn actor14Grabbed69(&self, actor: i32) {
        self.fallAfterGrab(actor, 144, 145, 0, 185, 30, -1, 1, 68);
    }
    pub(crate) fn actor23Grabbed67(&self, actor: i32) {
        self.fallAfterGrab(actor, 187, 188, 4, 184, 20, 68, 0, 66);
    }
    pub(crate) fn actor23Grabbed69(&self, actor: i32) {
        self.fallAfterGrab(actor, 187, 188, 4, 184, 20, 68, 0, 68);
    }
    pub(crate) fn actor50Grabbed67(&self, actor: i32) {
        self.fallAfterGrab(actor, 187, 189, 4, 185, 0, 45, 1, 66);
    }
    pub(crate) fn actor51Grabbed67(&self, actor: i32) {
        self.fallAfterGrab(actor, 187, 189, 4, 185, 60, -1, 1, 66);
    }
    pub(crate) fn actor54Grabbed69(&self, actor: i32) {
        self.fallAfterGrab(actor, 90, 91, 0, 185, 30, -1, 1, 68);
    }
    pub(crate) fn actor75Grabbed67(&self, actor: i32) {
        self.fallAfterGrab(actor, 187, 188, 4, 184, 20, 68, 0, 66);
    }
    pub(crate) fn actor75Grabbed69(&self, actor: i32) {
        self.fallAfterGrab(actor, 187, 188, 4, 184, 20, 68, 0, 68);
    }
    pub(crate) fn actor103Grabbed69(&self, actor: i32) {
        self.fallAfterGrab(actor, 157, 158, 0, 184, 2, 46, 0, 68);
    }
    pub(crate) fn actor105Grabbed67(&self, actor: i32) {
        self.fallAfterGrab(actor, 187, 188, 0, 185, 30, 48, 0, 66);
    }
    pub(crate) fn actor106Grabbed69(&self, actor: i32) {
        self.fallAfterGrab(actor, 170, 171, 0, 185, 60, -1, 1, 68);
    }
}
