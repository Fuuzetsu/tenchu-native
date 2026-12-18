#include "host.h"
#include "grapple.h"
#include "stage_collision.h"
#include "stage_maps.h"
#include "screen.h"
#include "view.h"

static_assert(__builtin_offsetof(WorldItem, owner) == 168);
static_assert(__builtin_offsetof(GrappleTarget, range) == 40);
static_assert(__builtin_offsetof(GrappleTarget, surface) == 48);
static_assert(__builtin_offsetof(Camera, target) == 64);

int checkGrapplePath(WorldItem *item, GrappleTarget *target, const Vec4 *start) {
    struct {
        int *index;
        float spacing;
    } query{&((CollisionWork *)spriteBuffer)->best[0].index, heightMapSpacing};
    return request(HostAimGrapple, (unsigned)item, (unsigned)target, (unsigned)start, (unsigned)&query);
}

int aimGrapple(WorldItem *item, GrappleTarget *target) {
    return checkGrapplePath(item, target, nullptr);
}
