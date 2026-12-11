use super::*;
use crate::{
    actor::{Context, State as ActorState},
    game::Game,
    ids::MOT_STATE_PICKUP,
    items::RollingStatus,
    terrain,
};

impl Game {
    pub fn reset_arena_flags(&mut self) {
        if let Some(state) = &mut self.roster.arena
            && state.summary.settings.mode == Mode::CaptureTheFlag
        {
            for flag in &mut state.summary.flags {
                flag.reset();
                flag.pickup_cooldown = 30;
            }
        }
    }

    pub(in crate::game) fn drop_carried_flag(&mut self, slot: usize) {
        if let Some(state) = &mut self.roster.arena {
            for flag in &mut state.summary.flags {
                if flag.carrier == Some(slot) {
                    flag.drop_requested = true;
                }
            }
        }
    }

    pub(super) fn step_flags(
        &mut self,
        state: &mut Summary,
        ground: &[Position],
    ) -> crate::Result<()> {
        let mut ctx = Context {
            mission: &mut self.mission,
            math: &self.math,
            body: &self.body,
            cursor: &mut self.cursor,
            random: &mut self.random,
            effects: &mut self.effects,
            scene: &mut self.scene,
            collision: &mut self.collision,
            camera: &mut self.camera,
            drawing: &mut self.drawing,
        };
        for (team, flag) in state.flags.iter_mut().enumerate() {
            if flag.carrier.is_some() {
                continue;
            }
            // Probe without the rolling item's cached polygon: falling beyond the map
            // must recover now, rather than waiting for a nonexistent collision.
            let mut cursor = terrain::Cursor::new(&ctx.mission.terrain);
            let floor = terrain::level(
                &ctx.mission.terrain,
                &mut cursor,
                Position::new(flag.position.x, flag.position.y - 600, flag.position.z),
                0,
            )?;
            if floor == terrain::NONE || cursor.attribute & 0x204 != 0 {
                recover(flag, &ctx.mission.terrain, ground)?;
                continue;
            }
            if let Some(rolling) = &mut flag.rolling {
                rolling.step(&mut flag.position, &mut ctx)?;
                if matches!(
                    rolling.status,
                    RollingStatus::Water | RollingStatus::OutsideTerrain
                ) {
                    recover(flag, &ctx.mission.terrain, ground)?;
                    continue;
                }
                if !matches!(
                    rolling.status,
                    RollingStatus::Ground | RollingStatus::Settled
                ) {
                    continue;
                }
                flag.rolling = None;
            }
            let mut cursor = terrain::Cursor::new(&ctx.mission.terrain);
            let floor = terrain::level(
                &ctx.mission.terrain,
                &mut cursor,
                Position::new(flag.position.x, flag.position.y - 300, flag.position.z),
                0,
            )?;
            if floor == terrain::NONE
                || cursor.attribute & 0x204 != 0
                || (floor - flag.position.y).abs() > 1200
            {
                recover(flag, &ctx.mission.terrain, ground)?;
                continue;
            }
            flag.position.y = floor;
            if let Some((slot, ticks)) = &mut flag.pickup {
                let actor = self.roster.get(self.roster.players[*slot]);
                if !state.players[*slot].connected
                    || actor.health <= 0
                    || actor.motion.action != MOT_STATE_PICKUP
                {
                    flag.pickup = None;
                    flag.pickup_cooldown = 10;
                    continue;
                }
                *ticks += 1;
                if *ticks >= 10 {
                    flag.carrier = Some(*slot);
                    flag.dropped = 0;
                    flag.pickup = None;
                    ctx.effects.sounds.push((actor.position, 0x0d).into());
                }
                continue;
            }
            if flag.pickup_cooldown > 0 {
                continue;
            }
            for (slot, player) in state.players.iter().enumerate() {
                let actor = self.roster.get_mut(self.roster.players[slot]);
                if usize::from(player.team) == team
                    || !player.alive
                    || !player.connected
                    || player.protected > 0
                    || actor.health <= 0
                    || !matches!(
                        actor.status,
                        ActorState::Normal
                            | ActorState::Walk
                            | ActorState::Engage
                            | ActorState::Chase
                            | ActorState::Crouch
                    )
                    || actor.map.attribute & 4 != 0
                    || !near(actor.position, flag.position, 750)
                    || !routes::segment(&ctx.mission.terrain, actor.position, flag.position)?
                {
                    continue;
                }
                // The same ten-tick pickup pose/transfer used by retail equipment.
                actor.clear_attack(&mut ctx, 3)?;
                if actor.enter(&ctx, MOT_STATE_PICKUP, true) {
                    flag.pickup = Some((slot, 0));
                }
                break;
            }
        }
        Ok(())
    }
}

fn recover(
    flag: &mut Flag,
    map: &tenchu_assets::terrain::AreaMap,
    ground: &[Position],
) -> crate::Result<()> {
    let position = routes::nearest_ground(map, ground, flag.position)?;
    flag.drop();
    flag.position = position;
    flag.rolling = None;
    Ok(())
}
