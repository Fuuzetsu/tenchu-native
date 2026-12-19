// Prop and mechanism callbacks still live in the shared stage task list.
#include "actor_assets.h"
#include "activity.h"
#include "audio.h"
#include "camera_control.h"
#include "ground_effects.h"
#include "replay_effects.h"
#include "body_list.h"
#include "draw_list.h"
#include "resource.h"
#include "stage_scenery.h"
#include "stage_transition.h"

extern ApiMatrix boundsTransform;

namespace {
enum Fixture {
    None,
#define ACTION(code) code,
#include "scenery.def"
#undef ACTION
};
static_assert(sizeof(EventDoor) == 852 && __builtin_offsetof(EventDoor, front) == 36);
static_assert(sizeof(StagePropGroup) == 1264 && __builtin_offsetof(StagePropGroup, models) == 40);
static_assert(__builtin_offsetof(SceneryPlacement, option) == 20 && LegacyFileCount == 543);

struct Scene {
    unsigned device = (unsigned)graphicsDevice, files = (unsigned)legacyFiles;
    unsigned motion = 0, world = 0, bounds = (unsigned)&boundsTransform;
    TaskCallback update = nullptr, alternate = nullptr, drop = nullptr;
    unsigned layout = stageLayout, end = stageSignals & EndStage;
    unsigned active = (unsigned)stageActive, mission = missionFlags, mask = activeAreaMask;
    int event = stageEventIndex, area = currentArea;
    unsigned pal = gameFlags & Timing50Hz;
    Actor *player = playerActors[0];
    AreaActivity view;
    unsigned paused = gameFlags & GamePaused;
    Figure *figure = nullptr;
    ModelAttachment *cloth = activeCloth;
    Vec4 *effects = nullptr;
    CameraController *cameras[2] = {cameraControllers[0],cameraControllers[1]};
};

unsigned place(Fixture kind, TaskCallback update, TaskCallback alt = nullptr,
           void *input = nullptr, unsigned arg = 0) {
    Scene s;
    s.update = update;
    s.alternate = alt;
    return request(HostPlaceScenery, (unsigned)&s, kind, (unsigned)input, arg);
}
void run(void *task, Fixture kind, TaskCallback drop = releaseStageProp, unsigned resume = 0) {
    MotionScene motion(nullptr, 0);
    DrawWorld world;
    Scene s;
    Vec4 points[2];
    Figure figure;
    s.figure = &figure;
    s.effects = points;
    s.drop = drop;
    s.motion = (unsigned)&motion;
    s.world = (unsigned)&world;
    for (;;) {
        unsigned command = request(HostStepScenery,(unsigned)&s,kind,(unsigned)task,resume);
        switch (command) {
        case 0: return;
        case 1: case 2:
            resume = beginAreaTransition(s.pal ? 25 : 30, command, 0) ? 1 : 2;
            break;
        case 3:
            playPositionSound(0xbfb, &((StageMechanism *)task)->model.position);
            resume = 3;
            break;
        case 4: unregisterSecondaryBody((StageMechanism *)task); resume = 4; break;
        case 6: createWireEffect(points,points+1,&((FallingPanel *)task)->model);return;
        case 7: case 8:
            createGroundDust(points);
            createGroundDust(points+1);
            if (command==8) shakeCamera(-1,1,0,&((FallingPanel *)task)->model.position);
            return;
        default: fail("Invalid scenery command", command);
        }
    }
}
void drop(void *task, Fixture kind) {
    request(HostDropScenery, (unsigned)task, kind, (unsigned)activeCloth);
}
void releasePair(void *task) { drop(task, RELEASE_PAIR); }
void port(void *task) { run(task, PORT); }
void castle(void *task) { run(task, CASTLE); }
void ornaments(void *task) { run(task, ORNAMENT); }
void fence(void *task) { run(task, FENCE, releasePropGroup); }
void bossDoor(void *task) { run(task, BOSS_DOOR); }
void gate(void *task) { run(task, GATE); }
void key(void *task) { run(task, KEY); }
void prison(void *task) { run(task, PRISON); }
void shutter(void *task) { run(task, SHUTTER, releaseStageMechanism); }
void showShutter(void *task) { run(task, SHUTTER, releaseStageMechanism, 5); }
void stone(void *task) { run(task, STONE, releaseStageMechanism); }
}

void releaseStageProp(void *task) { drop(task, RELEASE_PROP); }
void releaseSceneryActor(void *task) { drop(task, RELEASE_ACTOR); }
void releaseStageMechanism(void *task) { drop(task, RELEASE_MECHANISM); }
void releasePropGroup(void *task) { drop(task, RELEASE_GROUP); }
void drawStageProp(void *task) { run(task, STANDARD); }
void updateEventDoor(void *task) { run(task, EVENT_DOOR, releasePair); }
void updateSceneryFile(void *task) { run(task, SCREEN_FILE); }
void createSceneryProp(const SceneryPlacement *placement, const char *path) {
    place(SCREEN_FILE, updateSceneryFile, nullptr, (void *)placement, (unsigned)path);
}
void createStage1Door() { place(PORT, port); }
void createStage2Doors() { place(CASTLE, castle); }
void createStage2Props() { place(ORNAMENT, ornaments); }
void createStage3Props() { place(SCREEN_SET, updateSceneryFile); }
void createStage4Locks() { place(LOCK, updateSceneryFile); }
void createStage8Fence() { place(FENCE, fence); }
void createStage26Grass() { place(GRASS, updateSceneryProp); }
void createStage4Gate() { place(GATE, gate, key); }
void createStage30Gate() { place(PRISON, prison, prison); }
int handleProp9(CollisionGroup *g) { place(BOSS_DOOR, bossDoor, nullptr, g); return 1; }
int handleProp2(CollisionGroup *g, unsigned char variant) { place(SHUTTER, shutter, showShutter, g, variant); return 1; }
void createStage29Prop(CollisionGroup *g) { place(STONE, stone, nullptr, g); }

static_assert(sizeof(FallingPanel)==484 && __builtin_offsetof(FallingPanel,timer)==480);
FallingPanel *createSlidingScreen(const Vec4 *position, int) {
    return (FallingPanel *)place(SLIDING,updateSlidingScreen,drawFallingPanel,(void *)position);
}
FallingPanel *createTransom(const Vec4 *position) {
    return (FallingPanel *)place(TRANSOM,updateTransom,drawFallingPanel,(void *)position);
}
void updateTransom(void *task) { run(task, TRANSOM); }
void updateSlidingScreen(void *task) { run(task, SLIDING); }
void drawFallingPanel(void *task) { run(task, SHOW_PANEL); }
void releaseScenery(void *task) { drop(task, RELEASE_TREE); }
void updateStage4Tree(void *task) { run(task, TREE, releaseScenery); }
void updateStage5Tree(void *task) { run(task, GARDEN_TREE, releaseScenery); }
void drawScenery(void *task) { run(task, SHOW_TREE); }
int sceneryEventIndex() { return stageEventIndex; }
void updateStage16Girl(void *task) { run(task, GIRL, releaseScenery); }
void updateStage16BellTower(void *task) { run(task, TOWER); }
void drawStage16BellTower(void *task) { run(task, SHOW_TOWER); }
void updateSceneryProp(void *task) { run(task, ANIMATED); }
void drawSceneryProp(void *task) { run(task, SHOW_PROP); }
void updateStage5Bird(void *task) { run(task, BIRD); }
