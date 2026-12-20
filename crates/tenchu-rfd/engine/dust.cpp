#include "host.h"
#include "effects.h"
#include "attachment_dust.h"
#include "stage_dust.h"
#include "frame_effects.h"
#include "tracked_effects.h"
#include "stage_collision.h"
#include "screen.h"

extern const TaskCallback stageRings[], stageSprays[];

static_assert(sizeof(GroundDust) == 444 && sizeof(ColoredDust) == 1584);
static_assert(sizeof(AttachmentDust) == 116 && sizeof(WeaponDustCloud) == 316);
static_assert(__builtin_offsetof(EquipmentAttachment, trailIndex) == 166);
static_assert(AttackActive == 0x1000);

static_assert(sizeof(SmokeBall) == 1784 && sizeof(SmokeShadow) == 68);

namespace {
void smoke(void *task, bool advance) {
    EffectFrame frame;
    unsigned flags = advance | (stageSignals & EndStage ? 2u : 0);
    unsigned index = (unsigned)&((CollisionWork *)spriteBuffer)->best[0].index;
    unsigned result = request(HostStepSmokeBall, (unsigned)task, (unsigned)&frame, flags, index);
    if (result == 1) destroyTask((Task *)task);
    if (result == 2) effectViewIndex = frame.split;
}
void tickSmoke(void *task) { smoke(task, true); }
void drawSmokeBallTask(void *task) { smoke(task, false); }
const TaskCallback smokeCallbacks[] = {tickSmoke, drawSmokeBallTask};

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

void createSmokeBall(ModelLighting *owner, Vec4 *position) {
    request(HostStartSmokeBall, (unsigned)owner, (unsigned)position, (unsigned)smokeCallbacks, gameFlags & Timing50Hz);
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

extern const TaskCallback weatherCallbacks[2];
extern int effectViewIndex;
static_assert(sizeof(HitSpark)==476);

namespace {
const TaskCallback sparkCallbacks[] = {updateHitSpark,drawHitSpark};
void contact(Actor *actor,unsigned value,unsigned kind) {
    Vec4 point;
    unsigned sources[] = {(unsigned)currentStage, gameFlags & SplitScreen, (unsigned)stageRings, (unsigned)stageSprays,
                          (unsigned)callbacks, (unsigned)weatherCallbacks, (unsigned)sparkCallbacks, (unsigned)&point};
    request(HostFootContact,(unsigned)actor,value,kind,(unsigned)sources);
}
void spark(void *data,bool advance) {
    EffectFrame frame;
    unsigned state = advance | (stageSignals & EndStage ? 2u : 0);
    if (request(HostStepFootSpark,(unsigned)data,(unsigned)&frame,state)) effectViewIndex=frame.split;
}
}
void stepJointEffect(Actor *actor,unsigned short joint) { contact(actor,joint,1); }
void dustyJointEffect(Actor *actor,unsigned short joint) { contact(actor,joint,2); }
void rippleJointEffect(Actor *actor,unsigned short joint) { contact(actor,joint,3); }
void splashActorEffect(Actor *actor,unsigned short spread) { contact(actor,spread,4); }
Task *createHitSpark(Vec4 *point) {
    return (Task *)request(HostFootSpark,(unsigned)point,(unsigned)sparkCallbacks);
}
void updateHitSpark(void *data) { spark(data,true); }
void drawHitSpark(void *data) { spark(data,false); }
