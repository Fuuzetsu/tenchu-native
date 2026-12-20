#include "host.h"
#include "effects.h"
#include "attachment_dust.h"
#include "stage_dust.h"
#include "frame_effects.h"
#include "tracked_effects.h"
#include "stage_collision.h"
#include "screen.h"

static_assert(sizeof(GroundDust) == 444 && sizeof(ColoredDust) == 1584);
static_assert(sizeof(AttachmentDust) == 116 && sizeof(WeaponDustCloud) == 316);
static_assert(__builtin_offsetof(EquipmentAttachment, trailIndex) == 166);
static_assert(AttackActive == 0x1000);

static_assert(sizeof(SmokeBall) == 1784 && sizeof(SmokeShadow) == 68);

namespace {
AttachmentDust *attach(Service op, EquipmentAttachment *item, unsigned *flags, float scale) {
    return (AttachmentDust *)request(op, (unsigned)item, (unsigned)flags, (unsigned)&scale);
}
}

void createSmokeBall(ModelLighting *owner, Vec4 *position) {
    request(HostStartSmokeBall, (unsigned)owner, (unsigned)position, gameFlags & Timing50Hz);
}
void createGroundDust(Vec4 *position) {
    request(HostStartDust, (unsigned)position, currentStage);
}
void spawnMaterialEffect(Actor *actor, const Vec4 *position) {
    Vec4 point;
    request(HostMaterialEffect, (unsigned)actor, (unsigned)position, (unsigned)&point);
}
void createGroundDust2(Vec4 *position) {
    request(HostStartDust, (unsigned)position, currentStage, 1 | (gameFlags & SplitScreen ? 2u : 0));
}
Task *createColoredDust(Vec4 *position, unsigned color) {
    return (Task *)request(HostStartTintedDust, (unsigned)position, color);
}
AttachmentDust *createAttachmentDust(EquipmentAttachment *item, unsigned *flags, float scale) {
    return attach(HostStartBladeDust, item, flags, scale);
}
AttachmentDust *createAttachmentSpray(EquipmentAttachment *item, unsigned *flags, float scale) {
    return attach(HostStartBladeSpray, item, flags, scale);
}

static_assert(sizeof(HitSpark)==476);

namespace {
void contact(Actor *actor,unsigned value,unsigned kind) {
    Vec4 point;
    request(HostFootContact,(unsigned)actor,value,kind,(unsigned)&point);
}
}
void stepJointEffect(Actor *actor,unsigned short joint) { contact(actor,joint,1); }
void dustyJointEffect(Actor *actor,unsigned short joint) { contact(actor,joint,2); }
void rippleJointEffect(Actor *actor,unsigned short joint) { contact(actor,joint,3); }
void splashActorEffect(Actor *actor,unsigned short spread) { contact(actor,spread,4); }
Task *createHitSpark(Vec4 *point) {
    return (Task *)request(HostFootSpark,(unsigned)point);
}
