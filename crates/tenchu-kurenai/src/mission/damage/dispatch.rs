use super::{ActorResponse, Character, HitEvent, ItemResponse, Mission, Model, Opponent};

impl Mission {
    pub(super) fn block(
        &mut self,
        c: &mut Character,
        source: &mut Opponent,
        model: &mut Model,
        guard: u8,
    ) -> bool {
        let spark = if matches!(source.strike.flags & 0x3f, 6..=9) {
            0x3e
        } else {
            0x3d
        };
        let action = match guard {
            1 | 2 => {
                self.effect(c, model, if guard == 1 { spark } else { 0x43 }, 9, 0.0);
                if guard == 1 { 0x1d } else { 0x1f }
            }
            3..=5 => {
                c.strike.damage = 0.0;
                let flags = if matches!(source.model_resource, 0x22 | 0x23) {
                    0x2040
                } else if source.action_flags & 4 != 0 {
                    0x20c0
                } else {
                    0
                };
                if flags != 0 {
                    c.strike.flags = flags;
                }
                self.actor_response(
                    source.id,
                    ActorResponse::Counter {
                        defender: c.id,
                        flags,
                    },
                );
                if guard == 4 {
                    return false;
                }
                self.effect(c, model, 0x41, 9, 0.0);
                0x1e
            }
            6 => {
                c.damage.remember(source.strike.id);
                self.effect(c, model, spark, 9, 0.0);
                return false;
            }
            8 => {
                self.effect(c, model, 0x48, 9, 0.0);
                self.item_response(source.id, ItemResponse::Reflect(c.id));
                // SetDamageWork reads the reflected item's new owner in this same call.
                source.owner = Some(c.id);
                0x3c
            }
            9 => {
                // BS03 and BS08 retain their frontal guard during 0x46.
                // Block the other hero's strike without giving the same
                // counter a second receiver or replacing its damage target.
                if c.action == 0x46
                    && let [Some(a), Some(b)] = &self.combat.players
                    && (c.damage.target == Some(a.id) && source.id == b.id
                        || c.damage.target == Some(b.id) && source.id == a.id)
                {
                    c.damage.remember(source.strike.id);
                    return true;
                }
                self.actor_response(
                    source.id,
                    ActorResponse::Caught {
                        defender: c.id,
                        definition: c.definition,
                    },
                );
                0x46
            }
            10..=15 => {
                if guard >= 13 {
                    c.respond(if c.action_flags & 0x4000000000000 != 0 {
                        0x40
                    } else {
                        0x41
                    });
                }
                c.damage.remember(source.strike.id);
                if let Some(sound) = c.guard_sound() {
                    self.hit_events.push(c.sound_event(sound));
                }
                c.previous_life = c.life;
                self.hit_events.push(HitEvent::enemy_life(c));
                let deflect = matches!(guard, 11 | 14);
                if deflect {
                    self.item_response(source.id, ItemResponse::Deflect(c.id));
                } else if matches!(guard, 12 | 15) {
                    c.face_source(source);
                }
                self.effect(c, model, spark, 9, 30.0);
                c.command_move_on(if deflect { -7.0 } else { -15.0 }, 0.8, 0.0);
                return false;
            }
            _ => return false,
        };
        self.damage_work(c, model, source, matches!(guard, 3 | 5 | 9));
        if guard != 8 {
            self.consume(source);
        }
        c.damage.remember(source.strike.id);
        if !matches!(guard, 8 | 9) {
            c.face_source(source);
        }
        c.respond(action);
        true
    }

    fn pair(&mut self, c: &mut Character, source: &Opponent, response: i8) {
        let grabbed = matches!(response, 11 | 12 | 14);
        let action = if matches!(response, 12 | 13) {
            0x47
        } else {
            0x45
        };
        let owner = if response == 13 {
            self.combat.damage_owner(c.damage.owner).unwrap_or(source)
        } else {
            source
        };
        c.damage.target_motions = Some(owner.definition);
        let id = owner.id;
        if matches!(response, 28 | 29) {
            self.actor_response(id, ActorResponse::Throw);
        } else {
            self.actor_response(
                id,
                ActorResponse::Grab {
                    target: c.id,
                    action: action - 1,
                    by_item: response == 13,
                },
            );
        }
        c.think(6);
        c.action_flags2 |= 0x18;
        c.set_action(action);
        c.disguise_time = 0;
        if grabbed {
            c.flags |= 0x40;
            if c.action_flags & 4 != 0 {
                c.movement.y += source.stage_position.y - c.stage_position.y;
            }
            c.action_flags |= 0x4000;
            c.rotation.x = 0.0;
            c.action_flags2 |= 0x800;
        } else {
            c.action_flags2 &= !0x1c0;
        }
    }

    pub(super) fn react(
        &mut self,
        c: &mut Character,
        source: &Opponent,
        model: &Model,
        response: i8,
    ) -> bool {
        if !matches!(response, -1 | 7 | 13 | 22) {
            c.damage.remember(source.strike.id);
        }
        let action = match response {
            0 => 0x24,
            1 => {
                if c.control_type == 0 {
                    c.body_disabled = true;
                }
                0x20
            }
            2 => {
                c.time = 0;
                c.damage.successive = c.damage.successive.wrapping_add(1);
                if c.damage.successive <= 3 && c.life >= 1.0 {
                    return true;
                }
                0x2c
            }
            3 => 0x29,
            4 => 0x2c,
            5 => {
                c.damage.successive = 0;
                0x2f
            }
            6 | 9 => {
                c.damage.successive = c.damage.successive.wrapping_add(1);
                0x2f
            }
            8 => 0x30,
            10 => 0x2e,
            11..=14 | 28 | 29 => {
                self.pair(c, source, response);
                return true;
            }
            15 => 0x25,
            16 => 0x2b,
            17 => 0x2a,
            18 => 0x2d,
            19 => 0x67,
            20 => 0x5d,
            21 => {
                if source.strike.flags & 0x40000 != 0 {
                    self.poison(c, model, 20, 0, 2, source.owner.or(Some(source.id)));
                }
                self.hit_events.push(HitEvent::enemy_life(c));
                return false;
            }
            22 => {
                c.step = 100;
                return true;
            }
            23 => 0x31,
            24 => 0x27,
            25 => 0x22,
            26 => 0x23,
            27 => 0x28,
            30 => {
                c.think(6);
                c.action_flags2 &= !0x1c0;
                c.disguise_time = 0;
                c.change_action(0x6a);
                self.item_response(source.id, ItemResponse::Koma(c.id));
                c.action_flags2 &= !0x200000000;
                return true;
            }
            31 => 0x6b,
            32 => 0x6c,
            _ => return false,
        };
        c.respond(action);
        if matches!(response, 15 | 16) {
            self.effect(c, model, if response == 15 { 0x40 } else { 0x60 }, 9, 0.0);
        }
        true
    }
}
