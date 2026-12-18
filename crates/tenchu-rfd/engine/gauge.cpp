#include "host.h"
#include "stealth_gauge.h"
#include "audio.h"
#include "camera_control.h"
#include "character.h"
#include "clear_event.h"
#include "game_state.h"
#include "draw_queue.h"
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
    auto *award = (GaugeAward *)task;
    shakePlayerView(0);
    if (!award->symbols) return;
    drawGaugeShadow(award, &award->shadow);
    if (award->symbols == 1) drawGaugeBurst(award, &award->burst);
    drawGaugeGlow(award, &award->glow);
    drawGaugeGlyph(award, &award->glyph);
}
void updateGaugeIncrease(void *task) {
    if (gauge(HostStepIncrease, (unsigned)task)) drawGaugeIncrease(task);
}
void drawGaugeIncrease(void *) {
    drawQueue.resetBlend();
    drawQueue.clearTexture();
    drawQueue.selectTexture(8);
    drawQueue.setBlend(PacketAdditive);
}
void updateGaugeDecrease(void *task) {
    gauge(HostStepDecrease, (unsigned)task);
}

static_assert(sizeof(GaugeAward) == 108 && __builtin_offsetof(GaugeAward, burst) == 80);
static_assert(sizeof(GaugeChange) == 44 && __builtin_offsetof(GaugeChange, phase) == 40);
static_assert(sizeof(GaugeFragments) == 1092 && __builtin_offsetof(GaugeFragments, angle) == 520);
static_assert(__builtin_offsetof(GaugeFragments, remaining) == 1030);
