#include "host.h"
#include "actor_contact.h"
#include "body_list.h"
#include "enemy.h"
#include "grab_action.h"
#include "item_use.h"
#include "screen.h"
#include "stage_collision.h"

static_assert(__builtin_offsetof(ActorType, grabReach) == 96);
static_assert(__builtin_offsetof(Actor, grabPartner) == 1760);
static_assert(__builtin_offsetof(Actor, impact.knockedDown) == 1788);
static_assert(__builtin_offsetof(Actor, impact.launchAnimation) == 1812);

static int attempt(Actor *actor, unsigned mode, int force = 0) {
    struct {
        NativeHealthQueue health;
        Actor **players = playerActors;
        CollisionBody **bodies = actorBodies, **player = playerBodies;
        int count = actorBodyCount;
        Actor **fallen = nearbyFallen;
        float *distances = fallenDistance;
        unsigned standby = (unsigned)standByAction;
        unsigned index = (unsigned)&((CollisionWork *)spriteBuffer)->best[0].index;
        int phase = stage9Phase(), alert = stageActors.alertLevel;
        unsigned split = gameFlags & SplitScreen;
    } scene;
    return request(HostTryGrab, (unsigned)actor, mode, force, (unsigned)&scene);
}
int tryGrabActor(Actor *actor) { return attempt(actor, 0); }
int tryRunningGrab(Actor *actor, int force) { return attempt(actor, 1, force); }
int tryDragBody(Actor *actor, int) { return attempt(actor, 2); }
int grabTargetReleased(Actor *actor, Actor *target) {
    return request(HostGrabTargetReleased, (unsigned)actor, (unsigned)target);
}
int grabHolderReleased(Actor *actor, Actor *holder) {
    return request(HostGrabHolderReleased, (unsigned)actor, (unsigned)holder);
}
