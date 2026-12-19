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
#include "stage_props.h"
#include "camera_control.h"
#include "input.h"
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

static void objective(ClearEvent *event, bool guest) {
    TaskCallback draw = event->alternate;
    unsigned context[]{(unsigned)playerActors[0], (unsigned)playerActors[1], (unsigned)&stageActors,
                       (unsigned)missionStats, (unsigned)&controlLocks, gameFlags & Timing50Hz,
                       (unsigned)onlineSessionActive(), sessionSignals(), guest,
                       (unsigned)&missionFlags, (unsigned)healthBeforeChange, (unsigned)healthAfterChange,
                       (unsigned)(event->phase == 9 && fadeComplete())};
    unsigned resume = 0;
    for (;;) {
        unsigned action = request(HostCoopObjective, (unsigned)event, 0, (unsigned)context, resume);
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
static void cooperative(ClearEvent *event) { objective(event, false); }
static void guest(ClearEvent *event) { objective(event, true); }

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

static void solo(ClearEvent *event) {
    struct { int character; Vec4 point; } spawn;
    MissionContext context;
    context.output = (unsigned)&spawn;
    for (;;) {
        switch (request(HostSoloClear, (unsigned)event, (unsigned)&context)) {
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

ClearEvent *clearEvent;
int clearEventFinished;

void enableClearEvent() { if (clearEvent) clearEvent->enabled = 1; }
void disableClearEvent() { if (clearEvent) clearEvent->enabled = 0; }
void setClearEventFinished(int finished) { clearEventFinished = finished; }

void updateClearEvent(void *data) {
    auto *event = (ClearEvent *)data;
    if (clearEventFinished) {
        request(HostEndObjective, (unsigned)event, gameFlags & SplitScreen, (unsigned)&controlLocks);
        clearEvent = nullptr;
    } else if (event->callback) {
        event->callback(event);
    }
}

ClearEvent *createClearEvent() {
    static ClearZone zone;
    unsigned config[]{(unsigned)updateClearEvent, (unsigned)solo, (unsigned)cooperative,
                      (unsigned)guest, (unsigned)clearVersus, (unsigned)drawStage7Timer,
                      (unsigned)drawVersusTimer, (unsigned)drawStage20Status,
                      (unsigned)drawStage22Status, (unsigned)drawStage23Status,
                      (unsigned)&zone, (unsigned)&timeLimitFlags, (unsigned)&controlLocks};
    unsigned remote = (gameFlags & SplitScreen) && onlineSessionActive() && !isSessionHost();
    clearEvent = (ClearEvent *)request(HostStartObjective, currentStage, stageLayout, remote, (unsigned)config);
    clearEventFinished = 0;
    return clearEvent;
}

static_assert(__builtin_offsetof(Actor, normalUpdate) == 0x780);
static_assert(__builtin_offsetof(StageLesson, image) == 88);
static_assert(sizeof(StageLesson) == 216);

StageLesson *startStageLesson(int *done, short lesson) {
    return (StageLesson *)request(HostStartLesson, (unsigned)done, lesson,
                                   (unsigned)updateStageLesson, (unsigned)idleTask);
}

void updateStageLesson(void *data) {
    auto *actor = playerActors[0];
    unsigned context[]{(unsigned)actor, (unsigned)&stageActors, (unsigned)&missionFlags,
                       (unsigned)&timerFlags, (unsigned)&controlLocks, (unsigned)&stageEventIndex,
                       (unsigned)&forceControllerCheck, pressedButtons[0], gameFlags & Timing50Hz,
                       getGameMode(), (unsigned)modelResources, (unsigned)modelFiles};
    if (request(HostStepLesson, (unsigned)data, (unsigned)context)) {
        resetCameraController(cameraControllers[0], &actor->lighting.position, actor->lighting.rotation.y, 0);
        request(HostStepLesson, (unsigned)data, (unsigned)context, 1);
    }
}
