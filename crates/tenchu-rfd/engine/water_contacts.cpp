#include "host.h"
#include "effects.h"
#include "stage_ripple.h"
#include "stage.h"
#include "screen.h"

extern int effectViewIndex;
static_assert(sizeof(RippleSource) == 44 && sizeof(StageRipple) == 124);
static_assert(__builtin_offsetof(StageRipple, life) == 118);

extern const TaskCallback stageRings[] = {
    updateStageRipple, drawStageRipple, updateWideRipple, drawWideRipple
};

RippleSource *createRippleSource(ModelLighting *model) {
    return (RippleSource *)request(HostRippleEmitter, (unsigned)model, (unsigned)updateRippleSource);
}
void updateRippleSource(void *data) {
    request(HostStepRippleEmitter, (unsigned)data, currentStage, (unsigned)stageRings, stageSignals & EndStage);
}
StageRipple *createStageRipple(const Vec4 *p) {
    return (StageRipple *)request(HostStageRipple, (unsigned)p, currentStage, (unsigned)stageRings);
}
StageRipple *createWideRipple(const Vec4 *p) {
    return (StageRipple *)request(HostStageRipple, (unsigned)p, currentStage, (unsigned)stageRings, 1);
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

static_assert(sizeof(WaterSpray) == 224 && __builtin_offsetof(WaterSpray, life) == 212);
extern const TaskCallback stageSprays[] = {
    updateStandingSpray, drawStandingSpray,
    updateWaterSpray, drawWaterSpray,
    updateFineSpray, drawWaterSpray
};

void createStandingSpray(const Vec4 *position) {
    request(HostStartSpray, (unsigned)position, currentStage, (unsigned)stageSprays);
}
void createWaterSpray(Vec4 *position, int spread) {
    request(HostStartSpray, (unsigned)position, currentStage, (unsigned)stageSprays, 1 | ((unsigned)spread << 16));
}
void createFineSpray(const Vec4 *position) {
    request(HostStartSpray, (unsigned)position, currentStage, (unsigned)stageSprays, 2);
}

static void spray(void *data, unsigned kind, bool update) {
    EffectFrame frame;
    unsigned mode = kind | (update ? 4 | (stageSignals & EndStage ? 8 : 0) : 0);
    if (request(HostStepSpray, (unsigned)data, currentStage, (unsigned)&frame, mode))
        effectViewIndex = frame.split;
}
void updateStandingSpray(void *data) { spray(data, 0, true); }
void updateWaterSpray(void *data) { spray(data, 1, true); }
void updateFineSpray(void *data) { spray(data, 2, true); }
void drawStandingSpray(void *data) { spray(data, 0, false); }
void drawWaterSpray(void *data) { spray(data, 1, false); }
