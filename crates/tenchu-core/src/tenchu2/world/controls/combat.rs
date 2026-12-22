use super::*;
use crate::tenchu2::input::{CROUCH, DOWN, GUARD, LEFT, RIGHT, UP};

impl<E: Events> Context<'_, E> {
    pub(super) fn unarmed_input(&self, actor: &Actor) -> bool {
        self.index == self.player
            && self.enabled
            && self.input_allowed
            && *self.script == 0
            && !matches!(self.camera.mode, 6 | 20)
            && actor.unarmed_available()
    }

    pub(super) fn start_attack(
        &mut self,
        actor: &mut Actor,
        request: &mut Request,
        held: u16,
        resources: &Resources,
    ) -> Result<()> {
        let victim = (self.index == self.player)
            .then(|| self.nearest(actor, i32::from(actor.height), false, resources))
            .flatten();
        let mut attack = actor.attack_input(
            *request,
            held,
            victim.and_then(|id| self.others.get(id, actor)),
            self.map as i16,
            &resources.math,
        )?;
        if self.controls.stealth_terrain
            && !matches!(attack.start, AttackStart::Stealth(_))
            && let Some(target) = victim.and_then(|id| self.others.get(id, actor))
            && let Some(relaxed) = super::super::stealth_terrain::relaxed_start(
                actor,
                target,
                *request,
                held,
                self.map as i16,
                resources,
            )?
        {
            attack = relaxed;
        }
        if self.unarmed_input(actor)
            && !matches!(attack.start, AttackStart::Stealth(_))
            && actor.flags & crate::tenchu2::physics::FALLING == 0
            && !matches!(
                actor.state,
                State::Jumping | State::Wall | State::Ledge | State::Swimming
            )
        {
            attack.draw_weapon = false;
            attack.start = actor.strike_input(*request, held);
            if let AttackStart::Strike { action, .. } = attack.start {
                let unarmed = actor.unarmed.as_mut().unwrap();
                if unarmed.moves.motions.contains_key(&action) {
                    unarmed.active = true;
                } else {
                    attack.start = AttackStart::None;
                }
            }
        }
        if (self.controls.back_special || actor.moveset.as_ref().is_some_and(|m| m.back_special))
            && self.index == self.player
            && self.enabled
            && self.input_allowed
            && *self.script == 0
            && !matches!(self.camera.mode, 6 | 20)
            && actor.weapon_drawn()
            && actor.flags & crate::tenchu2::physics::FALLING == 0
            && matches!(actor.motion.action, 0..=4 | 0x100..=0x104)
            && matches!(request.action, 0..=4 | 0x100..=0x104)
            && held & (UP | DOWN | LEFT | RIGHT | GUARD | CROUCH) == DOWN
            && matches!(attack.start, AttackStart::Strike { .. })
            && resources
                .registry
                .clip(actor.definition_kind(), 0x913)
                .is_some_and(|clip| resources.clips.contains_key(&clip))
        {
            attack.start = AttackStart::Strike {
                action: 0x913,
                velocity: Velocity::Motion,
            };
        }
        if attack.draw_weapon {
            self.weapon(actor, WeaponMode::Draw, resources)?;
        }
        if let AttackStart::Stealth(style) = attack.start {
            let id = victim.ok_or("Missing Tenchu 2 stealth victim")?;
            let victim = &mut self.others.get_mut(id)?.actor;
            let style = if self.index == self.player
                && self.enabled
                && self.input_allowed
                && *self.script == 0
            {
                style.preferred(
                    self.controls.stealth_choice,
                    actor,
                    victim.kind,
                    self.hero,
                    resources,
                )
            } else {
                style
            };
            if self.controls.stealth_terrain
                && style != crate::tenchu2::control::StealthAttack::Falling
            {
                let floor = actor.position.y.min(victim.position.y);
                actor.position.y = floor;
                victim.position.y = floor;
            }
            let mut input = StealthInput {
                hero: self.hero,
                victim: id,
                style,
                penalties: *self.detections,
                story_damage: self.controls.story_damage,
            };
            let rig = &mut self.instances[id].rig;
            self.controls.stealth = Some(actor.start_stealth(
                victim,
                request,
                &mut input,
                resources,
                |_, victim, cue| {
                    match cue {
                        StealthCue::VictimWeapons => victim.set_weapon(
                            rig,
                            id,
                            self.collision,
                            resources,
                            WeaponMode::Remove,
                        )?,
                        StealthCue::VictimCollision => {
                            victim.set_body_collision(rig.joints[0], id, self.collision, false)?
                        }
                        StealthCue::KillCredit => credit(
                            self.stats,
                            self.script,
                            victim,
                            id == self.player,
                            Some(self.index) == Some(self.player),
                            self.hero == 2 && self.map >= 12,
                        ),
                        _ => return Err("Unexpected Tenchu 2 stealth-entry event".into()),
                    }
                    Ok(())
                },
            )?);
            *self.detections = input.penalties;
            self.controls.story_damage = input.story_damage;
        } else {
            actor.start_strike(attack.start, request, resources, |actor| self.root(actor))?;
            if self.assisted_melee(actor, resources) {
                actor.target = None;
            }
        }
        self.sync_contacts(actor);
        Ok(())
    }
}

impl<E: Events> Driver<'_, E> {
    pub(super) fn attack(
        &mut self,
        actor: &mut Actor,
        request: &mut Request,
        input: &mut ControlInput,
        resources: &Resources,
    ) -> Result<()> {
        let c = &mut self.context;
        if (0x920..=0x926).contains(&actor.motion.action) {
            let sound_listener =
                listener(&c.others, c.controls.camera_actor, actor, c.view_distance)?;
            let victim = &c
                .others
                .get_mut(actor.target.ok_or("Missing Tenchu 2 stealth victim")?)?
                .actor;
            let session = c
                .controls
                .stealth
                .as_ref()
                .ok_or("Missing Tenchu 2 stealth session")?;
            let voice = c.instances[c.index].voice;
            let rig = &mut c.instances[c.index].rig;
            return actor.update_stealth(
                victim,
                request,
                session,
                resources,
                |actor, request, cue| {
                    let event = match cue {
                        StealthCue::Root => {
                            actor.commit_root(rig.root_position(actor, c.scene)?);
                            None
                        }
                        StealthCue::Recover => {
                            request.action = actor
                                .normal_motion(input.held, |a| rig.root_position(a, c.scene))?;
                            request.velocity = Velocity::Motion;
                            None
                        }
                        StealthCue::ReleaseGrip => actor
                            .swap_attachments(rig, 0, 3, Grip::Release)?
                            .map(Event::Voice),
                        StealthCue::Voice(id) => Some(Event::Voice(id)),
                        StealthCue::Tint => Some(Event::StealthTint),
                        StealthCue::FinishContacts => {
                            actor.set_attack_contacts(
                                rig,
                                c.collision,
                                resources,
                                Contacts::Finish,
                            )?;
                            None
                        }
                        _ => return Err("Unexpected Tenchu 2 stealth-update event".into()),
                    };
                    if let Some(event) = event {
                        Events::emit(
                            c.events,
                            EventSource {
                                listener: sound_listener,
                                voice,
                                index: c.index,
                                actor,
                                rig,
                                scene: c.scene,
                            },
                            event,
                            self.random,
                        )?;
                    }
                    Ok(())
                },
            );
        }
        let preparation =
            actor.prepare_attack(request, resources, self.random, input.player, c.enabled)?;
        if preparation.status != StatusResult::default() {
            c.status(actor, preparation.status, self.random)?;
        }
        if preparation.interrupted {
            return Ok(());
        }
        let assisted = c.assisted_melee(actor, resources);
        if preparation.retarget {
            actor.target = if assisted {
                c.select_melee_target(actor, &self.terrain, resources)?
            } else {
                c.nearest(actor, 3000, true, resources)
            };
            *c.tracking = actor.target;
        }
        if assisted {
            if let Some(attack) = actor
                .attack
                .index
                .and_then(|i| resources.weapons.attacks.get(i))
                && actor.motion.frame >= 0
                && actor.motion.frame < i16::from(attack.steering.min(attack.start))
            {
                c.steer_melee_target(actor, &self.terrain, resources)?;
                *c.tracking = actor.target;
            }
        } else {
            actor.steer_attack(
                *request,
                actor
                    .target
                    .and_then(|id| c.others.get(id, actor))
                    .map(|a| a.position),
                resources,
            )?;
        }
        let mut falling_dead = false;
        if actor
            .attack_sequence(request, input.held, resources, |actor, _, cue| {
                match cue {
                    AttackCue::Grip { slot, spare, grip } => {
                        c.grip(actor, slot, spare, grip, self.random)?
                    }
                    AttackCue::NockArrow => c.emit(actor, Event::NockArrow, self.random)?,
                    AttackCue::Fire(kind) => c.fire(actor, kind, &mut self.terrain, self.random)?,
                    AttackCue::Land => {
                        c.emit(
                            actor,
                            Event::Rumble {
                                action: crate::effects::RumbleAction::HeavyLanding,
                                kind: 2,
                                strength: 1,
                            },
                            self.random,
                        )?;
                        if actor.terrain.material & 0xf00 == 0x200 {
                            c.emit(
                                actor,
                                Event::WaterRipple {
                                    position: actor.position,
                                    size: 0x400,
                                },
                                self.random,
                            )?;
                            c.emit(actor, Event::Voice(28), self.random)?;
                            if input.player {
                                c.alert.raise(
                                    crate::tenchu2::ai::status::AlertCause::Suspicion,
                                    c.difficulty,
                                    c.rules,
                                )?;
                            }
                        } else {
                            c.emit(actor, Event::Dust, self.random)?;
                            c.emit(actor, Event::Voice(23), self.random)?;
                        }
                    }
                    AttackCue::FallDead => {
                        actor.motion.action = 0x702;
                        falling_dead = true;
                    }
                }
                Ok(())
            })?
            .is_break()
        {
            return if falling_dead {
                self.special(actor, request, input, resources)
            } else {
                Ok(())
            };
        }
        actor.finish_attack(
            request,
            input.held,
            resources,
            &mut AttackContext {
                rig: &c.instances[c.index].rig,
                scene: c.scene,
                collision: c.collision,
                random: self.random,
                multi_target: input.player
                    && c.enabled
                    && c.input_allowed
                    && *c.script == 0
                    && c.controls.multi_target_attacks,
            },
            |actor, context, cue| {
                match cue {
                    CombatCue::Trail { slot, part } => {
                        return c.effects.start_ribbon(
                            crate::tenchu2::effects::ribbon::Source::Weapon {
                                actor: c.index,
                                slot,
                                part,
                            },
                        );
                    }
                    CombatCue::EndTrail(slot) => {
                        c.effects.end_weapon_ribbon(c.index, slot);
                        return Ok(());
                    }
                    CombatCue::Clash { opponent, position } => {
                        c.others.get_mut(opponent)?.actor.motion.loops = -5;
                        return c.effects.flash(position, false);
                    }
                    _ => {}
                }
                Events::emit(
                    c.events,
                    EventSource {
                        listener: listener(
                            &c.others,
                            c.controls.camera_actor,
                            actor,
                            c.view_distance,
                        )?,
                        voice: c.instances[c.index].voice,
                        index: c.index,
                        actor,
                        rig: context.rig,
                        scene: context.scene,
                    },
                    Event::Combat(cue),
                    context.random,
                )
            },
        )
    }
}
