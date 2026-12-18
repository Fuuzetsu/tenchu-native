#include "host.h"
#include "effects.h"
#include "game_state.h"
#include "model_draw.h"
#include "model_rain.h"
#include "screen.h"
#include "stage.h"
#include "stage_control.h"
#include "stage_rain.h"
#include "stage_resources.h"

namespace {
void step(void *task, bool advance) {
    struct {
        EffectFrame frame;
        int stage, layout, mode, event;
        unsigned rendering, mission;
    } state;
    state.stage = currentStage;
    state.layout = stageLayout;
    state.mode = stageViewMode;
    state.event = stageEventIndex;
    state.rendering = renderFrame;
    state.mission = missionFlags;
    unsigned flags = advance | ((stageSignals & EndStage) ? 2u : 0);
    if (request(HostDrawRain, (unsigned)task, (unsigned)&state, flags))
        destroyTask((Task *)task);
}
void update(void *task) { step(task, true); }
void draw(void *task) { step(task, false); }
}

StageRain *startStageRain() {
    return (StageRain *)request(HostStartRain, (unsigned)update, (unsigned)draw);
}
void endStageRain() { request(HostEndRain); }
Task *createRain(int amount, ModelLighting *model) {
    if (gameFlags & SplitScreen) return nullptr;
    return (Task *)request(HostStartRain, (unsigned)update, (unsigned)draw, (unsigned)model, amount);
}
int weatherRegion(int stage, const Vec4 *point) {
    return request(HostWeatherRegion, stage, currentStage, (unsigned)point);
}
