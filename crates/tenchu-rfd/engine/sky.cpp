#include "host.h"
#include "controller.h"
#include "game_state.h"
#include "mission_event.h"
#include "skill_demo.h"
#include "sky.h"
#include "view.h"
#include "stage.h"
#include "stage_control.h"
#include "stage_moon.h"
#include "stage_resources.h"

int effectViewIndex;
int moonActive;

static_assert(sizeof(SkyDome) == 48);

#include "projection.h"
#include "screen.h"
#include "stage_control.h"
extern unsigned stageBlockCount;

void bindSky() {
    unsigned data[] = {(unsigned)&stageSignals, (unsigned)&stageActive, (unsigned)&activeAreaMask,
        (unsigned)&stageBlockCount, (unsigned)&primaryCamera, (unsigned)&primaryView.view,
        (unsigned)viewports, (unsigned)&projection, (unsigned)&moonActive,
        (unsigned)&eventCut, (unsigned)&stageEventIndex, (unsigned)&gameMode, (unsigned)&mission,(unsigned)loadedAreas,(unsigned)&stageViewMode,(unsigned)&primaryView.viewProjection,(unsigned)&displayFlags};
    request(HostBindSky, (unsigned)data);
}
void startSkyPreset(int preset) { request(HostStartSky, currentStage, stageLayout, preset); }
void startSky() { startSkyPreset(-1); }
void selectSky(int variant) { request(HostSelectSky, currentStage, stageLayout, variant); }
void stopSky() { request(HostStopSky); }
void startLandscape() { request(HostStartLandscape, currentStage, stageLayout); }
void startFootprints() { request(HostFootprints, 1); }
void stopFootprints() { request(HostFootprints, 0); }
