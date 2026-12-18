#include "host.h"
#include "actor_events.h"
#include "enemy.h"
#include "screen.h"
#include "stealth.h"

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
