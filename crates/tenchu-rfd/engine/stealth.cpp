#include "actor_contact.h"
#include "actor_fall.h"
#include "frame_effects.h"
#include "model.h"
#include "projection.h"
#include "results.h"

#include "host.h"
#include "actor_events.h"
#include "enemy.h"
#include "screen.h"
#include "stealth.h"
#include "stage_collision.h"
#include "scene_actor.h"
#include "environment.h"

static ActorFrameEvent scripts[36][20];

static void victim(Actor *actor, unsigned direction) {
    unsigned clip = request(HostVictimClip, (unsigned)actor, direction, (unsigned)scripts, sizeof(scripts));
    if (clip) playSharedAnimation(actor, clip, 0);
    stepStealthVictim(actor);
}

void frontStealthVictim(Actor *actor) { victim(actor, 0); }
void rearStealthVictim(Actor *actor) { victim(actor, 1); }
void leftStealthVictim(Actor *actor) { victim(actor, 2); }
void rightStealthVictim(Actor *actor) { victim(actor, 3); }
void airStealthVictim(Actor *actor) { victim(actor, 4); }
void acrossStepVictim(Actor *actor) { victim(actor, 5); }

void stepStealthVictim(Actor *actor) {
    if (request(HostStepVictim, (unsigned)actor, gameFlags & Timing50Hz))
        clearAttachmentHighlight(actor->attachment);
    playFrameEvents(actor, actor->events);
}

static_assert(__builtin_offsetof(Actor, events) == 1216);
static_assert(__builtin_offsetof(Actor, alertState) == 1224);
static_assert(__builtin_offsetof(Actor, targetDistance) == 1264);
static_assert(__builtin_offsetof(Actor, stealth.other) == 1760);

void pairActors(Actor *attacker, Actor *victim) {
    request(HostLinkActors, (unsigned)attacker, (unsigned)victim);
}

void unpairActors(Actor *actor) {
    request(HostLinkActors, (unsigned)actor);
}

static void attack(Actor *actor, unsigned direction) {
    switch (request(HostStealthEntry, (unsigned)actor, direction, (unsigned)scripts, (unsigned)idleActor)) {
    case 1:
        createStealthNeedle(actor, 5);
        blendModelChannel(&actor->lighting, 2, 4, 10);
        break;
    case 2: playFrameEvents(actor, actor->events); break;
    }
    if (direction == 4) stepAirStealth(actor);
    else stepGroundStealth(actor);
}
void frontStealth(Actor *actor) { attack(actor, 0); }
void rearStealth(Actor *actor) { attack(actor, 1); }
void leftStealth(Actor *actor) { attack(actor, 2); }
void rightStealth(Actor *actor) { attack(actor, 3); }
void airStealth(Actor *actor) { attack(actor, 4); }

static_assert(__builtin_offsetof(Actor, partner) == 1180);
static_assert(__builtin_offsetof(Actor, pairedAction) == 1184);
static_assert(__builtin_offsetof(Actor, landingBlend) == 913);
static_assert(__builtin_offsetof(Actor, viewHeading) == 1188);
static_assert(__builtin_offsetof(Actor, preAction) == 776);
static_assert(__builtin_offsetof(Actor, postAction) == 784);
static_assert(__builtin_offsetof(Actor, stealth.animation) == 1768);
static_assert(__builtin_offsetof(Actor, stealth.finishAnimation) == 1772);
static_assert(__builtin_offsetof(Actor, stealth.restoreHeading) == 1776);
static_assert(__builtin_offsetof(Actor, stealth.turn) == 1788);
static_assert(__builtin_offsetof(ActorType, character) == 0);

void oppositeMotionOffset(Actor *actor, int animation, float *x, float *z) {
    struct {
        ModelResource *resources;
        ApiMatrix *basis;
        float x, z;
    } sample{modelResources, &projection};
    request(HostOppositeMotion, (unsigned)actor, animation, (unsigned)&sample);
    *x = sample.x;
    *z = sample.z;
}

namespace {
void follow(Actor *actor, Service service) {
    struct {
        ModelResource *resources;
        const ModelFiles *files;
        ApiMatrix *basis;
        MissionStats *stats;
        ActorAction idle, skip;
        ActorFrameEvent *scripts;
        unsigned pal;
        void *index;
    } world{modelResources, modelFiles, &projection, missionStats, idleActor, finishSkippedStealth,
            scripts[0], gameFlags & Timing50Hz, &((CollisionWork *)spriteBuffer)->best[0].index};
    unsigned resume = 0;
    for (;;) {
        resume = request(service, (unsigned)actor, (unsigned)&world, resume);
        switch (resume) {
        case 0: return;
        case 1: splashActorEffect(actor, 2); playFootstep(actor, 7); break;
        case 2: playFrameEvents(actor, actor->events); break;
        case 3: playFrameEvents(actor, landingEvents); break;
        case 4: createStealthNeedle(actor, 5); break;
        case 5: drawScreenQuad(0xffffff, 0x40808080, 1, 1); return;
        default:
            if (resume < (unsigned)scripts || resume - (unsigned)scripts >= sizeof(scripts))
                fail("Invalid stealth event list", resume);
            playFrameEvents(actor, (ActorFrameEvent *)resume);
            return;
        }
    }
}
}

void stepGroundStealth(Actor *actor) { follow(actor, HostGroundStealth); }
void stepAirStealth(Actor *actor) { follow(actor, HostAirStealth); }
void ayameAirStealth(Actor *actor) { follow(actor, HostAyameAir); }
void tesshuAirStealth(Actor *actor) { follow(actor, HostTesshuAir); }
void acrossStepStealth(Actor *actor) { follow(actor, HostStepStealth); }
void finishSkippedStealth(Actor *actor) { follow(actor, HostStealthRecovery); }

static_assert(__builtin_offsetof(Actor, pressedButtons) == 832);
static_assert(__builtin_offsetof(Actor, buttons) == 824);
static_assert(__builtin_offsetof(Actor, appearanceTimer) == 906);
static_assert(__builtin_offsetof(Actor, speedDecay) == 884);
static_assert(__builtin_offsetof(Actor, stealth.heading) == 1780);
static_assert(__builtin_offsetof(Actor, stealthFlash) == 1212);
static_assert(__builtin_offsetof(Actor, unpairFrame) == 1212);
static_assert(sizeof(MissionStats) == 28 && __builtin_offsetof(MissionStats, stealthKills) == 8);

namespace {
struct Conditions {
    unsigned stage, split;
    Actor *first;
    unsigned alert;
    void *index;
    Conditions() : stage(currentStage), split(gameFlags & SplitScreen), first(playerActors[0]),
                   alert(stageActors.alertLevel), index(&((CollisionWork *)spriteBuffer)->best[0].index) {}
};
struct Players {
    Actor *actors[2]{playerActors[0], playerActors[1]};
    float *before = healthBeforeChange;
    float *after = healthAfterChange;
};
}

int stealthModelClass(Actor *actor) {
    Conditions world;
    return request(HostStealthClass, (unsigned)actor, (unsigned)&world);
}
int prepareStealthVictim(Actor *victim, int action, Actor *actor) {
    return request(HostPrepareVictim, (unsigned)victim, action, (unsigned)actor, (unsigned)playerStatus);
}

Actor *tryStealthAttack(Actor *actor, Actor **targets, int count) {
    struct {
        Conditions conditions;
        unsigned short *status = playerStatus;
        unsigned *timer = &timerFlags;
        TaskCallback callback = updateStealthEffect;
        unsigned action = 0, gauge = 0;
    } setup;
    auto *victim = (Actor *)request(HostSelectVictim, (unsigned)actor, (unsigned)targets, count, (unsigned)&setup);
    if (victim && !tryJointKill(actor, victim))
        request(HostSoloStealth, (unsigned)actor, (unsigned)victim, (unsigned)&setup);
    return victim;
}

void healAttacker(Actor *actor, float amount) {
    Players players;
    request(HostHealAttacker, (unsigned)actor, __builtin_bit_cast(unsigned, amount), (unsigned)&players);
}
void destroyOnStageEnd(void *task) {
    if (stageSignals & EndStage) destroyTask((Task *)task);
}
void updateStealthEffect(void *task) {
    struct {
        Players players;
        ModelResource *resources;
        const ModelFiles *files;
        unsigned split, end;
        unsigned *screen, *blend, *timer;
        TaskCallback alternate;
    } world{{}, modelResources, modelFiles, gameFlags & SplitScreen, stageSignals & EndStage,
            &screenEffects, &frameBlend, &timerFlags, destroyOnStageEnd};
    auto *effect = (StealthEffect *)task;
    unsigned resume = 0;
    for (;;) {
        resume = request(HostStealthEffect, (unsigned)effect, (unsigned)&world, resume);
        switch (resume) {
        case 0: return;
        case 1: setEnvironment(currentStage); break;
        case 2: addStealthGauge(effect->gauge, effect->attacker->playerIndex); break;
        case 3: drawScreenQuad(0xffffff, 0x40808080, 1, 1); return;
        default: fail("Invalid stealth effect", resume);
        }
    }
}

static_assert(sizeof(StealthEffect) == 60 && __builtin_offsetof(StealthEffect, phase) == 48);
static_assert(__builtin_offsetof(Actor, previousHealth) == 84);
static_assert(__builtin_offsetof(ActorAttachment, id) == 164);
static_assert(__builtin_offsetof(ActorType, animations) == 28);
static_assert(__builtin_offsetof(ActorType, appearance) == 1);
static_assert(__builtin_offsetof(ModelLighting, modelId) == 216);
static_assert(__builtin_offsetof(ModelLighting, lookYaw) == 104);
