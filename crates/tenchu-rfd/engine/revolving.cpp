// Camera tasks, model resources and sound calls for the castle walls.
#include "host.h"
#include "audio.h"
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
