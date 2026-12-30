//! Create_TrapRance and TrapRance_Move. The object stays at the end
//! of the thrust while its model oscillates around the embedded tip.
use super::{Hit, Item, Manager, Update, projectile};
use crate::math::{normalized, sin_cos, wrap};
use glam::Vec3;
use std::f32::consts::{FRAC_PI_2, PI};
use tenchu_assets::{Result, kurenai::items::SpearTrap};

pub(super) const CODE: i16 = 0x2781;
const RATE: f32 = (PI / 180.) * 64.;

#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) struct Spear {
    pub translation: Vec3,
    amplitude: f32,
    vertical: f32,
    lateral: f32,
    increment: f32,
}

impl Manager {
    pub(crate) fn start_spear(&mut self) -> Result<()> {
        let id = self.allocate(None, CODE)?;
        self.item_mut(id).unwrap().mode = 11;
        Ok(())
    }
}

fn occupied(ctx: &Update, inside: impl Fn(Vec3) -> bool) -> bool {
    // TrapRance_Move reads stagePosition even after the abyss check
    // has removed a falling hero from the combat list.
    inside(ctx.primary.position) || ctx.visible_partner().is_some_and(|p| inside(p.position))
}

pub(super) fn in_view(p: Vec3) -> bool {
    50. < p.x && p.x < 1350. && -4150. < p.z && p.z < -3000.
}

impl Spear {
    fn shake(&mut self, item: &mut Item, trap: &SpearTrap) {
        self.vertical = wrap(RATE + self.vertical);
        self.lateral = wrap(self.lateral + self.increment);
        let side = self.amplitude * sin_cos(self.lateral).1;
        let mut p = item.body.position;
        p.y -= self.amplitude * sin_cos(self.vertical).0;
        self.amplitude *= 0.9;
        if self.amplitude.abs() < 0.1 {
            self.amplitude = 0.;
        }
        let (s, c) = sin_cos(wrap(FRAC_PI_2 + trap.angles[1]));
        p.x += side * s;
        p.z += side * c;
        let anchor = Vec3::from(trap.anchor);
        self.translation = normalized(p - anchor) * 190. + anchor;
        item.angles = projectile::orientation(anchor - self.translation);
        item.alpha -= 1.;
        if item.alpha < 10. {
            item.step = 8;
        }
    }

    pub(super) fn tick(&mut self, item: &mut Item, ctx: &mut Update) {
        let trap = ctx.stage.spear.as_ref().unwrap();
        let direction = Vec3::from(trap.direction);
        match item.step {
            0 | 1 => {
                item.body.velocity = direction * 60.;
                item.angles = trap.angles.into();
                item.body.position = trap.start.into();
                self.translation = item.body.position;
                item.travel = 0.;
                item.step = 2;
            }
            2 => {
                item.travel += 20.;
                if item.travel < trap.slide {
                    item.body.position += direction * 20.;
                } else {
                    item.body.position = trap.ready.into();
                    item.step = 3;
                }
                self.translation = item.body.position;
            }
            3 => {
                if !occupied(ctx, |p| {
                    90. < p.x
                        && p.x < 1300.
                        && -1450. < p.y
                        && p.y < -1150.
                        && -4100. < p.z
                        && p.z < -3860.
                }) {
                    item.travel = 0.;
                    item.step = 4;
                }
            }
            4 => {
                if occupied(ctx, |p| {
                    90. < p.x
                        && p.x < 1260.
                        && -1380. < p.y
                        && p.y < -1150.
                        && -4020. < p.z
                        && p.z < -3870.
                }) {
                    // The caller and NinguHitEntry each allocate an attack ID.
                    ctx.combat.next_id();
                    item.enter(ctx.combat);
                    let o = ctx.combat.object_mut(Some(item.id)).unwrap();
                    o.strike.flags = 0x2000c;
                    o.collision_flags |= 4;
                    o.strike.damage = 10.;
                    ctx.events.push(item.sound_event(4));
                    item.step = 5;
                }
            }
            5 => {
                item.travel += 60.;
                if item.travel < trap.thrust {
                    item.body.position += item.body.velocity;
                } else {
                    item.body.position = trap.end.into();
                    item.step = 6;
                }
                self.translation = item.body.position;
                ctx.combat.object_mut(Some(item.id)).unwrap().strike.hits[0] = Hit::Sphere {
                    center: item.body.position + Vec3::X * 130.,
                    radius: 15.,
                };
            }
            6 => {
                item.remove(ctx.combat);
                item.body.flags |= 0x200000;
                self.amplitude = 7. + 2. * ctx.fraction();
                self.vertical = 0.;
                self.lateral = 0.;
                self.increment = if ctx.integer(10) < 5 { -RATE } else { RATE };
                item.frames = 0;
                item.step = 7;
                self.shake(item, trap);
            }
            7 => self.shake(item, trap),
            8 => {
                item.frames += 1;
                if item.frames >= 40 {
                    item.alpha = 128.;
                    item.step = 1;
                }
                return;
            }
            _ => unreachable!(),
        }
        item.visible = occupied(ctx, in_view);
    }
}
