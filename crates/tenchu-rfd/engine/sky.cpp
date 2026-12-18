#include "host.h"
#include "controller.h"
#include "draw_queue.h"
#include "game_state.h"
#include "mission_event.h"
#include "skill_demo.h"
#include "sky.h"
#include "view.h"
#include "stage.h"
#include "stage_moon.h"
#include "stage_resources.h"

unsigned deviceAddress();
unsigned textureId(Texture *);
int effectViewIndex;
int moonActive;

static_assert(sizeof(SkyDome) == 48);

void updateSky(void *) { request(HostUpdateSky); }
void startSkyPreset(int preset) {
    unsigned callbacks[] = {(unsigned)updateSky, (unsigned)emptyTask};
    request(HostStartSky, currentStage, stageLayout, preset, (unsigned)callbacks);
}
void startSky() { startSkyPreset(-1); }
void selectSky(int variant) { request(HostSelectSky, currentStage, stageLayout, variant); }
void stopSky() { request(HostStopSky); }

void updateLandscape(void *task) {
    if (stageSignals & EndStage) request(HostStopLandscape, (unsigned)task);
}
void startLandscape() {
    request(HostStartLandscape, currentStage, stageLayout, (unsigned)updateLandscape);
}

static void moon(void *task, unsigned stage) {
    if (stageSignals & EndStage) {
        destroyTask((Task *)task);
        moonActive = 0;
        return;
    }
    struct {
        Vec4 eye;
        float playerX;
        unsigned suspended, cutscene, cut, event;
    } scene = {};
    if (stage == 3) {
        scene.eye = primaryCamera->eye;
        scene.playerX = mission->player->position.x;
        scene.suspended = gameplaySuspended();
        scene.cutscene = getGameMode() == InCutscene;
        scene.cut = eventCut;
        scene.event = stageEventIndex;
    }
    moonActive = request(HostUpdateMoon, stage, (unsigned)&scene);
}
void updateStage3Moon(void *task) { moon(task, 3); }
void updateStage13Moon(void *task) { moon(task, 13); }
void updateStage29Moon(void *task) { moon(task, 29); }
void updateStage30Moon(void *task) { moon(task, 30); }

void drawSky(int viewport) {
    if (demoFlags & 1) return;
    struct {
        Vec4 primary, eye, target;
        float centerX, centerY, nearPlane, farPlane;
        unsigned stage, layout, viewport, connected, suspended, moon;
        unsigned textures[8];
    } view = {};
    Camera *camera = viewport < 2 ? primaryCamera : secondaryCamera;
    if (primaryCamera) view.primary = primaryCamera->eye;
    if (camera) {
        view.eye = camera->eye;
        view.target = camera->target;
    }
    const auto &port = viewports[viewport];
    view.centerX = port.centerX;
    view.centerY = port.centerY;
    view.nearPlane = port.nearPlane;
    view.farPlane = port.farPlane;
    view.stage = currentStage;
    view.layout = stageLayout;
    view.viewport = viewport;
    view.connected = isSessionConnected();
    view.suspended = gameplaySuspended();
    view.moon = moonActive;
    unsigned slots[] = {2, 10, 11, 15, 47, 134, 135, 234};
    for (int i = 0; i < 8; ++i) view.textures[i] = textureId(drawQueue.textures[slots[i]]);
    if (request(HostDrawSky, (unsigned)&view, deviceAddress())) effectViewIndex = viewport >= 2;
}
