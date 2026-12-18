// Project the fields used by the remaining actor, animation and stage callbacks.
#include "host.h"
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

void resetActorLocks() { request(HostActorReset); }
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

static unsigned condition(Actor *a, Service op) {
    struct {
        unsigned state, combat;
        int action;
        float health;
        unsigned paired, revival;
    } c = {a->stateFlags, a->combatFlags, a->action, a->health, a->partner != nullptr, 0};
    if (op != HostActorBusy && !(c.combat & 0x10000000) &&
        (op == HostActorDefeat ? !!(c.state & 0x8000) : c.health < 1.0f))
        c.revival = carriedCount(ItemCodeBase + 22, &a->bag);
    return request(op, (unsigned)&c, missionFlags);
}

int actorBusy(Actor *actor) { return actor ? condition(actor, HostActorBusy) : 2; }
int eventEligibility(Actor *actor) { return actor ? condition(actor, HostActorEligibility) : 0; }
int beginActorEvent(Actor *actor) {
    if (eventEligibility(actor) != 1) return 0;
    actor->flags |= ActorInEvent;
    clearActorEffect(actor);
    controlLocks |= 9;
    return 1;
}

int defeatState(Actor *actor) {
    if (!actor) return 0;
    unsigned result = condition(actor, HostActorDefeat);
    switch (result >> 8) {
    case 1: defeatSource = nullptr; break;
    case 2: defeatSource = actor->lastAttacker == actor ? nullptr : actor->lastAttacker; break;
    }
    return result & 255;
}

int beginAreaTransition(int frames, unsigned short index, unsigned short flags) {
    if (!playerActors[0] || !condition(playerActors[0], HostActorAreaTransition)) return 0;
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

int stage2DefeatPending() {
    struct {
        unsigned flags;
        float health;
        unsigned attacked;
        int category, model;
    } group[6] = {};
    for (int i = 0; i < 6; ++i) {
        auto *actor = stageActors.actors[8 + i];
        if (!actor) continue;
        group[i].flags = actor->flags;
        group[i].health = actor->health;
        if (actor->flags && actor->health < 1.0f && actor->lastAttacker) {
            auto *source = actor->lastAttacker;
            group[i].attacked = 1;
            group[i].category = source->category;
            group[i].model = source->lighting.modelId;
        }
    }
    return request(HostStageDefeatPending, (unsigned)group);
}
