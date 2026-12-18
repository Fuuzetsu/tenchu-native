// The remaining prop and floor tasks refer to faces by archive address.
#include "host.h"
#include "stage_collision.h"
#include "native_tools.h"

static_assert(sizeof(StageTriangle) == 80 && sizeof(CollisionResult) == 240 && sizeof(StageHit) == 32);

void nativeCollisionArchive(const void *data, int length) {
    request(HostCollisionArchive, (unsigned)data, length);
}

void nativeDisable(CollisionGroup *group, bool disabled) {
    if (disabled) group->flags |= GroupDisabled;
    else group->flags &= ~GroupDisabled;
    request(HostDisableGroup, (unsigned)group, disabled);
}

void nativeSurface(void *group, unsigned mask, int clear) {
    request(HostSetSurface, (unsigned)group, mask, clear);
}

void getTriangleFace(CollisionFace *out, const StageTriangle *triangle) {
    request(HostReadFace, (unsigned)out, (unsigned)triangle);
}

enum Search { Both, Nearest, First, Collect };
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
