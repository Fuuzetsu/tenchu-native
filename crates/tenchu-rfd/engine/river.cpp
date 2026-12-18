#include "host.h"
#include "effects.h"
#include "game_state.h"
#include "lens_flare.h"
#include "mission_event.h"
#include "stage.h"
#include "stage26_river.h"
#include "water_pillar.h"

extern int effectViewIndex;
void drawDirectionalEffect(int id, float strength, Vec4 *position, int fromCamera) {
    EffectFrame frame;
    request(HostFlare, (unsigned)&frame, (unsigned)id | (fromCamera ? 0x80000000u : 0),
            __builtin_bit_cast(unsigned, strength), (unsigned)position);
    effectViewIndex = frame.split;
}

namespace {
void river(Task *task, bool advance) {
    EffectFrame frame;
    unsigned flags = advance | ((stageSignals & EndStage) ? 2u : 0) |
                     ((missionFlags & SceneRunning) ? 4u : 0);
    if (request(HostRiver, (unsigned)task, (unsigned)&frame, flags, eventCut)) destroyTask(task);
}
void update(void *data) { river((Task *)data, true); }
void draw(void *data) { river((Task *)data, false); }

void start(unsigned kind) {
    unsigned callbacks[] = {(unsigned)update, (unsigned)draw, (unsigned)eventCut};
    request(HostStartRiver, kind, (unsigned)callbacks);
}
}

void createStage26FallWater() { start(0); }
void createStage26River() { start(1); }
void createStage26RiverFlash() { start(2); }
