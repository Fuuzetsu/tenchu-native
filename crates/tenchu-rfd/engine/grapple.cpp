#include "host.h"
#include "grapple.h"
#include "actor_events.h"
#include "effects.h"
#include "actor_animation.h"
#include "item_use.h"
#include "player_camera.h"
#include "view.h"

static_assert(__builtin_offsetof(WorldItem, owner) == 168);
static_assert(__builtin_offsetof(GrappleTarget, range) == 40);
static_assert(__builtin_offsetof(GrappleTarget, surface) == 48);
static_assert(__builtin_offsetof(Camera, target) == 64);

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

static_assert(__builtin_offsetof(Actor, interactionItem) == 804);
static_assert(__builtin_offsetof(Actor, recentButtons) == 828);
static_assert(__builtin_offsetof(Actor, grapple) == 1744 && __builtin_offsetof(Actor, itemMotion.blendFrames) == 1810);
static_assert(__builtin_offsetof(Camera, angles) == 16);

extern unsigned motionRequest(Service operation, Actor *actor, unsigned argument);

void useGrapple(Actor *actor) {
    struct {
        unsigned resume;
        const void *callbacks;
        TaskCallback shutdown;
        ActorAction negative, positive;
    } hooks{0, &tasks, shutdownWorldItem, turnAimNegative, turnAimPositive};
    for (;;) {
        hooks.resume = motionRequest(HostUseGrapple, actor, (unsigned)&hooks);
        switch (hooks.resume) {
        case 0: return;
        case 1:
            actor->interactionItem = spawnItem(actor, 0, 0);
            playActorSound(26, actor);
            break;
        case 2:
            playActorSound(25, actor);
            playActorSound(53, actor);
            break;
        case 3:
        case 7: lockPlayerView(actor->playerIndex); break;
        case 4: playFrameEvents(actor, grappleEvents); break;
        case 5: playActorSound(53, actor->interactionItem); break;
        case 6: playActorSound(3007, actor); break;
        case 8:
        case 9: drawAimMarker(1, hooks.resume == 9, actor->playerIndex); return;
        default: fail("Invalid grapple event", hooks.resume);
        }
    }
}
