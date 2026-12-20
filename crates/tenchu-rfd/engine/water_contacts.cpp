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
StageRipple *createWideRipple(const Vec4 *p) {
    return (StageRipple *)request(HostStageRipple, (unsigned)p, currentStage, 1);
}

static_assert(sizeof(WaterSpray) == 224 && __builtin_offsetof(WaterSpray, life) == 212);
void createStandingSpray(const Vec4 *position) {
    request(HostStartSpray, (unsigned)position, currentStage);
}
void createWaterSpray(Vec4 *position, int spread) {
    request(HostStartSpray, (unsigned)position, currentStage, 1 | ((unsigned)spread << 16));
}
void createFineSpray(const Vec4 *position) {
    request(HostStartSpray, (unsigned)position, currentStage, 2);
}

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
void createFootWaterSplash(const Vec4 *p, float height, ModelLighting *model, unsigned char direction, unsigned char mode) {
    unsigned args[]{(unsigned)p, __builtin_bit_cast(unsigned, height), (unsigned)model, direction, mode};
    request(HostFootRings, (unsigned)args);
}
