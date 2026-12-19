#include "host.h"
#include "input.h"
#include "debug_text.h"
#include "mission_selection.h"
#include "item_selection.h"
#include "character_menu.h"
#include "multiplayer_menu.h"
#include "mission_preview.h"
#include "lobby_results.h"
#include "ambient_sound.h"
#include "area_loading.h"
#include "audio.h"
#include "blood_effects.h"
#include "body_list.h"
#include "character.h"
#include "clear_event.h"
#include "continue.h"
#include "camera_control.h"
#include "model.h"
#include "controller.h"
#include "credits.h"
#include "cut_actions.h"
#include "cut_circle.h"
#include "enemy.h"
#include "environment.h"
#include "fade.h"
#include "fire_breath.h"
#include "flying_effects.h"
#include "foliage.h"
#include "inventory.h"
#include "item_manager.h"
#include "joint_flames.h"
#include "lava.h"
#include "mini_map.h"
#include "mission.h"
#include "movie.h"
#include "puppet.h"
#include "results.h"
#include "save.h"
#include "save_task.h"
#include "screen_capture.h"
#include "seals.h"
#include "session_packet.h"
#include "settings.h"
#include "sky.h"
#include "stage_animals.h"
#include "stage_collision.h"
#include "stage_control.h"
#include "stage_items.h"
#include "stage_layers.h"
#include "stage_lights.h"
#include "stage_props.h"
#include "stage_resources.h"
#include "stage_transition.h"
#include "stealth_gauge.h"
#include "view.h"
#include "waterfall.h"
#include "weapon_effects.h"
#include "window_lights.h"

unsigned stageEffectFlags, timeLimitFlags;
void setPlayerControlLock(int locked) {
    request(HostControlLock, (unsigned)&controlLocks, (unsigned)&stageActors.playerLockFlags, locked);
}

unsigned short gameMode, previousGameMode;
unsigned gameFlags, missionFlags, timerFlags;
int frameTimers[4];
int titleReturn;
int sessionExit, sessionInterrupted, returningToLobby, resumeLobby;
int sessionExitRequested() { return sessionExit; }
int sessionWasInterrupted() { return sessionInterrupted; }
void setSessionExit(int value) { sessionExit = value; }
void setSessionInterruption(int value) { sessionInterrupted = value; }
void setLocalPlayers(int count);
VersusRecord versusRecord;
signed char creditsComplete;
extern int cableConnected;
void startStage30Effects();
int checkEffectVolumes(unsigned short, unsigned short, unsigned short);

namespace {
struct Clock {
    unsigned short *mode = &gameMode, *previous = &previousGameMode;
    unsigned *flags = &gameFlags, *timer = &timerFlags;
    int *frames = frameTimers;
};

void updateMissionTimer(void *data) {
    Clock clock;
    unsigned controls[] = {(unsigned)rightStickMoved, (unsigned)stickSpeed, (unsigned)heldButtons, (unsigned)debugText};
    unsigned color = request(HostMissionTimer, (unsigned)data, (unsigned)&clock, (unsigned)&timeLimitFlags, (unsigned)controls);
    if (color) drawColoredText(304, 8, debugText, 0, color);
}

struct World {
    Clock clock;
    unsigned stage = currentStage, layout = stageLayout;
    unsigned *signals = &stageSignals, *effects = &screenEffects, *blend = &frameBlend;
    unsigned *locks = &controlLocks, *display = &displayFlags;
    int *grayscale = &indicatorGrayscale, *value = &stageValue674, *step = &stageLoadStep;
    int *returning = &titleReturn, *exiting = &sessionExit, *interrupted = &sessionInterrupted;
    int *lobby = &returningToLobby;
    unsigned short *common = &commonResourcesReady;
    unsigned char *starts = &versusRecord.starts;
    unsigned short *continues = &missionStats[0].continuesUsed;
    signed char *movie = &storyMovie, *stopMovie = &movieStopRequested, *credits = &creditsComplete;
    short *playing = &storyMoviePlaying;
    Actor **players = playerActors;
    GameProgress *progressData = &progress, *retry = &retryProgress;
    Loadout *items = loadouts, *backup = inventoryStorage.backup;
    unsigned save = (unsigned)&gameSave.data, defaults = (unsigned)&newGame;
    Task **saving = &activeSaveTask;
    unsigned online = onlineEnabled && cableConnected;
    unsigned listener = onlineSessionActive() && isSessionConnected() ? (isSessionHost() ? 0 : 1) : 2;
    TaskCallback title = updateTitle, startup = loadStartupSave, opening = playOpening;
    TaskCallback load = loadMission, run = runMission, failure = runGameOver;
    TaskCallback finish = finishMission, exit = exitMission, selection = selectMissionItems;
    TaskCallback ending = playEnding, roll = showCredits, results = showResults;
    TaskCallback coop = showCoopResults, session = updateSessionMenu;
    short *stageId = &currentStage, *number = &missionNumber, *variant = &enemyLayout;
    int *ignore = &ignoreSessionTimeout, *resume = &resumeLobby;
    unsigned connected = onlineSessionActive();
    TaskCallback single = selectCharacters, multiplayer = selectMultiplayerCharacters;
    TaskCallback missions = selectMission, preview = showMissionPreview;
    int *ports = playerPort;
    unsigned short *layoutId = &stageLayout;
    float *healthBefore = healthBeforeChange, *healthAfter = healthAfterChange;
    CollisionBody **bodies = playerBodies;
    ModelResource *resources = modelResources;
    const ModelFiles *files = modelFiles;
    short *events = &stageActors.playerEventFlags;
    unsigned short *status = playerStatus;
    unsigned char *lock = &stageActors.playerLockFlags;
    unsigned *effectFlags = &stageEffectFlags;
    unsigned stats = (unsigned)missionStats;
    unsigned short *controller = &controllerFlags;
    unsigned *limits = &timeLimitFlags;
    TaskCallback timer = updateMissionTimer;
};
static_assert(sizeof(Mission) == 96 && __builtin_offsetof(Mission, sceneReady) == 80);
static_assert(__builtin_offsetof(Actor, requests) == 760 && __builtin_offsetof(Actor, lighting.renderFlags) == 372);
static_assert(sizeof(World)==75*4);

enum Callback {
    Stop,
#define ACTION(name) name,
#include "mission.def"
#undef ACTION
};

void execute(Service operation, void *data) {
    auto *m = (Mission *)data;
    World world;
    unsigned command = 0, result = 0;
    while ((command = request(operation, (unsigned)m, (unsigned)&world, command, result))) {
        result = 0;
        switch (command) {
        case OPENING_VIEW: primaryCamera->farMargin = 0; break;
        case TITLE_VIEW: resetLights(); primaryCamera->farMargin = 0; break;
        case OPEN_TITLE:
            resetInventory(0);
            resetInventory(1);
            request(HostStartTitle, (unsigned)(releaseLanguage == Japanese ?
                    updateJapaneseTitle : updateLocalizedTitle), (unsigned)&m->menuChoice);
            clearActiveSkills();
            gameFlags &= ~SplitScreen;
            break;
        case SECOND_LOADOUT: setupLoadout(1, 1); break;
        case BOOT_SCENE: startSceneLoad(0, &m->sceneReady); break;
        case AUTO_LOAD: beginAutoLoad(); break;
        case REGIONAL: applyRegionalEffects(); break;
        case STAGE_AUDIO: loadStageSounds(currentStage); break;
        case AUDIO_READY: result = stageSoundsReady(); break;
        case COMMON_SCENE:
            startSceneLoad(1, &m->sceneReady);
            resetLights();
            startBodyContacts();
            beginCollisionLoad(currentStage);
            resetNoticeableItems();
            resetFallenActors();
            break;
        case LOADING_SCREEN: openLoadingScreen(&m->loadingScreen, currentStage); break;
        case STAGE_SCENE:
            resetStage();
            m->sceneReady = 0;
            startSceneLoad(stageResourceIndex(), &m->sceneReady);
            break;
        case LOAD_STAGE: result = loadStage(); break;
        case COLLISION: result = loadCollision(); break;
        case PROPS: createStageProps(); break;
        case FIRST_PLAYER: result = (unsigned)createPlayer(0, stageLayout); break;
        case SECOND_PLAYER: result = (unsigned)createPlayer(1, secondLayout); break;
        case LIGHTING:
            initWeaponEffects();
            loadStageLighting(currentStage);
            break;
        case BEGIN_STAGE: result = startStageScene(currentStage); break;
        case SEND_READY: queueSessionSignal(2); break;
        case CHECK_READY: result = sessionSignals(); break;
        case CLEAR_READY:
            clearSessionSignal(1);
            clearSessionSignal(2);
            peerReady = 0;
            resetSessionFrames();
            break;
        case ACTIVATE: result = activateActor(m->player); break;
        case ACTIVATE_PARTNER: activateActor(m->secondPlayer); break;
        case INTRO_START: setCaptureSize(960, 360); break;
        case EQUIP: giveStartingItems(0); break;
        case LIGHTS: startStageLights(); break;
        case WATERFALL_4: startStage4Waterfalls(); break;
        case WATERFALL_6: startStage6Waterfalls(); break;
        case LAVA: startLavaEffects(); startGroundCircle(); break;
        case FIRE: startFireBreathManager(); break;
        case SEALS: startSeals(); break;
        case SPHERE: startCutSphere(); break;
        case FIREFLIES: createFireflies(); break;
        case MOSQUITOES: createMosquitoes(); break;
        case BELLS: startStage30Effects(); break;
        case POPULATE:
            setStageActive(1);
            setEnvironment(currentStage);
            startAmbientSounds();
            startItemManager();
            initEnemies(currentStage);
            startStageAnimals(currentStage);
            createBloodMarks();
            createBurningManager();
            initPuppets();
            startStageItems();
            createStealthGauge(0);
            startWindowLights();
            startStageWind(currentStage);
            startMiniMaps();
            startFootprints();
            resetStageLayers();
            break;
        case SKY: startSky(); break;
        case LANDSCAPE: startLandscape(); break;
        case CONTINUE_PROMPT: startContinue((int *)&m->menuChoice); break;
        case END_PLAYER_CAMERA: endCameraEvent(0); break;
        case RESET_PLAYER_CAMERA: {
            auto &model = playerActors[0]->lighting;
            resetCameraController(cameraControllers[0], &model.position, model.rotation.y, 0);
            break;
        }
        case STOP_TIMER: stopAmbientSounds(); break;
        case FOOTPRINTS: stopFootprints(); break;
        case REMOVE_PLAYER: removePlayer(m->player); break;
        case REMOVE_PARTNER: removePlayer(m->secondPlayer); break;
        case STOP_STAGE:
            stopEnemies(0);
            stopWeaponEffects();
            setClearEventFinished(1);
            releaseCameraControllers();
            stopSky();
            break;
        case RELEASE_STAGE: result = releaseStage(); break;
        case RESET_VIEW:
            cameras[2].farMargin = cameras[2].nearMargin = -1;
            setFog(7000, 10000, 0, 0, 0, 0, 1);
            break;
        case RELEASE_CONTACTS: stopBodyContacts(); releaseCollision(); break;
        case VOLUMES: checkEffectVolumes(0, 0, 0); break;
        case RELEASE_SCENE: releaseMissionScene(currentStage); break;
        case RELEASE_COMMON: releaseScene(1); break;
        case LOADOUT: setupLoadout(0, 1); break;
        case CLEAR_EFFECTS: resetEffects(); break;
        case CREDITS_VIEW:
            setFog(4000, 5000, 0, 0, 0, 0, 1);
            screenEffects |= FogOverride;
            primaryCamera->farMargin = 0;
            break;
        case CREDITS: startCredits(&m->menuChoice, 0); break;
        case ITEM_ROOM: setStageActive(1); setEnvironment(200); break;
        case CLOSE_ROOM: setStageActive(0); break;
        case OPEN_ITEMS: openItemSelection(&m->menuChoice); break;
        case OPEN_MULTI: openMultiplayerMenu(&m->menuChoice); break;
        case FIRST_ITEMS: setupLoadout(0, 1); giveStartingItems(0); break;
        case SECOND_ITEMS: setupLoadout(1, 1); giveStartingItems(1); break;
        case MENU_FOG: setFog(4000, 5000, 0, 0, 0, 0, 1); break;
        case FIRST_VOICE: loadPlayerSounds(stageLayout, 1); break;
        case SECOND_VOICE: loadPlayerSounds(secondLayout, 2); break;
        case VOICE_READY: result = playerSoundsReady(); break;
        case SYNC_PLAYERS: queueSessionSignal(1); break;
        case CHAR_SCENE:
            startSceneLoad(18, &m->sceneReady);
            cameras[2].farMargin = cameras[2].nearMargin = 1;
            break;
        case CHAR_BACKGROUND: setEnvironment(200); break;
        case OPEN_CHARACTERS: openCharacterSelection(&m->menuChoice, 0); break;
        case CLOSE_CHARACTERS: releaseScene(18); break;
        case OPEN_MISSIONS: openMissionSelection(&m->menuChoice); break;
        case PREVIEW_SCENE:
            primaryCamera->farMargin = 0;
            startSceneLoad(19, &m->sceneReady);
            break;
        case OPEN_PREVIEW: openMissionPreview(&m->menuChoice, currentStage); break;
        case CLOSE_PREVIEW: releaseScene(19); break;
        case OPEN_RESULTS: openResults(&m->menuChoice, 0); break;
        case START_SAVE: beginSave(1); break;
        case UPDATE_LOBBY: beginLobbyUpdate(1); break;
        case LOCAL_PAIR: setLocalPlayers(2); break;
        }
    }
}

unsigned control(Service op, Mission *m, unsigned value = 0) {
    World world;
    return request(op, (unsigned)m, (unsigned)&world, value);
}
}

void advanceTimers(int, int, int) { Clock c; request(HostAdvanceTimers, (unsigned)&c); }
int initTimers() { Clock c; return request(HostInitTimers, (unsigned)&c); }
int getTimer(int timer) { return frameTimers[timer]; }
unsigned short getGameMode() { return gameMode; }
void setGameMode(unsigned short mode) { Clock c; request(HostSetMode, (unsigned)&c, mode); }
unsigned short changeGameMode(unsigned short mode) { Clock c; return request(HostChangeMode, (unsigned)&c, mode); }
unsigned short swapGameMode() { Clock c; return request(HostSwapMode, (unsigned)&c); }

void createMission(short idle, short limit) {
    World world;
    mission = (Mission *)request(HostCreateMission, (unsigned)beginStartup, (unsigned)&world,
                                 (unsigned short)idle, (unsigned short)limit);
}
void resetMissionDisplay() { control(HostResetDisplay, mission); }
void resetMissionProcess(Mission *m) { control(HostResetProcess, m); }
void returnToTitle(void *m) { control(HostBackToTitle, (Mission *)m); }
void changeMissionProcess(void *m, TaskCallback next) { control(HostChangeProcess, (Mission *)m, (unsigned)next); }
void releaseMissionScene(int) { releaseScene(stageResourceIndex()); }
void setNextMode(signed char next) { mission->nextMode = next; }
int saveAfterMission(Mission *m) {
    if (!control(HostPostMissionSave, m)) return 0;
    beginSave(1);
    return 1;
}
int missionSaveFinished(Mission *m) { return control(HostPostMissionWait, m); }

void playOpening(void *m) { execute(HostIntroRoute, m); }
void updateTitle(void *m) { execute(HostTitleRoute, m); }
void beginStartup(void *m) { execute(HostBeginStartup, m); }
void loadStartupSave(void *m) { execute(HostStartupSave, m); }
void loadMission(void *m) { execute(HostLoadMission, m); }
void runMission(void *m) { execute(HostRunMission, m); }
void finishMission(void *m) { execute(HostFinishMission, m); }
void playEnding(void *m) { execute(HostPlayEnding, m); }
void showCredits(void *m) { execute(HostShowCredits, m); }
void exitMission(void *m) { execute(HostExitMission, m); }

void selectMissionItems(void *m) { execute(HostItemRoute, m); }
void selectMultiplayerCharacters(void *m) { execute(HostMultiplayerRoute, m); }
void selectCharacters(void *m) { execute(HostCharacterRoute, m); }
void selectMission(void *m) { execute(HostMissionRoute, m); }
void showMissionPreview(void *m) { execute(HostPreviewRoute, m); }
void showResults(void *m) { execute(HostResultsRoute, m); }
void showCoopResults(void *m) { execute(HostCoopRoute, m); }
