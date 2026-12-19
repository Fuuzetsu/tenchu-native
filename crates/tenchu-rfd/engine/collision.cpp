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

void nativeDisable(CollisionGroup *group, bool disabled) {
    if (disabled) group->flags |= GroupDisabled;
    else group->flags &= ~GroupDisabled;
    request(HostDisableGroup, (unsigned)group, disabled);
}

void setDoorSurface(CollisionGroup *group, unsigned mask, int clear) {
    request(HostSetSurface, (unsigned)group, mask, clear);
}

void getTriangleFace(CollisionFace *out, const StageTriangle *triangle) {
    request(HostReadFace, (unsigned)out, (unsigned)triangle);
}

enum Search { Both, Nearest, First, Collect, ContactBits };
struct Trace {
    Vec4 origin, delta;
    float radius;
    unsigned mask, exclude;
    int mode, strict, capacity, count;
};
static_assert(sizeof(Trace) == 60);

static int trace(CollisionBody *body, const Vec4 *delta, CollisionResult *hit, unsigned mask,
                 unsigned exclude, Search mode, int strict, StageHit *list = nullptr,
                 int capacity = 0, int *count = nullptr) {
    Trace query = {body->position, *delta, body->radius, mask, exclude, mode, strict, capacity};
    auto *work = (CollisionWork *)spriteBuffer;
    int result = request(HostStageTrace, (unsigned)&query, (unsigned)hit, (unsigned)list,
                         (unsigned)&work->best[0].index);
    if (count) *count = query.count;
    return result;
}

int moveWorldItem(WorldItem *item, const Vec4 *delta, Vec4 *out, Vec4 *normal, float offset, short *) {
    struct { const Vec4 *delta; Vec4 *out, *normal; float offset; } sweep{delta, out, normal, offset};
    auto *work = (CollisionWork *)spriteBuffer;
    return request(HostMoveItem, (unsigned)item, (unsigned)&sweep, (unsigned)&work->best[0].index,
                   __builtin_bit_cast(unsigned, heightMapSpacing));
}

int traceStageLine(CollisionBody *body, const Vec4 *delta, CollisionResult *hit, unsigned mask, unsigned flags) {
    return trace(body, delta, hit, mask, flags, Both, 0);
}
int checkBodyContacts(CollisionBody *body, const Vec4 *delta, CollisionResult *hit, unsigned mask, unsigned flags) {
    return trace(body, delta, hit, mask, flags, Both, 1);
}
int traceBodyFiltered(CollisionBody *body, const Vec4 *delta, CollisionResult *hit, unsigned mask, unsigned flags, int strict) {
    return trace(body, delta, hit, mask, flags, Nearest, strict);
}
int traceBodyStrict(CollisionBody *body, const Vec4 *delta, CollisionResult *hit, unsigned mask, unsigned flags) {
    return trace(body, delta, hit, mask, flags, Nearest, 1);
}
int traceFirstInGroups(CollisionBody *body, const Vec4 *delta, CollisionResult *hit, unsigned mask, unsigned flags) {
    return trace(body, delta, hit, mask, flags, First, 0);
}
int collectStageHitsFiltered(CollisionBody *body, const Vec4 *delta, CollisionResult *hit, unsigned mask,
                             unsigned flags, StageHit *list, int capacity, int *count, int strict) {
    return trace(body, delta, hit, mask, flags, Collect, strict, list, capacity, count);
}
int collectStageHits(CollisionBody *body, const Vec4 *delta, CollisionResult *hit, unsigned mask,
                     unsigned flags, StageHit *list, int capacity, int *count) {
    return trace(body, delta, hit, mask, flags, Collect, 0, list, capacity, count);
}
int collectStageHitsStrict(CollisionBody *body, const Vec4 *delta, CollisionResult *hit, unsigned mask,
                           unsigned flags, StageHit *list, int capacity, int *count) {
    return trace(body, delta, hit, mask, flags, Collect, 1, list, capacity, count);
}

int checkBodyRadius(CollisionBody *body, float radius, int, CollisionResult *hit, unsigned mask, unsigned flags) {
    auto *work = (CollisionWork *)spriteBuffer;
    unsigned params[] = {__builtin_bit_cast(unsigned, radius), __builtin_bit_cast(unsigned, body->radius), mask, flags};
    return request(HostBodyRadius, (unsigned)&body->position, (unsigned)params, (unsigned)&work->result, (unsigned)hit);
}


int traceBody(CollisionBody *body, const Vec4 *delta, CollisionResult *hit, unsigned mask, unsigned flags) {
    return trace(body, delta, hit, mask, flags, Nearest, 0);
}
int testBodyContacts(CollisionBody *body, const Vec4 *delta, CollisionResult *hit, unsigned mask, unsigned flags) {
    return trace(body, delta, hit, mask, flags, ContactBits, 1);
}
void copyCollision(CollisionResult *out, const CollisionResult *in) { *out = *in; }
void faceNormal(Vec4 *out, const CollisionFace *face) {
    *out = face->normal;
    out->w = 0;
}

static unsigned hitIndex() {
    return (unsigned)&((CollisionWork *)spriteBuffer)->best[0].index;
}
int checkBladeClash(Actor *actor) {
    return request(HostCheckBladeClash, (unsigned)actor, (unsigned)actorBodies, actorBodyCount, hitIndex());
}
int actorSightBlocked(Actor *actor, Actor *target, int mode) {
    return request(HostActorSight, (unsigned)actor, (unsigned)target, mode, hitIndex());
}
int clearActorFloor(Actor *actor, float distance) {
    return request(HostClearFloor, (unsigned)actor, __builtin_bit_cast(unsigned, distance), hitIndex());
}
float eventFloorHeight(Actor *actor, const Vec4 *point) {
    return __builtin_bit_cast(float, request(HostEventFloor, (unsigned)actor, (unsigned)point, hitIndex()));
}

static_assert(__builtin_offsetof(ActorType, height) == 40);
static_assert(__builtin_offsetof(Actor, rotation) == 48);
static_assert(__builtin_offsetof(Actor, radius) == 64);

unsigned char stageMaterial(unsigned char surface) {
    return request(HostStageMaterial, currentStage, surface);
}
unsigned char actorMaterial(Actor *actor) { return actor ? stageMaterial(actor->surface) : 0; }
void resetSurfaceView(Actor *actor) {
    actor->viewType = request(HostSurfaceView, actorMaterial(actor));
}
int playerSurfaceFlags(Actor *actor) {
    return actor ? request(HostSurfaceFlags, actorMaterial(actor), actor->playerIndex, actor->stateFlags, actor->statusFlags) : 0;
}
int querySurface(const Vec4 *position, float margin, float *height, unsigned char *material) {
    unsigned result = request(HostQuerySurface, currentStage, (unsigned)position, __builtin_bit_cast(unsigned, margin), (unsigned)height);
    if (result) *material = result >> 8;
    return result & 0xff;
}

float modelFloorHeight(const Vec4 *point, float offset) {
    auto *work = (CollisionWork *)spriteBuffer;
    return __builtin_bit_cast(float, request(HostModelFloor, (unsigned)point,
        __builtin_bit_cast(unsigned, offset), (unsigned)&work->best[0].index));
}

int traceActorSurface(Actor *actor, const Vec4 *delta, CollisionResult *hit, unsigned mask, unsigned flags) {
    return traceBodyStrict(actor, delta, hit, mask, flags) && hit->count;
}
int probeActorGround(Actor *actor, float *height) {
    return request(HostProbeGround, (unsigned)actor, (unsigned)height);
}
int correctActorCeiling(Actor *actor, const Vec4 *at, short movementOnly) {
    return request(HostCorrectCeiling, (unsigned)actor, (unsigned)at, movementOnly,
                   (unsigned)&boundsTransform);
}
int clearActorCeiling(Actor *actor) {
    return correctActorCeiling(actor, &actor->stagePosition, 0);
}
int clearFallCeiling(Actor *actor, float distance) {
    return request(HostFallCeiling, (unsigned)actor, __builtin_bit_cast(unsigned, distance), hitIndex());
}
void advanceFall(Actor *actor) {
    request(HostFallMotion, (unsigned)actor, 0, gameFlags & Timing50Hz, hitIndex());
}
void delayFall(Actor *actor) {
    request(HostFallMotion, (unsigned)actor, 1, gameFlags & Timing50Hz, hitIndex());
}
