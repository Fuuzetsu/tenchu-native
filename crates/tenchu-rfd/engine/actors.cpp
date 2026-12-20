// Project the fields used by the remaining actor, animation and stage callbacks.
#include "host.h"
#include "effects.h"
#include "equipment.h"
#include "kumihimo.h"
#include "puppet.h"
#include "sinm.h"
#include "character.h"
#include "continue.h"
#include "results.h"
#include "screen.h"
#include "stage.h"
#include "stage_transition.h"

unsigned short playerStatus[2], areaFadeFrames, areaChangeIndex;
unsigned controlLocks, stageSignals;
Actor *defeatSource;
signed char stageEventIndex;

void assignActorSerial(CollisionBody *actor) { actor->serial = request(HostActorSerial); }
int isPlayerActor(Actor *actor) { return actor->playerIndex <= 1; }
int actorFacing(Actor *actor) {
    return actor ? request(HostActorFacing, __builtin_bit_cast(unsigned, actor->rotation.y)) : 5;
}
void blockActorEvents() { request(HostActorBlock, 1); }
void allowActorEvents() { request(HostActorBlock, -1); }
void clearActorStatusBit0(Actor *actor) { actor->statusFlags &= ~1; }
void requestActorAction(Actor *actor, short flags) { if (actor) actor->requests |= flags; }
unsigned actorState(Actor *actor) { return actor->stateFlags; }
int stage9Phase() {
    return missionStats[0].character == Rikimaru && currentStage == 9 ? stageEventIndex : 0;
}
int inStage9FinalPhase(Actor *actor) { return isPlayerActor(actor) && stage9Phase() == 4; }

unsigned char actorEffect(Actor *actor) { return actor->effectFlags & 3; }
int actorEffectLevel(Actor *actor) {
    return request(HostActorLevel, actor->stateFlags, actor->statusFlags);
}

int updateActorTimers(Actor *a) {
    int player = a->playerIndex;
    struct {
        unsigned state;
        float health;
        short effect, delay, strength, appearance, fade, gold, enrage, grab, damage;
        unsigned short player;
        unsigned char status, effects;
        unsigned short flash;
    } t = {
        a->stateFlags, a->health, a->effectTimer, a->effectDelay, a->strengthTime, a->appearanceTimer,
        a->fadeTimer, a->goldTime, a->enrageTime, a->grabGrace, a->damageGrace,
        (unsigned short)(player < 2 ? playerStatus[player] : 0), a->statusFlags, a->effectFlags, 0
    };
    static_assert(sizeof(t) == 32);
    unsigned actions = request(HostActorTimers, (unsigned)&t, gameFlags & Timing50Hz);
    if (player < 2) playerStatus[player] = t.player;
    a->effectTimer = t.effect;
    a->effectFlags = t.effects;
    if (actions & 1) a->effectSource = nullptr;
    a->effectDelay = t.delay;
    a->strengthTime = t.strength;
    if (actions & 2) ((PowerAura *)a->goldAura)->life = 0;
    a->goldTime = t.gold;
    if (actions & 4) {
        spawnChangeEffect(&a->lighting.position, t.flash);
        a->lighting.flags |= 0x1000;
    }
    if (actions & 8) setActorAppearance(&a->lighting, a->type->appearance);
    if (actions & 16) {
        a->lighting.flags &= ~0x20000;
        spawnChangeEffect(&a->lighting.position, t.flash);
    }
    if (actions & 32) a->lighting.flags |= 0x20000;
    a->appearanceTimer = t.appearance;
    a->fadeTimer = t.fade;
    a->statusFlags = t.status;
    a->enrageTime = t.enrage;
    a->grabGrace = t.grab;
    a->damageGrace = t.damage;
    return 0;
}

void clearActorEffect(Actor *actor) { request(HostActorClear, (unsigned)actor, (unsigned)playerStatus); }
static_assert(__builtin_offsetof(Actor, effectFlags) == 1366);
static_assert(__builtin_offsetof(Actor, effectTimer) == 900);
static_assert(__builtin_offsetof(Actor, effectSource) == 920);

int actorBusy(Actor *actor) { return actor ? request(HostActorBusy, (unsigned)actor) : 2; }
int eventEligibility(Actor *actor) { return actor ? request(HostActorEligibility, (unsigned)actor) : 0; }
int beginActorEvent(Actor *actor) {
    if (eventEligibility(actor) != 1) return 0;
    actor->flags |= ActorInEvent;
    clearActorEffect(actor);
    controlLocks |= 9;
    return 1;
}

int defeatState(Actor *actor) {
    return request(HostActorDefeat, (unsigned)actor, (unsigned)&defeatSource);
}

int beginAreaTransition(int frames, unsigned short index, unsigned short flags) {
    if (!playerActors[0] || !request(HostActorAreaTransition, (unsigned)playerActors[0], missionFlags)) return 0;
    startFade(frames, ToBlack);
    missionFlags |= ReplaceStageAreas;
    areaFadeFrames = frames;
    stageEventFlags |= flags;
    areaChangeIndex = index;
    setPlayerControlLock(1);
    timerFlags |= 1;
    gameFlags |= 0x1000000;
    return 1;
}

int stage2DefeatPending() { return request(HostStageDefeatPending, (unsigned)&stageActors); }

static void stepCord(void *data, bool update) {
    EffectFrame frame;
    request(HostStepCord, (unsigned)data, (unsigned)&frame, update ? (unsigned)redrawCord : 0, stageSignals & EndStage);
}
void updateVerticalCord(void *data) { stepCord(data, true); }
void updateAngledCord(void *data) { stepCord(data, true); }
void redrawCord(void *data) { stepCord(data, false); }

static_assert(sizeof(PuppetManager) == 92 && sizeof(PuppetEffect) == 268 && sizeof(PuppetHandle) == 60);
PuppetManager *puppetManager;

PuppetManager *initPuppets() {
    puppetManager = (PuppetManager *)request(HostStartPuppets, (unsigned)updatePuppets);
    return puppetManager;
}
void updatePuppets(void *data) {
    request(HostStepPuppets, (unsigned)data, (unsigned)&puppetManager, stageSignals & EndStage);
}

void applyTimedEffect(Actor *actor, short duration, short delay, unsigned char flags, Actor *source) {
    struct {
        TaskCallback step, draw;
        PuppetManager *manager;
        Actor *source;
        int duration, delay;
        unsigned flags, pal;
    } setup{updatePuppet, drawPuppet, puppetManager, source, duration, delay, flags, gameFlags & Timing50Hz};
    request(HostApplyTimedEffect, (unsigned)actor, (unsigned)&setup);
}
Task *createPuppet(ModelLighting *model, float *health, short duration) {
    TaskCallback callbacks[] = {updatePuppet, drawPuppet};
    return (Task *)request(HostStartPuppet, (unsigned)model, (unsigned)health, duration, (unsigned)callbacks);
}
Task *createHandle(Vec4 *point) {
    return (Task *)request(HostStartPuppetHandle, (unsigned)point, (unsigned)updateHandle, (unsigned)drawHandle);
}
static void puppet(Service service, void *data, bool update) {
    EffectFrame frame;
    request(service, (unsigned)data, (unsigned)&frame, update, stageSignals & EndStage);
}
void updatePuppet(void *data) { puppet(HostStepPuppet, data, true); }
void drawPuppet(void *data) { puppet(HostStepPuppet, data, false); }
void updateHandle(void *data) { puppet(HostStepPuppetHandle, data, true); }
void drawHandle(void *data) { puppet(HostStepPuppetHandle, data, false); }
