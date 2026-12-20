#include "host.h"
#include "effects.h"
#include "gun_effect.h"
#include "stage.h"
#include "gunshot.h"
#include "fire_breath.h"
#include "actor_events.h"
#include "bs04_actions.h"
#include "em10_actions.h"
#include "em23_actions.h"
#include "bs13_actions.h"
#include "hadou.h"
#include "charm_shots.h"
#include "bs00_actions.h"
#include "bs16_actions.h"
#include "magic_spark.h"
#include "cut_actions.h"
#include "ice_effect.h"
#include "attachment.h"
#include "blow_effect.h"
#include "wire_effect.h"
#include "actor_assets.h"
#include "draw_list.h"
#include "camera_control.h"
#include "ofuda_flight.h"
#include "enchantment.h"
#include "em08_actions.h"
#include "em11_actions.h"
#include "guard_defeat.h"
#include "explosion.h"
#include "wind.h"
#include "replay_effects.h"
#include "em25_actions.h"
#include "body_list.h"
#include "projection.h"
#include "vanish.h"
#include "audio.h"
#include "screen.h"

extern int effectViewIndex;
extern const TaskCallback itemImpacts[];

static const TaskCallback muzzle[] = {
    updateGunFlash, drawGunFlash, updateGunSmoke, drawGunSmoke,
    updateGunFireTrail, drawGunFireTrail, updateGunSmokeTrail, drawGunSmokeTrail,
    updateGunSparks, drawGunSparks,
};

void createGunFire(ModelLighting *model, Vec4 *direction) {
    request(HostGunFire, (unsigned)model, (unsigned)direction, (unsigned)muzzle, displayFlags);
}

void endGunTrails() { request(HostEndGunTrails); }

Task *createNakSpark(ModelLighting *model) {
    return (Task *)request(HostNakSpark, (unsigned)model, (unsigned)updateNakSpark);
}

void updateNakSpark(void *data) {
    request(HostStepNakSpark, (unsigned)data, (unsigned)muzzle, (gameFlags & Timing50Hz ? 1 : 0) | (stageSignals & EndStage ? 2 : 0), displayFlags);
}

static_assert(sizeof(IceEffect) == 2468 && __builtin_offsetof(IceEffect, phase) == 476);
IceEffect *createIceEffect(const Vec4 *source, const Vec4 *direction) {
    return (IceEffect *)request(HostStartIce, (unsigned)source, (unsigned)direction,
                                (unsigned)updateIce, (unsigned)drawIce);
}
void shatterIce(IceEffect *ice) { request(HostShatterIce, (unsigned)ice); }
static void iceModel(void *data, bool advance) {
    DrawWorld world;
    MotionScene motion(&((IceEffect *)data)->model, 0);
    unsigned input[]{(unsigned)&world, (unsigned)&motion, (unsigned)world.bounds,
                     (unsigned)activeCloth, (unsigned)graphicsDevice, (unsigned)legacyFiles[67]};
    request(HostStepIce, (unsigned)data, advance, (unsigned)input);
}
void updateIce(void *data) { iceModel(data, true); }
void drawIce(void *data) { iceModel(data, false); }

Task *createWireEffect(Vec4 *position, Vec4 *axis, ModelLighting *model) {
    return (Task *)request(HostStartWire, (unsigned)position, (unsigned)axis, (unsigned)model);
}
Task *createBlowEffect(Vec4 *position, ModelLighting *model) {
    return (Task *)request(HostStartBlow, (unsigned)position, (unsigned)&model->rotation);
}
void createTuba(EquipmentAttachment *item) {
    request(HostStartTuba, (unsigned)item);
}

void createJointFlash(ModelLighting *model, int joint, Vec4 *direction, int) {
    request(HostJointMcGun, (unsigned)model, joint, (unsigned)direction, 1);
}
void createJointMcGunEffect(ModelLighting *model, int joint, const Vec4 *vector, int) {
    request(HostJointMcGun, (unsigned)model, joint, (unsigned)vector);
}

static void gunParticle(void *data, unsigned kind, bool update) {
    EffectFrame frame;
    if (request(HostGunParticle, (unsigned)data, kind, (unsigned)&frame,
                update ? 1 | (stageSignals & EndStage ? 2 : 0) : 0))
        effectViewIndex = frame.split;
}

void updateGunFlash(void *data) { gunParticle(data, 0, true); }
void drawGunFlash(void *data) { gunParticle(data, 0, false); }
void updateGunSmoke(void *data) { gunParticle(data, 1, true); }
void drawGunSmoke(void *data) { gunParticle(data, 1, false); }
void updateGunFireTrail(void *data) { gunParticle(data, 2, true); }
void drawGunFireTrail(void *data) { gunParticle(data, 2, false); }
void updateGunSmokeTrail(void *data) { gunParticle(data, 3, true); }
void drawGunSmokeTrail(void *data) { gunParticle(data, 3, false); }
void updateGunSparks(void *data) { gunParticle(data, 4, true); }
void drawGunSparks(void *data) { gunParticle(data, 4, false); }

static const TaskCallback gunImpacts[] = {
    updateGunHitSmoke, drawGunHitSmoke, updateGunHitSparks, drawGunHitSparks,
    updateGunHitFlash, drawGunHitFlash,
};
void createGunHit(Vec4 *point) { createGunHit(point, false); }
void createGunHit(Vec4 *point, bool body) {
    request(HostGunHit, (unsigned)point, (unsigned)gunImpacts, body);
}

static void hitParticle(void *data, unsigned kind, bool update) {
    EffectFrame frame;
    if (request(HostGunHitParticle, (unsigned)data, kind, (unsigned)&frame,
                update ? 1 | (stageSignals & EndStage ? 2 : 0) : 0))
        effectViewIndex = frame.split;
}
void updateGunHitSmoke(void *data) { hitParticle(data, 0, true); }
void drawGunHitSmoke(void *data) { hitParticle(data, 0, false); }
void updateGunHitSparks(void *data) { hitParticle(data, 1, true); }
void drawGunHitSparks(void *data) { hitParticle(data, 1, false); }
void updateGunHitFlash(void *data) { hitParticle(data, 2, true); }
void drawGunHitFlash(void *data) { hitParticle(data, 2, false); }

static_assert(sizeof(AttackPulse) == 204 && __builtin_offsetof(AttackPulse, direction) == 160);
static_assert(__builtin_offsetof(AttackPulse, hit) == 184 && __builtin_offsetof(AttackPulse, phase) == 200);

static constexpr unsigned EM08 = 0, EM25 = 1, BS04 = 2, DISCHARGE = 3, FIRE = 4, EM11 = 5, BLAST = 6, LARGE = 7;
static const TaskCallback shooting[] = {updateEm08Shot, updateEm25Shot, updateBs04Shot, updateGunShot,
                                      updateFirePulse, updateEm11Shot, updateGuardBlast, updateGuardBlast};

static AttackPulse *launch(Actor *actor, unsigned kind, unsigned parameter, const Vec4 *position = nullptr,
                           const Vec4 *direction = nullptr) {
    unsigned scene[] = {(unsigned)shooting[kind], (unsigned)&projection, !!(gameFlags & Timing50Hz),
                        !!(gameFlags & SplitScreen), (unsigned)position, (unsigned)direction};
    auto *shot = (AttackPulse *)request(HostFireShot, (unsigned)actor, kind, parameter, (unsigned)scene);
    registerActor(shot);
    return shot;
}

static void guardBlast(Actor *actor, unsigned kind) {
    auto *p = launch(actor, kind, 0);
    createFireBurst(&p->position);
    startExplosion(&p->position);
    createGust(&p->position, 10, 60, 10);
    playActorSound(28, p);
}
void createGuardBlast(Actor *actor) { guardBlast(actor, BLAST); }
void createLargeGuardBlast(Actor *actor) { guardBlast(actor, LARGE); }
void fireEm11Shot(Actor *actor, int joint) { launch(actor, EM11, joint); }
void emitFirePulse(Actor *actor) { launch(actor, FIRE, 10); }
void fireEm08Shot(Actor *actor, int joint) {
    auto *p = launch(actor, EM08, joint);
    playActorSound(0xc84, actor);
    createJointFlash(&actor->lighting, joint, &p->direction, (int)&p->hit);
}
void fireEm25Shot(Actor *actor, int joint) {
    launch(actor, EM25, joint);
    playActorSound(0xc34, actor);
}
void fireBs04Shot(Actor *actor, int joint) {
    auto *p = launch(actor, BS04, joint);
    createJointMcGunEffect(&actor->lighting, joint, &p->direction, (int)&p->hit);
}
void createGunShot(Actor *actor, Vec4 *origin, Vec4 *direction, float speed) {
    launch(actor, DISCHARGE, __builtin_bit_cast(unsigned, speed), origin, direction);
}
void startJointDischarge(Actor *actor, float scale) {
    auto *p = launch(actor, DISCHARGE, __builtin_bit_cast(unsigned, scale));
    createGunFire(&actor->lighting, &p->direction);
}
void fireBlank(Actor *actor) {
    Vec4 axis{};
    createGunFire(&actor->lighting, &axis);
}

static void fly(void *data, unsigned kind) {
    auto *shot = (AttackPulse *)data;
    for (;;) {
        unsigned result = request(HostFlyShot, (unsigned)data, kind | (stageSignals & EndStage ? 8 : 0),
                                  (unsigned)releaseGunShot, (unsigned)(kind == EM11 ? itemImpacts : gunImpacts));
        if (result & 16) {
            playActorSound(0xc84, shot);
            continue;
        }
        if (result & 4) playActorSound(0xc36, shot);
        if (result & 8) playActorSound(0xc38, shot);
        if (result & 1) unregisterActor(shot);
        if (result & 2) destroyTask(shot);
        return;
    }
}
void updateGuardBlast(void *task) { fly(task, BLAST); }
void updateEm11Shot(void *task) { fly(task, EM11); }
void updateFirePulse(void *task) { fly(task, FIRE); }
void updateGunShot(void *task) { fly(task, DISCHARGE); }
void updateEm08Shot(void *task) { fly(task, EM08); }
void updateEm25Shot(void *task) { fly(task, EM25); }
void updateBs04Shot(void *task) { fly(task, BS04); }

void releaseGunShot(void *data) {
    if (request(HostReleaseShot, (unsigned)data)) unregisterActor((GunShot *)data);
}

void shootHeldActor(Actor *actor) {
    DamageScene scene;
    auto *enemy = (Actor *)request(HostShootHeld, (unsigned)actor, (unsigned)&scene);
    Vec4 direction{0, -1, 0, 0};
    createCutEffect(enemy, &enemy->lighting, 1, &direction, 0);
    NativeHealthQueue queue;
    request(HostHeldImpact, (unsigned)actor, (unsigned)enemy, (unsigned)&queue, (unsigned)gunImpacts);
}

static constexpr unsigned EM10 = 0, EM23 = 1, BS19 = 2;

static void cast(Actor *actor, unsigned kind, TaskCallback update, float parameter = 0) {
    unsigned mode = kind | (gameFlags & Timing50Hz ? 4 : 0);
    auto *body = (AttackPulse *)request(HostCreateHadou, (unsigned)actor, mode,
                                       __builtin_bit_cast(unsigned, parameter), (unsigned)update);
    if (kind == BS19) body->enchantment = (Enchantment *)createEnchant(&body->position);
    else body->hadou = (Hadou *)createHadou(&body->position);
    registerActor(body);
}
void createEm10Hadou(Actor *actor) { cast(actor, EM10, updateEm10Hadou); }
void createEm23Hadou(Actor *actor) { cast(actor, EM23, updateEm23Hadou); }
void createHadouPulse(Actor *actor, float parameter) { cast(actor, BS19, updateHadouPulse, parameter); }

static void flyHadou(void *data, unsigned kind) {
    auto *body = (AttackPulse *)data;
    unsigned mode = kind | (gameFlags & Timing50Hz ? 4 : 0) | (stageSignals & EndStage ? 8 : 0);
    Vec4 point;
    unsigned result = request(HostFlyHadou, (unsigned)data, mode, (unsigned)gunImpacts, (unsigned)&point);
    if (result & 8) {
        if (kind == BS19) endEnchant(&point);
        playActorSound(0xc38, body);
    }
    if (result & 1) unregisterActor(body);
    if (result & 32) {
        if (kind == BS19) changeEnchant(body->enchantment, EnchantFading);
        else releaseHadou(body->hadou);
    }
    if (result & 2) destroyTask(body);
}
void updateEm10Hadou(void *data) { flyHadou(data, EM10); }
void updateEm23Hadou(void *data) { flyHadou(data, EM23); }
void updateHadouPulse(void *data) { flyHadou(data, BS19); }

static_assert(sizeof(Hadou) == 984 && sizeof(HadouShell) == 72);
Task *createHadou(Vec4 *position) {
    return (Task *)request(HostHadouOrb, (unsigned)position, (unsigned)updateHadou, (unsigned)drawHadou);
}

void releaseHadou(Hadou *effect) { request(HostReleaseHadou, (unsigned)effect); }

void updateHadou(void *data) {
    EffectFrame frame;
    request(HostHadouFrame, (unsigned)data, stageSignals & EndStage ? 0 : (unsigned)&frame, 1);
}

void drawHadou(void *data) {
    EffectFrame frame;
    request(HostHadouFrame, (unsigned)data, (unsigned)&frame);
}

static_assert(sizeof(CharmShot) == 204 && __builtin_offsetof(Actor, buttons) == 824);
static const TaskCallback charmShots[] = {updateSpreadCharm, updateDelayedCharm, updateDivingCharm};
static void castCharm(Actor *actor, int kind, unsigned point, unsigned direction) {
    unsigned scene[] = {(unsigned)charmShots[kind], !!(gameFlags & SplitScreen),
                        !!(gameFlags & Timing50Hz), point, direction};
    auto *shot = (CharmShot *)request(HostCastCharm, (unsigned)actor, kind, (unsigned)scene);
    if (kind) registerActor(shot);
    shot->effect = (FlyingOfuda *)createOfuda(&shot->position, &shot->direction, kind);
}
void shootCharm(Actor *actor, int kind, float heading) {
    castCharm(actor, kind, 0, __builtin_bit_cast(unsigned,heading));
}
void launchCharm(Actor *actor, int kind, Vec4 *origin, Vec4 *direction) {
    castCharm(actor, kind, (unsigned)origin, (unsigned)direction);
}
static void stepCharm(void *data, unsigned kind) {
    auto *p = (CharmShot *)data;
    unsigned result = request(HostStepCharmShot, (unsigned)p, kind,
                              !!(gameFlags & SplitScreen), !!(stageSignals & EndStage));
    if (result & 1) registerActor(p);
    if (result & 2) playActorSound(0xc38, p);
    if (result & 4) unregisterActor(p);
    if (result & 8) destroyTask(p);
}
void updateSpreadCharm(void *task) { stepCharm(task, CharmSpread); }
void updateDelayedCharm(void *task) { stepCharm(task, CharmDelayed); }
void updateDivingCharm(void *task) { stepCharm(task, CharmDive); }

namespace {
enum Spell { Ring = 3, Rock, Curve, Quake, Poison };
const TaskCallback spellCallbacks[] = {
    updateIceShot, updateThunderStrike, updateRockWave, updateThunderRing,
    updateRockStrike, updateCurvingRocks, updateQuakePulse, updatePoisonPulse
};
void spell(unsigned kind, Actor *actor, AttackPulse *current, float angle) {
    struct {
        const TaskCallback *callbacks;
        unsigned pal, end;
        AttackPulse *spawn;
        Vec4 point;
    } scene{spellCallbacks, !!(gameFlags & Timing50Hz), !!(stageSignals & EndStage)};
    unsigned result;
    if (actor) {
        result = request(HostCastSpell, (unsigned)actor, kind, __builtin_bit_cast(unsigned, angle), (unsigned)&scene);
    } else {
        result = request(HostStepSpell, (unsigned)current, kind, 0, (unsigned)&scene);
        if (result & 0x300) {
            if (result & 0x100) playActorSound(0xd84, current);
            if (result & 0x200) {
                playActorSound(0xd85, current);
                shakeCamera(-1, 1, 0, &current->position);
            }
            result = request(HostStepSpell, (unsigned)current, kind, 1, (unsigned)&scene);
        }
    }
    if (result & 4) registerActor(scene.spawn);
    if (result & 8) {
        Vec4 initial{};
        scene.spawn->ice = createIceEffect(&scene.spawn->position, &initial);
    }
    if (result & 16) shatterIce(current->ice);
    if (result & 32) createRock(&scene.point);
    if (result & 64) createMagicCircle(&scene.point);
    if (result & 128) request(HostStartMagicSpark,(unsigned)&scene.point);
    if (result & 1) unregisterActor(current);
    if (result & 2) destroyTask(current);
}
}
void castBs00Spell(Actor *a, int kind, float heading) { spell(kind, a, nullptr, heading); }
void createThunderRing(Actor *a) { spell(Ring, a, nullptr, 0); }
void createCurvingRocks(Actor *a, float heading) { spell(Curve, a, nullptr, heading); }
void createQuakePulse(Actor *a) { spell(Quake, a, nullptr, 0); }
void launchPoison(Actor *a) { spell(Poison, a, nullptr, 0); }
void updateIceShot(void *p) { spell(IceShot, nullptr, (AttackPulse *)p, 0); }
void updateThunderStrike(void *p) { spell(ThunderStrike, nullptr, (AttackPulse *)p, 0); }
void updateRockWave(void *p) { spell(RockWave, nullptr, (AttackPulse *)p, 0); }
void updateThunderRing(void *p) { spell(Ring, nullptr, (AttackPulse *)p, 0); }
void updateRockStrike(void *p) { spell(Rock, nullptr, (AttackPulse *)p, 0); }
void updateCurvingRocks(void *p) { spell(Curve, nullptr, (AttackPulse *)p, 0); }
void updateQuakePulse(void *p) { spell(Quake, nullptr, (AttackPulse *)p, 0); }
void updatePoisonPulse(void *p) { spell(Poison, nullptr, (AttackPulse *)p, 0); }

#include "ectoplasm.h"
#include "siki_trail.h"
static_assert(sizeof(SikiTrail) == 2304 && sizeof(Ectoplasm) == 2524);

static void spiritFrame(void *data, bool trail, bool update) {
    EffectFrame frame;
    request(HostSpiritFrame, (unsigned)data, (unsigned)&frame, trail,
            update ? 1 | (stageSignals & EndStage ? 2 : 0) : 0);
}
void updateEctoplasm(void *data) { spiritFrame(data, false, true); }
void drawEctoplasm(void *data) { spiritFrame(data, false, false); }
void updateSikiTrail(void *data) { spiritFrame(data, true, true); }
void drawSikiTrail(void *data) { spiritFrame(data, true, false); }

#include "cut_wave.h"
#include "spout.h"

static_assert(sizeof(CutWave)==5524 && sizeof(RisingRock)==2824 && sizeof(Spout)==1952);
static_assert(__builtin_offsetof(Spout,dim)==62);
Task *createRock(Vec4 *position){
    return (Task*)request(HostStartRock,(unsigned)position);
}
Task *createSpout(Vec4 *position,float size,unsigned first,unsigned second){
    return (Task*)request(HostStartSpout,(unsigned)position,__builtin_bit_cast(unsigned,size),first,second);
}

#include "magic_spark.h"

static_assert(sizeof(MagicSpark)==3556 && sizeof(MagicCircle)==216 && sizeof(SparkSmoke)==1344);
Task *createMagicSpark(ModelLighting *model) {
    return (Task *)request(HostStartMagicSpark,(unsigned)&model->position);
}
MagicCircle *createMagicCircle(const Vec4 *point) {
    return (MagicCircle *)request(HostStartMagicCircle,(unsigned)point);
}

#include "fire_burst.h"
#include "appear.h"

static_assert(sizeof(Appearance)==592 && sizeof(BurstFire)==1072 && sizeof(BurstSmoke)==1340 && sizeof(BurstSparks)==1508);
void createFireBurst(Vec4 *position) {request(HostStartFireBurst,(unsigned)position);}
