#include "host.h"
#include "controller.h"
#include "fade.h"
#include "overlay.h"
#include "screen.h"
#include "screen_capture.h"

int indicatorGrayscale;
extern int holdFade;

void startFade(int frames, FadeMode mode) { request(HostStartFade, frames, mode); }
void finishFade(FadeMode mode) { request(HostFinishFade, mode); }
int fadeComplete() { return request(HostFadeComplete); }
void setDimmer(float amount) { request(HostSetDimmer, __builtin_bit_cast(unsigned, amount)); }

void pulseIndicator(int x, int y, int, int restart) {
    request(HostPulseIndicator, x, y, restart, indicatorGrayscale);
}
void pulseMenuIndicator(int x, int y, int, int restart) {
    request(HostPulseMenuIndicator, x, y, restart, indicatorGrayscale);
}
void fadeIndicator(int x, int y, int) {
    request(HostFadeIndicator, x, y, 0, indicatorGrayscale);
}

void enableRamp(int player) { screenEffects = request(HostSetRamp, screenEffects, gameFlags, player, 1); }
void disableRamp(int player) { screenEffects = request(HostSetRamp, screenEffects, gameFlags, player, 0); }
void setFrameBlend(unsigned mode, int amount) {
    screenEffects = (screenEffects & ~BlendModeMask) | mode;
    if (amount != -1) frameBlend = amount;
}

void drawFrameEffects() {
    unsigned settings = request(HostFrameSettings, screenEffects, frameBlend);
    requestedRamp = settings & 1;
    if (appliedRamp != requestedRamp) {
        SetGammaRamp(2, requestedRamp ? &invertedRamp : &normalRamp);
        appliedRamp = requestedRamp;
    }
    if (settings & 2) enableHistory(settings >> 8);
    else disableHistory();
    screenFadeAlpha = request(HostFrameEffects, gameFlags, missionFlags, gameMode, isSessionConnected());
}
void submitDeferredFade() { request(HostSubmitFade, holdFade); }
void submitDeferredIndicator() { request(HostSubmitIndicator); }

#include "environment.h"
#include "view.h"

unsigned deviceAddress();
unsigned environmentBindings() {
    static struct {
        unsigned device;
        void *start, *end, *squared, *limit, *scale, *color, *saved;
        void *effects, *blend, *intensity, *depth, *distance, *farClip, *nearClip;
    } registers = {0, &fogStart, &fogEnd, &fogRangeSquared, &fogRangeLimit, &fogScale,
        &fogColor, &savedFogColor, &screenEffects, &frameBlend, &stageValue674,
        &projectionDepthMax, &stageValue1d8, &cameras[2].farMargin, &cameras[2].nearMargin};
    registers.device = deviceAddress();
    return (unsigned)&registers;
}

void setFog(float start, float end, int, int, int, int, float scale) {
    request(HostSetFog, environmentBindings(), __builtin_bit_cast(unsigned, start),
            __builtin_bit_cast(unsigned, end), __builtin_bit_cast(unsigned, scale));
}
void setEnvironment(int stage) { request(HostStageEnvironment, environmentBindings(), stage); }
