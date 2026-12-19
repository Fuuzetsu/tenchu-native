#include "host.h"
#include "application.h"
#include "input.h"
#include "mission.h"
#include "movie.h"
#include "results.h"
#include "title.h"
#include "tutorial.h"
#include "save_task.h"
#include "options.h"
static_assert(sizeof(SaveData) == 0x434);
#include "session_frames.h"
#include "session_transport.h"

static_assert(sizeof(void *) == 4 && sizeof(Task) == 32);
static_assert(sizeof(SaveData) == 0x434 && sizeof(MissionStats) == 28);
static_assert(__builtin_offsetof(MissionStats, character) == 16);
static_assert(sizeof(ControllerPort) == 0xdc);
static_assert(sizeof(CollisionBody) == 0xa0);
static_assert(__builtin_offsetof(Actor, stagePosition) == 0x258);
static_assert(__builtin_offsetof(Actor, behaviorPhase) == 0x4fc);

ControllerPort controllerPorts[4];
PadPacket padPackets[4];
PlatformApplication *activeApplication;
void *graphicsDevice;
unsigned char warningDDS[0x20080];

PlatformApplication::PlatformApplication() {
    width = 640;
    height = 480;
    ports = controllerPorts;
    device = graphicsDevice = this;
    activeApplication = this;
}
int PlatformApplication::initialize() { return 0; }
int PlatformApplication::update() { return 0; }
int PlatformApplication::render() { return 0; }
int PlatformApplication::cleanup() { return 0; }

extern "C" {
unsigned XGetLaunchInfo(unsigned *type, LaunchData *) { *type = 4; return 0; }
unsigned XGetLanguage() { return 1; }
unsigned XLaunchNewImage(const char *, LaunchData *) { return request(HostExit); }
unsigned XInputSetState(void *port, ControllerFeedback *feedback) {
    return request(HostRumble, (ControllerPort *)port - controllerPorts, feedback->left, feedback->right);
}
}

// Both the application (movies) and the game (packed controller reads)
// consume these same physical pads. Keep unassigned ports available to join.
static void setPad(ControllerPort &pad, unsigned buttons, int lx, int ly, int rx, int ry) {
    pad.handle = &pad;
    pad.previous = pad.buttons;
    pad.buttons = buttons & 255;
    pad.pressed = pad.buttons & ~pad.previous;
    for (unsigned i = 0; i < 8; ++i) {
        pad.analogPrevious[i] = pad.analog[i];
        pad.analog[i] = (buttons & (0x100 << i)) ? 255 : 0;
        pad.analogPressed[i] = !pad.analogPrevious[i] && pad.analog[i];
    }
    pad.leftX = lx;
    pad.leftY = ly;
    pad.rightX = rx;
    pad.rightY = ry;
    pad.normalizedLeftX = lx / 32768.0f;
    pad.normalizedLeftY = ly / 32768.0f;
    pad.normalizedRightX = rx / 32768.0f;
    pad.normalizedRightY = ry / 32768.0f;
    ++pad.packet;
}

static GameApplication *app;
void initializeDevice();
void initializeItems();
void initializeModelSounds();
void initializeLighting();
void initializeJumpEvents();
void initializeStrideEvents();
void initializeWeaponProfiles();
void mixTick();
void readTweaks();
bool missionLoaded();
void inspectActors();
struct Player {
    float x, y, z, heading, health, maximum;
    int action, animation, phase, frame, stickSpeed;
    unsigned buttons;
    float radius, height;
    int armor, selected, model;
    unsigned state, combat;
    unsigned char items[60];
};
struct State {
    int total, missionTime, unpaused, mode, previousMode, stage;
    unsigned flags, missionFlags, phase, substep, choice, rng;
    int tasks, actors, playerPort[2], movie, movieFrame, hero;
    unsigned input[2], shared, pressed;
    int titlePhase, titleCursor;
    Player players[2];
    int autoLoad, savePhase, optionPage, optionPhase, optionCursor, optionRow, difficulty;
    int tutorialPhase, tutorialCategory, tutorialLesson, tutorialClip, alert;
};

extern "C" {
void __wasm_call_ctors();
extern unsigned char __heap_base;

void boot() {
    request(HostHeapInit, (unsigned)&__heap_base, __builtin_wasm_memory_size(0) * 65536);
    __wasm_call_ctors();
    // This resource is the only texture embedded in the XBE.
    if (request(HostRead, (unsigned)"D:\\default.xbe", 0x434d28 - 0xfba0,
                (unsigned)warningDDS, sizeof(warningDDS)) != sizeof(warningDDS))
        fail("Missing Xbox warning texture");
    initializeDevice();
    initializeItems();
    initializeModelSounds();
    initializeLighting();
    initializeJumpEvents();
    initializeStrideEvents();
    initializeWeaponProfiles();
    app = new GameApplication;
    app->initialize();
}

void pad(unsigned index, unsigned buttons, unsigned left, unsigned right) {
    if (index >= 4) fail("Invalid controller port", index);
    auto &port = controllerPorts[index];
    if (buttons == ~0u) {
        port = {};
        return;
    }
    setPad(port, buttons, short(left), short(left >> 16), short(right), short(right >> 16));
    padPackets[index].packet = port.packet;
    memcpy(&padPackets[index].pad, &port, sizeof(SessionPad));
}

void tick() {
    unsigned buttons = 0;
    for (auto &port : controllerPorts) {
        if (!port.handle) continue;
        buttons |= port.buttons;
        for (int i = 0; i < 8; ++i)
            if (port.analog[i]) buttons |= (0x100 << i);
    }
    setPad(app->combined, buttons, 0, 0, 0, 0);
    // render() owns runTasks, input edges, timers and the game draw queue.
    // Run it on every logic tick. The host presents the resulting packets.
    readTweaks();
    app->update();
    app->render();
    mixTick();
}

const State *inspect() {
    static State state;
    const int taskCount = (int)request(HostTaskCount);
    state = {
        frameTimers[TotalFrames], frameTimers[MissionFrames], frameTimers[UnpausedFrames],
        gameMode, previousGameMode, currentStage, gameFlags, ::missionFlags,
        mission->phase, mission->substep, mission->menuChoice, request(HostRandomState),
        taskCount, stageActors.count, {playerPort[0], playerPort[1]}, storyMovie, movieFrameIndex,
        missionStats[0].character, {heldButtons[0], heldButtons[1]}, sharedButtons, sharedPressed,
        -1, -1, {}, autoLoadResult, activeSaveTask ? ((SaveTask *)activeSaveTask)->phase : -1,
        -1, -1, -1, -1, gameSave.data.difficulty, -1, -1, -1, 0, stageActors.alertLevel
    };
    inspectActors();
    if (missionLoaded()) {
        for (int i = 0; i < 2; ++i) {
            auto *actor = i ? mission->secondPlayer : mission->player;
            if (!actor || (i && !(gameFlags & SplitScreen))) continue;
            auto &v = actor->lighting.position;
            state.players[i] = {v.x, v.y, v.z, actor->lighting.rotation.y, actor->health,
                actor->maxHealth, actor->action, actor->animation, actor->phase, actor->phaseFrame,
                actor->stickSpeed, actor->buttons, actor->radius, actor->height,
                actor->statusFlags & 1, -1, actor->lighting.modelId, actor->stateFlags, actor->combatFlags, {}};
            auto &bag = actor->bag;
            for (int j = 0; j < bag.size && j < MaxCarriedTypes; ++j) {
                int item = bag.slots[j].item;
                if (item < 0 || item >= 60) continue;
                state.players[i].items[item] = bag.slots[j].count;
                if (bag.selected == j) state.players[i].selected = item;
            }
        }
    }
    for (auto *task = taskHead; task; task = task->next) {
        if (task->update == updateLocalizedTitle || task->update == updateJapaneseTitle || task->update == runLocalizedTitle || task->update == runJapaneseTitle) {
            auto *title = (TitleTask *)task;
            state.titlePhase = title->phase;
            state.titleCursor = title->cursor;
        } else if (task->update == runTutorial || task->update == showTutorialClip) {
            auto *tutorial = (TutorialMenu *)task;
            state.tutorialPhase = tutorial->phase;
            state.tutorialCategory = tutorial->category;
            state.tutorialLesson = tutorial->lesson;
            state.tutorialClip = task->update == showTutorialClip;
        } else if (task->update == runLocalizedOptions || task->update == runJapaneseOptions ||
                   task->update == runSaveOptions || task->update == runOptionTransfer) {
            auto *options = (OptionsTask *)task;
            state.optionPage = options->page;
            state.optionPhase = options->phase;
            state.optionCursor = options->cursor;
            state.optionRow = options->row;
        }
    }
    return &state;
}
}
