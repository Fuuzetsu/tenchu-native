#include "host.h"
#include "effects.h"
#include "stage_ripple.h"
#include "stage.h"
#include "screen.h"

extern int effectViewIndex;
static_assert(sizeof(RippleSource) == 44 && sizeof(StageRipple) == 124);
static_assert(__builtin_offsetof(StageRipple, life) == 118);

static const TaskCallback rings[] = {
    updateStageRipple, drawStageRipple, updateWideRipple, drawWideRipple
};

RippleSource *createRippleSource(ModelLighting *model) {
    return (RippleSource *)request(HostRippleEmitter, (unsigned)model, (unsigned)updateRippleSource);
}
void updateRippleSource(void *data) {
    request(HostStepRippleEmitter, (unsigned)data, currentStage, (unsigned)rings, stageSignals & EndStage);
}
StageRipple *createStageRipple(const Vec4 *p) {
    return (StageRipple *)request(HostStageRipple, (unsigned)p, currentStage, (unsigned)rings);
}
StageRipple *createWideRipple(const Vec4 *p) {
    return (StageRipple *)request(HostStageRipple, (unsigned)p, currentStage, (unsigned)rings, 1);
}

static void ripple(void *data, bool wide, bool update) {
    EffectFrame frame;
    unsigned mode = wide | (update ? 2 | (stageSignals & EndStage ? 4 : 0) : 0);
    if (request(HostStepRipple, (unsigned)data, currentStage, (unsigned)&frame, mode))
        effectViewIndex = frame.split;
}
void updateStageRipple(void *data) { ripple(data, false, true); }
void drawStageRipple(void *data) { ripple(data, false, false); }
void updateWideRipple(void *data) { ripple(data, true, true); }
void drawWideRipple(void *data) { ripple(data, true, false); }
