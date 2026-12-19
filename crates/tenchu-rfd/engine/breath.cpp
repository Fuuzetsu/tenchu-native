#include "host.h"
#include "effects.h"
#include "fire_breath.h"
#include "screen.h"

static_assert(sizeof(FireBreath) == 3084 && sizeof(FireBreathManager) == 15464);
FireBreathManager *fireBreaths;

void startFireBreathManager() {
    fireBreaths = (FireBreathManager *)request(HostBreathManager, (unsigned)updateFireBreaths,
                                              (unsigned)drawFireBreaths);
}

void updateFireBreaths(void *data) {
    if (stageSignals & EndStage) {
        fireBreaths = nullptr;
        request(HostBreathFrame, (unsigned)data);
    } else {
        EffectFrame frame;
        request(HostBreathFrame, (unsigned)data, (unsigned)&frame, 1);
    }
}

void drawFireBreaths(void *data) {
    EffectFrame frame;
    request(HostBreathFrame, (unsigned)data, (unsigned)&frame);
}

static_assert(__builtin_offsetof(Actor, enemyEffects[3]) == 1388);

void cancelFireBreath(Actor *actor) {
    request(HostCancelBreath, (unsigned)actor, (unsigned)fireBreaths);
}

void initAttackBody(AttackBody *body, Actor *owner, float damage, float radius,
                    float height, unsigned flags, signed char shape) {
    struct {
        float damage, radius, height;
        unsigned flags;
        int shape;
    } attack{damage, radius, height, flags, shape};
    request(HostAttackBody, (unsigned)body, (unsigned)owner, (unsigned)&attack);
}
