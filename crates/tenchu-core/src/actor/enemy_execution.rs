use super::*;
use crate::game::executions::family;

impl Actor {
    pub(super) fn enemy_execution(
        &mut self,
        ctx: &mut Context,
        world: &mut ActionContext,
    ) -> Result<Option<(i16, bool)>> {
        let settings = world.combat.executions.settings;
        if settings.chance == 0
            || self.id == world.player
            || self.health <= 0
            || self.scripted
            || world.intelligence.cinematic
            || world.intelligence.action_halt != crate::ai::Halt::Running
            || self.attribute & (ATTR_HIT | ATTR_SUSPEND) != 0
        {
            return Ok(None);
        }
        let Some(family) = family(self.kind) else {
            return Ok(None);
        };
        let victim = world.roster.get(world.player);
        if victim.health <= 0
            || victim.invulnerable
            || victim.scripted
            || victim.attribute & (ATTR_HIT | ATTR_SUSPEND) != 0
            || self.target != Some(victim.root_model)
            || !matches!(
                victim.status,
                State::Normal
                    | State::Walk
                    | State::Engage
                    | State::Chase
                    | State::Crouch
                    | State::Attack
            )
            || victim.motion.action >= MOT_ATTACK_STEALTH_BACK && victim.status == State::Attack
            || self.position.y != victim.position.y
            || self.map.vector != 0
            || self.map.angle_low != 0
            || self.map.angle_high != 0
            || self.map.height != 0
            || victim.map.height != 0
        {
            return Ok(None);
        }
        let dx = victim.position.x.wrapping_sub(self.position.x);
        let dz = victim.position.z.wrapping_sub(self.position.z);
        let limit = ctx.mission.characters[self.definition]
            .width
            .wrapping_add(1000);
        if world
            .roster
            .distance(ctx.math, crate::math::Position::new(dx, 0, dz))
            >= i32::from(limit)
        {
            return Ok(None);
        }
        let attack_angle = ctx.math.direction(dx, dz, self.rotation[1])?;
        let victim_angle = ctx.math.direction(
            self.position.x.wrapping_sub(victim.position.x),
            self.position.z.wrapping_sub(victim.position.z),
            victim.rotation[1],
        )?;
        if i32::from(attack_angle).abs() >= 1000 || i32::from(victim_angle).abs() <= 1000 {
            return Ok(None);
        }
        let actions = if settings.variants { 3 } else { 1 };
        for variant in 0..actions {
            let attack = MOT_ATTACK_STEALTH_BACK + family * 3 + variant;
            let death = MOT_DEAD_STEALTH_BACK + family * 3 + variant;
            let death_clip = ctx.mission.characters[victim.definition]
                .motions
                .iter()
                .find(|m| m.action == death && m.clip >= 0)
                .or_else(|| {
                    ctx.mission
                        .common_motions
                        .iter()
                        .find(|m| m.action == death)
                });
            if !self.registered(ctx, attack)
                || death_clip.is_none_or(|m| !ctx.mission.clips.iter().any(|c| c.id == m.clip))
            {
                return Ok(None);
            }
        }
        if settings.chance < 100 && ctx.random.next15() % 100 >= i32::from(settings.chance) {
            return Ok(None);
        }
        let variant = if settings.variants {
            (ctx.random.next15() % 3) as i16
        } else {
            0
        };
        let offset = family * 3 + variant;
        let victim = world.roster.get_mut(world.player);
        victim.clear_attack(ctx, 3)?;
        self.clear_attack(ctx, 3)?;
        victim.rotation[1] = self.rotation[1];
        victim.position.x = self.position.x;
        victim.position.z = self.position.z;
        victim.previous = victim.position;
        ctx.scene
            .set_translation(victim.root_model, victim.position);
        victim.target = Some(self.root_model);
        victim.health = 0;
        victim.enter(ctx, MOT_DEAD_STEALTH_BACK + offset, true);
        ctx.collision.remove(ctx.scene, victim.parts[0]);
        world.combat.executions.attacker = Some(self.id);
        Ok(Some((MOT_ATTACK_STEALTH_BACK + offset, true)))
    }
}
