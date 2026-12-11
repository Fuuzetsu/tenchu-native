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
            || victim.map.vector != 0
            || victim.map.angle_low != 0
            || victim.map.angle_high != 0
        {
            return Ok(None);
        }
        let dx = victim.position.x.wrapping_sub(self.position.x);
        let dz = victim.position.z.wrapping_sub(self.position.z);
        let limit = (i32::from(ctx.mission.characters[self.definition].width) + 1000)
            * i32::from(settings.range_percent.clamp(25, 500))
            / 100;
        if world
            .roster
            .distance(ctx.math, crate::math::Position::new(dx, 0, dz))
            >= limit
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
        let mut from = self.position;
        from.y -= i32::from(ctx.mission.characters[self.definition].height) / 2;
        let mut step = crate::math::Position::new(dx, 0, dz);
        let mut count = 1;
        while step.iter().any(|v| v.abs() > 300) {
            step = step.map(|v| v >> 1);
            count *= 2;
        }
        if terrain::passage(
            &ctx.mission.terrain,
            ctx.cursor,
            from,
            step.map(|v| v as i16).to_array(),
            count,
        )?
        .is_some()
        {
            return Ok(None);
        }
        let landing = terrain::vector(
            &ctx.mission.terrain,
            ctx.cursor,
            victim.position,
            i32::from(ctx.mission.characters[self.definition].width),
            terrain::STEP_DOWN,
        )?;
        if landing.height != 0
            || landing.vector != 0
            || landing.angle_low != 0
            || landing.angle_high != 0
        {
            return Ok(None);
        }
        let imported = settings.animations.hero(family);
        let actions = if settings.variants {
            if imported.is_some() { 7 } else { 3 }
        } else {
            1
        };
        let pair = |variant| {
            if let Some(hero) = imported {
                let style = if settings.variants { variant } else { 1 };
                (
                    MOT_ATTACK_ENEMY_T2 + crate::game::moveset::stealth::enemy_offset(hero, style),
                    MOT_DEAD_ENEMY_T2 + crate::game::moveset::stealth::enemy_offset(hero, style),
                )
            } else {
                (
                    MOT_ATTACK_STEALTH_BACK + family * 3 + variant,
                    MOT_DEAD_STEALTH_BACK + family * 3 + variant,
                )
            }
        };
        let definition = if imported.is_some() {
            self.definition
        } else {
            victim.definition
        };
        for variant in 0..actions {
            let (attack, death) = pair(variant);
            if !self.registered(ctx, attack)
                || crate::motion::Motion::clip_index(
                    death,
                    &ctx.mission.characters[definition].motions,
                    &ctx.mission.common_motions,
                    &ctx.mission.clips,
                )
                .is_none()
            {
                return Ok(None);
            }
        }
        if settings.chance < 100 && ctx.random.next15() % 100 >= i32::from(settings.chance) {
            return Ok(None);
        }
        let variant = if settings.variants {
            (ctx.random.next15() % i32::from(actions)) as i16
        } else {
            0
        };
        let (attack, death) = pair(variant);
        let victim = world.roster.get_mut(world.player);
        victim.clear_attack(ctx, 3)?;
        self.clear_attack(ctx, 3)?;
        if imported == Some(2) {
            self.weapons.swap(0, 2);
            self.imported_holster = true;
        }
        victim.rotation[1] = self.rotation[1];
        self.position.x = victim.position.x;
        self.position.z = victim.position.z;
        self.previous = self.position;
        self.map = landing;
        victim.previous = victim.position;
        ctx.scene.update(self.root_model, self.root(ctx.math));
        ctx.scene.update(victim.root_model, victim.root(ctx.math));
        victim.target = Some(self.root_model);
        victim.health = 0;
        victim.pad = Default::default();
        victim.unarmed_death = false;
        victim.enter_definition(ctx, definition, death, true, None);
        victim.play_pose(ctx)?;
        ctx.collision.remove(ctx.scene, victim.parts[0]);
        world.intelligence.action_halt = crate::ai::Halt::StageEnd;
        world.combat.executions.attacker = Some(self.id);
        world.combat.executions.death_voice = false;
        Ok(Some((attack, true)))
    }

    pub(super) fn execution_voice(&mut self, ctx: &Context, world: &mut ActionContext) -> bool {
        if self.id != world.player
            || world.combat.executions.attacker.is_none()
            || world.combat.executions.death_voice
        {
            return false;
        }
        world.combat.executions.death_voice = true;
        world.voice(self, ctx, self.id, 8);
        true
    }

    pub(super) fn execution_impact(
        &mut self,
        ctx: &mut Context,
        world: &mut ActionContext,
    ) -> Result<()> {
        if !self.execution_voice(ctx, world) {
            return Ok(());
        }
        let rear = matches!(
            self.motion.action,
            MOT_DEAD_STEALTH_BACK | MOT_DEAD_STEALTH_BACK_AYAME
        ) || (MOT_DEAD_ENEMY_T2..=MOT_DEAD_ENEMY_T2_LAST).contains(&self.motion.action)
            && crate::game::moveset::stealth::enemy_pair(self.motion.action - MOT_DEAD_ENEMY_T2).1
                == 1;
        if !rear
            || world
                .combat
                .executions
                .attacker
                .is_none_or(|id| family(world.roster.get(id).kind).is_none())
        {
            return Ok(());
        }
        let attacker = world.roster.get(world.combat.executions.attacker.unwrap());
        if attacker.kind == 0x61 {
            // ONIKERAI carries a naginata, despite sharing the male execution family.
            return Ok(());
        }
        let chance = world.combat.executions.settings.decapitation;
        if chance >= 100 || chance > 0 && ctx.random.next15() % 100 < i32::from(chance) {
            self.sever_part(ctx, world, 2)?;
        }
        Ok(())
    }
}
