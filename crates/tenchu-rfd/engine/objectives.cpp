// Keep the local split-screen objectives on the same update path as
// the mission banners, status draws and session signal callbacks.
#include "host.h"
#include "clear_conditions.h"
#include "civilian.h"
#include "controller.h"
#include "hud_frames.h"
#include "enemy.h"
#include "fade.h"
#include "stage_resources.h"
#include "match_banner.h"
#include "model.h"
#include "results.h"
#include "screen.h"
#include "settings.h"
#include "item_manager.h"
#include "mission.h"
#include "mission_event.h"
#include "player_frame.h"
#include "save.h"
#include "stage_transition.h"
#include "body_list.h"
#include "enemy_data.h"
#include "model_draw.h"
#include "vanish.h"
#include "player_camera.h"
#include "stage_lesson.h"
#include "lobby_results.h"
#include "multiplayer_menu.h"
#include "session_packet.h"
#include "stage.h"

static_assert(__builtin_offsetof(Actor, puppetTimer) == 1362);
static_assert(__builtin_offsetof(Actor, flags9c) == 156);
static_assert(__builtin_offsetof(StageActors, puppetActive) == 0x2ce);
static_assert(__builtin_offsetof(ClearEvent, messageDone) == 60);
static_assert(__builtin_offsetof(ClearEvent, lastTotal) == 78);
static_assert(sizeof(ClearEvent) == 80);

unsigned followCivilianRoute(Actor *actor) {
    if (!playerActors[0] && !playerActors[1]) return 0;
    return request(HostEscortRoute, (unsigned)actor, (unsigned)modelResources, (unsigned)modelFiles);
}

static void objective(ClearEvent *event, unsigned stage, TaskCallback draw = nullptr, bool guest = false) {
    unsigned context[]{(unsigned)playerActors[0], (unsigned)playerActors[1], (unsigned)&stageActors,
                       (unsigned)missionStats, (unsigned)&controlLocks, gameFlags & Timing50Hz,
                       (unsigned)onlineSessionActive(), sessionSignals(), guest,
                       (unsigned)&missionFlags, (unsigned)healthBeforeChange, (unsigned)healthAfterChange,
                       (unsigned)(stage == 21 && event->phase == 9 && fadeComplete())};
    unsigned resume = 0;
    for (;;) {
        unsigned action = request(HostCoopObjective, (unsigned)event, stage, (unsigned)context, resume);
        unsigned round = (action >> 8) & 255, duration = action >> 16;
        action &= 255;
        switch (action) {
        case 1: startMissionIntro(&event->messageDone); return;
        case 2: startMissionVerdict(&event->messageDone, 1); return;
        case 3: startMissionVerdict(&event->messageDone, -1); return;
        case 4: startTimeUp(&event->messageDone); return;
        case 5: sendObjectiveSignal(1); return;
        case 6: sendObjectiveSignal(2); return;
        case 7: sendObjectiveSignal(3); startTimeUp(&event->messageDone); return;
        case 8:
        case 9:
            startMissionVerdict(&event->messageDone, action == 8 ? 1 : -1);
            clearSessionSignal(4);
            return;
        case 10:
        case 11:
            startMissionVerdict(&event->messageDone, action == 10 ? 1 : -1);
            queueSessionSignal(4);
            return;
        case 12:
        case 13:
            draw(event);
            if (action == 13) recordObjective(event);
            resume = 1;
            break;
        case 14:
            playObjective(event);
            if (draw) draw(event);
            resume = 1 + readObjectiveSignal();
            break;
        case 15: positionPlayerPair(round); resume = 1; break;
        case 16:
            startStage21Pair(round, (signed char *)&event->messageDone);
            changeGameMode(5);
            return;
        case 17:
        case 18:
            spawnPlacedEnemy(round * 2);
            spawnPlacedEnemy(round * 2 + 1);
            startFade(duration, FromBlack);
            if (action == 17) startMissionIntro(&event->messageDone);
            changeGameMode(3);
            return;
        case 19: startRoundIntro(&event->messageDone, round); return;
        case 20: resume = 1 + readObjectiveSignal(); break;
        case 21: startFade(duration, ToBlack); resume = 1; break;
        case 22:
        case 23:
            startMissionVerdict(&event->messageDone, 1);
            if (action == 23) queueSessionSignal(4);
            event->messageDone = 0;
            return;
        default: return;
        }
    }
}
void clearStage20(ClearEvent *event) { objective(event, 20, drawStage20Status); }
void clearStage21(ClearEvent *event) { objective(event, 21); }
void clearStage21Guest(ClearEvent *event) { objective(event, 21, nullptr, true); }
void clearStage22(ClearEvent *event) { objective(event, 22, drawStage22Status); }
void clearStage23(ClearEvent *event) { objective(event, 23, drawStage23Status); }
void clearStage24(ClearEvent *event) { objective(event, 24); }
void clearStage25(ClearEvent *event) { objective(event, 25); }
void clearGuest(ClearEvent *event) {
    objective(event, currentStage, guestConditions[currentStage - 20].draw, true);
}

static void display(void *data, unsigned stage) {
    unsigned config[]{gameFlags & Timing50Hz, (unsigned)isSessionConnected(),
                      gameLanguage == Japanese, (unsigned)debugText};
    request(HostObjectiveDisplay, (unsigned)data, stage, (unsigned)config);
}
void drawStage20Status(void *data) { display(data, 20); }
void drawStage22Status(void *data) { display(data, 22); }
void drawStage23Status(void *data) { display(data, 23); }

static_assert(__builtin_offsetof(ClearEvent, zone) == 36);
static_assert(__builtin_offsetof(Actor, maxHealth) == 80);

void drawStage7Timer(void *data) { if (!(missionFlags & 2)) display(data, 7); }

struct MissionContext {
    unsigned player = (unsigned)playerActors[0], actors = (unsigned)&stageActors;
    unsigned mission = (unsigned)&missionFlags, events = (unsigned)&stageEventFlags;
    unsigned requests = eventRequests, update = (unsigned)updateEventPlayer;
    unsigned items = (unsigned)itemManager, locks = (unsigned)&controlLocks;
    unsigned stats = (unsigned)missionStats, frames = getTimer(MissionFrames);
    unsigned mode = getGameMode(), limit = timeLimitFlags;
    int difficulty = gameSave.data.difficulty, index = stageEventIndex;
    int alternate = progress.flags[0], placement = enemyLayout;
    unsigned frame = renderFrame, areaFade = (unsigned)&areaFadeFrames;
    unsigned resources = (unsigned)modelResources, files = (unsigned)modelFiles;
    unsigned resume = 0, output = 0;
    unsigned camera = (unsigned)playerCameras[0], eventIndex = (unsigned)&stageEventIndex;
    unsigned display[4] = {gameFlags & Timing50Hz, 1, gameLanguage == Japanese, (unsigned)debugText};
};

static_assert(__builtin_offsetof(Actor, enemyFlags) == 1232);
void updateWaveLight(void *data) {
    auto *glow = (WaveLight *)data;
    unsigned mode = (stageSignals & 1) | ((gameFlags & Timing50Hz) ? 2 : 0);
    if (request(HostWaveLight, (unsigned)glow->actor, (unsigned)&glow->elapsed,
                (unsigned)glow->active, mode))
        destroyTask(glow);
}

static void watch(ClearEvent *event, Actor *actor) {
    auto *glow = (WaveLight *)createTask(updateWaveLight, 9100, sizeof(WaveLight), "ST05PE");
    glow->actor = actor;
    glow->elapsed = 0;
    glow->active = &event->activeEnemies;
}

static void solo(ClearEvent *event, unsigned stage, unsigned layout = 0) {
    struct { int character; Vec4 point; } spawn;
    MissionContext context;
    context.output = (unsigned)&spawn;
    for (;;) {
        switch (request(HostSoloClear, (unsigned)event, stage, layout, (unsigned)&context)) {
        case 1: startTimeUp(&event->messageDone); return;
        case 2: detachActor(event->actor); return;
        case 3: unregisterActor(event->second); break;
        case 4: restoreStageMusic(); return;
        case 5:
            for (int i = 14; i < 30; ++i) spawnPlacedEnemy(i);
            return;
        case 6:
            if (!beginActorEvent(playerActors[0])) return;
            context.resume = 1;
            break;
        case 7:
            reviveEnemy(event->actor);
            context.resume = 2;
            break;
        case 8:
            watch(event, stageActors.actors[5]);
            watch(event, stageActors.actors[6]);
            return;
        case 9:
            spawnEnemy(spawn.character, 62, 0, &spawn.point);
            context.resume = 3;
            break;
        case 10:
            watch(event, event->second);
            createDarkSpout(&event->second->position);
            return;
        case 11: startStageLesson(&event->messageDone, stageEventIndex); return;
        default: return;
        }
    }
}
void clearStage1Layout0(ClearEvent *e) { solo(e, 1, 0); }
void clearStage1Layout1(ClearEvent *e) { solo(e, 1, 1); }
void clearStage2Layout1(ClearEvent *e) { solo(e, 2, 1); }
void clearStage2Layout2(ClearEvent *e) { solo(e, 2, 2); }
void clearStage3Layout2(ClearEvent *e) { solo(e, 3, 2); }
void clearStage4Layout1(ClearEvent *e) { solo(e, 4, 1); }
void clearStage4Layout2(ClearEvent *e) { solo(e, 4, 2); }
void clearStage5Layout0(ClearEvent *e) { solo(e, 5, 0); }
void clearStage5Layout1(ClearEvent *e) { solo(e, 5, 1); }
void clearStage5Layout2(ClearEvent *e) { solo(e, 5, 2); }
void clearStage6Layout1(ClearEvent *e) { solo(e, 6, 1); }
void clearStage6Layout2(ClearEvent *e) { solo(e, 6, 2); }
void clearStage7Layout0(ClearEvent *e) { solo(e, 7, 0); }
void clearStage7Layout1(ClearEvent *e) { solo(e, 7, 1); }
void clearStage8Layout0(ClearEvent *e) { solo(e, 8, 0); }
void clearStage8Layout1(ClearEvent *e) { solo(e, 8, 1); }
void clearStage16(ClearEvent *e) { solo(e, 16); }
void clearStage28(ClearEvent *e) { solo(e, 28); }
void clearStage17(ClearEvent *e) { solo(e, 17); }
void clearStage26(ClearEvent *e) { solo(e, 26); }
void clearStage29Layout0(ClearEvent *e) { solo(e, 29, 0); }
void clearStage29Layout1(ClearEvent *e) { solo(e, 29, 1); }
void clearStage29Layout2(ClearEvent *e) { solo(e, 29, 2); }
void clearStage30Layout0(ClearEvent *e) { solo(e, 30, 0); }
void clearStage30Layout1(ClearEvent *e) { solo(e, 30, 1); }
void clearStage30Layout2(ClearEvent *e) { solo(e, 30, 2); }
void clearStage0Layout1(ClearEvent *e) { solo(e, 0, 1); }
void clearStage0Layout2(ClearEvent *e) { solo(e, 0, 2); }
void clearStage2Layout0(ClearEvent *e) { solo(e, 2, 0); }
void clearStage3Layout0(ClearEvent *e) { solo(e, 3, 0); }
void clearStage3Layout1(ClearEvent *e) { solo(e, 3, 1); }
void clearStage4Layout0(ClearEvent *e) { solo(e, 4, 0); }
void clearStage6Layout0(ClearEvent *e) { solo(e, 6, 0); }
void clearStage9Layout0(ClearEvent *e) { solo(e, 9, 0); }
void clearStage9Layout1(ClearEvent *e) { solo(e, 9, 1); }

static_assert(__builtin_offsetof(VersusRecord, firstWins) == 13);
static_assert(__builtin_offsetof(VersusRecord, winner) == 16);

void drawVersusTimer(void *data) { if (versusTimeChoice != 3) display(data, 10); }

void clearVersus(ClearEvent *event) {
    unsigned context[]{(unsigned)playerActors[0], (unsigned)playerActors[1], (unsigned)&controlLocks,
                       (unsigned)&versusRecord.firstWins, (unsigned)versusTimeChoice,
                       (unsigned)onlineSessionActive(), sessionSignals(), gameFlags & Timing50Hz,
                       (unsigned)isSessionConnected(), gameLanguage == Japanese, (unsigned)debugText};
    switch (request(HostVersusClear, (unsigned)event, (unsigned)context)) {
    case 1: startVersusIntro(&event->messageDone); break;
    case 2: startTimeUp(&event->messageDone); break;
    case 3: startVersusVerdict(&event->messageDone); break;
    case 4:
        updateLobbyStreaks(versusRecord.winner);
        queueSessionSignal(4);
        break;
    case 5: startVersusResults(&event->messageDone); break;
    case 6: startVersusResults(&event->messageDone); clearSessionSignal(4); break;
    }
}
