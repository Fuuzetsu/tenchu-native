#include "host.h"
#include "body_list.h"
#include "enemy.h"
#include "item_use.h"
#include "stage.h"
#include "projection.h"
#include "screen.h"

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
