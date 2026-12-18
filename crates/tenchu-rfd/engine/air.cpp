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
#include "actor_movement.h"
#include "player_motion.h"
#include "stage_collision.h"
#include "wall_cling.h"

extern ApiMatrix boundsTransform;

ActorFrameEvent wallKickEvents[4], landingEvents[3], longFallEvents[3];
ActorFrameEvent wallJumpEvents[7], ledgeGrabEvents[3], ledgeClimbEvents[3], grappleEvents[4];
static ActorFrameEvent strikes[4][13], jumps[6][3], walls[3][8];
static ActorFrameEvent *scripts[] = {
    wallKickEvents, landingEvents, longFallEvents, strikes[0], strikes[1], strikes[2], strikes[3],
    jumps[0], jumps[1], jumps[2], jumps[3], jumps[4], jumps[5],
    wallJumpEvents, walls[0], walls[1], walls[2], ledgeGrabEvents, ledgeClimbEvents, grappleEvents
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
        ActorAction jump, rebound;
        unsigned short *skills;
        unsigned stage;
        void *index;
        ActorFrameEvent *events[17];
    } world{modelResources, modelFiles, &projection, idleActor, gameFlags & Timing50Hz,
            (unsigned)inStage9FinalPhase(actor), inputCodes,
            {missionStats[0].stealthGauge, missionStats[1].stealthGauge}, &boundsTransform,
            levelGrapplePitch, advanceFall, delayFall, gameSave.data.difficulty,
            advanceJump, advanceWallRebound, activeSkills, (unsigned)currentStage,
            &((CollisionWork *)spriteBuffer)->best[0].index, {}};
    memcpy(world.events, scripts, sizeof(world.events));
    static_assert(sizeof(world) == 140);
    unsigned resume = 0, success = 0;
    for (;;) {
        resume = request(service, (unsigned)actor, (unsigned)&world, resume, success);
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
            vibrate(Pulse::HardLanding, actor->playerIndex, 1, 100, 30);
            if (resume == 9) recordNoise(&actor->lighting.position, 4000000.f);
            break;
        case 10:
            if (tryAirStealthAttack(actor) || tryWallKick(actor)) return;
            break;
        case 11: shakeCamera(-1, 1, 0, &actor->lighting.position); break;
        case 12: setModelEffect(&actor->lighting, 0, 0); break;
        case 13: playActorSound(1010, actor); break;
        case 14: success = tryAirStealthAttack(actor) != nullptr; break;
        case 15:
        case 17: success = tryJumpAttack(actor); break;
        case 16: success = tryWallCling(actor, 1, actor->wall.jumpDirection); break;
        default: fail("Invalid airborne action", resume);
        }
    }
}

void updateFallAttachment(Actor *actor) { request(HostFallAttachment, (unsigned)actor); }
void wallKickAction(Actor *actor) { run(actor, HostStepKick); }
void playerFallAction(Actor *actor) { run(actor, HostPlayerFall); }
void enemyFallAction(Actor *actor) { run(actor, HostEnemyFall); }
void airAttack(Actor *actor) { run(actor, HostAirStrike); }

void standingJump(Actor *actor) { run(actor, HostPlayerStand); }
void runningJump(Actor *actor) { run(actor, HostPlayerRun); }
void doubleJump(Actor *actor) { run(actor, HostPlayerDouble); }
void backJump(Actor *actor) { run(actor, HostPlayerBack); }
void flipJump(Actor *actor) { run(actor, HostPlayerFlip); }
void enemyStandingJump(Actor *actor) { run(actor, HostEnemyStand); }
void enemyRunningJump(Actor *actor) { run(actor, HostEnemyRun); }
void enemyDoubleJump(Actor *actor) { run(actor, HostEnemyDouble); }
void enemyBackJump(Actor *actor) { run(actor, HostEnemyBack); }
void enemyFlipJump(Actor *actor) { run(actor, HostEnemyFlip); }
void wallRebound(Actor *actor) { run(actor, HostRebound); }
void wallJumpAction(Actor *actor) { run(actor, HostWallJump); }
void wallJumpLeftAction(Actor *actor) { run(actor, HostWallJumpLeft); }
void wallJumpRightAction(Actor *actor) { run(actor, HostWallJumpRight); }
void wallJumpBackAction(Actor *actor) { run(actor, HostWallJumpBack); }
void sideJump(Actor *actor) { enemyRunningJump(actor); }

void advanceJump(Actor *actor) {
    request(HostJumpMotion, (unsigned)actor, 0, gameFlags & Timing50Hz);
}
void advanceWallRebound(Actor *actor) {
    request(HostJumpMotion, (unsigned)actor, 1, gameFlags & Timing50Hz);
}
int tryDualButtonSkill(Actor *actor) {
    return request(HostDualButtonSkill, (unsigned)actor, (unsigned)activeSkills);
}

static_assert(__builtin_offsetof(Actor, jump.flags) == 1804);
static_assert(__builtin_offsetof(Actor, jump.wallHeading) == 1760);
static_assert(__builtin_offsetof(Actor, launchHeading) == 924);
static_assert(__builtin_offsetof(Actor, cameraSlot) == 936);
static_assert(__builtin_offsetof(Actor, queuedInput) == 1196);
static_assert(__builtin_offsetof(Actor, wall.jumpSpeed) == 1780);
static_assert(__builtin_offsetof(Actor, wall.jumpDirection) == 1784);
static_assert(__builtin_offsetof(Actor, viewHeading) == 1188);
static_assert(__builtin_offsetof(Actor, fall.startHeight) == 1780);
static_assert(__builtin_offsetof(ActorType, eventLists) == 32);
static_assert(__builtin_offsetof(Actor, wallKick) == 1744 && sizeof(WallKickMotion) == 80);
static_assert(__builtin_offsetof(Actor, contactNormal) == 744);
static_assert(__builtin_offsetof(Actor, slideSpeed) == 892);
static_assert(__builtin_offsetof(Actor, slideTime) == 1212);
static_assert(__builtin_offsetof(Actor, landingPosition) == 680);
