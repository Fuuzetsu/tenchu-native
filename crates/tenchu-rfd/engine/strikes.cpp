#include "host.h"
#include "stage.h"
#include "results.h"

namespace {
struct Damage { unsigned mask; float power; unsigned flags; };
}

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

void setAttachmentVisibility(ModelLighting *model, int visible, int alternate) {
    request(HostAttachmentVisibility, (unsigned)model, visible, alternate);
}
void requestModelEffect(ModelLighting *model, int enable) {
    request(HostModelEffect, (unsigned)model, enable);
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
