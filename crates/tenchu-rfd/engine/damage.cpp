#include "host.h"
#include "enemy.h"
#include "actor_events.h"
#include "damage_contact.h"
#include "hit_action.h"
#include "revival.h"
#include "stage_collision.h"
#include "projection.h"
#include "input.h"
#include "model_pool.h"
#include "save.h"
#include "screen.h"

struct DamageScene {
    NativeGauge gauge;
    Actor *players[2]{playerActors[0], playerActors[1]};
    float *before = healthBeforeChange, *after = healthAfterChange;
    unsigned short *status = playerStatus;
    signed char *revive = autoRevive;
    ModelAttachment *cloth = activeCloth;
    int difficulty = gameSave.data.difficulty, alert = stageActors.alertLevel;
    unsigned flags;
};

static int damage(Service service, Actor *actor, float amount, CollisionBody *source, unsigned flags) {
    DamageScene scene;
    scene.flags = flags;
    return request(service, (unsigned)actor, (unsigned)source,
                   __builtin_bit_cast(unsigned, amount), (unsigned)&scene);
}

int applyActorDamage(Actor *actor, float amount, CollisionBody *source, unsigned flags) {
    return damage(HostApplyDamage, actor, amount, source, flags);
}
int damageActor(Actor *actor, float amount, CollisionBody *source, unsigned flags) {
    return damage(HostDamageActor, actor, amount, source, flags);
}
int damageActor(Actor *actor, float amount, CollisionBody *source) {
    return damageActor(actor, amount, source, 0);
}
float protectedDamage(Actor *actor, CollisionBody *source) {
    unsigned bits = request(HostProtectedDamage, (unsigned)actor, (unsigned)source);
    return __builtin_bit_cast(float, bits);
}
void stepHitRecoil(Actor *actor) {
    request(HostHitRecoil, (unsigned)actor, (unsigned)idleActor);
}

static_assert(__builtin_offsetof(Actor, actorSerial) == 948);
static_assert(__builtin_offsetof(Actor, recoilPhase) == 1208);
static_assert(__builtin_offsetof(Actor, damageGrace) == 1412);

struct ReactionScene {
    DamageScene damage{};
    NativeHealthQueue health;
    ActorAction idle = idleActor, recoil = stepHitRecoil;
    unsigned hit = (unsigned)&((CollisionWork *)spriteBuffer)->best[0].index;
};

int selectDamageReaction(Actor *actor, CollisionBody *source) {
    ReactionScene scene;
    int hit = request(HostSelectDamage, (unsigned)actor, (unsigned)source, (unsigned)&scene);
    if (hit < NoReaction) {
        playHitEffects(actor, source, 1);
        updateAttackerEffect(actor, source);
        hit = request(HostGuardFeedback, (unsigned)actor, (unsigned)source, (unsigned)&scene, hit);
    }
    return hit;
}
