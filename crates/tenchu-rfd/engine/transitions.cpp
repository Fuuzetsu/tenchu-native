#include "host.h"
#include "effects.h"
#include "change_effect.h"
#include "cut_actions.h"
#include "timed_flash.h"
#include "screen.h"

static_assert(sizeof(ChangeCloud) == 1344 && sizeof(TimedFlash) == 48);

namespace {
void step(void *task, bool advance) {
    EffectFrame frame;
    unsigned flags = advance | (stageSignals & EndStage ? 2u : 0) | (gameFlags & Timing50Hz ? 4u : 0);
    if (request(HostStepTransition, (unsigned)task, (unsigned)&frame, flags))
        destroyTask((Task *)task);
}
void tick(void *task) { step(task, true); }
void draw(void *task) { step(task, false); }
const TaskCallback callbacks[] = {tick, draw};
}

Task *spawnChangeEffect(const Vec4 *position, int) {
    return (Task *)request(HostChangeCloud, (unsigned)callbacks, (unsigned)position);
}
Task *createCutFlash(const Vec4 *position, int duration) {
    return (Task *)request(HostCutFlash, (unsigned)callbacks, (unsigned)position, duration);
}
TimedFlash *startTimedFlash(short hold, short fade) {
    EffectFrame frame;
    return (TimedFlash *)request(HostTimedFlash, (unsigned)callbacks, hold, fade, (unsigned)&frame);
}
