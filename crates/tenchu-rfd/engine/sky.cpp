#include "host.h"
#include "controller.h"
#include "game_state.h"
#include "mission_event.h"
#include "skill_demo.h"
#include "sky.h"
#include "view.h"
#include "stage.h"
#include "stage_moon.h"
#include "stage_resources.h"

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
