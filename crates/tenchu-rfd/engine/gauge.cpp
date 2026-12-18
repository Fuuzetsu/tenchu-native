#include "host.h"
#include "stealth_gauge.h"
#include "audio.h"
#include "camera_control.h"
#include "character.h"
#include "clear_event.h"
#include "game_state.h"
#include "stage_props.h"
#include "fade.h"
#include "view.h"
#include "screen.h"

namespace {
unsigned gauge(Service service, unsigned a, unsigned b = 0, unsigned resume = 0) {
    struct {
        MissionStats *stats;
        unsigned short skills[2];
        unsigned *timer;
        int stage;
        unsigned flags, end;
        TaskCallback award[2], increase[2], decrease[2], fragments[2], demo;
    } world{missionStats, {activeSkills[0], activeSkills[1]}, &timerFlags, currentStage,
            gameFlags, stageSignals & EndStage,
            {updateGaugeAward, drawGaugeAward}, {updateGaugeIncrease, drawGaugeIncrease},
            {updateGaugeDecrease, emptyTask}, {updateGaugeFragments, drawGaugeFragments}, updateSkillDemo};
    return request(service, (unsigned)&world, a, b, resume);
}
}

void addStealthGauge(short amount, short player) {
    gauge(HostAwardGauge, amount, player);
}
GaugeChange *lowerGauge(short amount, short player) {
    return (GaugeChange *)gauge(HostLowerGauge, amount, player);
}
void updateGaugeAward(void *task) {
    auto *award = (GaugeAward *)task;
    unsigned released = remapButtons(releasedButtons[0], 0);
    unsigned resume = 0;
    for (;;) {
        resume = gauge(HostStepAward, (unsigned)task, released, resume);
        switch (resume) {
        case 0: return;
        case 1:
            playEffect(43, 0);
            shakeCamera(-1, 4, 0, &playerActors[award->player]->stagePosition);
            break;
        case 2: drawGaugeAward(task); break;
        case 3: disableClearEvent(); changeGameMode(InCutscene); break;
        default: fail("Invalid gauge award", resume);
        }
    }
}
void drawGaugeAward(void *task) {
    shakePlayerView(0);
    request(HostGaugeAwardDraw, (unsigned)task, __builtin_bit_cast(unsigned, viewports[0].scaleY));
}
void updateGaugeIncrease(void *task) {
    if (gauge(HostStepIncrease, (unsigned)task)) drawGaugeIncrease(task);
}
void drawGaugeIncrease(void *) { request(HostGaugeIncreaseDraw); }
void updateGaugeDecrease(void *task) {
    gauge(HostStepDecrease, (unsigned)task);
}

unsigned displayFlags;
unsigned char hideOverlay;
int showStageOverlay() {
    return request(HostStageOverlay, displayFlags, missionFlags, screenFadeAlpha, hideOverlay);
}

StealthGauge *createStealthGauge(short player) {
    TaskCallback callbacks[] = {updateStealthGauge, drawStealthGauge};
    return (StealthGauge *)gauge(HostCreateGauge, player, stageLayout, (unsigned)callbacks);
}

static void display(Service service, void *task, bool update) {
    unsigned data = service == HostGaugeMeter ? (unsigned)missionStats
                                             : __builtin_bit_cast(unsigned, viewports[0].scaleY);
    unsigned flags = (update ? 1 : 0) | ((stageSignals & EndStage) ? 2 : 0);
    request(service, (unsigned)task, data, flags, showStageOverlay());
}
void updateStealthGauge(void *task) { display(HostGaugeMeter, task, true); }
void drawStealthGauge(void *task) { display(HostGaugeMeter, task, false); }
void updateGaugeFragments(void *task) { display(HostGaugeFragments, task, true); }
void drawGaugeFragments(void *task) { display(HostGaugeFragments, task, false); }

static_assert(sizeof(StealthGauge) == 36);
static_assert(sizeof(GaugeAward) == 108 && __builtin_offsetof(GaugeAward, burst) == 80);
static_assert(sizeof(GaugeChange) == 44 && __builtin_offsetof(GaugeChange, phase) == 40);
static_assert(sizeof(GaugeFragments) == 1092 && __builtin_offsetof(GaugeFragments, angle) == 520);
static_assert(__builtin_offsetof(GaugeFragments, remaining) == 1030);
