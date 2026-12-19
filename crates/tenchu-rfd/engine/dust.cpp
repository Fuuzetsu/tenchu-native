#include "host.h"
#include "effects.h"
#include "attachment_dust.h"
#include "stage_dust.h"
#include "stage_collision.h"
#include "screen.h"

extern const TaskCallback stageRings[], stageSprays[];

static_assert(sizeof(GroundDust) == 444 && sizeof(ColoredDust) == 1584);
static_assert(sizeof(AttachmentDust) == 116 && sizeof(WeaponDustCloud) == 316);
static_assert(__builtin_offsetof(EquipmentAttachment, trailIndex) == 166);
static_assert(AttackActive == 0x1000);

namespace {
void cloud(void *task, bool advance) {
    EffectFrame frame;
    unsigned flags = advance | (stageSignals & EndStage ? 2u : 0);
    if (request(HostStepDust, (unsigned)task, (unsigned)&frame, flags))
        destroyTask((Task *)task);
}
void tick(void *task) { cloud(task, true); }
void draw(void *task) { cloud(task, false); }
const TaskCallback callbacks[] = {tick, draw};

void blade(void *task) {
    unsigned scene[] = {(unsigned)stageRings, (unsigned)stageSprays, (unsigned)callbacks,
                        (unsigned)&((CollisionWork *)spriteBuffer)->best[0].index};
    if (request(HostStepBladeDust, (unsigned)task, currentStage, (unsigned)scene, stageSignals & EndStage))
        destroyTask((Task *)task);
}
AttachmentDust *attach(Service op, EquipmentAttachment *item, unsigned *flags, float scale) {
    return (AttachmentDust *)request(op, (unsigned)item, (unsigned)flags, (unsigned)&scale, (unsigned)blade);
}
}

void createGroundDust(Vec4 *position) {
    request(HostStartDust, (unsigned)position, currentStage, (unsigned)callbacks);
}
void createGroundDust2(Vec4 *position) {
    request(HostStartDust, (unsigned)position, currentStage, (unsigned)callbacks, 1 | (gameFlags & SplitScreen ? 2u : 0));
}
Task *createColoredDust(Vec4 *position, unsigned color) {
    return (Task *)request(HostStartTintedDust, (unsigned)position, color, (unsigned)callbacks);
}
AttachmentDust *createAttachmentDust(EquipmentAttachment *item, unsigned *flags, float scale) {
    return attach(HostStartBladeDust, item, flags, scale);
}
AttachmentDust *createAttachmentSpray(EquipmentAttachment *item, unsigned *flags, float scale) {
    return attach(HostStartBladeSpray, item, flags, scale);
}
