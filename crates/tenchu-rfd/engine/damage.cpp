#include "host.h"
#include "enemy.h"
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

int applyActorDamage(Actor *actor, float amount, CollisionBody *source, unsigned flags) {
    DamageScene scene;
    scene.flags = flags;
    return request(HostApplyDamage, (unsigned)actor, (unsigned)source,
                   __builtin_bit_cast(unsigned, amount), (unsigned)&scene);
}
