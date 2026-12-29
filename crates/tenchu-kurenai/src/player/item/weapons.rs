use super::{Mission, Player, Resources};
use tenchu_assets::{
    Result,
    kurenai::{player::Hero, sequence::Event},
};

impl Player {
    pub(super) fn switch_weapon(&mut self, data: &Resources, m: &mut Mission) -> Result<()> {
        if self.actor.step != 0 {
            if self.motion_end() {
                self.neutral_motion(data, 2, 2)?;
            }
            return Ok(());
        }
        self.camera_action = 0;
        self.actor.action_flags2 |= 8;
        self.model.hold(true);
        let lance = matches!(self.item.code, 0x2766 | 0x2767);
        let motion = if lance || matches!(self.weapons.primary.kind, 19 | 25) {
            7
        } else {
            8
        };
        self.change_motion(data, motion, 4)?;
        // Rin keeps Ayame's lance blend table even when returning to her sword.
        self.lance_blends = lance || data.definition.hero == Hero::Rin;
        if lance {
            self.weapons
                .equip(if self.item.code == 0x2766 { 19 } else { 25 })?;
            self.weapons
                .event(Event::Weapon(true), &self.actor, &mut self.model);
            self.model.parts |= 0x80;
            self.weapons.restore &= !1;
            self.actor.status |= 0x80;
        } else {
            let mut kind = data.definition.weapon;
            if data.definition.hero == Hero::Ayame {
                self.weapons.restore |= 1;
            } else if self.item.code == 0x2761 {
                kind = 4;
                m.poison(&mut self.actor, &self.model, 17, 120, 2, None);
            }
            self.weapons.equip(kind)?;
            self.model.parts &= !0x80;
            self.actor.status &= !0x80;
        }
        self.actor.step = 1;
        Ok(())
    }
}
