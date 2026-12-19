// The task scheduler and presentation are in Rust. These callbacks link
// the remaining stage and message scripts to the match panel tasks.
#include "host.h"
#include "match_banner.h"
#include "controller.h"
#include "enemy.h"
#include "input.h"
#include "message_window.h"
#include "mission.h"
#include "screen.h"
#include "settings.h"
#include "stage.h"
#include "stage_hud.h"

static_assert(sizeof(MatchBanner) == 352);
static_assert(sizeof(OnlineMatchPanel) == 864);
static_assert(__builtin_offsetof(MatchBanner, labels) == 96);
static_assert(sizeof(SpriteLayout) == 32);

SpriteLayout onlineVersusArt[11], onlineMissionArt[7];
static MessageWindow *prompt;
static int promptReady;

enum Panel {
    VersusStart, LocalWin, OnlineWin, MissionStart, RoundStart, Timer,
    LocalScore, MissionScore, NetworkScore, NetworkMission
};

static MatchBanner *start(Panel kind, int *done, int value = 0) {
    static TaskCallback updates[]{updateVersusIntro, updateVersusVerdict, updateOnlineVerdict,
                                  updateMissionIntro, updateRoundIntro, updateTimeUp,
                                  initVersusResults, updateMissionVerdict, initOnlineResults,
                                  updateOnlineMissionVerdict};
    unsigned init[]{(unsigned)updates[kind], (unsigned)onlineVersusArt, (unsigned)onlineMissionArt};
    return (MatchBanner *)request(HostStartBanner, kind, (unsigned)done, value, (unsigned)init);
}

MatchBanner *startVersusIntro(int *done) { return start(VersusStart, done); }
MatchBanner *startVersusVerdict(int *done) {
    auto *task = start(onlineSessionActive() ? OnlineWin : LocalWin, done);
    changeGameMode(11);
    return task;
}
MatchPanel *startVersusResults(int *done) {
    auto *task = start(onlineSessionActive() ? NetworkScore : LocalScore, done);
    changeGameMode(11);
    return task;
}
MatchBanner *startMissionIntro(int *done) { return start(MissionStart, done); }
MatchPanel *startMissionVerdict(int *done, int verdict) {
    return start(onlineSessionActive() ? NetworkMission : MissionScore, done, verdict);
}
MatchBanner *startRoundIntro(int *done, int round) { return start(RoundStart, done, round); }
MatchBanner *startTimeUp(int *done) { return start(Timer, done); }

static void banner(void *data, Panel kind, bool draw = false, bool init = false) {
    static TaskCallback alternate[]{drawVersusIntro, drawVersusVerdict, drawVersusVerdict,
                                    drawMissionIntro, drawRoundIntro, drawTimeUp,
                                    drawVersusResults, drawMissionVerdict};
    unsigned scene[]{stageSignals, (unsigned)sessionInterrupted, (unsigned)(kind == OnlineWin && isSessionHost()),
                     gameFlags & Timing50Hz, (unsigned)&versusRecord.firstWins, (unsigned)&hideOverlay,
                     pressedButtons[0] | pressedButtons[1], (unsigned)&gameFlags, confirmButton, cancelButton,
                     (unsigned)&promptReady, (unsigned)debugText, gameLanguage == Japanese,
                     (unsigned)alternate[kind], (unsigned)updateVersusResults};
    unsigned cue = request(HostMatchBanner, (unsigned)data, kind, (unsigned)scene, init ? 2 : (unsigned)draw);
    switch (cue) {
    case 1: changeGameMode(11); break;
    case 2: {
        WindowLayout window{0, 48, 184, 544, 112, 0x4ffffff};
        prompt = openMessageWindow<ExitPrompt>(&window, &promptReady);
        break;
    }
    case 3: closeMessageWindow(prompt); break;
    }
}

void updateVersusIntro(void *data) { banner(data, VersusStart); }
void drawVersusIntro(void *data) { banner(data, VersusStart, true); }
void updateVersusVerdict(void *data) { banner(data, LocalWin); }
void drawVersusVerdict(void *data) { banner(data, LocalWin, true); }
void updateOnlineVerdict(void *data) { banner(data, OnlineWin); }
void drawOnlineVerdict(void *data) { banner(data, OnlineWin, true); }
void updateMissionIntro(void *data) { banner(data, MissionStart); }
void drawMissionIntro(void *data) { banner(data, MissionStart, true); }
void updateRoundIntro(void *data) { banner(data, RoundStart); }
void drawRoundIntro(void *data) { banner(data, RoundStart, true); }
void updateTimeUp(void *data) { banner(data, Timer); }
void drawTimeUp(void *data) { banner(data, Timer, true); }
void initVersusResults(void *data) { banner(data, LocalScore, false, true); }
void updateVersusResults(void *data) { banner(data, LocalScore); }
void drawVersusResults(void *data) { banner(data, LocalScore, true); }
void updateMissionVerdict(void *data) { banner(data, MissionScore); }
void drawMissionVerdict(void *data) { banner(data, MissionScore, true); }
