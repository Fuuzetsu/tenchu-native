#include "host.h"
#include "effects.h"
#include "draw_queue.h"
#include "skill_demo.h"

namespace {
void submit(void *data, bool update) {
    EffectFrame frame;
    TexturedPacket packet;
    unsigned flags = (stageSignals & EndStage) | (gameFlags & Timing50Hz) | (update ? 2 : 0);
    unsigned slot = request(HostSkillEffect, (unsigned)data, (unsigned)&frame, (unsigned)&packet, flags);
    if (slot) {
        drawQueue.resetBlend();
        drawQueue.selectTexture(slot);
        drawQueue.texturedQuad(&packet);
    }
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
Task *createSkillDisc(SkillDisplay *display) { return start(display, 3); }
Task *createSkillRing(SkillDisplay *display, float spin) { return start(display, spin > 0 ? 4 : 5); }
Task *createSkillSymbols(SkillDisplay *display) { return start(display, 6); }
Task *createSkillLight(SkillDisplay *display) { return start(display, 7); }
Task *createSkillFlash(SkillDisplay *display) { return start(display, 8); }
Task *createSkillBackdrop(SkillDisplay *display) { return start(display, 9); }

static_assert(sizeof(TexturedPacket) == 160 && __builtin_offsetof(TexturedPacket, uv) == 128);
