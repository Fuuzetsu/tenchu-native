// Actor tasks still index two lists directly. Keep their pointer view and
// resource-pool allocations until the remaining target scans move to Rust.
#include "host.h"
#include "block_pool.h"
#include "body_list.h"
#include "actor_contact.h"
#include "actor_events.h"
#include "projection.h"
#include "actor_terrain.h"
#include "actor_movement.h"
#include "actor_walls.h"
#include "wall_cling.h"
#include "stage_maps.h"
#include "character.h"
#include "ledge.h"
#include "model.h"
#include "item_use.h"
#include "enemy.h"
#include "screen.h"
#include "gero.h"
#include "item_manager.h"
#include "skill_demo.h"
#include "stage.h"
#include "stage_collision.h"

static_assert(__builtin_offsetof(ActorType, contactClass) == 92);
float actorBaseHeight(Actor *a) {
    return __builtin_bit_cast(float, request(HostActorBase, (unsigned)a));
}
void updateActorPosition(Actor *a) { request(HostActorShape, (unsigned)a); }
void resolveActorContacts(Actor *a) {
    request(HostResolveContacts, (unsigned)a, 0, gameFlags & SplitScreen);
}

static_assert(sizeof(CollisionBody) == 0xa0 && __builtin_offsetof(CompoundBody, parts) == 0xc0);
CollisionBody *playerBodies[2], **actorBodies;
short actorBodyCount;
static CollisionBody stageBody, **secondary;
static Task *bodyTask;
static short secondaryCount;
static int actorSize, secondarySize;

static void reserve(CollisionBody ***list, int &size, int count) {
    if (size > count + 1) return;
    size += 16;
    if (*list) resourcePool.resize((void **)list, size * sizeof(**list));
    else resourcePool.allocate((void **)list, size * sizeof(**list));
    memset(*list + size - 16, 0, 16 * sizeof(**list));
}

void startBodyContacts() {
    bodyTask = createTask(updateBodyContacts, -32760, 4, "EHtTMan");
    actorSize = secondarySize = actorBodyCount = secondaryCount = 0;
    reserve(&actorBodies, actorSize, 0);
    reserve(&secondary, secondarySize, 0);
    playerBodies[0] = playerBodies[1] = nullptr;
    Vec4 origin;
    setOrigin(&origin);
    initBody(&stageBody, &origin, &origin, 10, 100, 25000);
    request(HostBodyLists, (unsigned)&stageBody);
}
void stopBodyContacts() {
    destroyTask(bodyTask);
    bodyTask = nullptr;
    if (secondary) resourcePool.release((void **)&secondary);
    if (actorBodies) resourcePool.release((void **)&actorBodies);
    secondary = actorBodies = nullptr;
    request(HostBodyLists);
}
void updateBodyContacts(void *) {
    auto *work = (CollisionWork *)spriteBuffer;
    request(HostBodyPass, (unsigned)actorBodies, (unsigned)&work->best[0].index, demoFlags, controlLocks);
}
void setContactRanges(float players, float actors) {
    request(HostBodyRanges, __builtin_bit_cast(unsigned,players), __builtin_bit_cast(unsigned,actors));
}
static void setPlayerBody(int player, CollisionBody *body) {
    playerBodies[player] = body;
    request(HostBodyPlayer, player, (unsigned)body);
}
void registerPlayer(Actor *actor, int player) { setPlayerBody(player, actor); }
void unregisterPlayer(int player) { setPlayerBody(player, nullptr); }

int registerActor(CollisionBody *actor) {
    reserve(&actorBodies, actorSize, actorBodyCount);
    actorBodyCount = request(HostBodyActor, (unsigned)actor, 1, (unsigned)actorBodies);
    return 1;
}
void unregisterActor(CollisionBody *actor) {
    if (actorBodies)
        actorBodyCount = request(HostBodyActor, (unsigned)actor, 0, (unsigned)actorBodies);
}
int registerSecondaryBody(CollisionBody *body) {
    reserve(&secondary, secondarySize, secondaryCount);
    secondaryCount = request(HostBodySecondary, (unsigned)body, 1);
    return 1;
}
void unregisterSecondaryBody(CollisionBody *body) {
    secondaryCount = request(HostBodySecondary, (unsigned)body);
}
static CollisionBody *findBody(CollisionBody *body, short *category, int which, unsigned flags = 0) {
    return (CollisionBody *)request(HostBodyFind, (unsigned)body, (unsigned)category, which, flags);
}
CollisionBody *findContact(CollisionBody *body, short *category) { return findBody(body, category, 0); }
CollisionBody *findOtherContact(CollisionBody *body, short *category) { return findBody(body, category, 1); }
CollisionBody *contactPlayerOne(CollisionBody *body, short *category) {
    return findBody(body, category, 2, playerActors[0]->stateFlags);
}
CollisionBody *contactPlayerTwo(CollisionBody *body, short *category) {
    return findBody(body, category, 3, playerActors[1]->stateFlags);
}

void setBodySegment(CollisionBody *body, const Vec4 *start, const Vec4 *end) {
    body->segmentStart = *start;
    body->segmentEnd = *end;
}
void setBodyHeading(CollisionBody *body, const Vec4 *position, float heading) {
    body->position = *position;
    body->rotation.y = heading;
}
void setBodyTransform(CollisionBody *body, const Vec4 *position, const Vec4 *rotation) {
    body->position = *position;
    body->rotation = *rotation;
}
void initBody(CollisionBody *body, const Vec4 *position, const Vec4 *rotation,
              float radius, float height, short category) {
    setBodyTransform(body, position, rotation);
    request(HostInitBody, (unsigned)body, __builtin_bit_cast(unsigned,radius), __builtin_bit_cast(unsigned,height), category);
}

ItemManager *itemManager;
int staggerItemContact(CollisionBody *body, signed char type, signed char shape) {
    return request(HostBodyStagger, (unsigned)body, (unsigned)&itemManager->contactIndex, type, shape);
}

GeroContact *createGeroContact(Actor *actor, float damage, unsigned flags) {
    GeroSpray *spray = createGeroSpray(&actor->lighting);
    unsigned fields[] = {(unsigned)&actor->lighting.rotation, __builtin_bit_cast(unsigned, damage), flags};
    return (GeroContact *)request(HostStartPoisonBody, (unsigned)updateGeroContact,
                                   (unsigned)actor, (unsigned)spray, (unsigned)fields);
}

void updateGeroContact(void *data) {
    auto *body = (GeroContact *)data;
    switch (request(HostStepPoisonBody, (unsigned)body, (unsigned)&itemManager->contactIndex,
                    stageSignals & EndStage)) {
    case 1: registerActor(body); break;
    case 2: unregisterActor(body); break;
    case 3: destroyTask(body); break;
    }
}

static_assert(__builtin_offsetof(Actor, carryX) == 940);
static_assert(__builtin_offsetof(Actor, changeFlags) == 1408);
static_assert(__builtin_offsetof(Actor, contactNormal) == 744);

static_assert(sizeof(TerrainWallWork) == 128);
int pushFromTerrain(Actor *actor, TerrainWallWork *) {
    return request(HostTerrainPush, (unsigned)actor, (unsigned)spriteBuffer,
                   __builtin_bit_cast(unsigned, heightMapSpacing));
}

static_assert(__builtin_offsetof(Actor, groundContact) == 1424);
static_assert(__builtin_offsetof(Actor, groundContact.face.flags) == 1648);
static_assert(__builtin_offsetof(Actor, viewType) == 910);
static_assert(__builtin_offsetof(Actor, surface) == 912);

static_assert(__builtin_offsetof(Actor, hoverGround) == 1312);
static_assert(__builtin_offsetof(Actor, hoverOffset) == 1352);
static_assert(__builtin_offsetof(Actor, ceilingHeight) == 1396);
static_assert(__builtin_offsetof(Actor, ledge.atEnd) == 1802);

int aboveTerrain(CollisionBody *body, float *height) {
    return request(HostAboveTerrain, (unsigned)&body->position, (unsigned)height);
}

extern ApiMatrix boundsTransform;
static unsigned vertical(Service operation, Actor *actor, unsigned argument = 0) {
    struct {
        int *index;
        float spacing;
        unsigned pal;
        ActorAction idle;
        unsigned short *skills;
        unsigned alert;
        ModelResource *resources;
        const ModelFiles *files;
        ApiMatrix *bounds;
    } check{&((CollisionWork *)spriteBuffer)->best[0].index, heightMapSpacing, gameFlags & Timing50Hz,
            idleActor, activeSkills, stageActors.alertLevel, modelResources, modelFiles, &boundsTransform};
    return request(operation, (unsigned)actor, (unsigned)&check, currentStage, argument);
}

static_assert(__builtin_offsetof(Actor, fallState) == 1748);
static_assert(__builtin_offsetof(ActorType, ledgeInset) == 48);
static_assert(__builtin_offsetof(Actor, viewHeight) == 872);
extern ActorFrameEvent ledgeGrabEvents[3], ledgeClimbEvents[3];

void hangLedgeAction(Actor *actor) {
    struct {
        unsigned resume;
        ApiMatrix *basis;
        ActorAction level, advance;
        ActorFrameEvent *grab, *climb;
    } hooks{0, &projection, levelGrapplePitch, advanceForwardOffset, ledgeGrabEvents, ledgeClimbEvents};
    for (;;) {
        hooks.resume = vertical(HostHangLedge, actor, (unsigned)&hooks);
        switch (hooks.resume) {
        case 0: return;
        case 1:
        case 2: playActorSound(14, actor); break;
        case 3: playFrameEvents(actor, actor->events); break;
        case 4: playFrameEvents(actor, ledgeClimbEvents); break;
        default: fail("Invalid ledge event", hooks.resume);
        }
    }
}

void dropLedgeAction(Actor *actor) {
    vertical(HostDropLedge, actor, (unsigned)reverseForwardOffset);
    actor->type->actions[28](actor);
}

int tryGrabLedge(Actor *actor, Vec4 *offset) { return vertical(HostGrabLedge, actor, (unsigned)offset); }
int canClimbLedge(Actor *actor) { return vertical(HostClimbClear, actor); }
void checkVerticalMotion(Actor *actor) {
    Vec4 reach;
    switch (vertical(HostVerticalMotion, actor, (unsigned)&reach)) {
    case 1:
        if (!reachFromGrapple(actor, actor->stagePosition.y))
            vertical(HostCeilingDrop, actor);
        break;
    case 2: tryGrabLedge(actor, &reach); break;
    }
}

static_assert(__builtin_offsetof(Actor, ledge) == 1744 && sizeof(LedgeGrab) == 68);
struct TerrainMotion {
    unsigned pal = gameFlags & Timing50Hz;
    float spacing = heightMapSpacing;
    void *work = spriteBuffer;
    int *index = &((CollisionWork *)spriteBuffer)->best[0].index;
};

int clipActorStep(Actor *actor, const Vec4 *start, Vec4 *delta) {
    TerrainMotion motion;
    return request(HostClipActorStep, (unsigned)actor, (unsigned)&motion, (unsigned)start, (unsigned)delta);
}

void moveOnTerrain(Actor *actor) {
    TerrainMotion motion;
    request(HostTerrainMove, (unsigned)actor, (unsigned)&motion, currentStage);
    checkVerticalMotion(actor);
    request(HostFinishMove, (unsigned)actor);
}
