#include "host.h"
#include "stealth_gauge.h"
#include "stage_hud.h"
#include "hud_frames.h"
#include "input.h"
#include "body_list.h"
#include "projection.h"
#include "controller.h"
#include "audio.h"
#include "camera_control.h"
#include "character.h"
#include "clear_event.h"
#include "game_state.h"
#include "stage_props.h"
#include "fade.h"
#include "view.h"
#include "screen.h"
#include "settings.h"
#include "enemy.h"

NativeGauge::NativeGauge() {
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
    static_assert(sizeof(world) == sizeof(values));
    memcpy(values, &world, sizeof(values));
}

namespace {
unsigned gauge(Service service, unsigned a, unsigned b = 0, unsigned resume = 0) {
    NativeGauge world;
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

static_assert(__builtin_offsetof(StageHud, closing) == 41);
static_assert(__builtin_offsetof(Actor, collectedFunds) == 1400);
static_assert(sizeof(PlayerGauge) == 128 && __builtin_offsetof(PlayerGauge, sprite) == 64);
static_assert(__builtin_offsetof(StageHud, alert) == 44 && __builtin_offsetof(StageHud, proximity) == 56);
static void life(Service service, void *task, bool update) {
    int i = ((PlayerGauge *)task)->player;
    float health[] = {healthBeforeChange[i], healthAfterChange[i]};
    request(service, (unsigned)task, (unsigned)health, (unsigned)&playerStatus[i],
            update | (showStageOverlay() ? 2 : 0));
}
void updatePlayerGauge(void *task) { life(HostPlayerGauge, task, true); }
void redrawPlayerGauge(void *task) { life(HostPlayerGauge, task, false); }
void updateDamageTrail(void *task) { life(HostDamageTrail, task, true); }
void redrawDamageTrail(void *task) { life(HostDamageTrail, task, false); }

static_assert(__builtin_offsetof(HealthDisplay, sprite) == 52 && sizeof(HealthDisplay) == 116);
static_assert(__builtin_offsetof(FundsDisplay, sprite) == 40 && sizeof(FundsDisplay) == 104);

static void bars(void *task, bool update) {
    unsigned bits = (update ? 1 : 0) | (gameFlags & SplitScreen ? 2 : 0) | (showStageOverlay() ? 4 : 0);
    request(HostHudHealth, (unsigned)task, (unsigned)&pendingHealth, (unsigned)healthLists, bits);
}
void updateHealthDisplay(void *task) { bars(task, true); }
void redrawHealthDisplay(void *task) { bars(task, false); }
void updateFundsDisplay(void *task) {
    request(HostHudFunds, (unsigned)task, (unsigned)playerActors[0], gameFlags & GamePaused, showStageOverlay());
}
void drawHealthNumber(SpritePacket *sprite, int x, int y, int value, int style) {
    int glyph[] = {value, style};
    request(HostHudNumber, (unsigned)sprite, x, y, (unsigned)glyph);
}

static_assert(sizeof(ItemDisplay) == 136 && __builtin_offsetof(ItemDisplay, sprite) == 68);
static void carried(Service service, ItemDisplay *display) {
    auto *player = playerActors[display->player];
    request(service, (unsigned)display, player && player->type ? player->type->character : 0);
}
void drawCarriedItems(ItemDisplay *display) { carried(HostCarriedIcons, display); }
void drawRecordedItems(ItemDisplay *display) { carried(HostRecordedIcons, display); }

static void extra(Service service, ItemDisplay *display) {
    request(service, (unsigned)display, (unsigned)&extraItems[display->player], gameFlags & SplitScreen,
            isSessionHost());
}
void drawExtraItems(ItemDisplay *display) { extra(HostExtraIcons, display); }
void advanceExtraItems(ItemDisplay *display) { extra(HostAdvanceExtra, display); }
void drawRecordedExtra(ItemDisplay *display) { extra(HostRecordedExtra, display); }

static_assert(__builtin_offsetof(StageHud, cursorMoving) == 42 && __builtin_offsetof(StageHud, bag) == 64);
static_assert(sizeof(ItemCursor) == 216 && __builtin_offsetof(ItemCursor, quad) == 56);
static_assert(sizeof(StageHud) == 68 && __builtin_offsetof(StageHud, player) == 50);
static_assert(sizeof(AlertDisplay) == 68 && __builtin_offsetof(AlertDisplay, frames) == 62);
static_assert(__builtin_offsetof(Actor, bag) == 1840);
void startPlayerInfo(int i) {
    unsigned signals[] = {(unsigned)&nearestEnemyDistance[i], (unsigned)&playerAlert[i],
                          (unsigned)&playerStatus[i]};
    request(HostStartInfo, i, (unsigned)updateStageHud, (unsigned)signals);
    setupLoadout(i, 0);
}
void updateStageHud(void *data) {
    auto *owner = (StageHud *)data;
    int i = owner->player;
    struct {
        float *distance;
        int *alert;
        unsigned char *hidden;
        unsigned end;
        HealthList *pending, *targets;
        void *body;
        char *label;
        float health;
        unsigned character, first, split;
        TaskCallback background, symbol[2], healthBar[2], trail[2], opponents[2], inventory[4], funds;
    } scene{&nearestEnemyDistance[i], &playerAlert[i], &hideOverlay, stageSignals & EndStage,
            &pendingHealth, &healthLists[i], playerBodies[i], debugText, healthAfterChange[i],
            missionStats[i].character, missionStats[0].character, gameFlags & SplitScreen,
            drawHudFrame, {updateAlertDisplay, drawAlertDisplay}, {updatePlayerGauge, redrawPlayerGauge},
            {updateDamageTrail, redrawDamageTrail}, {updateHealthDisplay, redrawHealthDisplay},
            {updateItemDisplay, redrawItemDisplay, updateItemCursor, redrawItemCursor}, updateFundsDisplay};
    static_assert(sizeof(scene) == 104);
    request(HostStageHud, (unsigned)data, (unsigned)&scene);
}
void drawHudFrame(void *task) { request(HostHudFrame, (unsigned)task, showStageOverlay()); }
void redrawItemDisplay(void *task) {
    if (showStageOverlay()) drawCarriedItems((ItemDisplay *)task);
}
static_assert(sizeof(AlertSparks) == 1524 && __builtin_offsetof(AlertSparks, remaining) == 1440);
unsigned floatBits(float value);
static void alert(Service service, void *task, bool update) {
    unsigned mode = update | (showStageOverlay() ? 2 : 0) | (gameLanguage == Japanese ? 4 : 0)
                    | ((stageSignals & EndStage) ? 8 : 0);
    TaskCallback callbacks[] = {updateAlertSparks, drawAlertSparks};
    if (request(service, (unsigned)task, mode, floatBits(viewports[0].scaleY), (unsigned)callbacks)) {
        playEffect(13, 0);
        vibrate(Pulse::Alert, ((AlertDisplay *)task)->player, 120, 120, 5);
    }
}
void updateAlertDisplay(void *task) { alert(HostAlertSymbol, task, true); }
void drawAlertDisplay(void *task) { alert(HostAlertSymbol, task, false); }
void updateAlertSparks(void *task) { alert(HostAlertSparks, task, true); }
void drawAlertSparks(void *task) { alert(HostAlertSparks, task, false); }

void updatePickupNotice(ItemDisplay *icons) {
    request(HostPickupNotice, (unsigned)icons, releaseLanguage, gameFlags & SplitScreen, gameLanguage == Japanese);
}
void drawRecordedPickup(ItemDisplay *icons) {
    request(HostRecordedPickup, (unsigned)icons);
}
static bool beginIcons(ItemDisplay *icons, bool playback) {
    return request(HostBeginItemDisplay, (unsigned)icons, (unsigned)&repeatInterval[icons->player],
                   (missionFlags & 1) || hideOverlay == 1, playback);
}
static void clickItem() { playChannelEffect(22, 1, 0x3fff, 0x3fff); }
void updateItemDisplay(void *task) {
    auto *icons = (ItemDisplay *)task;
    if (!beginIcons(icons, false)) return;
    updatePickupNotice(icons);
    int i = icons->player;
    unsigned options = (unsigned short)loadouts[i].quickItem | ((controlLocks & 1) << 16);
    if (request(HostControlItems, (unsigned)task, (unsigned)playerActors[i], repeatButtons[i], options))
        clickItem();
    if (screenFadeAlpha < 128 && !(displayFlags & 0x40000)) {
        drawCarriedItems(icons);
        drawExtraItems(icons);
    }
}
void replayItemDisplay(void *task) {
    auto *icons = (ItemDisplay *)task;
    if (!beginIcons(icons, true)) return;
    int flash = 0;
    playLoadout(task, &flash);
    if (flash) drawRecordedPickup(icons);
    if (screenFadeAlpha < 128) {
        drawRecordedItems(icons);
        drawRecordedExtra(icons);
    }
}
static void cursor(void *task, unsigned mode) {
    unsigned flags = (showStageOverlay() ? 1u : 0u) | (gameFlags & Timing50Hz ? 2u : 0u);
    if (request(HostItemCursor, (unsigned)task, (unsigned)&projection, mode, flags)) clickItem();
}
void updateItemCursor(void *task) { cursor(task, 1); }
void redrawItemCursor(void *task) { cursor(task, 0); }
void replayItemCursor(void *task) { cursor(task, 2); }
