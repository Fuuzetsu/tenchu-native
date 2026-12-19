// Scene requests still enter the stage, camera and shared model callbacks.
#include "actor_assets.h"
#include "actor_terrain.h"
#include "camera_control.h"
#include "cut_commands.h"
#include "event_props.h"
#include "model_channel.h"
#include "model_draw.h"
#include "pause.h"
#include "player_frame.h"
#include "stage_collision.h"
#include "stage_control.h"
#include "stage_props.h"

extern ApiMatrix boundsTransform;
namespace {
struct Roles {
    unsigned stage = currentStage, layout = stageLayout;
    unsigned *mission = &missionFlags;
    unsigned pal = gameFlags & Timing50Hz, shutdown = enemyShutdown;
    unsigned char *data = eventScene;
    int frame = previousEventFrame, cut = eventCut, cuts = eventCutCount;
    unsigned bank = sceneFlags;
    float *origin = eventOrigin, *camera = previousEventCamera;
    unsigned hit = (unsigned)&((CollisionWork *)spriteBuffer)->best[0].index;
    TaskCallback play = updateEventPlayer, draw = drawEventActor, wait = waitForMission, resume = resumeEventActor;
    TaskCallback equipped = drawEquippedProp, attached = drawAttachedProp, layered = drawLayeredProp;
    TaskCallback placed = drawActorProp, light = updatePropLight;
    WeaponBindings *weapons;
    Vec4 offset;
    unsigned arg;
};
static_assert(sizeof(Roles)==28*4);
static_assert(__builtin_offsetof(Actor, eventFlags)==1896 && __builtin_offsetof(Actor, eventEquipment)==2006);
static_assert(__builtin_offsetof(ModelChannel, flags)==26);
static_assert(sizeof(EventProp)==480 && sizeof(EventPropLight)==80);

void actorTask(void *task, Service service) {
    Actor *actor = (Actor *)task;
    WeaponBindings weapons;
    Roles ctx;
    ctx.weapons = &weapons;
    unsigned step = 0;
    while ((step = request(service, (unsigned)actor, (unsigned)&ctx, step))) {
        switch (step & 255) {
        case 1: updateStage(actor); break;
        case 2: updateActorTimers(actor); break;
        case 3: destroyEnemy(actor); break;
        case 4: initMotionAtOffset(&actor->lighting, (unsigned char *)ctx.arg, 0); break;
        case 5: advanceModelAnimation(&actor->lighting); break;
        case 6: drawActorModel(&actor->lighting, ctx.arg); break;
        case 7: playActorAnimation(actor, ctx.arg, 0); break;
        case 8:
            changeCameraMode(actor->playerIndex, actor->cameraMode, 0, &actor->stagePosition, actor->viewHeading, 0, 1);
            break;
        case 9: requestCheckpoint(); break;
        case 10:
            if (ctx.stage < 28 && stageCutCommands[ctx.stage])
                stageCutCommands[ctx.stage](ctx.arg >> 24 == 0x16 ? nullptr : actor, &ctx.offset,
                    ctx.arg >> 24 == 0x16 ? 0 : (ctx.arg >> 16) & 255, ctx.arg & 0xffff);
            break;
        }
        if (step < 256) break;
    }
}
struct Models {
    unsigned flags = missionFlags, display = displayFlags;
    ModelResource *resources = modelResources;
    ApiMatrix *bounds = &boundsTransform;
    ModelAttachment *cloth = activeCloth;
    void *device = graphicsDevice;
    const void *files = legacyFiles;
    TaskCallback retire = releaseEventProp, equipped = drawEquippedProp, attached = drawAttachedProp;
    TaskCallback actor = drawActorProp, scene = drawSceneProp;
};
static_assert(sizeof(Models)==48);
void propTask(void *task, Service service) {
    Models models;
    auto *prop = (EventProp *)task;
    unsigned step = 0;
    while ((step = request(service, (unsigned)task, (unsigned)&models, step))) {
        switch (step & 255) {
        case 1: initBaseMotion(&prop->model, 0); break;
        case 2: advanceModelAnimation(&prop->model); break;
        case 3: drawModel(&prop->model, step >> 8); return;
        }
    }
}
}
void drawEventActor(void *task) { actorTask(task, HostDrawRole); }
void updateEventPlayer(void *task) { actorTask(task, HostPlayRole); }
void resumeEventActor(void *task) { actorTask(task, HostResumeRole); }
void waitForMission(void *task) { actorTask(task, HostWaitRole); }

void releaseEventProp(void *task) { propTask(task, HostReleaseSceneProp); }
void drawEquippedProp(void *task) { propTask(task, HostEquippedProp); }
void drawAttachedProp(void *task) { propTask(task, HostAttachedProp); }
void drawLayeredProp(void *task) { propTask(task, HostLayeredProp); }
void drawActorProp(void *task) { propTask(task, HostActorProp); }
void drawSceneProp(void *task) { propTask(task, HostSceneProp); }
void updatePropLight(void *task) { propTask(task, HostPropLight); }
