mod parts;
use super::{Player, Resources};
use crate::{math::wrap, mission::Mission};
pub(super) use parts::PartChange;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};
use tenchu_assets::{Result, kurenai::sequence::Event};

const DIRECTIONS: [f32; 8] = [
    0.0,
    -FRAC_PI_4,
    -FRAC_PI_2,
    -3.0 * FRAC_PI_4,
    PI,
    3.0 * FRAC_PI_4,
    FRAC_PI_2,
    FRAC_PI_4,
];
const GUARD: [u64; 5] = [1 << 47, 1 << 48, 1 << 21, 1 << 46, 1 << 51];

impl Player {
    pub(super) fn vibrate(
        &mut self,
        m: &mut Mission,
        pulse: crate::input::Pulse,
        small: i16,
        large: i16,
        frames: i32,
    ) {
        self.vibrate_at(m, 0, pulse, small, large, frames);
    }

    pub(super) fn vibrate_at(
        &mut self,
        m: &mut Mission,
        port: u8,
        pulse: crate::input::Pulse,
        small: i16,
        large: i16,
        frames: i32,
    ) {
        self.events.push(Event::Vibration {
            player_only: false,
            small,
            large,
            frames,
        });
        m.hit_events.push(crate::mission::HitEvent::Rumble {
            port,
            pulse,
            small,
            large,
            frames,
        });
    }

    pub(super) fn sequence(
        &mut self,
        data: &Resources,
        stage: &crate::Stage,
        mission: &mut Mission,
        timer: &mut impl FnMut() -> u16,
    ) -> Result<()> {
        let c = &mut self.actor;
        let clip = data.player_clip(c, c.motion, self.selected_motion)?;
        for command in self.model.commands(clip, &mut c.action_flags2) {
            if command
                .mask
                .is_some_and(|m| data.character(c).sequence_mask & m == 0)
            {
                continue;
            }
            match command.event {
                Event::Motion { set, clear } => {
                    self.motion_event = (self.motion_event | set) & !clear
                }
                Event::AttackOn(attack) => {
                    c.attack_on(attack, &mut mission.combat, self.weapons.primary.kind)?;
                    self.weapons.attach(c);
                    self.events.push(command.event);
                }
                Event::AttackOff(slot) => {
                    c.strike.disable(slot)?;
                    self.events.push(command.event);
                }
                Event::Weapon(_) | Event::AfterImage { .. } | Event::HideWeaponOnce => {
                    self.weapons.event(command.event, c, &mut self.model);
                    self.events.push(command.event);
                }
                Event::ShowParts(mask) => self.model.parts |= mask,
                Event::HideParts(mask) => self.model.parts &= !mask,
                Event::BoneEffect {
                    kind,
                    bone,
                    parameter,
                } => {
                    mission.particles.sequence_bone(
                        c.id,
                        &self.model,
                        kind,
                        bone as usize,
                        parameter.unwrap_or_default(),
                    );
                    self.events.push(command.event);
                }
                Event::Foot { kind, bone } => {
                    mission.foot_effect(stage, c, &self.model, kind, bone);
                    self.events.push(command.event);
                }
                Event::Move {
                    direction,
                    speed,
                    damping,
                } => {
                    let angle = *DIRECTIONS
                        .get(direction as usize)
                        .ok_or("Invalid sequence movement direction")?;
                    c.command_move_on(speed as f32 / 1000.0, damping as f32 / 1000.0, angle);
                }
                Event::EndMove => c.command_move = None,
                Event::Guard { kind, enabled } => {
                    let mask = *GUARD
                        .get(kind as usize)
                        .ok_or("Invalid sequence guard type")?;
                    if enabled {
                        c.action_flags |= mask;
                    } else {
                        c.action_flags &= !mask;
                    }
                }
                Event::EnemyParts { show, hide } => {
                    let change = PartChange::new(c.action, show, hide);
                    change.start(&mut self.model.parts);
                    self.temporary_parts.insert(0, change);
                    self.events.push(command.event);
                }
                Event::Hit {
                    bone,
                    direction,
                    kind,
                } => {
                    let angle = *DIRECTIONS
                        .get(direction as usize)
                        .ok_or("Invalid sequence hit direction")?;
                    if kind == 55 {
                        mission.particles.kill_blood(c.id, &self.model);
                    } else {
                        mission.particles.bone_burst(
                            c.id,
                            &self.model,
                            bone,
                            wrap(c.rotation.y + angle),
                        );
                    }
                    mission
                        .hit_events
                        .push(c.sound_event(if kind != 0 { 45 } else { 46 }));
                    self.events.push(command.event);
                }
                Event::BehindHit => {
                    let (s, cos) = crate::math::sin_cos(c.rotation.y);
                    let behind = c.stage_position - glam::Vec3::new(s, 0., cos) * 70.;
                    mission.particles.hit(71, c.id, behind, self.model.angles);
                    self.events.push(command.event);
                }
                Event::Dash(index) => {
                    mission.particles.dash(
                        c,
                        &self.model,
                        index,
                        mission.selection.current_costume,
                    );
                    self.events.push(command.event);
                }
                Event::Hit100 => {
                    mission.particles.hit_100(c.id, &self.model);
                    self.events.push(command.event);
                }
                Event::BossHit(kind, bone) => {
                    mission.boss_hit(c.id, &self.model, kind, bone);
                    self.events.push(command.event);
                }
                Event::Neate(frames) => {
                    mission.negate(c, frames);
                    self.events.push(command.event);
                }
                Event::PauseTrim(frames) | Event::StealthPause(frames) => {
                    mission.stealth_pause(frames, matches!(command.event, Event::PauseTrim(_)));
                    self.events.push(command.event);
                }
                Event::Xray(kind) => {
                    mission.xray(data, kind);
                    self.events.push(command.event);
                }
                Event::CutPlayer(..) => {
                    mission.cut_player(data);
                    self.events.push(command.event);
                }
                Event::CutEnemy(side, frames) => {
                    mission.cut_enemy(side, frames, timer);
                    self.events.push(command.event);
                }
                Event::SwordSlash(kind) => {
                    mission.sword_slash(kind);
                    self.events.push(command.event);
                }
                Event::Technique(technique) => {
                    mission.stealth.technique(technique, c.definition);
                    self.events.push(command.event);
                }
                Event::StealthCloth(enabled) => {
                    mission.particles.stealth_cloth(c.id, enabled);
                    if enabled {
                        c.action_flags2 |= 0x400000000;
                    } else {
                        c.action_flags2 &= !0x400000000;
                    }
                    self.events.push(command.event);
                }
                Event::Voice(_)
                | Event::VoiceExt(..)
                | Event::CutSound(_)
                | Event::EnemySound(..) => {
                    let sound = match command.event {
                        Event::Voice(id) => mission.voice_sound(c, data, id as usize, None, timer),
                        Event::VoiceExt(id, index) => {
                            mission.voice_sound(c, data, id as usize, Some(index as usize), timer)
                        }
                        Event::CutSound(id) => {
                            let index = (mission.random.draw(timer()) & 3) as usize;
                            data.sounds.get(id as usize).map(|row| row[index])
                        }
                        Event::EnemySound(id, index) => data
                            .sounds
                            .get(id as usize)
                            .and_then(|row| row.get(index as usize))
                            .copied(),
                        _ => unreachable!(),
                    };
                    if let Some(sound) = sound {
                        mission.hit_events.push(c.sound_event(sound));
                    }
                    self.events.push(command.event);
                }
                Event::Sound(id) => {
                    let sound = mission.ground_sound(c, stage, id)?;
                    mission.hit_events.push(c.sound_event(sound));
                    self.events.push(command.event);
                }
                Event::Noise {
                    distance,
                    kind,
                    difficulty,
                } => {
                    mission.hit_events.push(crate::mission::HitEvent::Noise {
                        position: c.stage_position,
                        range_squared: distance as f32 * distance as f32,
                        kind,
                        difficulty,
                    });
                    self.events.push(command.event);
                }
                Event::Vibration {
                    player_only,
                    small,
                    large,
                    frames,
                } => {
                    if !player_only || c.control_type == 0 {
                        use crate::input::Pulse;
                        let pulse = if c.control_type == 0 {
                            Pulse::PlayerMotion
                        } else {
                            Pulse::EnemyMotion
                        };
                        mission.vibrate(pulse, small, large, frames);
                    }
                    self.events.push(command.event);
                }
                Event::Quake {
                    player_only,
                    amount,
                    horizontal_chance,
                } => {
                    if !player_only || c.control_type == 0 {
                        mission.quake.start(
                            c.stage_position,
                            amount.map(|v| f32::from(v) / 100.),
                            horizontal_chance,
                            &mut mission.random,
                            timer,
                        );
                    }
                    self.events.push(command.event);
                }
                Event::Shock {
                    radius,
                    height,
                    frames,
                } => {
                    mission.earthquake(c, radius as f32, height as f32, frames as i16);
                    self.events.push(command.event);
                }
                Event::EndOffset => c.end_pair(mission, false),
                Event::OffsetRelease(mode) => c.offset_release = mode,
                Event::OffsetDamage(amount) => c.hold_damage(mission, amount as f32, timer),
                Event::Nop => (),
                other => self.events.push(other),
            }
        }
        // Action routines and the clip can both change the same channel.
        // Process this tick's events in the order they were emitted.
        for &event in &self.events {
            let (channel, target, blend) = match event {
                Event::AnimateShape { channel, animation } => {
                    if let Some(shape) = self.model.shapes.get_mut(channel as usize) {
                        shape.animate(animation, true);
                    }
                    continue;
                }
                Event::Shape {
                    channel,
                    target,
                    blend,
                } => (channel, target, blend),
                Event::Hand([channel, target, frames]) if c.control_type == 0 => {
                    use crate::character::HandPose;
                    c.hand_poses[usize::from(channel != 2)] = if target == 0 {
                        HandPose::Free
                    } else {
                        HandPose::Held
                    };
                    (channel, target, i32::from(frames))
                }
                _ => continue,
            };
            if let Some(shape) = self.model.shapes.get_mut(channel as usize) {
                shape.set(target, blend as f32);
            }
        }
        if let Some(motion) = c.command_move {
            if motion == c.motion {
                let angle = wrap(c.rotation.y + c.command_angle);
                let speed = c.command_speed;
                c.command_speed *= c.command_damping;
                self.add_movement(angle, speed);
            } else {
                c.command_move = None;
            }
        }
        Ok(())
    }
}
