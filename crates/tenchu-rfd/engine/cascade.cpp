#include "host.h"
#include "activity.h"
#include "character.h"
#include "effects.h"
#include "game_state.h"
#include "mission_event.h"
#include "stage_resources.h"
#include "view.h"
#include "water_pillar.h"

Task *stage26Waterfall;

namespace {
void step(void *task, bool advance) {
    struct {
        EffectFrame frame;
        AreaActivity activity;
        Vec4 eye;
        int cut;
    } state;
    unsigned flags = advance | ((stageSignals & EndStage) ? 2u : 0);
    state.eye = primaryCamera->eye;
    state.cut = eventCut;
    if (request(HostCascade, (unsigned)task, (unsigned)&state, flags)) {
        if (task == stage26Waterfall)
            stage26Waterfall = nullptr;
        destroyTask((Task *)task);
    }
}
void update(void *task) { step(task, true); }
void draw(void *task) { step(task, false); }

unsigned start(unsigned kind, const Vec4 *origin = nullptr) {
    unsigned callbacks[] = {(unsigned)update, (unsigned)draw};
    return request(HostStartCascade, kind, (unsigned)callbacks, (unsigned)origin, stageLayout == Ayame);
}
}

void startStage4Waterfalls() { start(4); }
void startStage6Waterfalls() { start(6); }
Task *createStage26Waterfall() {
    stage26Waterfall = (Task *)start(0);
    return stage26Waterfall;
}
Task *createWaterfallSpray() { return (Task *)start(1); }
Task *createWaterPillar(const Vec4 *position) { return (Task *)start(2, position); }
