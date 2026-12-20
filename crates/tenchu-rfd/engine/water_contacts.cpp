#include "host.h"
#include "effects.h"
#include "stage_ripple.h"
#include "stage.h"
#include "screen.h"

static_assert(sizeof(RippleSource) == 44 && sizeof(StageRipple) == 124);
static_assert(__builtin_offsetof(StageRipple, life) == 118);

RippleSource *createRippleSource(ModelLighting *model) {
    return (RippleSource *)request(HostRippleEmitter, (unsigned)model);
}
StageRipple *createStageRipple(const Vec4 *p) {
    return (StageRipple *)request(HostStageRipple, (unsigned)p, currentStage);
}

static_assert(sizeof(WaterSpray) == 224 && __builtin_offsetof(WaterSpray, life) == 212);

#include "model_draw.h"
#include "model_effects.h"
#include "surface_effects.h"
#include "game_state.h"

static_assert(sizeof(Breath) == 320 && sizeof(Bubbles) == 44 && sizeof(FootWaterSplash) == 96);
Breath *createBreath(ModelLighting *model, float *health) {
    return (Breath *)request(HostColdBreath, (unsigned)model, (unsigned)health);
}
Bubbles *createBubbles(ModelLighting *model, float *health) {
    return (Bubbles *)request(HostBubbles, (unsigned)model, (unsigned)health, currentStage);
}
