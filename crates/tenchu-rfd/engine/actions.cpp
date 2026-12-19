#include "host.h"
#include "body_list.h"
#include "enemy.h"
#include "item_use.h"
#include "stage.h"
#include "projection.h"
#include "screen.h"
#include "vanish.h"
#include "health_display.h"
#include "stage_callbacks.h"
#include "stage_scenery.h"
#include "continue.h"
#include "controller.h"
#include "actor_events.h"
#include "actor_contact.h"
#include "character.h"
#include "guard.h"
#include "input.h"

void dispatchItemAction(Actor *actor) {
    static const ActorAction handlers[] = {
#define ITEM(id, fn) fn,
#include "item_actions.def"
#undef ITEM
    };
    request(HostBindItemAction, (unsigned)actor, (unsigned)handlers);
    actor->updateAction(actor);
}
void setActorAction(Actor *actor, int action) {
    request(HostSetAction, (unsigned)actor, action);
}
void setActorBehavior(Actor *actor, int behavior) {
    request(HostSetBehavior, (unsigned)actor, behavior);
}
void resetActorAction(Actor *actor, int rate, int alternateRate) {
    int next[3] = {};
    request(HostRestAction, (unsigned)actor, rate, alternateRate, (unsigned)next);
    playActorAnimation(actor, next[0], next[1]);
    setActorAction(actor, next[2]);
}
void finishActorAction(Actor *actor, unsigned short action) {
    auto blend = actor->actionBlends[action];
    resetActorAction(actor, blend.normal, blend.alternate);
}
void setActorAnchors(Actor *actor, int) {
    request(HostSetAnchors, (unsigned)actor, (unsigned)&projection);
}
void releaseActorAnchors(Actor *actor) {
    request(HostReleaseAnchors, (unsigned)actor);
}
void releaseHorizontalAnchors(Actor *actor) {
    request(HostReleaseAnchors, (unsigned)actor, 1);
}
void detachActor(Actor *actor) {
    switch (request(HostActorAttached, (unsigned)actor)) {
    case 1: unregisterPlayer(actor->playerIndex); break;
    case 2: unregisterActor(actor); break;
    }
}
void reattachActor(Actor *actor) {
    switch (request(HostActorAttached, (unsigned)actor, 1)) {
    case 1: registerPlayer(actor, actor->playerIndex); break;
    case 2: registerActor(actor); break;
    }
}

static int drop(Service service, Actor *actor, float speed, float gravity) {
    return request(service, (unsigned)actor, __builtin_bit_cast(unsigned, speed),
                   __builtin_bit_cast(unsigned, gravity), gameFlags & Timing50Hz);
}
void startActorDrop(Actor *actor) { request(HostStartDrop, (unsigned)actor); }
void finishActorDrop(Actor *actor) { request(HostFinishDrop, (unsigned)actor); }
int stepActorDrop(Actor *actor, float speed, float gravity) {
    return drop(HostActorDrop, actor, speed, gravity);
}
int stepJumpDrop(Actor *actor, float speed, float gravity) {
    return drop(HostJumpDrop, actor, speed, gravity);
}
int stepAirAnimation(Actor *actor, float speed, float gravity) {
    return drop(HostAirAnimation, actor, speed, gravity);
}

static_assert(__builtin_offsetof(Actor, phase) == 762);
static_assert(__builtin_offsetof(Actor, phaseFrame) == 764);
static_assert(__builtin_offsetof(Actor, releasePhase) == 766);
static_assert(__builtin_offsetof(Actor, action) == 808);
static_assert(__builtin_offsetof(Actor, previousAction) == 812);
static_assert(__builtin_offsetof(Actor, updateAction) == 780);
static_assert(__builtin_offsetof(Actor, behavior) == 788);
static_assert(__builtin_offsetof(Actor, behaviorPhase) == 1276);
static_assert(__builtin_offsetof(Actor, behaviorFrame) == 1278);
static_assert(__builtin_offsetof(Actor, behaviorId) == 1367);
static_assert(__builtin_offsetof(Actor, previousBehavior) == 1368);
static_assert(__builtin_offsetof(Actor, localAnchor) == 728);
static_assert(__builtin_offsetof(Actor, landingPosition) == 680);
static_assert(__builtin_offsetof(Actor, dropAcceleration) == 880);
static_assert(__builtin_offsetof(Actor, dropSpeed) == 888);
static_assert(__builtin_offsetof(ActorType, actions) == 20);
static_assert(__builtin_offsetof(ActorType, behaviors) == 24);
static_assert(__builtin_offsetof(CollisionBody, bodyType) == 136);

void startForwardOffset(Actor *actor, float distance, float step) {
    request(HostStartOffset, (unsigned)actor, __builtin_bit_cast(unsigned, distance),
            __builtin_bit_cast(unsigned, step));
}
void applyForwardOffset(Actor *actor, Vec4 *point) {
    request(HostForwardOffset, (unsigned)actor, (unsigned)point);
}
void advanceForwardOffset(Actor *actor) {
    request(HostStepOffset, (unsigned)actor, 0, (unsigned)idleActor);
}
void reverseForwardOffset(Actor *actor) {
    request(HostStepOffset, (unsigned)actor, 1, (unsigned)idleActor);
}

static_assert(__builtin_offsetof(Actor, offsetGoal) == 848);
static_assert(__builtin_offsetof(Actor, stickSpeed) == 844);

HealthList pendingHealth, healthLists[2];
HealthFrame healthFrames[PlaybackFrames];
static_assert(sizeof(HealthFrame) == 9 && sizeof(HealthList) == 204);

NativeHealthQueue::NativeHealthQueue()
    : pending(&pendingHealth), lists(healthLists), record(healthFrames + recordingFrame),
      playback(healthFrames + viewPlaybackFrame), players(playerActors), actors(stageActors.actors),
      online(onlineSessionActive()), host(online && isSessionHost()),
      before(healthBeforeChange), after(healthAfterChange), status(playerStatus) {}

static int guard(Actor *actor, CollisionBody *source, bool player) {
    struct {
        ActorAction standby;
        unsigned short *skills;
        unsigned codes, player;
    } setup{standByAction, activeSkills, inputCodes, player};
    int result = request(HostCheckGuard, (unsigned)actor, (unsigned)source, (unsigned)&setup);
    if (result == -1) {
        actor->type->behaviors[7](actor);
        result = request(HostCheckGuard, (unsigned)actor, (unsigned)source, (unsigned)&setup, 1);
    }
    return result;
}
int checkPlayerGuard(Actor *actor, CollisionBody *source) { return guard(actor, source, true); }
int checkEnemyGuard(Actor *actor, CollisionBody *source) { return guard(actor, source, false); }

void deflectAttack(Actor *attacker, Actor *defender) {
    if (unsigned flags = request(HostDeflectAttack, (unsigned)attacker, (unsigned)defender)) {
        applyHitReaction(attacker, defender, flags);
        playActorSound(27, attacker);
    }
    setActorBehavior(attacker, 6);
}

float relativeHitAngle(float x, float z, float heading) {
    auto angle = request(HostRelativeHitAngle, __builtin_bit_cast(unsigned, x),
        __builtin_bit_cast(unsigned, z), __builtin_bit_cast(unsigned, heading));
    return __builtin_bit_cast(float, angle);
}
Actor *attackOwner(CollisionBody *source) {
    return (Actor *)request(HostAttackOwner, (unsigned)source);
}
void recordActorHit(Actor *actor, CollisionBody *source, unsigned flags) {
    NativeHealthQueue queue;
    request(HostRecordActorHit, (unsigned)actor, (unsigned)source, flags, (unsigned)&queue);
}
void applyHitReaction(Actor *actor, CollisionBody *source, unsigned damage) {
    NativeHealthQueue queue;
    request(HostApplyHitReaction, (unsigned)actor, (unsigned)source, damage, (unsigned)&queue);
}

static void health(Service op, Actor *actor = nullptr, unsigned source = 0, int extended = 0, unsigned flags = 0) {
    NativeHealthQueue queue;
    unsigned event[] = {(unsigned)extended, flags};
    request(op, (unsigned)&queue, (unsigned)actor, source, (unsigned)event);
}
void recordHealthDisplay(int player, Actor *actor, int extended, unsigned flags) {
    health(HostRecordHealth, actor, player, extended, flags);
}
void playHealthDisplays() { health(HostPlayHealth); }
void shareHealthDisplays() { health(HostShareHealth); }
void queueHealthDisplay(int player, Actor *actor, int extended, unsigned flags) {
    health(HostQueueHealth, actor, player, extended, flags);
}
void displayActorHealth(Actor *actor, Actor *source, int extended, unsigned flags) {
    health(HostDisplayHealth, actor, (unsigned)source, extended, flags);
}
void clearAttachmentHighlight(ActorAttachment *attachment) {
    request(HostClearHighlight, (unsigned)attachment);
}

int (*stageFallZone)(const Vec4 *, int);
unsigned (*stageActorResponse)(Actor *, Vec4 *, float *);

unsigned fallMap() {
    if (!stageFallZone) return 0;
    if (stageFallZone == stage1FallZone) return 1;
    if (stageFallZone == stage2FallZone) return 2;
    if (stageFallZone == stage4FallZone) return 4;
    if (stageFallZone == stage6FallZone) return 6;
    if (stageFallZone == stage7FallZone) return 7;
    if (stageFallZone == stage8FallZone) return 8;
    if (stageFallZone == stage9FallZone) return 9;
    if (stageFallZone == stage30FallZone) return 30;
    fail("Unknown fall zone", (unsigned)stageFallZone);
}
int inFallZone(const Vec4 *point, int layer) {
    return stageFallZone ? stageFallZone(point, layer) : 0;
}
static_assert(__builtin_offsetof(Actor, stageResponse) == 933);
static_assert(__builtin_offsetof(Actor, areaLayer) == 1348);
static_assert(__builtin_offsetof(Actor, removeRequested) == 1347);
static_assert(__builtin_offsetof(Actor, lastAttacker) == 1168);
static_assert(__builtin_offsetof(Actor, lighting.modelId) == 376);
unsigned enemyLayerMap() {
    return selectEnemyLayer == stage2EnemyLayer ? 2u : selectEnemyLayer == stage9EnemyLayer ? 9u : 0u;
}
int checkStageResponse(Actor *actor) {
    struct {
        unsigned layer, fall, castle;
        int room;
        int *zones;
        unsigned *effects;
    } area{enemyLayerMap(),
           fallMap(), stageActorResponse == stage7ActorResponse, currentArea, stage7ZoneState, &stageEffectFlags};
    unsigned result = request(HostCheckResponse, (unsigned)actor, (unsigned)&area);
    if (result & 4) setPlayerControlLock(1);
    if (result & 8) detachActor(actor);
    return result & 1;
}
int updateFallingActor(Actor *actor) {
    struct {
        float *before, *after;
        short *counts;
        HealthList *pending;
        unsigned split;
    } scene{healthBeforeChange, healthAfterChange, &stageActors.activeEnemies, &pendingHealth, gameFlags & SplitScreen};
    unsigned resume = 0;
    for (;;) {
        resume = request(HostFallingActor, (unsigned)actor, (unsigned)&scene, resume);
        switch (resume) {
        case 0:
        case 1: return resume;
        case 2: playActorVoice(actor, 12); break;
        case 3: createDeathAura(&actor->lighting); break;
        default: fail("Invalid fall event", resume);
        }
    }
}
