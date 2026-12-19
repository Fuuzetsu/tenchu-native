#include "host.h"
#include "effects.h"
#include "change_effect.h"
#include "cut_actions.h"
#include "cut_sprites.h"
#include "mission_event.h"
#include "stage_collision.h"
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

unsigned changeCallbacks() { return (unsigned)callbacks; }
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

static_assert(sizeof(MothFlash) == 388 && sizeof(DarkAura) == 1432 && sizeof(HeadFlame) == 1348);
static_assert(sizeof(Curse) == 1448 && sizeof(CutDust) == 2632);

namespace {
void cutSprites(void *task, bool advance) {
    EffectFrame frame;
    unsigned flags = advance | (unsigned(eventCut) << 16);
    if ((stageSignals & EndStage) || !(missionFlags & SceneRunning)) flags |= 2;
    unsigned index = (unsigned)&((CollisionWork *)spriteBuffer)->best[0].index;
    if (request(HostStepCutSprites, (unsigned)task, (unsigned)&frame, flags, index))
        destroyTask((Task *)task);
}
void tickCut(void *task) { cutSprites(task, true); }
void drawCut(void *task) { cutSprites(task, false); }
Task *cut(unsigned kind, void *model, unsigned value) {
    const TaskCallback table[] = {tickCut, drawCut};
    return (Task *)request(HostStartCutSprites, (unsigned)table, kind, (unsigned)model, value);
}
}

Task *createMothFlash(ModelLighting *model, short joint) {
    return cut(0, model, (unsigned(eventCut) << 16) | (unsigned short)joint);
}
Task *createDarkAura(ModelLighting *model, short duration) { return cut(1, model, duration); }
Task *createHeadFlame(ModelLighting *model, short joint) { return cut(2, model, joint); }
Task *createCurse(ActorAttachment *item) { return cut(3, item, 0); }
Task *createCutDust() { return cut(4, nullptr, 0); }
