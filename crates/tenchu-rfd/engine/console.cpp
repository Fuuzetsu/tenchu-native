// Share the live inputs with stage and menu callbacks that still use the
// original globals. The Rust tick decides when to run each group.
#include "host.h"
#include "application.h"
#include "audio.h"
#include "character.h"
#include "controller.h"
#include "debug_text.h"
#include "dialog.h"
#include "draw_queue.h"
#include "fade.h"
#include "input.h"
#include "lighting.h"
#include "model_draw.h"
#include "model_frame.h"
#include "model_pool.h"
#include "movie.h"
#include "overlay.h"
#include "packet_api.h"
#include "paired_effect.h"
#include "pause.h"
#include "player_frame.h"
#include "recorded_frame.h"
#include "results.h"
#include "save.h"
#include "scene_actor.h"
#include "screen.h"
#include "screen_capture.h"
#include "session_packet.h"
#include "settings.h"
#include "stage.h"
#include "view.h"

extern "C" int __stdcall Present(void *, void *, void *, void *);
extern "C" int sprintf(char *, const char *, ...);
extern DialogBox warningBox;
extern SpriteLayout warningLayouts[10];
extern int modelPacketBank, holdFade;
extern unsigned localMenuButtons, localPressedButtons;
void addStealthGauge(short, short);

int playerPort[2], checkBothPads, forceControllerCheck, menuRepeatBlocked;
float leftMotor[2], rightMotor[2];
unsigned short controllerFlags;
unsigned short repeatInterval[2] = {15, 15};
signed char autoRevive[2];
int pauseSelection;
unsigned inputCodes, confirmButton, cancelButton;
unsigned heldButtons[2], pressedButtons[2], releasedButtons[2], recentButtons[2];
unsigned repeatButtons[2], menuButtons[2], stickButtons[2], stickPressed[2], recentStickButtons[2];
unsigned sharedButtons, sharedPressed, sharedMenuButtons, sharedStickButtons, sharedStickPressed;
StickAxes sticks[2];
float stickHeading[2];
short stickSpeed[2], rightStickMoved[2];

int onlineSessionActive() { return onlineEnabled && sessionConnected; }
int isSessionConnected() { return sessionConnected; }
int isSessionHost() { return sessionHost; }

int initInput() {
    confirmButton = ButtonA;
    cancelButton = ButtonB;
    return 1;
}
int hasTwoControllers() { return request(HostHasPair); }
int bothControllersPresent() { return request(HostPaired, (unsigned)playerPort); }
void selectPrimaryController() { request(HostChoosePort, (unsigned)playerPort); }
int menuInputBlocked() { return menuRepeatBlocked || sessionClosing || holdFade; }
int suppressMenuRepeat() { return menuRepeatBlocked; }
void setMenuRepeatBlock(int value) { menuRepeatBlocked = value; }

namespace {
int ready;
MessageWindow *prompt;

struct Console {
    unsigned short *mode = &gameMode, *previous = &previousGameMode;
    unsigned *flags = &gameFlags, *timer = &timerFlags;
    int *frames = frameTimers;
    unsigned *mission = &missionFlags, *locks = &controlLocks, *render = &renderFrame;
    unsigned stage = currentStage, language = gameLanguage;
    unsigned short *controller = &controllerFlags;
    int *force = &forceControllerCheck, *both = &checkBothPads, *ports = playerPort;
    float *left = leftMotor, *right = rightMotor;
    unsigned *held = heldButtons, *pressed = pressedButtons, *released = releasedButtons;
    unsigned *recent = recentButtons, *repeat = repeatButtons, *menu = menuButtons;
    unsigned *directions = stickButtons, *edge = stickPressed, *history = recentStickButtons;
    StickAxes *axes = sticks;
    float *heading = stickHeading;
    short *speed = stickSpeed, *moved = rightStickMoved;
    unsigned *shared = &sharedButtons, *sharedEdge = &sharedPressed;
    unsigned *sharedStick = &sharedStickButtons, *sharedStickEdge = &sharedStickPressed;
    unsigned *sharedMenu = &sharedMenuButtons, *codes = &inputCodes;
    unsigned confirm = confirmButton, cancel = cancelButton;
    int *selection = &pauseSelection, *window = &ready;
    Actor **players = playerActors;
    GameProgress *campaign = &progress;
    unsigned short *saveFlags = &gameSave.data.flags;
    unsigned short *gauge = &missionStats[0].stealthGauge, *bonus = &missionStats[0].scoreCodeUses;
    unsigned *local = &localMenuButtons, *localEdge = &localPressedButtons;
    int *gray = &indicatorGrayscale;
    DialogBox *dialog = &warningBox;
    SpriteLayout *art = warningLayouts;
};
static_assert(sizeof(Console)==49*4);
static_assert(__builtin_offsetof(Actor, requests) == 760);

enum Callback {
    Stop,
#define ACTION(name) name,
#include "console.def"
#undef ACTION
};
}

int GameApplication::render() {
    modelPacketBank = 0;
    resetText();
    updatePrimaryView(primaryCamera);
    updateSecondaryView(secondaryCamera);
    saveModelProjection();

    Console io;
    unsigned resume = 0, result = 0;
    while ((resume = request(HostConsoleTick, (unsigned)&io, resume, result))) {
        result = 0;
        switch (resume) {
        case MENU_SESSION: result = updateMenuSession(); break;
        case GAME_SESSION: result = updateGameSession(); break;
        case OPEN_PROMPT: {
            WindowLayout layout{0, 48, 318, 544, 112, 0x04ffffff};
            prompt = openMessageWindow<PausePrompt>(&layout, &ready);
            break;
        }
        case CLOSE_PROMPT: closeMessageWindow(prompt); break;
        case HEAL_ONE: restoreHealth(0); break;
        case HEAL_TWO: restoreHealth(1); break;
        case SKILLS_ONE: result = updateSkillMenu(0); break;
        case SKILLS_TWO: result = updateSkillMenu(1); break;
        case STEALTH_ONE: addStealthGauge(4, 0); break;
        case STEALTH_FULL: addStealthGauge(4, 0); break;
        case DEBUG_SCORE: {
            char line[32];
            setTextMode(1);
            sprintf(line, "SCORE:%d", missionScore(0));
            glyphWidth = glyphHeight = 8;
            drawDebugText(16, 148, line);
            int frames = frameTimers[MissionFrames];
            sprintf(line, "TIME %03d:%02d", frames / 3600, frames % 3600 / 60);
            drawDebugText(16, 156, line);
            glyphWidth = glyphHeight = 12;
            setTextMode(0);
            break;
        }
        case ALL_ITEMS: grantAllItems(); break;
        case RUN_TASKS:
        case PAUSED_TASKS:
            clearDynamicLights();
            runTasks(resume == PAUSED_TASKS ? GamePaused : 0);
            updateAudio();
            drawModelFrame();
            drawFrameEffects();
            break;
        case OVERLAYS:
            queueMovie();
            submitDeferredFade();
            submitDeferredIndicator();
            break;
        case PRESENT:
            captureScreen();
            drawCamouflageCloth();
            drawHistory();
            drawQueue.flush();
            Present(0, 0, 0, 0);
            return 0;
        default: fail("Invalid tick command", resume);
        }
    }
    return 0;
}

#include "camera_control.h"
#include "item_manager.h"
#include "mini_map.h"
#include "stage_resources.h"

int checkpointPending;
void requestCheckpoint() {
    if (!(gameFlags & SplitScreen)) checkpointPending = 1;
}
void saveCheckpoint() {
    request(HostRememberCheckpoint, (unsigned)playerActors[0], (unsigned)&checkpointPending, gameFlags, controlLocks);
}
struct MapInput {
    unsigned stage = currentStage, hero = stageLayout;
    int event = stageEventIndex;
    unsigned mode = gameMode, mission = missionFlags, frozen = freezeTasks, end = stageSignals & EndStage, split = gameFlags & SplitScreen;
    Actor *players[2] = {playerActors[0], playerActors[1]};
    unsigned pressed[2] = {pressedButtons[0], pressedButtons[1]};
    float scale[3] = {viewports[0].scaleY, viewports[1].scaleY, viewports[2].scaleY};
    ItemManager *items = itemManager;
    int *checkpoint = &checkpointPending;
};

MiniMap *startMiniMaps() {
    MapInput input;
    return (MiniMap *)request(HostStartMaps, (unsigned)&input, (unsigned)updateMiniMap,
                              (unsigned)drawMiniMap, sizeof(MiniMap));
}
static void mapFrame(void *task, bool redraw) {
    MapInput input;
    request(HostStepMap, (unsigned)&input, (unsigned)task, redraw);
}
void updateMiniMap(void *task) { mapFrame(task, false); }
void drawMiniMap(void *task) { mapFrame(task, true); }

void updatePauseTask(void *) {
    unsigned char scratch[256];
    unsigned input[] = {gameFlags, (unsigned)gameMode, inputCodes, (unsigned)currentStage, stageLayout,
                        (unsigned)stageEventIndex, gameLanguage, (unsigned)pauseMessage, (unsigned)scratch};
    request(HostPauseObjective, (unsigned)input);
}
