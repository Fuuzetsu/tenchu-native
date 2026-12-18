#include "host.h"
#include "actor_events.h"
#include "enemy.h"
#include "screen.h"
#include "stealth.h"

static void victim(Actor *actor, unsigned direction) {
    static ActorFrameEvent scripts[18][20];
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
