#include "host.h"
#include "effects.h"
#include "skill_demo.h"

namespace {
void submit(void *data, bool update) {
    EffectFrame frame;
    request(HostSkillEffect, (unsigned)data, (unsigned)&frame, update, (stageSignals & EndStage) | (gameFlags & Timing50Hz));
}
void step(void *data) { submit(data, true); }
void draw(void *data) { submit(data, false); }
Task *start(SkillDisplay *display, unsigned kind) {
    return (Task *)request(HostStartSkillEffect, (unsigned)display, kind, (unsigned)step, (unsigned)draw);
}
}

Task *createSkillFragments(SkillDisplay *display) { return start(display, 0); }
Task *createSkillSmoke(SkillDisplay *display) { return start(display, 1); }
Task *createSkillPanels(SkillDisplay *display) { return start(display, 2); }
