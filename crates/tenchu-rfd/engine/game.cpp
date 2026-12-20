#include "host.h"
#include "enemy_data.h"
#include "character.h"
#include "debug_text.h"
#include "application.h"
#include "input.h"
#include "mission.h"
#include "movie.h"
#include "results.h"
#include "title.h"
#include "save_task.h"
static_assert(sizeof(SaveData) == 0x434);
#include "enemy.h"
#include "model_draw.h"
#include "stage_resources.h"
#include "mission_event.h"
#include "stage_transition.h"
#include "stage_callbacks.h"

static_assert(sizeof(void *) == 4 && sizeof(Task) == 32);
static_assert(sizeof(SaveData) == 0x434 && sizeof(MissionStats) == 28);
static_assert(__builtin_offsetof(MissionStats, character) == 16);
static_assert(sizeof(CollisionBody) == 0xa0);
static_assert(__builtin_offsetof(Actor, stagePosition) == 0x258);
static_assert(__builtin_offsetof(Actor, behaviorPhase) == 0x4fc);

void *graphicsDevice;
unsigned char warningDDS[0x20080];

unsigned deviceAddress();
void initializeApplication();
void bindSky();
void bindCues();
void bindModels();
unsigned pollApplication();
unsigned movieCommand(unsigned);
unsigned prepareConsole();
unsigned missionCommand(unsigned, unsigned);
void consoleCommand(unsigned);
void drawTasks();

void initializeItems();
void initializeModelSounds();
void initializeLighting();
void initializeJumpEvents();
void initializeStrideEvents();
void initializeWeaponProfiles();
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
    initializeItems();
    initializeModelSounds();
    initializeLighting();
    initializeJumpEvents();
    initializeStrideEvents();
    initializeWeaponProfiles();
    graphicsDevice = (void *)deviceAddress();
    initializeApplication();
    bindSky();
    bindCues();
    bindModels();
    struct {
        unsigned layout[41];
        DamageScene damage;
        NativeHealthQueue health;
    } bindings{{
        (unsigned)frameTimers, (unsigned)&gameMode, (unsigned)&previousGameMode,
        (unsigned)&currentStage, (unsigned)&gameFlags, (unsigned)&missionFlags,
        (unsigned)&mission, (unsigned)&stageActors, (unsigned)playerPort,
        (unsigned)&storyMovie, (unsigned)&movieFrameIndex, (unsigned)&missionStats[0].character,
        (unsigned)heldButtons, (unsigned)&sharedButtons, (unsigned)&sharedPressed,
        (unsigned)&autoLoadResult, (unsigned)&activeSaveTask, (unsigned)&gameSave.data.difficulty,
        (unsigned)playerActors, (unsigned)&renderFrame, (unsigned)&stageLayout,
        (unsigned)&eventState, (unsigned)&stageEventFlags, (unsigned)&eventRequests,
        (unsigned)&eventDelay, (unsigned)&eventFrame, (unsigned)&stageEventIndex,
        (unsigned)&stageEventCount, (unsigned)&currentArea, (unsigned)&stage5AreaLayer,
        (unsigned)runEnemy, (unsigned)updateLocalizedTitle,
        (unsigned)updateJapaneseTitle, (unsigned)runLocalizedTitle, (unsigned)runJapaneseTitle,
        (unsigned)&enemyLayout, (unsigned)actorTypes, (unsigned)updateEnemy, (unsigned)drawEnemy,
        (unsigned)debugText, (unsigned)activeSkills
    }, {}, {}};
    static_assert(__builtin_offsetof(Mission, player)==60 && __builtin_offsetof(Mission, secondPlayer)==64);
    static_assert(__builtin_offsetof(TitleTask, phase)==56 && __builtin_offsetof(TitleTask, cursor)==70);
    static_assert(__builtin_offsetof(StageActors, count)==704 && __builtin_offsetof(StageActors, alertLevel)==666);
    request(HostBindState, (unsigned)&bindings);
}

unsigned invoke(unsigned operation, unsigned a, unsigned b) {
    switch (operation) {
    case 0: boot(); break;
    case 1: return pollApplication();
    case 2: return movieCommand(a);
    case 3: return prepareConsole();
    case 4: consoleCommand(a); break;
    case 5: ((TaskCallback)a)((Task *)b); break;
    case 6: drawTasks(); break;
    case 7: return missionCommand(a, b);
    default: fail("Invalid game operation", operation);
    }
    return 0;
}
}
