use super::super::Painter;
use crate::render_effects::style::blood_color;
use glam::Vec3;
use tenchu_core::{effects::Effect, game::Game};

impl Painter<'_> {
    pub(in crate::render_effects::combat) fn blood(
        &mut self,
        game: &Game,
        style: crate::render_effects::Style,
        frame: Option<&crate::visuals::interpolation::Frame>,
    ) {
        for (slot, effect) in crate::visuals::death::blood::slots(&game.effects, frame).enumerate()
        {
            if style.gunfire
                && game.effects.gun_sources[..game.effects.active_slots().len()]
                    .get(slot)
                    .is_some_and(Option::is_some)
            {
                continue;
            }
            let source = crate::visuals::death::blood::gore_source(&game.effects, frame, slot);
            if style.for_gore(game, source).blood.hit != crate::settings::BloodStyle::Modern {
                continue;
            }
            self.blood_drop(slot, effect, style.alpha);
        }
    }

    pub(in crate::render_effects::combat) fn blood_drop(
        &mut self,
        slot: usize,
        effect: Option<&Effect>,
        alpha: f32,
    ) {
        let (position, velocity, count, size) = match effect {
            Some(Effect::Blood(blood)) if blood.mode == 0 => (
                blood.position,
                blood.velocity,
                5,
                (blood.scale as f32 / 8192.0).clamp(0.5, 2.0) * 19.0,
            ),
            Some(Effect::Bleed(bleed)) if blood_color(bleed.color) => {
                (bleed.position, bleed.velocity, 1, 11.0)
            }
            _ => return,
        };
        let velocity = Vec3::from(velocity.map(f32::from));
        let position = Vec3::from(position.map(|n| n as f32).to_array())
            - velocity * (1.0 - alpha.clamp(0.0, 1.0));
        super::Drop {
            position,
            velocity,
            count,
            size,
            seed: slot as u32 * 37,
        }
        .draw(self.camera, |center, axes, color| {
            self.patch(center, axes, color, false, true);
        });
    }
}
