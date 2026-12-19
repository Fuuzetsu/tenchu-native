#include "host.h"
#include "effects.h"
#include "arm_effect.h"
#include "guard_cancel.h"
#include "stage.h"

extern int effectViewIndex;
static_assert(sizeof(MagicGuard) == 224 && __builtin_offsetof(MagicGuard, rings) == 60);
static_assert(sizeof(GuardCancel) == 2280 && __builtin_offsetof(GuardCancel, waves) == 2108);

Task *createGuardCancel(ActorAttachment *attachment, ModelLighting *model, short joint, int) {
    struct {
        TaskCallback update, draw;
        EffectFrame frame;
    } context = {updateGuardCancel, drawGuardCancel, {}};
    return (Task *)request(HostGuardCancel, (unsigned)attachment, (unsigned)model, joint, (unsigned)&context);
}

Task *createMagicGuard(ModelLighting *model, Vec4 *position, float radius) {
    static const TaskCallback callbacks[] = {updateMagicGuard, drawMagicGuard};
    return (Task *)request(HostMagicGuard, (unsigned)model, (unsigned)position, (unsigned)&radius, (unsigned)callbacks);
}

static void step(void *data, bool magic, bool update) {
    EffectFrame frame;
    unsigned mode = magic | (update ? 2 | (stageSignals & EndStage ? 4 : 0) : 0);
    if (request(HostStepGuardEffect, (unsigned)data, (unsigned)&frame, mode))
        effectViewIndex = frame.split;
}
void updateMagicGuard(void *data) { step(data, true, true); }
void drawMagicGuard(void *data) { step(data, true, false); }
void updateGuardCancel(void *data) { step(data, false, true); }
void drawGuardCancel(void *data) { step(data, false, false); }
