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
