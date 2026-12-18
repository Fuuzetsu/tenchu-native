#include "host.h"
#include "effects.h"
#include "game_state.h"
#include "lens_flare.h"
#include "mission_event.h"
#include "stage.h"
#include "stage26_river.h"

namespace {
void river(Task *task, bool advance) {
    EffectFrame frame;
    unsigned flags = advance | ((stageSignals & EndStage) ? 2u : 0) |
                     ((missionFlags & SceneRunning) ? 4u : 0);
    if (request(HostRiver, (unsigned)task, (unsigned)&frame, flags, eventCut)) destroyTask(task);
}
void update(void *data) { river((Task *)data, true); }
void draw(void *data) { river((Task *)data, false); }

void start(unsigned kind, Vec4 *splashes = nullptr) {
    unsigned callbacks[] = {(unsigned)update, (unsigned)draw, (unsigned)eventCut};
    request(HostStartRiver, kind, (unsigned)callbacks, (unsigned)splashes);
}
}

void createStage26FallWater() { start(0); }
void createStage26River() {
    createFallSmoke();
    Vec4 splashes[8];
    start(1, splashes);
    start(2);
    start(3);
    for (auto &point : splashes) createRiverSplash(&point);
    createStage26Flare();
}
