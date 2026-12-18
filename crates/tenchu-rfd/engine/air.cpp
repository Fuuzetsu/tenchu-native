#include "host.h"
#include "actor_events.h"
#include "actor_fall.h"
#include "camera_control.h"
#include "character.h"
#include "enemy.h"
#include "frame_effects.h"
#include "item_use.h"
#include "model.h"
#include "projection.h"
#include "results.h"
#include "screen.h"
#include "save.h"

extern ApiMatrix boundsTransform;

ActorFrameEvent wallKickEvents[4], landingEvents[3], longFallEvents[3];
static ActorFrameEvent strikes[4][13];
static ActorFrameEvent *scripts[] = {
    wallKickEvents, landingEvents, longFallEvents, strikes[0], strikes[1], strikes[2], strikes[3]
};
void initializeJumpEvents() {
    request(HostAirEvents, (unsigned)scripts);
}

int tryWallKick(Actor *actor) {
    return request(HostStartKick, (unsigned)actor, (unsigned)activeSkills,
                   currentStage, (unsigned)idleActor);
}

static void run(Actor *actor, Service service) {
    struct {
        ModelResource *resources;
        const ModelFiles *files;
        ApiMatrix *basis;
        ActorAction idle;
        unsigned pal, finalPhase, codes;
        unsigned short gauge[2];
        ApiMatrix *bounds;
        ActorAction level, advance, delay;
        unsigned difficulty;
        ActorFrameEvent *events[7];
    } world{modelResources, modelFiles, &projection, idleActor, gameFlags & Timing50Hz,
            (unsigned)inStage9FinalPhase(actor), inputCodes,
            {missionStats[0].stealthGauge, missionStats[1].stealthGauge}, &boundsTransform,
            levelGrapplePitch, advanceFall, delayFall, gameSave.data.difficulty, {}};
    memcpy(world.events, scripts, sizeof(scripts));
    static_assert(sizeof(world) == 80);
    unsigned resume = 0;
    for (;;) {
        resume = request(service, (unsigned)actor, (unsigned)&world, resume);
        switch (resume) {
        case 0: return;
        case 1: playFrameEvents(actor, actor->events); break;
        case 2: playFrameEvents(actor, wallKickEvents); break;
        case 3: playActorSound(24, actor); break;
        case 4: playActorVoice(actor, 17); break;
        case 5: shakeCamera(-1, 1, 0, &actor->stagePosition); break;
        case 6: playFootstep(actor, 7); return;
        case 7: dustyJointEffect(actor, 3); break;
        case 8:
        case 9:
            vibrate(actor->playerIndex, 1, 100, 30);
            if (resume == 9) recordNoise(&actor->lighting.position, 4000000.f);
            break;
        case 10:
            if (tryAirStealthAttack(actor) || tryWallKick(actor)) return;
            break;
        case 11: shakeCamera(-1, 1, 0, &actor->lighting.position); break;
        case 12: setModelEffect(&actor->lighting, 0, 0); break;
        default: fail("Invalid airborne action", resume);
        }
    }
}

void updateFallAttachment(Actor *actor) { request(HostFallAttachment, (unsigned)actor); }
void wallKickAction(Actor *actor) { run(actor, HostStepKick); }
void playerFallAction(Actor *actor) { run(actor, HostPlayerFall); }
void enemyFallAction(Actor *actor) { run(actor, HostEnemyFall); }
void airAttack(Actor *actor) { run(actor, HostAirStrike); }

static_assert(__builtin_offsetof(Actor, fall.startHeight) == 1780);
static_assert(__builtin_offsetof(ActorType, eventLists) == 32);
static_assert(__builtin_offsetof(Actor, wallKick) == 1744 && sizeof(WallKickMotion) == 80);
static_assert(__builtin_offsetof(Actor, contactNormal) == 744);
static_assert(__builtin_offsetof(Actor, slideSpeed) == 892);
static_assert(__builtin_offsetof(Actor, slideTime) == 1212);
static_assert(__builtin_offsetof(Actor, landingPosition) == 680);
