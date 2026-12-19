#include "host.h"
#include "effects.h"
#include "skill_effects.h"

static_assert(sizeof(RfsCharge) == 568 && sizeof(SkillPrayer) == 2004);
static_assert(sizeof(SkillGlyphs) == 276 && sizeof(RfsDash) == 388);
static_assert(sizeof(DashDust) == 228 && __builtin_offsetof(ModelLighting, position) == 112);

extern int effectViewIndex;

namespace {
void tick(void *);
void draw(void *);
const TaskCallback callbacks[] = {tick, draw, emptyTask};
void step(void *task, bool advance) {
    EffectFrame frame;
    unsigned flags = advance | (stageSignals & EndStage ? 2u : 0) | (currentStage == 1 ? 4u : 0);
    unsigned result = request(HostStepWrath, (unsigned)task, (unsigned)&frame, flags, (unsigned)callbacks);
    if (result == 1) destroyTask((Task *)task);
    if (result == 2) effectViewIndex = frame.split;
}
void tick(void *task) { step(task, true); }
void draw(void *task) { step(task, false); }

Task *start(unsigned code, ModelLighting *model, int *action = nullptr) {
    return (Task *)request(HostStartWrath, code, (unsigned)model, (unsigned)action, (unsigned)callbacks);
}
}

Task *createRfsDash(ModelLighting *model) { return start(41, model); }
Task *createRfsCharge(ModelLighting *model) { return start(42, model); }
Task *createRfsPrayer(ModelLighting *model, int *action) { return start(43, model, action); }
Task *createAfsPrayer(ModelLighting *model, int *action) { return start(44, model, action); }
Task *createDashDust(ModelLighting *model) { return start(0, model); }
