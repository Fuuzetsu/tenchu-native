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

#include "actor_contact.h"
#include "item_use.h"
#include "item_hook.h"
#include "gero.h"
#include "character.h"
#include "equipment.h"
#include "fire_breath.h"
#include "guard.h"
#include "model.h"
#include "replay_effects.h"
#include "timed_flash.h"

static_assert(__builtin_offsetof(AttackPulse, hit) == 184);
static_assert(__builtin_offsetof(TrapContact, flags) == 570);
static_assert(__builtin_offsetof(BlastContact, flags) == 184);
static_assert(__builtin_offsetof(GeroContact, stop) == 168);
static_assert(__builtin_offsetof(WorldItem, trappedActor) == 712);

int checkActorDamage(Actor *actor) {
    struct {
        ReactionScene reaction;
        ActorAction standby;
        unsigned short *skills;
        unsigned codes, player;
        CollisionBody *body;
        short *paired, *puppet;
        unsigned mission, final;
        TaskCallback hook;
        unsigned subject, value;
    } scene{{}, standByAction, activeSkills, inputCodes, (unsigned)isPlayerActor(actor),
            actor->source, &stageActors.pairedAttackDelay, &stageActors.puppetActive,
            missionFlags, (unsigned)inStage9FinalPhase(actor), returnHook};
    unsigned event = 0;
    for (;;) {
        event = request(HostDispatchDamage, (unsigned)actor, (unsigned)&scene, event);
        switch (event) {
        case 0: case 2: return event;
        case 3: actor->type->behaviors[7](actor); break;
        case 4: playActorSound(27, (Actor *)scene.subject); break;
        case 5: createGuardCancel((ActorAttachment *)scene.subject, (ModelLighting *)scene.value, 6, 0); break;
        case 6:
            playHitEffects(actor, scene.body, 1);
            updateAttackerEffect(actor, scene.body);
            break;
        case 7: {
            Vec4 handle;
            createPuppet(&actor->lighting, &actor->health, scene.value);
            jointPosition(&handle, &((Actor *)scene.body)->lighting, 19);
            createHandle(&handle);
            break;
        }
        case 8: startPairedScene((Actor *)scene.subject, actor); return 2;
        case 9: startTimedFlash(2, 6); break;
        case 10: startBreathHitEffect(&actor->lighting, scene.value); return 2;
        case 11: applyTimedEffect(actor, 20, 0, 2, (Actor *)scene.subject); break;
        default: fail("RFD damage event", event);
        }
    }
}
