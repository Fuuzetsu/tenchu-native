// Hand off only operations that still require a task callback or a resource owner.
#include "actor_assets.h"
#include "draw_list.h"
#include "area_loading.h"
#include "area_lights.h"
#include "camera_data.h"
#include "cut_effects.h"
#include "firefly_group.h"
#include "fixed_flames.h"
#include "flame_effects.h"
#include "flying_effects.h"
#include "mission_event.h"
#include "model_rain.h"
#include "native_tools.h"
#include "player_camera.h"
#include "stage.h"
#include "stage17_effects.h"
#include "stage26_river.h"
#include "model.h"
#include "stage3_dust.h"
#include "stage_control.h"
#include "stage_lights.h"
#include "stage_moon.h"
#include "stage_scenery.h"
#include "stage_splash.h"
#include "stage_transition.h"
#include "view.h"

int stage7ZoneState[16];
void createStage0Boss();
void createStage1Door();
void createStage26Grass();
void createStage29Lamps();
void createStage2Boss();
void createStage2Doors();
void createStage2Props();
void createStage3Props();
void createStage4Locks();
void createStage8Fence();

LegacyModel stage30Scenery[3];
void updateStage3Npc(void *);
void updateStage4Body(void *);
void updateStage4Mask(void *);
void updateStage5Npc(void *);
void updateKiku(void *);
void drawKiku(void *);
void updateKikuScenery(void *);
void updateHangingProp(void *);

namespace {
enum Operation {
    END_STARTUP,
#define ACTION(code) code,
#include "startup.def"
#undef ACTION
};
struct Startup {
    unsigned stage, layout = stageLayout;
    int *step = &stageLoadStep;
    unsigned short *view = &stageView, *mode = &stageViewMode, *zone = &cameraZone;
    int *reserve = &stageMeshReserve, *active = &stageActive, *group = &stage4GroupCount;
    unsigned *locks = &controlLocks, *mission = &missionFlags;
    unsigned short *flags = &stageEventFlags;
    int *traps = stage7ZoneState, *moon = &moonActive;
    unsigned moonSize = sizeof(Moon);
    TaskCallback moons[4] = {updateStage3Moon, updateStage13Moon, updateStage29Moon, updateStage30Moon};
    Camera *camera = primaryCamera;
    ViewState *primary = &primaryView;
    TaskCallback girl = updateStage16Girl, tower = updateStage16BellTower, bell = drawStage16BellTower;
    TaskCallback tree = updateStage4Tree, garden = updateStage5Tree, draw = drawScenery;
    TaskCallback bird = updateStage5Bird, fixture = updateSceneryProp, show = drawSceneryProp;
    TaskCallback door = updateEventDoor, fixtureFile = updateSceneryFile;
    void *device = graphicsDevice, *files = (void *)legacyFiles;
    Figure *figure;
    MotionScene *motion;
    TaskCallback body3 = updateStage3Npc, body4 = updateStage4Body, mask4 = updateStage4Mask, body5 = updateStage5Npc;
    TaskCallback kiku = updateKiku, showKiku = drawKiku, platform = updateKikuScenery;
    TaskCallback hanging = updateHangingProp, drawProp = drawStageProp;
    LegacyModel *bells[3] = {stage30Scenery, stage30Scenery+1, stage30Scenery+2};
    unsigned cursor = 0, complete = 0, args[5] = {};
};
static_assert(sizeof(SceneryTask) == 460 && sizeof(LargeSceneryTask) == 480);
}

int startStageScene(int stage) {
    Startup s;
    Figure figure;
    MotionScene motion(nullptr, 0);
    s.figure = &figure;
    s.motion = &motion;
    s.stage = stage;
    for (;;) {
        auto *a = s.args;
        unsigned action = request(HostStartStageScene, (unsigned)&s);
        switch (action) {
        case END_STARTUP: return s.complete;
        case START_EVENTS: startEvents(); break;
        case START_FLAME_CONTACTS: startFlameContacts(); break;
        case CREATE_STAGE0_SPLASH: createStage0Splash(); break;
        case START_STAGE0_CUTS: startStage0Cuts(); break;
        case START_STAGE16_CUTS: startStage16Cuts(); break;
        case CREATE_STAGE0_BOSS: createStage0Boss(); break;
        case CREATE_STAGE1_DOOR: createStage1Door(); break;
        case START_STAGE1_CUTS: startStage1Cuts(); break;
        case CREATE_STAGE1_SPLASH: createStage1Splash(); break;
        case CREATE_STAGE2_DOORS: createStage2Doors(); break;
        case CREATE_STAGE2_BOSS: createStage2Boss(); break;
        case CREATE_STAGE2_PROPS: createStage2Props(); break;
        case START_STAGE2_CUTS: startStage2Cuts(); break;
        case START_STAGE3_CUTS: startStage3Cuts(); break;
        case CREATE_STAGE3_LAMPS: createStage3Lamps(); break;
        case CREATE_STAGE3_SPLASH: createStage3Splash(); break;
        case CREATE_STAGE3_PROPS: createStage3Props(); break;
        case CREATE_MOTHS: createMoths(); break;
        case CREATE_STAGE3_DUST: createStage3Dust(); break;
        case CREATE_FIREFLIES: createFireflies(); break;
        case CREATE_BATS: createBats(); break;
        case CREATE_STAGE4_LOCKS: createStage4Locks(); break;
        case START_STAGE4_CUTS: startStage4Cuts(); break;
        case CREATE_STAGE4_SPLASH: createStage4Splash(); break;
        case START_STAGE5_CUTS: startStage5Cuts(); break;
        case CREATE_STAGE6_LAMPS: createStage6Lamps(); break;
        case CREATE_STAGE6_FIRE: createStage6Fire(); break;
        case START_STAGE6_CUTS: startStage6Cuts(); break;
        case CREATE_STAGE7_TRAPS: createStage7Traps(); break;
        case CREATE_STAGE7_GEARS: createStage7Gears(); break;
        case START_STAGE7_CUTS: startStage7Cuts(); break;
        case CREATE_STAGE7_LARGE_GEAR: createStage7LargeGear(); break;
        case START_STAGE8_CUTS: startStage8Cuts(); break;
        case CREATE_STAGE8_FENCE: createStage8Fence(); break;
        case START_STAGE9_CUTS: startStage9Cuts(); break;
        case CREATE_STAGE17_EFFECT: createStage17Effect(); break;
        case CREATE_STAGE26_GRASS: createStage26Grass(); break;
        case CREATE_STAGE26_RIVER: createStage26River(); break;
        case START_STAGE26_CUTS: startStage26Cuts(); break;
        case START_STAGE29_CUTS: startStage29Cuts(); break;
        case CREATE_STAGE29_LAMPS: createStage29Lamps(); break;
        case START_STAGE30_CUTS: startStage30Cuts(); break;
        case CREATE_STAGE30_PARTICLES: createStage30Particles(); break;
        case BACKGROUND_0: createBackgroundTask(stage0Background); break;
        case BACKGROUND_1: createBackgroundTask(stage1Background); break;
        case BACKGROUND_3: createBackgroundTask(stage3Background); break;
        case BACKGROUND_6: createBackgroundTask(stage6Background); break;
        case BACKGROUND_7: createBackgroundTask(stage7Background); break;
        case SETUP: setupFlames(a[0], a[1], a[2], a[3], a[4]); break;
        case PLACE: nativePlaceFlames(stage); break;
        case RAIN: createRain(30, (ModelLighting *)a[0]); break;
        case PANEL: createSlidingScreen((Vec4 *)a, 0); break;
        case TRANSOM: createTransom((Vec4 *)a); break;
        case AREA_MOON: createAreaMoon((Vec4 *)a, 25, ~0u); break;
        case FIXED_MAP:
            stageFallZone = nullptr;
            selectEnemyLayer = nullptr;
            stageActorResponse = nullptr;
            break;
        default: fail("Invalid stage startup callback", action);
        }
    }
}
