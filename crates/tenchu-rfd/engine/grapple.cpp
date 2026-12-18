#include "host.h"
#include "grapple.h"
#include "actor_events.h"
#include "effects.h"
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

static_assert(__builtin_offsetof(WorldItem, flags) == 160 && __builtin_offsetof(WorldItem, phase) == 164);
static_assert(__builtin_offsetof(WorldItem, spawnMode) == 166);
static_assert(__builtin_offsetof(WorldItem, action) == 172 && __builtin_offsetof(WorldItem, ownerAction) == 180);
static_assert(__builtin_offsetof(WorldItem, lighting) == 192);
static_assert(__builtin_offsetof(WorldItem, displacement) == 600);
static_assert(__builtin_offsetof(WorldItem, grappleTarget) == 616);
static_assert(__builtin_offsetof(WorldItem, launchPosition) == 680);
static_assert(__builtin_offsetof(WorldItem, grapple) == 696 && sizeof(WorldItem::grapple) == 48);

static void cable(Service operation, WorldItem *item, WorldItem *hook) {
    EffectFrame frame;
    request(operation, (unsigned)item, (unsigned)hook, (unsigned)&frame);
}
void drawLooseGrapple(WorldItem *item, WorldItem *hook) { cable(HostLooseGrapple, item, hook); }
void drawCurvedGrapple(WorldItem *item, WorldItem *hook) { cable(HostCurvedGrapple, item, hook); }
void drawTightGrapple(WorldItem *item, WorldItem *hook) { cable(HostTightGrapple, item, hook); }
void redrawGrapple(void *data) {
    auto *item = (WorldItem *)data;
    item->grapple.draw(item, item);
}

static const struct {
    TaskCallback move, settle, hold, wait, redraw, empty;
    DrawGrapple loose, curved, tight;
} tasks{moveGrapple, settleGrapple, holdGrapple, waitForGrappleEnd, redrawGrapple,
        emptyTask, drawLooseGrapple, drawCurvedGrapple, drawTightGrapple};

void fireGrapple(WorldItem *item, const Vec4 *start, const Vec4 *target, float speed, unsigned, int skipFlight) {
    struct {
        const Vec4 *start, *target;
        float speed;
        int skip;
    } shot{start, target, speed, skipFlight};
    if (request(HostFireGrapple, (unsigned)item, (unsigned)&tasks, (unsigned)&shot))
        playActorSound(53, item);
}

static void update(Service operation, void *data) {
    auto *item = (WorldItem *)data;
    unsigned result = request(operation, (unsigned)item, (unsigned)&tasks);
    if (!result) return;
    if (result & 8) playItemFlash(item, &item->grappleTarget);
    drawItemModel(item);
    switch (result & 7) {
    case 1: drawLooseGrapple(item, item); break;
    case 2: drawCurvedGrapple(item, item); break;
    case 3: drawTightGrapple(item, item); break;
    }
}

void moveGrapple(void *data) { update(HostMoveGrapple, data); }
void settleGrapple(void *data) { update(HostSettleGrapple, data); }
void holdGrapple(void *data) { update(HostHoldGrapple, data); }
void waitForGrappleEnd(void *data) { update(HostWaitGrapple, data); }
int grappleStatus(WorldItem *item) { return request(HostGrappleStatus, (unsigned)item); }
int grappleAttached(WorldItem *item) { return item->flags & ItemTriggered; }
int grappleMissed(WorldItem *item) { return item->flags & ItemCanBounce; }
