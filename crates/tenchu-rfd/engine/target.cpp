#include "host.h"
#include "actor_fall.h"
#include "attack_target.h"
#include "body_list.h"
#include "character.h"
#include "enemy.h"
#include "item_use.h"
#include "knockdown.h"
#include "save.h"
#include "screen.h"
#include "stealth.h"

namespace {
unsigned bits(float value) { return __builtin_bit_cast(unsigned, value); }
}

float headingFromOffset(float x, float z) {
    return __builtin_bit_cast(float, request(HostOffsetHeading, bits(x), bits(z)));
}
float headingTo(float x, float z, float fromX, float fromZ) {
    return headingFromOffset(x - fromX, z - fromZ);
}

void turnAimNegative(Actor *a) { request(HostStepAim, (unsigned)a, 0, (unsigned)idleActor); }
void turnAimPositive(Actor *a) { request(HostStepAim, (unsigned)a, 1, (unsigned)idleActor); }
int turnToAim(Actor *a) {
    return request(HostStartAim, (unsigned)a, (unsigned)turnAimNegative, (unsigned)turnAimPositive);
}
void approachEnemyHeading(Actor *a, float limit) {
    request(HostAimEnemy, (unsigned)a, (unsigned)a->enemyTarget, bits(limit), gameFlags & Timing50Hz);
}
Actor *findGetUpTarget(Actor *a) {
    return (Actor *)request(HostGetUpTarget, (unsigned)a, currentStage);
}
void faceGetUpTarget(Actor *a, Actor *target, float step) {
    request(HostFaceTarget, (unsigned)a, (unsigned)target, bits(step), gameFlags & Timing50Hz);
}
void updatePlayerLockOn(Actor *a) {
    request(HostUpdateLock, (unsigned)a, currentStage, stageActors.alertLevel);
}
int turnToLockTarget(Actor *a, float rate) {
    return request(HostTurnLock, (unsigned)a, bits(rate), gameFlags & Timing50Hz);
}
int aimAtLockTarget(Actor *a, float tolerance, float *heading, const Vec4 *origin) {
    return request(HostWarpAim, (unsigned)a, bits(tolerance), (unsigned)heading, (unsigned)origin);
}

void turnAttackPositive(Actor *a) {
    request(HostTurnAttack, (unsigned)a, 1, gameFlags & Timing50Hz, (unsigned)idleActor);
}
void turnAttackNegative(Actor *a) {
    request(HostTurnAttack, (unsigned)a, 0, gameFlags & Timing50Hz, (unsigned)idleActor);
}
void turnTowardStick(Actor *a, float limit) {
    request(HostStickTurn, (unsigned)a, bits(limit));
}
void checkAttackContact(Actor *a) { request(HostAttackContact, (unsigned)a); }
CollisionBody *findAttackTarget(Actor *a) {
    return (CollisionBody *)request(HostAttackTarget, (unsigned)a, currentStage);
}
void aimPlayerAttack(Actor *a) {
    request(HostAttackTarget, (unsigned)a, currentStage,
            (unsigned)turnAttackNegative, (unsigned)turnAttackPositive);
}

Actor *tryAirStealthAttack(Actor *a) {
    if (!request(HostAirAttack, (unsigned)a, currentStage, gameSave.data.settings[0],
                 gameFlags & SplitScreen)) return nullptr;
    return tryStealthAttack(a, (Actor **)actorBodies, actorBodyCount);
}
int proneTargetAhead(Actor *a) { return request(HostProneAttack, (unsigned)a); }
int tryJumpAttack(Actor *a) {
    return isPlayerActor(a) && (tryAirStealthAttack(a) || request(HostProneAttack, (unsigned)a, 1));
}
Actor *findWallTarget(Actor *a, float heading) {
    return (Actor *)request(HostWallTarget, (unsigned)a, currentStage, bits(heading));
}
int tryWallKick(Actor *a) {
    return prepareWallKick(a) && request(HostStartKick, (unsigned)a, (unsigned)idleActor);
}

static_assert(__builtin_offsetof(Actor, attack.target) == 1744);
static_assert(__builtin_offsetof(Actor, turnGoal) == 860);
static_assert(__builtin_offsetof(Actor, lockPhase) == 932);
static_assert(__builtin_offsetof(Actor, lockTarget) == 1156);
static_assert(__builtin_offsetof(Actor, stickHeading) == 836);
static_assert(__builtin_offsetof(Actor, contact) == 140);
static_assert(__builtin_offsetof(Actor, postAction) == 784);
