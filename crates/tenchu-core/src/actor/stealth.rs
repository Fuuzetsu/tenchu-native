use super::*;
use crate::game::{executions::StealthChoice, moveset::stealth};
use tenchu_assets::tenchu2::registry::StealthEffect;

impl Actor {
    pub(super) fn stealth_pair(
        &self,
        ctx: &Context,
        victim: &Actor,
        approach: i16,
        imported: bool,
        choice: StealthChoice,
    ) -> (i16, i16) {
        let pair = |style| {
            if imported {
                (
                    MOT_ATTACK_IMPORTED_FRONT + style,
                    MOT_DEAD_IMPORTED_FRONT + style,
                )
            } else {
                // Gaisen stores rear before front and shares a single side pair.
                let variant = self.kind * 3
                    + match style {
                        0 => 1,
                        1 => 0,
                        _ => 2,
                    };
                (
                    MOT_ATTACK_STEALTH_BACK + variant,
                    MOT_DEAD_STEALTH_BACK + variant,
                )
            }
        };
        let style = match choice {
            StealthChoice::Approach => return pair(approach),
            StealthChoice::Front => 0,
            StealthChoice::Back => 1,
            StealthChoice::Right => 2,
            StealthChoice::Left => 3,
            StealthChoice::Falling if imported => 4,
            StealthChoice::Crouching if imported => 5,
            StealthChoice::Drawing if imported => 6,
            _ => return pair(approach),
        };
        let (attack, death) = pair(style);
        let available = |actor: &Actor, action| {
            crate::motion::Motion::clip_index(
                action,
                &ctx.mission.characters[actor.definition].motions,
                &ctx.mission.common_motions,
                &ctx.mission.clips,
            )
            .is_some()
        };
        if available(self, attack) && available(if imported { self } else { victim }, death) {
            (attack, death)
        } else {
            pair(approach)
        }
    }

    pub(super) fn imported_stealth_attack(
        &mut self,
        ctx: &mut Context,
        world: &mut ActionContext,
    ) -> Result<Option<(i16, bool)>> {
        if self.motion.count == 1 {
            if self.health == 0 {
                return Ok(Some((MOT_DEAD, true)));
            }
            self.clear_attack(ctx, 3)?;
            if world.combat.executions.attacker != Some(self.id) {
                world.intelligence.action_halt = crate::ai::Halt::Active;
            }
            ctx.camera.set_mode(
                crate::camera::Mode::Critical,
                self,
                &mut crate::camera::Environment {
                    terrain: &ctx.mission.terrain,
                    cursor: ctx.cursor,
                    math: ctx.math,
                    body: ctx.body,
                },
                ctx.random,
            )?;
            ctx.camera.snap_pending = true;
            return Ok(None);
        }
        let target = self.target.and_then(|root| {
            world
                .roster
                .order
                .iter()
                .copied()
                .find(|&id| id != self.id && world.roster.get(id).root_model == root)
        });
        let paired = target.map(|id| world.roster.get(id));
        let interrupted = paired.is_none_or(|actor| {
            actor.position.y != self.position.y || actor.target != Some(self.root_model)
        }) || self.health <= 0
            || self.attribute & ATTR_HIT != 0;
        if self.motion.loops == 0 && !interrupted {
            return Ok(None);
        }
        self.imported_stealth_grip(ctx, world, false);
        world.release_stealth_halt();
        self.snap_attack(ctx);
        self.motion.pose.translation[0][0] = 0;
        self.motion.pose.translation[0][2] = 0;
        ctx.scene
            .set_translation(self.parts[0], self.motion.pose.translation[0]);
        if interrupted {
            self.target = None;
        }
        if self.health > 0 && self.attribute & ATTR_HIT == 0 {
            let action = self.return_normal(ctx, world.player)?;
            self.enter(ctx, action, true);
            self.motion.count = 0;
            self.motion.loops = 0;
            self.play_pose(ctx)?;
        }
        ctx.camera.snap_pending = true;
        Ok((self.health <= 0).then_some((MOT_DEAD, true)))
    }

    fn imported_stealth_grip(&mut self, ctx: &Context, world: &mut ActionContext, hold: bool) {
        if self.imported_holster != hold {
            self.weapons.swap(0, 2);
            self.imported_holster = hold;
            world.voice(self, ctx, self.id, if hold { 0 } else { 1 });
        }
    }

    fn imported_stealth_voice(
        &self,
        ctx: &Context,
        world: &mut ActionContext,
        player: bool,
        id: u8,
    ) {
        let cue = if id >= 16 {
            stealth::sound(self.motion.action, i16::from(id))
        } else {
            // T2 vocal slots mapped to the host's equivalent actor cues.
            i16::from(match id {
                6 => 15,
                7 => 12,
                8 => 13,
                9 => 14,
                10 => 9,
                11 => 10,
                12 => 11,
                13 => 6,
                14 | 15
                    if self.id == world.player && world.combat.executions.attacker.is_some() =>
                {
                    7
                }
                14 | 15 => 8,
                id => id,
            })
        };
        let attacker = world
            .combat
            .executions
            .attacker
            .filter(|_| self.id == world.player)
            .unwrap_or(world.player);
        world.voice(self, ctx, if player { attacker } else { self.id }, cue);
    }

    pub(super) fn imported_stealth_death(
        &mut self,
        ctx: &mut Context,
        world: &mut ActionContext,
    ) -> Result<Option<(i16, bool)>> {
        let attacker = world
            .combat
            .executions
            .attacker
            .filter(|_| self.id == world.player)
            .unwrap_or(world.player);
        let player = world.roster.get(attacker);
        if player.target != Some(self.root_model)
            || self.position.y != player.position.y
            || player.health <= 0
            || matches!(player.status, State::Damaged | State::Dead)
        {
            self.target = None;
            self.motion.mask = if self.severed.is_some() {
                self.motion.mask | 1
            } else {
                0x7fff
            };
            self.position.y = self.position.y.wrapping_sub(1);
            world.release_stealth_halt();
            return Ok(Some((MOT_DEAD, true)));
        }
        if self.motion.loops > 0 {
            self.motion.loops = -1;
            self.motion.mask = if self.severed.is_some() {
                self.motion.mask | 1
            } else {
                0x7fff
            };
            self.velocity[0] = 0;
            self.velocity[2] = 0;
            self.attribute &= !ATTR_SEARCH;
            ctx.collision.remove(ctx.scene, self.parts[0]);
            if self.id == world.player {
                self.execution_impact(ctx, world)?;
                world.combat.executions.attacker = None;
            } else {
                world.items.drop_inventory(self, world.roster, ctx)?;
            }
            self.settle_severed(ctx, world.combat.dismemberment.head_rest)?;
            world.release_stealth_halt();
            ctx.camera.snap_pending = true;
            return Ok(None);
        }
        self.advance_severed(ctx, world)?;
        let events = stealth::events(ctx.mission, self.motion.action)
            .ok_or("Missing imported stealth events")?;
        let impact = events
            .iter()
            .filter_map(|event| match stealth::effect(event).ok()? {
                StealthEffect::Blood { .. } | StealthEffect::AttackerCue(12..=15) => {
                    Some(event.frame)
                }
                _ => None,
            })
            .max();
        if impact == Some(self.motion.count) {
            self.execution_impact(ctx, world)?;
        }
        let event = stealth::events(ctx.mission, self.motion.action)
            .ok_or("Missing imported stealth events")?
            .iter()
            .find(|event| event.frame == self.motion.count)
            .map(stealth::effect)
            .transpose()?;
        match event {
            Some(StealthEffect::VictimVoice(id)) => {
                self.imported_stealth_voice(ctx, world, false, id)
            }
            Some(StealthEffect::AttackerCue(id)) if id < 12 => {
                self.imported_stealth_voice(ctx, world, true, id)
            }
            Some(StealthEffect::AttackerCue(id)) => {
                world.voice(
                    self,
                    ctx,
                    self.id,
                    stealth::sound(self.motion.action, i16::from(id)),
                );
                let pulse = match id {
                    12 | 14 => Some((4, 1)),
                    13 => Some((3, 2)),
                    15 => Some((2, 3)),
                    _ => None,
                };
                if let Some((level, duration)) = pulse {
                    ctx.effects.rumble(
                        world.player,
                        RumbleAction::StealthKill,
                        level * 63,
                        duration * 5,
                        0,
                    );
                }
            }
            Some(StealthEffect::Blood { joint, turn }) => {
                self.imported_stealth_voice(ctx, world, false, 30);
                world.combat.request_life(self);
                let part = tenchu_assets::tenchu2::BONES
                    .iter()
                    .position(|&bone| bone == joint)
                    .ok_or("Unsupported imported blood joint")?;
                let parent = *self.parts.get(part).ok_or("Missing imported blood joint")?;
                let velocity = ctx
                    .math
                    .velocity(self.rotation[1].wrapping_add(turn), 100, 0);
                ctx.effects
                    .gore_world(parent, velocity, world.clock, ctx.random, ctx.scene)?;
            }
            Some(effect @ (StealthEffect::HoldWeapon | StealthEffect::ReleaseWeapon)) => {
                let hold = effect == StealthEffect::HoldWeapon;
                let hold = if (MOT_DEAD_ENEMY_T2..=MOT_DEAD_ENEMY_T2_LAST)
                    .contains(&self.motion.action)
                    && stealth::enemy_pair(self.motion.action - MOT_DEAD_ENEMY_T2).0 == 2
                {
                    !hold
                } else {
                    hold
                };
                let player = world.roster.get_mut(attacker);
                if player.imported_holster != hold {
                    player.weapons.swap(0, 2);
                    player.imported_holster = hold;
                    world.voice(
                        self,
                        ctx,
                        attacker,
                        if effect == StealthEffect::HoldWeapon {
                            0
                        } else {
                            1
                        },
                    );
                }
            }
            Some(StealthEffect::FreezeRoot) => {
                self.velocity = [0; 3];
                self.motion.mask &= !1;
            }
            Some(StealthEffect::Finish) => self.motion.loops = 1,
            Some(StealthEffect::FocusVictim) | None => (),
        }
        Ok(None)
    }
}
