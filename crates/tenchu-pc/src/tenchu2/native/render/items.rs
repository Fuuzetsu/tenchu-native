use super::*;

impl Models {
    pub(super) fn loose_items(
        &self,
        world: &World,
        assets: &Assets,
        scene: &mut tenchu_core::scene::Scene,
        output: &mut Builder,
    ) -> Result<()> {
        let math = &assets.resources.math;
        for entry in &world.items.entries {
            use tenchu_core::tenchu2::items::State;
            if let State::Arrow(arrow) = &entry.state
                && arrow.flame
            {
                let image = assets.sprites.effects[12 + (world.tick.wrapping_sub(1) & 3) as usize];
                let projected = output.project(arrow.flight.position);
                if projected[2] > 0.0 {
                    let scale = 2400.0 / projected[2];
                    output.screen_sprite(
                        projected,
                        image.size.map(f32::from),
                        [scale; 2],
                        0,
                        [1.0; 3],
                        Some(image),
                        2,
                    );
                }
            }
            if let Some((model, transform)) = entry.drawing(scene, math)?
                && let Some(parts) = assets.items.model(model)
            {
                output.parts(
                    &self.items,
                    parts,
                    transform,
                    math,
                    matches!(entry.state, State::Pickup(_)),
                )?;
            }
        }
        Ok(())
    }
}
