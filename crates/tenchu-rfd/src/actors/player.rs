//! Ground movement, idle, block, dash and evasion. A stride can change
//! between free and locked movement without restarting the actor action.
mod activation;
mod bait;
mod boss_chain;
mod boss_throw;
mod bs08;
mod bs10;
mod bs11;
mod bs13;
mod bs16;
mod bs18;
mod bs21;
mod bs22;
pub(crate) use bs22::set_capture_trail;
pub(crate) mod carry;
mod ceiling;
pub(crate) mod clash;
pub(crate) mod commands;
pub(crate) mod controls;
mod counter;
pub(crate) mod cover;
mod crouch;
mod direction;
mod drag;
mod duel;
mod em08;
mod em09;
mod evade;
mod fire;
mod flight;
mod guard_chain;
mod guard_defeat;
mod guard_strikes;
mod hadou;
mod heroes;
mod magic;
mod seals;
pub(crate) mod sequence;
mod tesshu;
mod warp;
mod wrath;
pub(crate) use fire::cancel_breath;
pub(crate) mod hit;
mod input;
mod lifecycle;
mod loadout;
mod passage;
mod patrol;
pub(crate) mod projectile;
mod slam;
mod standing;
mod stride;
mod throws;
pub(crate) mod view;
use standing::Stance;
pub(crate) mod update;

use super::{actions, air, fall, flags, stealth::attempt::equipment, strikes, target};
use crate::{
    bodies::Contacts,
    host::{Memory, op},
    math::wrap,
    model::{Rig, channels, motion},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{
    Result,
    darkness::motions::{BackwardTurn, WallView},
};

pub(crate) const SCRIPTS: [(u32, usize); 79] = [
    (0x4cd610, 7),
    (0x4cd668, 7),
    (0x4cd6c0, 8),
    (0x4cd720, 7),
    (0x4cf2e4, 5),
    (0x4cf320, 9),
    (0x4cd4e4, 5),
    (0x4cd460, 6),
    (0x4cd828, 5),
    (0x4cd864, 5),
    (0x4cd7ec, 5),
    (0x4ceff8, 7),
    (0x4cdc50, 5),
    (0x4cdc8c, 5),
    (0x4cf38c, 4),
    (0x4d2344, 4),
    (0x4cf3bc, 2),
    (0x4d2374, 2),
    (0x4cf07c, 4),
    (0x4a5814, 1),
    (0x4a5820, 1),
    (0x4a582c, 2),
    (0x4a5844, 2),
    (0x4cf3d4, 4),
    (0x4cf404, 4),
    (0x4cf434, 3),
    (0x4d238c, 4),
    (0x4d23bc, 4),
    (0x4d23ec, 3),
    (0x4d3ee8, 4),
    (0x4d3f18, 3),
    (0x4d3f3c, 3),
    (0x4a3fd0, 2),
    (0x4cf1a0, 10),
    (0x4cf218, 4),
    (0x4a3a40, 5),
    (0x4a3a7c, 5),
    (0x4a3ab8, 5),
    (0x49105c, 5),
    (0x4cf118, 3),
    (0x4cf13c, 4),
    (0x4d3ec4, 3),
    (0x4cf0ac, 4),
    (0x4cf0dc, 5),
    (0x4cdddc, 3),
    (0x4d2224, 5),
    (0x4d3ea0, 3),
    (0x4ce81c, 3),
    (0x4ce840, 3),
    (0x4ce864, 3),
    (0x4d22d8, 3),
    (0x4d22fc, 3),
    (0x4d2320, 3),
    (0x4d3e1c, 3),
    (0x4d3e40, 3),
    (0x474868, 2),
    (0x474880, 5),
    (0x4748bc, 3),
    (0x4d21d0, 7),
    (0x4727d0, 10),
    (0x4d3d38, 6),
    (0x4d3d80, 6),
    (0x4cdb90, 6),
    (0x4cdbd8, 5),
    (0x4a3fe8, 3),
    (0x4ce6fc, 3),
    (0x4ce720, 10),
    (0x4a47d0, 7),
    (0x4a4828, 12),
    (0x4d2260, 10),
    (0x4ceee0, 11),
    (0x4d20d0, 9),
    (0x4cef68, 12),
    (0x4d2140, 12),
    (0x4ce798, 11), // rikimaruControlEvents
    (0x4d1e60, 11), // ayameControlEvents
    (0x4d3dc8, 7),  // cordSounds
    (0x4a56d0, 11), // cordVictimEvents
    (0x4a5754, 1),  // cordReleaseEvents
];
const MODEL: u32 = 160;
const MOTION: u32 = MODEL + 80;
const HEADING: u32 = MODEL + 132;
const PHASE: u32 = 762;
const FRAMES: u32 = 764;
const CAMERA: u32 = 768;
const UPDATE: u32 = 780;
const ANIMATION: u32 = 792;
const FLAGS: u32 = 796;
const STATE: u32 = 800;
const HELD: u32 = 824;
const RECENT: u32 = 828;
const STICK: u32 = 836;
const STICK_SPEED: u32 = 844;
const LANDING: u32 = 913;
const LOCK: u32 = 1156;
const EVENTS: u32 = 1216;
const WORK: u32 = 1744;

const BLENDING: u32 = 4;
const ENDED: u32 = 8;
const A: u32 = 0x100;
const B: u32 = 0x200;
const X: u32 = 0x400;
const Y: u32 = 0x800;
const WHITE: u32 = 0x2000;
const LEFT: u32 = 0x4000;
const RIGHT: u32 = 0x8000;

// A completed input check returns whether it started a new action.
// The remaining results resume after the indicated callback.
const PLAY: u32 = 2;
const PRONE_DEATH_VOICE: u32 = 128;
const GRAB: u32 = 3;
const COMMAND_GRAB: u32 = 4;
const ATTACK: u32 = 5;
const CLING: u32 = 6;
const ITEM: u32 = 7;
const STEALTH: u32 = 8;
const DRAG: u32 = 9;
const ALIGN: u32 = 10;
const RECLING: u32 = 11;
const TAKE: u32 = 12;
const ENEMY_ITEM: u32 = 13;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Scene {
    bank: [u32; 2],
    idle: u32,
    free: u32,
    locked: u32,
    advance: u32,
    standby: u32,
    pal: u32,
    display: u32,
    skills: u32,
    binding: u32,
    camera: i32,
    scripts: [u32; SCRIPTS.len()],
    pending: u32,
    projection: u32,
    approach: f32,
    aligned: u32,
    args: [u32; 3],
    cloth: u32,
    effects: u32,
    stage: u32,
    mission: u32,
    enemies: u32,
    online: u32,
    reaction: hit::Reaction,
    point: [f32; 4],
}

struct Player<'a, 'm> {
    ram: &'a mut Memory<'m>,
    rig: &'a Rig,
    views: &'a [WallView; 3],
    rng: &'a mut crate::random::Random,
    backward: &'a [BackwardTurn; 2],
    bodies: &'a Contacts,
    assist: Option<target::Assist<'a>>,
    scene: Scene,
    world: u32,
    actor: u32,
    custom_gait: Option<i16>,
    stride_percent: u16,
    back_special: bool,
    fists: bool,
}

pub(crate) fn step<S>(
    host: &mut crate::host::Host<S>,
    ram: &mut Memory<'_>,
    custom_gait: Option<i16>,
    service: u32,
    [actor, address, resume, success]: [u32; 4],
) -> Result<u32> {
    let scene: Scene = ram.read(address)?;
    if matches!(service, op::BladeClash | op::LeadClash) && resume == clash::FLASH {
        host.watch_clash(ram, actor, scene.args[2])?;
    }
    if service == op::CordVictim && resume == 0 {
        hit::restraint::cord_hit(host, ram, actor, scene.args)?;
    }
    if service == op::FeignDeath
        && resume == 0
        && ram.read::<i16>(actor + PHASE)? == 1
        && ram.read::<i32>(actor + MODEL + 96)? >= 42
    {
        return hit::feign::self_hit(host, ram, actor, scene.args[0], address);
    }
    let effect_killed = matches!(service, op::TimedDamage | op::SourcedDamage)
        && resume == 0
        && ram.read::<i16>(actor + PHASE)? == 0
        && hit::timed::hurt(
            host,
            ram,
            actor,
            scene.args[2],
            service == op::SourcedDamage,
        )?;
    if service == op::LethalHit
        && resume == 0
        && ram.read::<u16>(actor + PHASE)? == 0
        && let Some(choice) = host
            .tools
            .death_poses
            .get_mut(usize::from(ram.read::<u8>(actor + 915)?))
    {
        choice.roll(host.tools.tweaks.alternate_death_chance, host.rng.0, actor);
    }
    if service == op::WrathVictim
        && resume == PLAY
        && matches!(ram.read::<i16>(actor + PHASE)?, 3 | 4)
        && !wrath::land(host, ram, actor, &scene)?
    {
        return Ok(0);
    }
    if matches!(
        service,
        op::Em12GrabHit
            | op::Em04CaptureHit
            | op::Bs05CaptureHit
            | op::DamageShotSubject
            | op::DamageScenePlayer
    ) {
        return boss_throw::capture_hit(host, ram, actor, &scene, service);
    }
    if matches!(
        service,
        op::Bs17Grab | op::Bs00Held | op::Bs16Held | op::Em15Held
    ) {
        boss_throw::grip_damage(host, ram, actor, &scene, service, resume)?;
    }
    if matches!(service, op::Bs02Held | op::Bs02Thrown | op::Bs02Capture)
        && boss_throw::bs02::before(host, ram, actor, service, &scene, resume)?
    {
        return Ok(0);
    }
    if service == op::Em08Grab
        && resume == PLAY
        && boss_throw::em08::hit(host, ram, actor, &scene, address)?
    {
        return Ok(boss_throw::em08::CUT);
    }
    if service == op::Em12Type68Grab
        && resume == 0
        && boss_throw::em12::bite(host, ram, actor, &scene, address)?
    {
        return Ok(boss_throw::em12::CUT);
    }
    if service == op::Em05Grab
        && resume == 0
        && boss_throw::em05::hit(host, ram, actor, &scene, address)?
    {
        return Ok(boss_throw::em05::CUT);
    }
    if matches!(service, op::GuardSelfHit | op::GuardItemDefeat) && resume == 0 {
        guard_defeat::prepare(host, ram, actor, service, &scene)?;
    }
    if service == op::Bs18Held && resume == 0 {
        boss_throw::bs18::impact(host, ram, actor, &scene)?;
    }
    if service == op::Bs01CaptureHit {
        return boss_throw::bs01::capture_hit(host, ram, actor, &scene, address, resume);
    }
    if matches!(service, op::Bs01Held | op::Bs01Thrown | op::Bs01Capture) {
        boss_throw::bs01::impact(host, ram, actor, service, &scene, resume)?;
    }
    if service == op::Bs11Grab && resume == boss_throw::SHAKE {
        boss_throw::capture_hit(host, ram, actor, &scene, service)?;
    }
    if matches!(service, op::Bs03Held | op::Bs04Held) && resume == boss_throw::LAND
        || service == op::Bs11Thrown && resume == boss_throw::SHAKE
        || matches!(service, op::Bs13Held | op::Bs19Held) && resume == boss_throw::DROP_SHAKE
    {
        boss_throw::impact(host, ram, actor, service, &scene)?;
    }
    if service == op::DuelHeld && resume == duel::LANDING {
        duel::impact(host, ram, actor, scene.args)?;
    }
    if service == op::RikimaruHeld && resume == carry::IMPACT {
        carry::impact(host, ram, actor, scene.args)?;
    }
    match service {
        op::AyameHeld | op::Bs22Held
            if resume == 0
                && throws::impact(host, ram, actor, service == op::Bs22Held, scene.args)? =>
        {
            return Ok(throws::SHAKE);
        }
        op::EnemyHeld
            if resume == slam::SLAM && slam::hurt(host, ram, actor, scene.args, false)? =>
        {
            return Ok(0);
        }
        op::TesshuHeld
            if resume == PLAY && slam::finish(host, ram, actor, scene.args, address)? =>
        {
            return Ok(slam::SHAKE_STAGE);
        }
        _ => {}
    }
    let files = &host.files;
    let stride_percent = if matches!(service, op::PlayerMove | op::PlayerFree) {
        host.tools.stride_percent(ram, actor)?
    } else {
        100
    };
    let mut player = Player {
        stride_percent,
        ram,
        rig: &files.rig,
        views: &files.views,
        rng: &mut host.rng,
        bodies: &host.bodies,
        assist: None,
        backward: &files.backward,
        scene,
        actor,
        custom_gait,
        back_special: host.tools.tweaks.back_special,
        fists: false,
        world: address,
    };
    let mut service = service;
    if host.loading.unarmed
        && matches!(
            service,
            op::RikimaruCombo
                ..=op::TesshuCombo
                    | op::PlayerRise
                    | op::AlternateDouble
                    | op::UpperStraight
                    | op::TesshuCharge
        )
        && player.kind::<u8>(0)? < 2
    {
        if matches!(
            service,
            op::TesshuCombo | op::TesshuCharge | op::UpperStraight
        ) {
            player.fists = true;
        } else if resume == 0
            && player.read::<i16>(PHASE)? == 0
            && host.tools.tweaks.sheathing.unarmed
            && matches!(player.read::<u32>(808)?, 58 | 60)
            && host
                .tools
                .stances
                .get(usize::from(player.read::<u8>(915)?))
                .is_some_and(|s| s.stowed())
        {
            service = player.borrow_strike(service)?;
        }
    }
    // A fatal landing has already switched to action 24. Resuming the
    // old throw at phase zero would start it again.
    if resume == PRONE_DEATH_VOICE {
        if scene.args[0] == 0 {
            player.mark_death_voice()?;
        }
        return Ok(0);
    }
    if service == op::Crawl {
        return player.passage(resume, success);
    }
    let resume = if hit::in_reaction(resume) {
        let next = player.resume_hit(resume)?;
        if next == 0 || hit::in_reaction(next) {
            return Ok(next);
        }
        next
    } else {
        resume
    };
    let success = success != 0;
    match service {
        op::BladeClash | op::LeadClash | op::FollowClash => player.clash(service, resume),
        op::Trapped => player.trapped(resume),
        op::MindControl => player.mind_control(resume),
        op::CordAttack => player.cord_attack(&mut host.tasks, &mut host.pool, resume),
        op::CordVictim => player.caught_by_cord(&mut host.tasks, &mut host.pool, resume),
        op::FeignDeath => player.feign_death(resume),
        op::CeilingCling => player.ceiling(&mut host.input, resume, success),
        op::HookedActor => player.hooked(resume),
        op::LandHooked => player.land_hook(resume),
        op::Knockback..=op::RisingHit => player.knockback(service, resume),
        op::LandHeavy..=op::LandRepeat => player.land_hit(service, resume),
        op::CanUkemi | op::TryUkemi => Ok(player
            .ukemi_input(scene.args[0] != 0, service == op::TryUkemi)?
            .into()),
        op::HitAnimation => player.resume_hit(0),
        op::StandingHit | op::FallingHit => {
            player.begin_hit(service == op::FallingHit)?;
            Ok(0)
        }
        op::FlinchClip => player.flinch_clip(scene.args[0] != 0, 0),
        op::Flinch => player.flinch(resume),
        op::LaunchHit..=op::DroppedHit => player.launch_hit(service, resume),
        op::LandFromHit | op::LandFromSpin => {
            player.land_launch(service == op::LandFromSpin, resume)
        }
        op::AlignLanding => {
            player.align_landing(scene.args[0])?;
            Ok(0)
        }
        op::HitProne => player.hit_prone(resume),
        op::HitFireArrow => player.hit_fire_arrow(resume),
        op::HitTimedBarrier | op::HitBarrier => {
            player.hit_barrier(service == op::HitTimedBarrier, resume)
        }
        op::WallImpact => player.wall_impact(resume),
        op::BeginWallImpact => {
            player.begin_wall_impact()?;
            Ok(0)
        }
        op::MoveWallImpact => {
            player.move_wall_impact()?;
            Ok(0)
        }
        op::Parry => player.parry(),
        op::Deflected => player.deflected(resume),
        op::GuardBreak => player.guard_break(resume),
        op::GuardHit => player.guard_hit(resume),
        op::LethalHit => player.lethal_hit(resume),
        op::StealthDefeat => player.stealth_defeat(resume),
        op::DragBody => player.drag_body(resume, &mut host.collision, &host.terrain),
        op::DraggedBody => {
            player.dragged_body(resume, &mut host.fallen, &host.terrain, &files.regions)
        }
        op::AyameGrab | op::Bs22Grab => player.throw_partner(resume, service == op::Bs22Grab),
        op::AyameHeld | op::Bs22Held => player.thrown(resume, service == op::Bs22Held),
        op::TesshuGrab | op::EnemyGrab => player.slam_grab(resume, service == op::TesshuGrab),
        op::TesshuHeld => player.tesshu_held(resume),
        op::EnemyHeld | op::Bs21Held => {
            let next = player.enemy_held(resume, service == op::Bs21Held)?;
            if next == slam::SLAM {
                slam::prepare(host, ram, actor, address, ram.read(actor + 1760)?, 15.)?;
            }
            Ok(next)
        }
        op::RikimaruGrab => player.carry(resume),
        op::RikimaruHeld => player.carried(resume, &mut host.actors),
        op::DuelGrab => player.duel_grab(),
        op::DuelHeld => player.duel_held(resume),
        op::FireBreathAction => player.fire_breath(resume),
        op::AttackChain..=op::GuardChain => {
            player.attack_chain(service, resume, [scene.args[0], scene.args[1]])
        }
        op::AttackCombo..=op::EnemyCombo => player.attack_combo(service, resume),
        op::SealSelect => player.seal_select(),
        op::SealCombo => player.seal_combo(resume),
        op::SealNext | op::SealGuardNext => player.seal_next(service == op::SealGuardNext),
        op::SealSpread | op::SealDelay => player.seal_cast(resume, service == op::SealDelay),
        op::SealSpecial => player.seal_special(resume),
        op::SealAir => player.seal_air(resume),
        op::SealMove => player.seal_move(resume),
        op::SealChainChoice => player.seal_chain(),
        op::SealGuardChoice => player.seal_guard(),
        op::SealWarp | op::MagicWarpAction => {
            player.fixed_warp(resume, &files.warps, service == op::MagicWarpAction)
        }
        op::TesshuCharge => player.tesshu_charge(resume),
        op::TesshuCall => player.tesshu_call(resume),
        op::Enrage => player.enrage(resume),
        op::RikimaruCombo..=op::TesshuCombo => {
            if host.tools.tweaks.attack_assist {
                player.assist = Some(target::Assist {
                    collision: &host.collision,
                    terrain: &host.terrain,
                    versus: (10..=15).contains(&scene.stage),
                    pal: scene.pal != 0,
                });
            }
            player.hero_combo(service, resume)
        }
        op::EnemyStrike57..=op::TesshuSlide => player.solo_attack(service, resume),
        op::Em02Block..=op::Em18Block => player.block_choice(service),
        op::GuardWallJump => player.guard_wall_jump(resume),
        op::GuardSpecial | op::Em23Special => {
            player.guard_special(service == op::Em23Special, resume)
        }
        op::GuardRisingRush => player.guard_rising_rush(resume),
        op::GuardSlide => player.em23_slide(resume),
        op::DuelFollowup..=op::Swing118 => player.duel_decision(service),
        op::Pl20Combo..=op::Pl02Combo => player.duel_combo(service, resume),
        op::ChooseBs02Chain..=op::Bs02Special => player.boss_chain(service, resume),
        op::ReadBs03Guard..=op::Bs04Whirl => {
            player.heavy_attack(service, resume, &mut host.actors, &mut host.air)
        }
        op::Bs03Grab..=op::Bs05Capture => player.boss_throw(service, resume),
        op::Bs03Held | op::Bs04Held => player.boss_held(service == op::Bs04Held, resume),
        op::Bs03CaptureVictim | op::Bs05CaptureVictim | op::Bs21CaptureVictim => {
            player.boss_captive(service, resume)
        }
        op::Bs00Grab..=op::Em15Grab => player.grip(service, resume),
        op::Bs00Held..=op::Em15Held => player.gripped(service, resume),
        op::Em04Capture => player.em04_capture(resume),
        op::Em04CaptureVictim => player.em04_captive(resume),
        op::Em05Slide => player.armed_slide(resume, 6., 47..=70),
        op::Em08Whirl => player.em08_whirl(resume, &mut host.actors),
        op::Em08Volley => player.em08_volley(resume),
        op::Em08Throw => player.em08_throw(resume),
        op::Em08Pickup => player.em08_pickup(resume),
        op::Em08Slide => player.armed_slide(resume, 8., 8..=60),
        op::Em08Hit => player.em08_hit(),
        op::Em08Combo | op::SelectEm08Attack => player.em08_combo(service, resume),
        op::Em09Cast => player.em09_cast(resume, &mut host.actors, &mut host.tasks, &mut host.pool),
        op::Em09Trail => {
            player.em09_trail(resume, &mut host.actors, &mut host.tasks, &mut host.pool)
        }
        op::Em09Captured => player.em09_captured(),
        op::Em22Grab => player.em22_grab(resume),
        op::Em09Capture | op::Em22Held => {
            let event = if service == op::Em09Capture {
                player.em09_capture(&mut host.actors, resume)?
            } else {
                player.em22_held(resume)?
            };
            if matches!(
                event,
                boss_throw::restraint::CUT | boss_throw::restraint::DRAIN
            ) {
                boss_throw::restraint::hit(host, ram, actor, address, scene.args[2], event)?;
            }
            Ok(event)
        }
        op::Em11Melee => player.em11_melee(resume),
        op::Em11Volley | op::Em11SingleShot | op::Em11Strike => player.em11_attack(service, resume),
        op::Em15Lunge..=op::Em15Charge => player.em15_lunge(service, resume),
        op::Em22Strike | op::Em22DoubleStrike => {
            player.em22_strike(service == op::Em22DoubleStrike, resume)
        }
        op::Em25SingleShot..=op::Em25Strike => player.em25_attack(service, resume),
        op::Em08Idle => player.em08_idle(resume, success),
        op::Em08Flight => player.em08_flight(resume),
        op::Em08Grab | op::Em08Held => player.em08_drop(service == op::Em08Held, resume),
        op::Em12Leap => player.em12_leap(&mut host.actors, resume),
        op::TimedDamage | op::SourcedDamage => {
            player.timed_hit(service == op::SourcedDamage, resume, effect_killed)
        }
        op::ActorEatBait => player.bait(&files.bites, resume),
        op::Em12EatBait => player.em12_bait(&files.bites, resume),
        op::Em12Grab | op::Em12Type68Grab => {
            player.em12_grab(service == op::Em12Type68Grab, resume)
        }
        op::Em12Held | op::Em12Type68Held => {
            player.em12_held(service == op::Em12Type68Held, &files.bites, resume)
        }
        op::Em05Grab => player.em05_grab(),
        op::Em05Held => player.em05_held(resume),
        op::Em04Rush => player.em04_rush(resume),
        op::Em04BlastRush => player.blast_rush(resume),
        op::GuardSelfHit..=op::GuardBlastDefeat => {
            let next = player.guard_defeat(service, resume)?;
            if next == guard_defeat::BLAST {
                guard_defeat::hurt(host, ram, actor, &scene, false)?;
                actions::finish(ram, actor)?;
            }
            Ok(next)
        }
        op::ChooseBs21Chain | op::ChooseBs22Chain => {
            player.bs21_decide(service == op::ChooseBs22Chain)
        }
        op::Bs21Attack58 => player.bs21_counter(resume),
        op::Bs21Attack59 => player.boss_slide(resume, true),
        op::Bs21Charge => player.bs21_charge(resume),
        op::Bs21Grab => player.bs21_grab(resume),
        op::Bs21Capture => player.bs21_capture(resume),
        op::Bs22GuardCombo..=op::Bs22Attack59 => player.bs22_attack(service, resume),
        op::ReadBs18Guard..=op::Bs18Attack59 => player.bs18_attack(service, resume),
        op::Bs18Grab => player.bs18_grab(resume),
        op::Bs18Held => player.bs18_held(resume),
        op::Bs18WireThrow => player.wire_throw(resume),
        op::Bs18WireVictim => player.wire_victim(resume),
        op::Bs01Grab..=op::Bs01Capture => player.bs01_throw(service, resume),
        op::Bs01Held..=op::Bs01CaptureVictim => player.bs01_held(service, resume),
        op::Bs02Grab | op::Bs02Throw => player.bs02_grab(service == op::Bs02Throw, resume),
        op::Bs02HeavyAttack => player.bs02_heavy(resume),
        op::Bs02Held => {
            let next = player.bs02_held(resume)?;
            if next == slam::SLAM {
                let points = if ram.read::<i16>(actor + PHASE)? == 8 {
                    10.
                } else {
                    3.
                };
                slam::prepare(host, ram, actor, address, ram.read(actor + 1164)?, points)?;
            }
            Ok(next)
        }
        op::Bs02Thrown => player.bs02_thrown(resume),
        op::Bs02Capture | op::Bs02CaptureVictim => {
            let next = if service == op::Bs02Capture {
                player.bs02_capture(resume, &mut host.collision, &host.terrain)?
            } else {
                player.bs02_victim()?
            };
            boss_throw::bs02::after(host, ram, actor, &scene, next)
        }
        op::Bs13Grab | op::Bs19Grab => player.bs13_grab(resume),
        op::Bs13Held | op::Bs19Held => player.bs13_held(service == op::Bs19Held, resume),
        op::Bs19ArmCapture => player.arm_capture(resume),
        op::Bs19ArmVictim => player.arm_victim(),
        op::Bs11Throw..=op::Bs11Held => player.bs11_pair(service, resume),
        op::ReadBs19Guard..=op::Bs19Combo => player.bs13_attack(service, resume),
        op::Bs11Combo..=op::Bs11BloodAttack => player.bs11_attack(service, resume),
        op::Bs05Wave => player.weapon_wave(resume),
        op::Bs10Gatotu => player.gatotu(resume, &mut host.actors),
        op::Bs10Attack59 => player.bs10_slide(resume),
        op::Bs10Bow => player.bs10_bow(resume, &mut host.tasks, &mut host.pool),
        op::Bs08Grab..=op::Bs08Special => player.bs08_attack(service, resume),
        op::Bs08ItemStance => player.bs08_item(resume, &mut host.audio),
        op::Bs08GuardCombo..=op::Em23Combo => player.guard_string(service, resume),
        op::FollowGrapple => player.follow_grapple(resume),
        op::RikimaruSecond..=op::TesshuFinish => player.hero_input(service),
        op::Bs16Combo | op::Bs17Combo => player.boss_combo(resume, service == op::Bs17Combo),
        op::Bs16Hit | op::Bs17Hit => player.boss_hit(service == op::Bs17Hit),
        op::Bs16Quake => player.quake(resume),
        op::Bs16Rush => player.guard_rush(resume),
        op::Bs17Poison => player.poison_cloud(resume),
        op::Bs17Rush => player.poison_rush(resume),
        op::IceFanAction => player.ice_fan(resume),
        op::RocksAction => player.rocks(resume),
        op::ThunderAction => player.thunder(resume),
        op::CharmCounterAction => player.charm_counter(resume),
        op::HadouAction => player.hadou(resume),
        op::WrathPrayer..=op::AyameWrathVictim => {
            let fx = wrath::Effects {
                wrath: &mut host.wrath,
                pool: &mut host.pool,
                tasks: &mut host.tasks,
            };
            let cue = player.wrath(service, resume, fx)?;
            if cue == wrath::DAMAGE {
                wrath::damage(host, ram, actor, &scene, true)?;
                return Ok(wrath::CUT);
            }
            Ok(cue)
        }
        op::StepDefeat => player.step_defeat(resume, &mut host.actors, &mut host.fallen),
        op::Ukemi => player.ukemi(scene.args[0] != 0, resume),
        op::PlayerKnockdown | op::EnemyKnockdown => {
            player.knockdown(service == op::PlayerKnockdown, resume)
        }
        op::ChangeEquipment => player.change_equipment(resume),
        op::EquipMotion => player.equip_motion(resume),
        op::UseRecovery => player.recovery(resume, &mut host.tools.wounds),
        op::UseScroll => player.scroll(resume, &host.files.disguises),
        op::SelectHandItem => player.select_hand_item(&mut host.actors, resume),
        op::TossHandItem | op::ThrowHandItem => {
            player.hand_item(service == op::TossHandItem, resume)
        }
        op::UseProjectile => {
            player.projectile(resume, &host.tools, &mut host.tasks, &mut host.pool)
        }
        op::ResetAction => {
            player.reset()?;
            Ok(0)
        }
        op::Standby => player.standby(resume, success),
        op::DirectionalJump => Ok(player.directional_jump()?.into()),
        op::PatrolInput => player.standing_input(Stance::Patrol, resume, success),
        op::AlertInput => player.standing_input(Stance::Alert, resume, success),
        op::EnemyWalk => player.standing_input(Stance::Walk, resume, success),
        op::NpcEscape => player.standing_input(Stance::Flee, resume, success),
        op::CivilianPatrol => player.standing_input(Stance::Civilian, resume, success),
        op::CivilianEscape => player.standing_input(Stance::Escape, resume, success),
        op::StopCivilian | op::BackCivilian => {
            player.write(HELD, if service == op::StopCivilian { 0u32 } else { 2 })?;
            Ok(0)
        }
        op::PatrolGesture..=op::CivilianRecovery => player.gesture(service, resume),
        op::PlayerIdle | op::VersusIdle => player.idle(service == op::VersusIdle, resume, success),
        op::PlayerMove | op::PlayerFree | op::PlayerLocked => {
            player.stride(service, resume, success)
        }
        op::PlayerBlock => player.block(resume, success),
        op::PlayerEvade => player.evade(resume, success),
        op::PlayerDash => player.dash(resume, success),
        op::FlightInput | op::FlightLock => {
            player.moving_input(service == op::FlightLock, true, resume, success)
        }
        op::CrouchWalk | op::CrouchIdle | op::CrouchGuard => player.sneak(service, resume, success),
        op::CrouchForward..=op::CrouchRight => player.low_direction(service, resume, success),
        op::CrouchFlip => player.flip(resume),
        op::StepForward..=op::StepLeft => player.step_direction(service, resume, success),
        op::DirectionalInput => player.directional_input(false, resume, success),
        op::DirectionalRun | op::GuardRun => player.run(resume, success, service == op::GuardRun),
        op::TurnBack | op::TurnLow => player.backward_turn(service == op::TurnLow, resume, success),
        op::WalkBack | op::Em06Back => player.retreat(resume, success, service == op::WalkBack),
        op::GuardIdleStance | op::GuardAlertStance => {
            player.guard_alert(service == op::GuardAlertStance, resume, success)
        }
        op::GuardForwardStrike => player.guard_forward(resume),
        op::GuardTurnLeft | op::GuardTurnRight => {
            player.guard_turn(service == op::GuardTurnLeft, resume)
        }
        op::CivilianGesture..=op::CivilianIdle => player.civilian_motion(service, resume),
        op::GuardBow => {
            let (event, shot) = player.guard_bow(resume)?;
            if let Some(shot) = shot {
                shot.nock(host, ram, actor, scene)?;
            }
            Ok(event)
        }
        op::GuardWalk => player.guard_walk(resume),
        op::Em06Attack => player.em06_attack(resume),
        op::Em06AlertStance..=op::Em12Run => player.patrol(service, resume, success),
        op::AnimalCall => Ok(u32::from(player.animal_call()?)),
        op::CoverAction => player.wall_action(resume, success),
        op::DigitalCommand => player.digital(&files.commands),
        op::DirectionCommand => player.directions(&files.commands),
        op::QueuedCommand => Ok(u32::from(player.combo(scene.args[0])?)),
        op::HeldStep => {
            player.held_direction(scene.args)?;
            Ok(0)
        }
        _ => unreachable!(),
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct StrikeContext {
    final_phase: i32,
    codes: u32,
    gauge: [u16; 2],
}

impl Player<'_, '_> {
    fn reset_anchors(&mut self) -> Result<()> {
        if self.has(FLAGS, 16)? {
            actions::release(self.ram, self.actor, false)?;
        }
        actions::anchor(self.ram, self.actor, self.scene.projection)
    }

    fn read<T: Pod>(&self, offset: u32) -> Result<T> {
        self.ram.read(self.actor + offset)
    }

    fn write<T: Pod>(&mut self, offset: u32, value: T) -> Result<()> {
        self.ram.write(self.actor + offset, bytes_of(&value))
    }

    fn has(&self, offset: u32, mask: u32) -> Result<bool> {
        Ok(self.read::<u32>(offset)? & mask != 0)
    }

    fn change(&mut self, offset: u32, clear: u32, set: u32) -> Result<()> {
        flags(self.ram, self.actor + offset, clear, set)
    }

    fn kind<T: Pod>(&self, offset: u32) -> Result<T> {
        self.ram.read(self.read::<u32>(816)? + offset)
    }

    fn weapon_wave(&mut self, resume: u32) -> Result<u32> {
        const VOICE: u32 = 27;
        const WAVE: u32 = 170;
        const FRAME: u32 = MODEL + 96;
        const COMBAT: u32 = 1228;
        if resume == VOICE {
            self.phase(2)?;
        }
        if self.read::<i16>(PHASE)? == 0 {
            self.change(STATE, 0, 0x100)?;
            self.change(FLAGS, 0, 0x20)?;
            self.change(COMBAT, 0, 0x10000)?;
            self.write(WORK + 52, 0u32)?;
            self.write(FRAMES, 0i16)?;
            self.play(121, 8)?;
            self.phase(1)?;
        }
        match self.read::<i16>(PHASE)? {
            1 => {
                target::turn_toward(self.ram, self.actor, self.scene.pal != 0)?;
                if self.read::<i32>(FRAME)? == 37 {
                    strikes::visibility(self.ram, self.actor + MODEL, true, true)?;
                }
                if self.has(FLAGS, ENDED)? {
                    self.play(122, 0)?;
                    return self.call_out(VOICE, 19);
                }
            }
            2 => {
                match self.read::<i32>(FRAME)? {
                    39 => strikes::visibility(self.ram, self.actor + MODEL, false, false)?,
                    7 if resume != WAVE => return Ok(WAVE),
                    _ => (),
                }
                if self.has(FLAGS, ENDED)? {
                    self.change(STATE, 0x100, 0)?;
                    self.change(FLAGS, 0x20, 0)?;
                    self.change(COMBAT, 0x10000, 0)?;
                    self.finish(52)?;
                }
            }
            _ => (),
        }
        Ok(0)
    }

    fn set_attack_state(&mut self, flags: u32) -> Result<()> {
        self.write(STATE, 0x100u32)?;
        self.change(FLAGS, 0, flags)?;
        self.change(1228, 0, 0x10000)
    }

    fn hit_player_body(&self) -> Result<bool> {
        target::hit_player_body(self.ram, self.actor)
    }

    fn skill(&self, flag: u16) -> Result<bool> {
        let id = u32::from(self.read::<u8>(915)?);
        Ok(crate::arena::is_player(id as u8)
            && self.ram.read::<u16>(self.scene.skills + 2 * id)? & flag != 0)
    }

    fn animal_call(&self) -> Result<bool> {
        Ok(self.skill(0x400)? && self.has(HELD, LEFT)? && self.has(RECENT, B)?)
    }

    fn available(&self, index: u32) -> Result<bool> {
        actions::available(self.ram, self.actor, index, self.scene.standby)
    }

    fn action(&mut self, index: u32) -> Result<()> {
        actions::set(self.ram, self.actor, index)
    }

    fn phase(&mut self, next: i16) -> Result<()> {
        self.write(PHASE, next)
    }

    fn play(&mut self, clip: u32, frames: u32) -> Result<()> {
        if self.fists && matches!(clip, 114 | 116..=122) {
            return self.shared(clip, frames);
        }
        motion::play_action(
            self.ram,
            self.rig,
            self.scene.bank,
            self.actor,
            clip,
            frames,
        )
    }

    fn shared(&mut self, clip: u32, blend: u32) -> Result<()> {
        motion::play_clip(
            self.ram,
            self.rig,
            self.scene.bank,
            self.actor,
            clip,
            blend,
            true,
        )
    }

    fn events(&mut self, script: u32) -> Result<u32> {
        self.ram.write(
            self.world + std::mem::offset_of!(Scene, pending) as u32,
            bytes_of(&script),
        )?;
        Ok(PLAY)
    }

    fn finish(&mut self, blend: u8) -> Result<()> {
        let [clip, frames, next] = actions::rest_blend(self.ram, self.actor, Some(blend))?;
        self.play(clip, frames)?;
        self.action(next)
    }

    fn rest(&mut self, frames: u32) -> Result<()> {
        let [clip, frames, next] = actions::rest(self.ram, self.actor, frames, frames)?;
        self.play(clip, frames)?;
        self.action(next)
    }

    fn stop_motion(&mut self) -> Result<()> {
        target::idle(self.ram, self.actor, self.scene.idle)
    }

    fn turn_at_speed(&mut self, speed: f32) -> Result<()> {
        target::turn_at_speed(self.ram, self.actor, speed, self.scene.pal != 0)
    }

    fn face_enemy(&mut self) -> Result<()> {
        let target = self.read::<u32>(1268)?;
        let [x, z] = target::delta(self.ram, target + 32, self.actor + 32)?;
        self.write(HEADING, wrap(wrap(x.atan2(z))))
    }

    fn face(&mut self, rate: f32) -> Result<u32> {
        target::request(
            self.ram,
            self.bodies,
            op::TurnLock,
            [self.actor, rate.to_bits(), self.scene.pal, 0],
        )
    }

    fn turn(&mut self, amount: f32) -> Result<()> {
        target::rotate(self.ram, self.actor, amount)
    }

    fn manual_turn(&mut self) -> Result<Option<u32>> {
        let step = if self.scene.pal != 0 {
            0.031_415_93_f32
        } else {
            0.02617994
        };
        match self.read::<i8>(840)? {
            ..=0 => {
                self.turn(-step)?;
                Ok(Some(3))
            }
            7.. => {
                self.turn(step)?;
                Ok(Some(4))
            }
            _ => Ok(None),
        }
    }

    fn camera_flags(&self) -> Result<u16> {
        if self.scene.binding == 0 {
            Ok(0)
        } else {
            self.ram.read(self.scene.binding + 40)
        }
    }

    fn reset(&mut self) -> Result<()> {
        self.change(FLAGS, !0x7d97d20f, 0)?;
        self.change(1228, 64, 0)?;
        let camera = self.camera_flags()?;
        if camera & 2 == 0 {
            self.write(CAMERA, 0u32)?;
        } else {
            self.ram
                .write(self.scene.binding + 40, bytes_of(&(camera | 4)))?;
        }
        self.stop_motion()?;
        self.change(MOTION, 1, 0)?;
        self.write(MODEL + 128, 0f32)?;
        self.change(STATE, 0x300, 0)?;
        self.write(136, 2u8)?;
        strikes::end(self.ram, self.actor)?;
        self.change(FLAGS, 0x10000, 0)
    }

    fn idle_shift(&mut self, next: i16) -> Result<()> {
        let old = self.read::<i16>(FRAMES)?;
        self.write(FRAMES, old.wrapping_add(1))?;
        if old > 360 {
            self.play(1, 8)?;
            self.phase(next)?;
            self.write(WORK + 16, 0u32)?;
        }
        Ok(())
    }

    fn idle(&mut self, short: bool, resume: u32, success: bool) -> Result<u32> {
        if resume <= PLAY {
            let mut phase = self.read::<i16>(PHASE)?;
            if phase == 0 {
                actions::behavior(self.ram, self.actor, 0)?;
                self.write(STATE, 0u32)?;
                self.reset()?;
                if !short {
                    self.write(WORK + 8, [0u32; 2])?;
                }
                phase = 1;
                self.phase(phase)?;
                if short {
                    air::visibility(self.ram, self.actor)?;
                }
            }
            if !short {
                if phase == 1 {
                    if self.has(FLAGS, BLENDING)? {
                        return Ok(0);
                    }
                    phase = 2;
                    self.phase(phase)?;
                }
                if phase == 2 && self.kind::<u8>(0)? <= 2 {
                    if self.scene.camera == 1 || self.camera_flags()? & 2 != 0 {
                        self.write(FRAMES, 0i16)?;
                    } else {
                        self.idle_shift(3)?;
                    }
                } else if phase == 3 {
                    if resume == 0 {
                        return self.events(self.scene.scripts[7]);
                    }
                    if self.has(FLAGS, ENDED)? || self.scene.camera == 1 {
                        self.play(0, 8)?;
                        self.phase(2)?;
                        self.write(FRAMES, 0i16)?;
                    }
                }
            }
        }
        self.idle_input(short, resume, success)
    }
}
