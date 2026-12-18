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

ActorFrameEvent wallKickEvents[4];
void initializeJumpEvents() {
    request(HostWallKickEvents, (unsigned)wallKickEvents);
}

int tryWallKick(Actor *actor) {
    return request(HostStartKick, (unsigned)actor, (unsigned)activeSkills,
                   currentStage, (unsigned)idleActor);
}

void wallKickAction(Actor *actor) {
    struct {
        ModelResource *resources;
        const ModelFiles *files;
        ApiMatrix *basis;
        ActorAction idle;
        unsigned pal, finalPhase, codes;
        unsigned short gauge[2];
        Vec4 old;
    } world{modelResources, modelFiles, &projection, idleActor, gameFlags & Timing50Hz,
            (unsigned)inStage9FinalPhase(actor), inputCodes,
            {missionStats[0].stealthGauge, missionStats[1].stealthGauge}, {}};
    static_assert(sizeof(world) == 48);
    unsigned resume = 0;
    for (;;) {
        resume = request(HostStepKick, (unsigned)actor, (unsigned)&world, resume);
        switch (resume) {
        case 0: return;
        case 1: correctActorCeiling(actor, &world.old, 1); break;
        case 2: playFrameEvents(actor, wallKickEvents); break;
        case 3: playActorSound(24, actor); break;
        case 4: playActorVoice(actor, 17); break;
        case 5: shakeCamera(-1, 1, 0, &actor->stagePosition); break;
        case 6: playFootstep(actor, 7); return;
        case 7: dustyJointEffect(actor, 3); break;
        default: fail("Invalid wall kick", resume);
        }
    }
}

static_assert(__builtin_offsetof(Actor, wallKick) == 1744 && sizeof(WallKickMotion) == 80);
static_assert(__builtin_offsetof(Actor, contactNormal) == 744);
static_assert(__builtin_offsetof(Actor, slideSpeed) == 892);
static_assert(__builtin_offsetof(Actor, slideTime) == 1212);
static_assert(__builtin_offsetof(Actor, landingPosition) == 680);
