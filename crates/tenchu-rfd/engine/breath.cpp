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

FireBreath *createFireBreath(ModelLighting *model, int duration) {
    return (FireBreath *)request(HostStartBreath, (unsigned)fireBreaths, (unsigned)model, duration);
}

void stopFireBreath(FireBreath *flame) {
    request(HostStopBreath, (unsigned)fireBreaths, (unsigned)flame);
}
