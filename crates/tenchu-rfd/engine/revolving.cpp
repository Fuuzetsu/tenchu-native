// Camera tasks, model resources and sound calls for the castle mechanisms.
#include "host.h"
#include "audio.h"
#include "activity.h"
#include "input.h"
#include "screen.h"
#include "camera_control.h"
#include "continue.h"
#include "model_draw.h"
#include "model_motion.h"
#include "projection.h"
#include "stage.h"
#include "stage_callbacks.h"
#include "stage_scenery.h"

void moveActor(Actor *actor, const Vec4 *point) {
    request(HostPlaceActor, (unsigned)actor, (unsigned)point);
}
void positionPlayerPair(int index) {
    for (unsigned i = 0; i < 2; ++i) {
        Actor *a = playerActors[i];
        request(HostPositionPair, (unsigned)a, index, i);
        resetCameraController(cameraControllers[i], &a->stagePosition, a->lighting.rotation.y, 0);
    }
}

Vec4 stage7CameraEye;
int checkStage7Zone() {
    return request(HostRevolvingZone, (unsigned)&mission->player->position, currentArea,
                   (unsigned)&stageEffectFlags);
}
int inCeilingTrapArea() { return request(HostTrapArea, currentArea); }

namespace {
struct Wall : Task {
    unsigned short releasePhase, pad;
    unsigned char finished, reserved[15];
    ModelLighting model;
};
static_assert(__builtin_offsetof(Wall, model) == 52 && sizeof(Wall) == 460);

void draw(void *data) {
    if (!stageActive) return;
    auto *model = &((Wall *)data)->model;
    advanceModelAnimation(model);
    updateModelBounds(model);
    drawModel(model, 2);
}
void release(void *data) {
    if (request(HostReleaseRevolving, (unsigned)data))
        releaseLegacyModel(&((Wall *)data)->model);
}
void run(void *data) {
    auto *wall = (Wall *)data;
    struct {
        Actor *player;
        unsigned *flags;
        ApiMatrix *basis;
        TaskCallback retire;
        unsigned end;
        int active, room;
    } scene{playerActors[0], &stageEffectFlags, &projection, release,
            stageSignals & EndStage, stageActive, currentArea};
    unsigned command = 0, camera = 0;
    for (;;) {
        command = request(HostStepRevolving, (unsigned)wall, (unsigned)&scene, command,
                          (unsigned)&camera);
        switch (command) {
        case 0: return;
        case 1: draw(data); return;
        case 2: startCameraEvent(0, camera, &wall->finished, &stage7CameraEye, 0); break;
        case 3:
        case 4: playPositionSound(0xc73, &wall->model.position); break;
        case 5: createCeilingTrap(); break;
        case 6: endCameraEvent(0); break;
        default: fail("Invalid revolving wall command", command);
        }
    }
}
}

void createRevolvingWall(CollisionGroup *geometry) {
    struct {
        unsigned offset, file;
        Vec4 position;
    } item;
    auto *wall = (Wall *)request(HostCreateRevolving, geometry->index, (unsigned)run,
                                 (unsigned)draw, (unsigned)&item);
    if (!wall) return;
    initLegacyItem(&wall->model, (int *)(stageObjectData + item.offset), 0, item.file, 1);
    memcpy(&wall->model.position, &item.position, 12);
}

#define FALL_ZONE(id) \
    int stage##id##FallZone(const Vec4 *p, int layer) { \
        return request(HostFallZone, id, (unsigned)p, layer); \
    }
FALL_ZONE(1)
FALL_ZONE(2)
FALL_ZONE(4)
FALL_ZONE(6)
FALL_ZONE(7)
FALL_ZONE(8)
FALL_ZONE(9)
FALL_ZONE(30)
#undef FALL_ZONE

unsigned stage7ActorResponse(Actor *actor, Vec4 *, float *) {
    unsigned result = request(HostTrapResponse, (unsigned)actor, currentArea, (unsigned)stage7ZoneState,
                              (unsigned)&stageEffectFlags);
    if (result & 4) setPlayerControlLock(1);
    return result & 2;
}

static_assert(sizeof(StageMechanism) == 600 && __builtin_offsetof(StageMechanism, phase) == 160);
static_assert(__builtin_offsetof(StageMechanism, brightness) == 172);
static_assert(__builtin_offsetof(StageMechanism, model) == 180);
static_assert(__builtin_offsetof(StageMechanism, geometry) == 592);

static void trapdoor(void *data, bool alternate) {
    auto *lid = (StageMechanism *)data;
    struct {
        AreaActivity view;
        int *state;
        TaskCallback release;
        unsigned end, alternate;
    } scene{{}, stage7ZoneState, releaseStageMechanism, stageSignals & EndStage, alternate};
    unsigned resume = 0;
    for (;;) {
        resume = request(HostTrapdoor, (unsigned)lid, (unsigned)&scene, resume);
        switch (resume) {
        case 0: return;
        case 1:
            advanceModelAnimation(&lid->model);
            updateModelBounds(&lid->model);
            drawModel(&lid->model, 2);
            return;
        case 2: vibrate(Pulse::Trapdoor, 0, 1, 60, 5); break;
        case 3: playPositionSound(0xc9d, &lid->model.position); break;
        default: fail("Invalid trapdoor event", resume);
        }
    }
}
void updateTrapdoor(void *data) { trapdoor(data, false); }
void drawTrapdoor(void *data) { trapdoor(data, true); }
void createTrapdoor(CollisionGroup *geometry) {
    struct {
        unsigned offset, file;
        Vec4 position;
    } item;
    auto *lid = (StageMechanism *)request(HostCreateTrapdoor, (unsigned)geometry,
                                         (unsigned)updateTrapdoor, (unsigned)drawTrapdoor, (unsigned)&item);
    if (!lid) return;
    initLegacyItem(&lid->model, (int *)(stageObjectData + item.offset), 0, item.file, 1);
    memcpy(&lid->model.position, &item.position, 12);
    lid->model.rotation.y = item.position.w;
}

#include "doors.h"
#include "model_pool.h"
#include "stage_transition.h"
#include "mission_event.h"

DoorManager *doorManager;
int (*drawStageModel)(ModelLighting *, int);

int animateStageModel(ModelLighting *model, int mode) {
    advanceModelAnimation(model);
    updateModelBounds(model);
    return drawModel(model, mode);
}

namespace {
struct DoorScene {
    unsigned args[4] = {};
    unsigned stage = currentStage, layout = stageLayout, pal = gameFlags & Timing50Hz;
    unsigned end = stageSignals & EndStage, active = (unsigned)stageActive;
    unsigned missionBits = missionFlags, events = stageEventFlags;
    int area = currentArea;
    Actor *player = mission->player, *hero = playerActors[0];
    TaskCallback lock = updateDoorLock, release = releaseDoors, drop = releaseStageProp;
    ModelAttachment *cloth = activeCloth;
    AreaActivity view;
};
static_assert(sizeof(DoorManager) == 48 + 844 * 48 + 4);
static_assert(sizeof(DoorLock) == 460 && __builtin_offsetof(DoorLock, model) == 52);
static_assert(__builtin_offsetof(DoorScene, view) == 72);
static_assert(__builtin_offsetof(CollisionGroup, origin) == 64);

void doorCall(Service op, void *task, CollisionGroup *group = nullptr) {
    DoorScene scene;
    unsigned reply = 0;
    for (;;) {
        reply = request(op, (unsigned)&scene, (unsigned)task, (unsigned)group, reply);
        auto *model = (ModelLighting *)scene.args[0];
        switch (reply) {
        case 0: return;
        case 1:
        case 2:
        case 3:
            initLegacyItem(model, (int *)((reply == 3 ? stageEffectData : stageObjectData) + scene.args[1]), 0, (int)scene.args[2], 1);
            break;
        case 4:
            advanceModelAnimation(model);
            updateModelBounds(model);
            drawStageModel(model, 0);
            break;
        case 5: drawStageModel(model, 0); break;
        case 6: {
            Vec4 p = *(Vec4 *)scene.args[0];
            p.w = 1.0f;
            playPositionSound(scene.args[1], &p);
            break;
        }
        case 7: animateStageModel(model, 0); return;
        case 8: playEffect(scene.args[0], 0); return;
        default: fail("Invalid door action", reply);
        }
    }
}
}

void createDoors() {
    auto *manager = (DoorManager *)request(HostDoorManager,(unsigned)updateDoors,(unsigned)drawDoors,
        gameFlags & Timing50Hz);
    if (manager) keyDoors = doorManager = manager;
}
void registerDoor(CollisionGroup *group) { doorCall(HostRegisterDoor, doorManager, group); }
void updateDoors(void *manager) { doorCall(HostUpdateDoors, manager); }
void drawDoors(void *manager) { doorCall(HostDrawDoors, manager); }
void releaseDoors(void *manager) { doorCall(HostReleaseDoors, manager); }
void updateDoorLock(void *lock) { doorCall(HostDoorLock, lock); }

#include "blood_effects.h"
#include "body_list.h"
#include "enemy.h"
#include "stage_items.h"

void updateStage0Boss(void *);
void updateStage2Boss(void *);
namespace {
struct Encounter {
    Actor *actor;
    int model, clip, bank;
    Vec4 blood, pickup;
    unsigned end = stageSignals & EndStage, active = (unsigned)stageActive;
    unsigned mode = missionFlags, paused = gameFlags & GamePaused;
    int event = stageEventIndex;
    unsigned loaded = loadedAreas[0];
    Actor *player = mission->player, *hero = playerActors[0];
    unsigned short *flags = &stageEventFlags;
    float *nearest = nearestEnemyDistance;
    ActorType **types = actorTypes;
    TaskCallback release = releaseSceneryActor;
    AreaActivity view;
};
void encounter(Actor *actor, TaskCallback callback, bool castle) {
    Encounter scene{actor};
    unsigned reply = 0;
    for (;;) {
        reply = request(HostSceneTarget, (unsigned)&scene, (unsigned)callback, castle, reply);
        actor = scene.actor;
        switch (reply) {
        case 0: return;
        case 1:
            loadActorModel(&actor->lighting, scene.model, 0);
            initModelAnimation(&actor->lighting, scene.bank, scene.clip);
            break;
        case 2: registerActor(actor); break;
        case 3: unregisterActor(actor); break;
        case 4: initModelAnimation(&actor->lighting, scene.bank, scene.clip); break;
        case 5: {
            Vec4 direction = {0, -1, 0, 0};
            addBloodMark(&scene.blood, &direction, 0, 3);
            spawnStagePickup(&scene.pickup, ItemCodeBase + ItemId::DoorKey);
            break;
        }
        case 6: advanceModelAnimation(&actor->lighting); break;
        case 7: drawActorModel(&actor->lighting, 2); return;
        default: fail("Invalid scene target action", reply);
        }
    }
}
}
void createStage0Boss() { encounter(nullptr, updateStage0Boss, false); }
void createStage2Boss() { encounter(nullptr, updateStage2Boss, true); }
void updateStage0Boss(void *task) { encounter((Actor *)task, nullptr, false); }
void updateStage2Boss(void *task) { encounter((Actor *)task, nullptr, true); }
