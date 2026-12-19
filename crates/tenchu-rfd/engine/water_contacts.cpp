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

#include "model_draw.h"
#include "model_effects.h"
#include "surface_effects.h"
#include "game_state.h"

static_assert(sizeof(Breath) == 320 && sizeof(Bubbles) == 44 && sizeof(FootWaterSplash) == 96);
Breath *createBreath(ModelLighting *model, float *health) {
    return (Breath *)request(HostColdBreath, (unsigned)model, (unsigned)health,
                             (unsigned)updateBreath, (unsigned)drawBreath);
}

static void coldBreath(void *data, bool update) {
    struct {
        EffectFrame frame;
        unsigned render = renderFrame, display = displayFlags;
    } scene;
    request(HostStepColdBreath, (unsigned)data, (unsigned)&scene, update, stageSignals & EndStage);
}
void updateBreath(void *data) { coldBreath(data, true); }
void drawBreath(void *data) { coldBreath(data, false); }

Bubbles *createBubbles(ModelLighting *model, float *health) {
    return (Bubbles *)request(HostBubbles, (unsigned)model, (unsigned)health,
                             (unsigned)updateBubbles, currentStage);
}
void updateBubbles(void *data) {
    auto *bubbles = (Bubbles *)data;
    float level;
    unsigned scene[]{(unsigned)currentStage, renderFrame, (unsigned)(stageSignals & EndStage)};
    if (request(HostStepBubbles, (unsigned)data, (unsigned)scene, (unsigned)&level))
        createFootWaterSplash(&bubbles->model->position, level, bubbles->model, 0, 0);
}
void createFootWaterSplash(const Vec4 *p, float height, ModelLighting *model, unsigned char direction, unsigned char mode) {
    unsigned args[]{(unsigned)p, __builtin_bit_cast(unsigned, height), (unsigned)model, direction, mode};
    request(HostFootRings, (unsigned)args, (unsigned)updateFootWaterSplash, (unsigned)drawFootWaterSplash);
}
static void footRings(void *data, bool update) {
    EffectFrame frame;
    if (request(HostStepFootRings, (unsigned)data, (unsigned)&frame, update, stageSignals & EndStage))
        effectViewIndex = frame.split;
}
void updateFootWaterSplash(void *data) { footRings(data, true); }
void drawFootWaterSplash(void *data) { footRings(data, false); }
