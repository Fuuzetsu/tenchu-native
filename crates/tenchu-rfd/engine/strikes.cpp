#include "host.h"
#include "stage.h"
#include "results.h"

namespace {
unsigned bits(float f) { return __builtin_bit_cast(unsigned, f); }
struct Damage { unsigned mask; float power; unsigned flags; };
}

float turnHeading(float heading, float angle) {
    unsigned result = request(HostTurnHeading, bits(heading), bits(angle));
    return __builtin_bit_cast(float, result);
}
void turnActor(Actor *actor, float angle) {
    request(HostTurnActor, (unsigned)actor, bits(angle));
}
void addActorMovement(Actor *actor, float heading, float distance) {
    request(HostActorMove, (unsigned)actor, bits(heading), bits(distance), bits(1.0f));
}
void scaleActorMovement(Actor *actor, float heading, float distance, float scale) {
    request(HostActorMove, (unsigned)actor, bits(heading), bits(distance), bits(scale));
}
void offsetActorMovement(Actor *actor, const Vec4 *offset) {
    request(HostActorOffset, (unsigned)actor, (unsigned)offset);
}
void setJointAnchors(Actor *actor) { request(HostJointAnchors, (unsigned)actor); }

void beginAttack(Actor *actor, float damage, unsigned flags, unsigned mask, short impact) {
    struct {
        Damage hit;
        short impact, final;
        unsigned codes;
        unsigned short gauge[2];
    } info = {{mask, damage, flags}, impact, (short)inStage9FinalPhase(actor), inputCodes,
              {missionStats[0].stealthGauge, missionStats[1].stealthGauge}};
    static_assert(sizeof(info) == 24);
    request(HostBeginAttack, (unsigned)actor, (unsigned)&info);
}
void endAttack(Actor *actor) { request(HostEndAttack, (unsigned)actor); }
void beginGuard(Actor *actor) { request(HostGuard, (unsigned)actor, 1); }
void endGuard(Actor *actor) { request(HostGuard, (unsigned)actor); }

void setAttachmentVisibility(ModelLighting *model, int visible, int alternate) {
    request(HostAttachmentVisibility, (unsigned)model, visible, alternate);
}
void requestModelEffect(ModelLighting *model, int enable) {
    request(HostModelEffect, (unsigned)model, enable);
}
void requestAlternateEffect(ModelLighting *model, int enable) {
    request(HostModelEffect, (unsigned)model, enable, 1);
}
void setAttackMask(ModelLighting *model, unsigned mask) {
    request(HostAttackMask, (unsigned)model, mask);
}
void setAttackDamage(ModelLighting *model, Actor *actor, unsigned mask, float damage, unsigned flags) {
    Damage hit{mask, damage, flags};
    request(HostAttackDamage, (unsigned)model, (unsigned)actor, (unsigned)&hit);
}

static_assert(__builtin_offsetof(Actor, stagePosition) == 600);
static_assert(__builtin_offsetof(Actor, movement) == 632);
static_assert(__builtin_offsetof(Actor, anchorA) == 648);
static_assert(__builtin_offsetof(Actor, anchorB) == 664);
static_assert(__builtin_offsetof(Actor, type) == 816);
static_assert(__builtin_offsetof(Actor, statusFlags) == 914);
static_assert(__builtin_offsetof(Actor, guardTime) == 1200);
static_assert(__builtin_offsetof(Actor, guardFrame) == 1202);
static_assert(__builtin_offsetof(Actor, enrageTime) == 1370);
static_assert(__builtin_offsetof(ActorType, guardDuration) == 100);
static_assert(__builtin_offsetof(CollisionBody, damage) == 76);
static_assert(__builtin_offsetof(CollisionBody, impactTime) == 90);
static_assert(__builtin_offsetof(CollisionBody, collisionFlags) == 134);
static_assert(__builtin_offsetof(CollisionBody, shape) == 137);
static_assert(__builtin_offsetof(CollisionBody, serial) == 152);
