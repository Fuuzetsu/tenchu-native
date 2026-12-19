#include "host.h"
#include "activity.h"
#include "attachment.h"
#include "bleed.h"
#include "hya_effects.h"
#include "gero.h"
#include "bo_blood.h"
#include "model_draw.h"
#include "effects.h"
#include "game_state.h"
#include "mission_event.h"
#include "screen.h"
#include "settings.h"
#include "stage_collision.h"
#include "stage_control.h"
#include "stage_props.h"
#include "stage_resources.h"
extern int effectViewIndex;

namespace {
void submit(void *task, bool advance) {
    struct {
        EffectFrame frame;
        AreaActivity activity;
        int layout, event;
        unsigned mission, index, setting, display, rendered;
        int cut;
    } state;
    state.rendered = renderFrame;
    state.cut = eventCut;
    state.setting = regionalEffectMode;
    state.display = displayFlags;
    state.layout = stageLayout;
    state.event = stageEventIndex;
    state.mission = missionFlags;
    state.index = (unsigned)&((CollisionWork *)spriteBuffer)->best[0].index;
    unsigned flags = advance | ((stageSignals & EndStage) ? 2u : 0);
    auto status = request(HostDrawBlood, (unsigned)task, (unsigned)&state, flags);
    if (status & 2) effectViewIndex = state.frame.split;
    if (status & 1) destroyTask((Task *)task);
}

void update(void *task) { submit(task, true); }
void draw(void *task) { submit(task, false); }
}

int bloodEffectMode() { return request(HostBloodMode, regionalEffectMode); }
void createBloodMarks() {
    request(HostStartBlood, (unsigned)update, (unsigned)draw);
}
Task *createDeathEffect(Vec4 *position) {
    unsigned flags = bloodEffectMode() | ((gameFlags & SplitScreen) ? 4u : 0);
    return (Task *)request(HostStartBlood, (unsigned)update, (unsigned)draw, (unsigned)position, flags);
}
void startDeathEffect(Vec4 *position) { createDeathEffect(position); }

void addBloodMark(const Vec4 *point, const Vec4 *normal, float ground, short surface) {
    if (bloodEffectMode() == 1)
        request(HostAddBlood, (unsigned)point, (unsigned)normal, __builtin_bit_cast(unsigned, ground), surface);
}
namespace {
Task *cut(ModelLighting *model, unsigned short joint, const Vec4 *direction, short flags, bool streams) {
    unsigned input[] = {(unsigned)model, joint, (unsigned)direction, (unsigned)(unsigned short)flags, regionalEffectMode};
    return (Task *)request(HostStartCut, (unsigned)update, (unsigned)draw, (unsigned)input, streams);
}
}
void createCutEffect(Actor *, ModelLighting *model, unsigned short joint, Vec4 *direction, short flags) {
    cut(model, joint, direction, flags, false);
}
void createForwardCut(Actor *, ModelLighting *model, unsigned short joint, short flags) {
    cut(model, joint, nullptr, flags, false);
}
Task *createCutStreams(ModelLighting *model, unsigned short joint, const Vec4 *direction, short flags) {
    return cut(model, joint, direction, flags, true);
}

extern const TaskCallback bleedCallbacks[] = {update, draw};

Task *createBleed(ModelLighting *model, short joint, const Vec4 *offset, const Vec4 *direction, short flags) {
    unsigned input[] = {(unsigned)model, (unsigned)(unsigned short)joint, (unsigned)offset, (unsigned)direction,
                        (unsigned)(unsigned short)flags, regionalEffectMode, (unsigned)eventCut};
    return (Task *)request(HostStartBleed, (unsigned)update, (unsigned)draw, (unsigned)input);
}
void createJoint11Bleed(ModelLighting *model, short flags) {
    createBleed(model, 11, nullptr, nullptr, flags);
}

BoBlood *createBoBlood(ModelLighting *model) {
    return (BoBlood *)request(HostStartBurst, (unsigned)update, (unsigned)draw, (unsigned)model);
}

namespace {
void blade(EquipmentAttachment *item, bool advance) {
    EffectFrame frame;
    unsigned args[] = {advance, stageSignals & 1, (unsigned)item->trail[item->trailIndex & 7]};
    request(HostAttachmentBlood, (unsigned)&frame, (unsigned)&item->blood, (unsigned)item->parentModel, (unsigned)args);
}
}
void updateAttachmentBlood(EquipmentAttachment *item) { blade(item, true); }
void drawAttachmentBlood(EquipmentAttachment *item) { blade(item, false); }

namespace {
Task *sceneSpray(const Vec4 *position, bool drops) {
    unsigned args[] = {(unsigned)position, regionalEffectMode, (unsigned)eventCut};
    return (Task *)request(HostStartCutsceneSpray, (unsigned)update, (unsigned)draw, (unsigned)args, drops);
}
}
Task *createHyaBlood(const Vec4 *position) { return sceneSpray(position, false); }
Task *createHyaDrops(const Vec4 *position) { return sceneSpray(position, true); }

GeroSpray *createGeroSpray(ModelLighting *model) {
    return (GeroSpray *)request(HostStartPoison, (unsigned)update, (unsigned)draw, (unsigned)model, 0);
}
void createOniMist(const Vec4 *position) {
    request(HostStartPoison, (unsigned)update, (unsigned)draw, (unsigned)position, 1);
}
