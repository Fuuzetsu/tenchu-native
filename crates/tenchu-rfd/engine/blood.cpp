#include "host.h"
#include "activity.h"
#include "blood_effects.h"
#include "effects.h"
#include "game_state.h"
#include "mission_event.h"
#include "screen.h"
#include "settings.h"
#include "stage_collision.h"
#include "stage_control.h"
#include "stage_props.h"
#include "stage_resources.h"
extern int effectViewIndex;

// The remaining bo_draw pass shares these tile coordinates.
unsigned short bloodU[4][12], bloodV[4][12];
void initializeBloodTiles() { request(HostBloodTiles, (unsigned)bloodU, (unsigned)bloodV); }

namespace {
void submit(void *task, bool advance) {
    struct {
        EffectFrame frame;
        AreaActivity activity;
        int layout, event;
        unsigned mission, index, setting, display;
    } state;
    state.setting = regionalEffectMode;
    state.display = displayFlags;
    state.layout = stageLayout;
    state.event = stageEventIndex;
    state.mission = missionFlags;
    state.index = (unsigned)&((CollisionWork *)spriteBuffer)->best[0].index;
    unsigned flags = advance | ((stageSignals & EndStage) ? 2u : 0);
    auto status = request(HostDrawBlood, (unsigned)task, (unsigned)&state, flags);
    if (status & 2) effectViewIndex = state.frame.split;
    if (status & 1) destroyTask((Task *)task);
}

void update(void *task) { submit(task, true); }
void draw(void *task) { submit(task, false); }
}

int bloodEffectMode() { return request(HostBloodMode, regionalEffectMode); }
void createBloodMarks() {
    request(HostStartBlood, (unsigned)update, (unsigned)draw);
}
Task *createDeathEffect(Vec4 *position) {
    unsigned flags = bloodEffectMode() | ((gameFlags & SplitScreen) ? 4u : 0);
    return (Task *)request(HostStartBlood, (unsigned)update, (unsigned)draw, (unsigned)position, flags);
}
void startDeathEffect(Vec4 *position) { createDeathEffect(position); }

void addBloodMark(const Vec4 *point, const Vec4 *normal, float ground, short surface) {
    if (bloodEffectMode() == 1)
        request(HostAddBlood, (unsigned)point, (unsigned)normal, __builtin_bit_cast(unsigned, ground), surface);
}
void bloodWallAxis(Vec4 *out, const float *points) {
    request(HostBloodAxis, (unsigned)points, (unsigned)out);
}

namespace {
Task *cut(ModelLighting *model, unsigned short joint, const Vec4 *direction, short flags, bool streams) {
    unsigned input[] = {(unsigned)model, joint, (unsigned)direction, (unsigned)(unsigned short)flags, regionalEffectMode};
    return (Task *)request(HostStartCut, (unsigned)update, (unsigned)draw, (unsigned)input, streams);
}
}
void createCutEffect(Actor *, ModelLighting *model, unsigned short joint, Vec4 *direction, short flags) {
    cut(model, joint, direction, flags, false);
}
void createForwardCut(Actor *, ModelLighting *model, unsigned short joint, short flags) {
    cut(model, joint, nullptr, flags, false);
}
Task *createCutStreams(ModelLighting *model, unsigned short joint, const Vec4 *direction, short flags) {
    return cut(model, joint, direction, flags, true);
}
