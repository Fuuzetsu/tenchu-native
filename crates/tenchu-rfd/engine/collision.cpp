// The remaining prop and floor tasks refer to faces by archive address.
#include "host.h"
#include "body_list.h"
#include "actor_contact.h"
#include "stage_collision.h"
#include "native_tools.h"
#include "stage.h"
#include "actor_terrain.h"
#include "actor_fall.h"
#include "item_use.h"
#include "item_actions.h"
#include "stage_maps.h"
#include "ledge.h"
#include "math_api.h"
#include "screen.h"
#include "block_pool.h"
#include "resource.h"

extern ApiMatrix boundsTransform;

static_assert(sizeof(StageTriangle) == 80 && sizeof(CollisionResult) == 240 && sizeof(StageHit) == 32);

void *collisionData;
short collisionGroupCount;
unsigned *collisionGroups;
static signed char ready;
static struct { int offset, size; } span;

void beginCollisionLoad(short stage) {
    request(HostBeginCollision, stage, (unsigned)&span);
}
void releaseCollision() {
    if (collisionData) resourcePool.release(&collisionData);
    collisionData = collisionGroups = nullptr;
    collisionGroupCount = 0;
    request(HostReleaseCollision);
}
int loadCollision() {
    int result = request(HostLoadCollision, (unsigned)collisionData, ready,
                         (unsigned)&collisionGroups, (unsigned)&collisionGroupCount);
    if (result == 1) {
        resourcePool.allocate(&collisionData, span.size);
        readResource("\\STG\\BOH.BIN;1", collisionData, span.offset, span.size, &ready);
    }
    return result == 2;
}

enum Search { Both, Nearest, First, Collect, ContactBits };
struct Trace {
    Vec4 origin, delta;
    float radius;
    unsigned mask, exclude;
    int mode, strict, capacity, count;
};
static_assert(sizeof(Trace) == 60);

static unsigned hitIndex() {
    return (unsigned)&((CollisionWork *)spriteBuffer)->best[0].index;
}
int checkBladeClash(Actor *actor) {
    return request(HostCheckBladeClash, (unsigned)actor, (unsigned)actorBodies, actorBodyCount, hitIndex());
}

static_assert(__builtin_offsetof(ActorType, height) == 40);
static_assert(__builtin_offsetof(Actor, rotation) == 48);
static_assert(__builtin_offsetof(Actor, radius) == 64);

int correctActorCeiling(Actor *actor, const Vec4 *at, short movementOnly) {
    return request(HostCorrectCeiling, (unsigned)actor, (unsigned)at, movementOnly,
                   (unsigned)&boundsTransform);
}
void advanceFall(Actor *actor) {
    request(HostFallMotion, (unsigned)actor, 0, gameFlags & Timing50Hz, hitIndex());
}
void delayFall(Actor *actor) {
    request(HostFallMotion, (unsigned)actor, 1, gameFlags & Timing50Hz, hitIndex());
}
