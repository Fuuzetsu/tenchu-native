#include "host.h"
#include "mission.h"
#include "enemy.h"
#include "terrain.h"
#include "model.h"
#include "model_draw.h"
#include "native_tools.h"
#include "title.h"
#include "enemy_data.h"
#include "stage_resources.h"
#include "save.h"
#include "mission_event.h"
#include "stage_transition.h"
#include "stage_callbacks.h"

bool missionLoaded();

static_assert(sizeof(EnemyPlacement) == 64);
static_assert(__builtin_offsetof(EnemyPlacement, heading) == 6);
static_assert(__builtin_offsetof(EnemyPlacement, waitForMission) == 46);

void nativePatrols(unsigned count) {
    request(HostPlanPatrols, (unsigned)stageEnemyPlacements(), count, currentStage);
}
float nativePlayerMaximum() { return request(HostPlayerMaximum); }
float nativeGuardMaximum(Actor *actor) {
    float health = actor->type->health;
    request(HostGuardMaximum, actor->actorIndex, (unsigned)&health);
    return health;
}

struct Tweaks {
    int invulnerable, armor, undetected, activeEnemies;
};
static Tweaks tweaks = {0, -1, 0, 0};

static Actor *pendingSpawns[128], *edited[128];
static bool hasEdits;

static void markEdited(Actor *actor) {
    if (actor->actorIndex >= 128) return;
    edited[actor->actorIndex] = actor;
    hasEdits = true;
}

// Off-screen playback normally retains the last visible bone transforms.
// A manually placed actor can begin outside the frustum without ever
// acquiring a world pose. Its collision height and anchors use those bones.
bool nativeActiveModel(Model *model) {
    if ((!hasEdits && !tweaks.activeEnemies) || !missionLoaded()) return false;
    for (int i = 0; i < stageActors.count && i < 128; ++i) {
        auto *a = stageActors.actors[i];
        if (a && (tweaks.activeEnemies || a == edited[i]) && a->lighting.instance == model)
            return true;
    }
    return false;
}
bool nativeSpawn(Actor *actor) {
    unsigned i = actor->actorIndex;
    if (i >= 128 || pendingSpawns[i] != actor) return false;
    pendingSpawns[i] = nullptr;
    return true;
}

void readTweaks() {
    if (hasEdits && !missionLoaded()) {
        hasEdits = false;
        memset(pendingSpawns, 0, sizeof(pendingSpawns));
        memset(edited, 0, sizeof(edited));
    }
    request(HostTweaks, (unsigned)&tweaks, sizeof(tweaks));
}

bool nativeInvulnerable(Actor *actor) {
    return tweaks.invulnerable && isPlayerActor(actor);
}

bool nativeArmor(Actor *actor) {
    if (tweaks.armor >= 0 && isPlayerActor(actor)) return tweaks.armor;
    return actor->statusFlags & 1;
}

bool nativeUndetected() { return tweaks.undetected; }

void nativeForgetPlayer(Actor *actor) {
    if (actor->alertState >= 16 || (actor->flags & ActorInEvent)) return;
    actor->combatFlags &= ~(TargetVisible | HasSearchPoint | PlayerContact);
    if (actor->alertState) {
        actor->alertState = 0;
        actor->behaviorPhase = 0;
        actor->behaviorTimer = 0;
    }
}

struct ActorInfo {
    int slot, id, category, model;
    float x, y, z, heading, radius, height, health, maximum;
    unsigned flags, state, combat;
    int action, animation, phase, frame, behavior, alert;
    float sight, horizontalFov, verticalFov;
    float homeX, homeY, homeZ, targetX, targetY, targetZ;
};

static Actor *enemy(int slot) {
    if (slot < 0 || slot >= stageActors.count || slot >= 128) return nullptr;
    auto *actor = stageActors.actors[slot];
    if (!actor || actor->update != runEnemy || !actor->type) return nullptr;
    return actor;
}

bool missionLoaded() {
    return mission->update == runMission && mission->phase >= 3 && mission->phase <= 7;
}

static_assert(__builtin_offsetof(Actor, attachment) == 0x36c);
static_assert(__builtin_offsetof(ActorAttachment, owner) == 0x240);
static_assert(__builtin_offsetof(ActorAttachment, secondary) == 0x250);
static_assert(__builtin_offsetof(ModelLighting, transform) == 288);
static_assert(__builtin_offsetof(ModelLighting, legacy) == 384);

void inspectActors() {
    struct {
        unsigned short layout, state, flags, requests;
        short delay, frame;
        signed char index, count, area, layer;
    } event = {};
    ActorInfo records[128];
    int n = 0;
    if (missionLoaded()) {
        event = {stageLayout, eventState, stageEventFlags, eventRequests,
                 eventDelay, eventFrame, stageEventIndex, stageEventCount, currentArea, 0};
        if (currentStage == 5) event.layer = stage5AreaLayer;
        if (playerActors[0] && (currentStage == 2 || currentStage == 7))
            event.layer = playerActors[0]->areaLayer;
        for (int i = 0; i < stageActors.count && i < 128; ++i) {
            auto *a = enemy(i);
            if (!a) continue;
            auto &p = a->position;
            auto &home = a->homePosition;
            auto &route = a->routeTarget;
            records[n++] = {i, a->enemyId, a->category, a->lighting.modelId,
                p.x, p.y, p.z, a->lighting.rotation.y, a->radius, a->height,
                a->health, a->maxHealth, a->flags, a->stateFlags, a->combatFlags,
                a->action, a->animation, a->phase, a->phaseFrame, a->behaviorId, a->alertState,
                a->type->sightRange, a->type->horizontalFov, a->type->verticalFov,
                home.x, home.y, home.z, route.x, route.y, route.z};
        }
    }
    request(HostActors, (unsigned)records, n, sizeof(ActorInfo), (unsigned)&event);
    if (missionLoaded())
        request(HostFeet, (unsigned)playerActors, (unsigned)stageActors.actors, renderFrame);
}

struct Edit {
    unsigned kind;
    int slot;
    float x, y, z, heading;
    float endX, endY, endZ;
    unsigned char items[60];
    unsigned char hero, stage, layout, difficulty;
};

// Enter updateTitle's existing direct-load branch after the normal title
// fade and texture teardown. This never runs in a regular story launch.
static const char *launch(const Edit &change) {
    for (Task *task = taskHead; task; task = task->next) {
        if (task->update != runLocalizedTitle && task->update != runJapaneseTitle) continue;
        auto *title = (TitleTask *)task;
        if (title->phase != 1 || gameMode != TitleScreen) break;
        playerPort[0] = 0;
        playerPort[1] = UnassignedPort;
        setNextMode(1);
        stageLayout = change.hero;
        currentStage = change.stage;
        enemyLayout = change.layout;
        gameSave.data.difficulty = change.difficulty;
        title->result = 10;
        title->phase = 100;
        return nullptr;
    }
    return "Wait for the RFD title prompt.";
}

// A deferred item is still referenced by the HUD. Avoid moving it until
// the original icon shrink and consume sequence has completed.
static const char *inventory(Actor *actor, const Edit &change) {
    auto &bag = actor->bag;
    if ((bag.deferredUse & ItemShrinkMask) || actor->action == 90 || actor->action == 84)
        return "Finish using the current item first.";
    if (bag.size > MaxCarriedTypes || !bag.itemStage)
        return "This player has no active loadout.";
    request(HostEditBag, (unsigned)&bag, (unsigned)change.items);
    return nullptr;
}

// Follow enemy_floor.cpp for the stage geometry mask and THIT fallback.
// Oblique picks also test the height grid along the segment.
static const char *intersection(const Edit &change) {
    const bool vertical = change.kind == 6;
    Vec4 start = {change.x, change.y, change.z, 1};
    Vec4 end = {change.endX, change.endY, change.endZ, 1};
    if (vertical) {
        start.y -= 1000;
        end = {change.x, change.y + 50000, change.z, 1};
    }
    Vec4 point, a, b, c, delta;
    bool found = false;
    if (vertical) {
        if (terrainTriangle(&start, &a, &b, &c)) {
            point = start;
            point.y = terrainHeight(&start);
            found = point.y >= start.y && point.y <= end.y;
        }
    } else {
        found = clipStageDiagonals(&start, &end, &point, &a, 0) == 1;
    }
    CollisionBody body = {};
    body.position = start;
    CollisionResult hit = {};
    subtractPosition(&delta, &end, &start);
    if (traceBody(&body, &delta, &hit, 0x20000, 0) && hit.count &&
        (!found || distanceXYZ(&start, &hit.point) < distanceXYZ(&start, &point))) {
        found = true;
        point = hit.point;
    }
    if (found) request(HostIntersection, (unsigned)&point);
    return nullptr;
}

static const char *spawn(Actor *source, const Edit &change) {
    if (stageActors.count >= 128) return "All Xbox actor slots are in use.";
    for (int i = 0; i <= 112; ++i) {
        if (actorTypes[i] != source->type) continue;
        Vec4 point = {change.x, change.y, change.z, 1};
        int index = stageActors.count;
        if (!spawnEnemy(i, source->enemyId, change.heading, &point)) break;
        pendingSpawns[index] = stageActors.actors[index];
        markEdited(pendingSpawns[index]);
        return nullptr;
    }
    return "This enemy type cannot be placed here.";
}

static const char *apply(const Edit &change) {
    if (change.kind == 8) return launch(change);
    if (!missionLoaded() || mission->phase != 5 || gameMode != InMission)
        return "Start a mission and wait for gameplay.";
    if (change.kind == 6 || change.kind == 7) return intersection(change);
    auto *a = change.slot == -1 ? mission->player :
        change.slot == -2 && (gameFlags & SplitScreen) ? mission->secondPlayer : enemy(change.slot);
    if (!a) return "This actor is no longer here.";
    if (change.kind == 5 && change.slot >= 0) return spawn(a, change);
    if (a->flags & ActorInEvent) return "Wait for the actor's event to finish.";
    switch (change.kind) {
    case 1:
        return inventory(a, change);
    case 2:
        // Same position copies as SYNC_LESSON_POSITION in stage_lesson.cpp.
        a->lighting.position = {change.x, change.y, change.z, 1};
        a->lighting.origin = a->previousPosition = a->stagePosition = a->position = a->lighting.position;
        a->movement = {};
        if (change.slot >= 0) markEdited(a);
        return nullptr;
    case 3:
        if (change.slot < 0) break;
        a->removeRequested = 1;
        return nullptr;
    case 4: {
        if (change.slot < 0) break;
        if (a->health < 1 || a->alertState == 16) return "This actor is already defeated.";
        if (a->partner || a->removeRequested) return "Wait for this actor's action to finish.";
        auto *player = mission->player;
        // damage_dispatch.cpp, Defeat. Let the game account for the kill
        // and play action 23, including any mission-specific follow-up.
        markEdited(a);
        a->combatFlags &= ~2u;
        applyActorDamage(a, 1000000, player, 0x30);
        recordActorHit(a, player, 0);
        a->lighting.rotation.x = 0;
        a->impact.reaction = 0;
        a->actorSerial = player->serial;
        setActorAction(a, 23);
        setActorBehavior(a, 6);
        return nullptr;
    }
    }
    return "Unknown actor edit.";
}

extern "C" void edit() {
    Edit change;
    request(HostEdit, (unsigned)&change, sizeof(change));
    if (const char *error = apply(change)) request(HostRejected, (unsigned)error);
}
