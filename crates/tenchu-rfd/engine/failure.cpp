#include "host.h"
#include "body_list.h"
#include "clear_event.h"
#include "enemy.h"
#include "environment.h"
#include "fade.h"
#include "game_over.h"
#include "continue.h"
#include "input.h"
#include "loadout.h"
#include "results.h"
#include "mission.h"
#include "save.h"
#include "sky.h"
#include "stage_collision.h"
#include "stage_control.h"
#include "stage_resources.h"
#include "view.h"
#include "weapon_effects.h"

static_assert(__builtin_offsetof(Mission, frames) == 32 && __builtin_offsetof(Mission, menuChoice) == 48);
static_assert(__builtin_offsetof(Mission, sceneReady) == 80 && __builtin_offsetof(Mission, retries) == 93);

namespace {
void openDefeat(int *result, unsigned hero);
}

void runGameOver(void *data) {
    auto *flow = (Mission *)data;
    unsigned previous = 0, result = 0;
    for (;;) {
        unsigned flags = stageLayout | (unsigned(gameMode) << 16);
        if (gameFlags & Timing50Hz) flags |= 256;
        if (!(gameFlags & SplitScreen) && gameSave.data.difficulty <= 1) flags |= 512;
        if (flow->phase == 3 && flow->player && flow->player->health < 1.0f) flags |= 1024;
        if (flow->phase == 32) flags |= (unsigned(missionStats[0].character) & 3) << 11;
        previous = request(HostGameOver, (unsigned)data, flags, previous, result);
        switch (previous) {
        case 2:
            cameras[2].farMargin = cameras[2].nearMargin = 1;
            return;
        case 20:
            gameFlags |= 0x1000000;
            screenEffects &= ~BlendModeMask;
            break;
        case 22:
            stageSignals |= EndStage;
            removePlayer(flow->player);
            flow->player = nullptr;
            if (gameFlags & SplitScreen) {
                removePlayer(flow->secondPlayer);
                flow->secondPlayer = nullptr;
            }
            stopEnemies(0);
            stopWeaponEffects();
            setClearEventFinished(1);
            stopSky();
            releaseCameraControllers();
            break;
        case 23:
            result = releaseStage();
            break;
        case 24:
            stopFootprints();
            stopBodyContacts();
            releaseCollision();
            releaseMissionScene(currentStage);
            releaseScene(1);
            cameras[2].farMargin = cameras[2].nearMargin = 0;
            return;
        case 30:
            changeGameMode(6);
            break;
        case 31:
            startSceneLoad(20, &flow->sceneReady);
            prepareMissionMenu();
            gameFlags &= ~SplitScreen;
            return;
        case 32:
        case 33:
        case 34: {
            auto *result = (int *)&flow->menuChoice;
            storeEquipment(0);
            saveInventory(0);
            setEnvironment(100 + previous - 32);
            openDefeat(result, previous - 32);
            return;
        }
        case 35:
        case 36:
            releaseScene(20);
            if (previous == 36) restoreRetryInventory();
            break;
        case 100:
            result = saveAfterMission(flow);
            break;
        case 101:
            result = missionSaveFinished(flow);
            break;
        case 102:
            gameFlags |= 0x1000000;
            returnToTitle(data);
            if (currentStage == 28) titleReturn = 1;
            return;
        case 103:
            screenEffects &= ~BlendModeMask;
            finishFade(FromBlack);
            screenEffects |= FogOverride;
            prepareMissionMenu();
            setFog(4000, 5000, 0, 0, 0, 0, 1);
            screenEffects |= FogOverride;
            return;
        case 200:
            changeMissionProcess(data, selectMissionItems);
            changeGameMode(ItemScreen);
            return;
        default:
            return;
        }
    }
}

static_assert(sizeof(ContinuePrompt) == 216 && __builtin_offsetof(ContinuePrompt, message) == 88);

namespace {
void prompt(void *task) {
    unsigned flags = 0;
    if (pressedButtons[0] & confirmButton) flags |= 2;
    if (pressedButtons[0] & cancelButton) flags |= 4;
    if (gameFlags & Timing50Hz) flags |= 8;
    switch (request(HostStepContinue, (unsigned)task, (unsigned)playerActors[0], flags, gameMode)) {
    case 1:
        timerFlags |= 1;
        controlLocks |= 7;
        break;
    case 2:
        timerFlags &= ~1;
        controlLocks &= ~7;
        break;
    }
}
void text(void *task) {
    request(HostStepDefeatText, (unsigned)task, gameLanguage == Japanese);
}
}

ContinuePrompt *startContinue(int *result) {
    controlLocks |= 8;
    return (ContinuePrompt *)request(HostContinuePrompt, (unsigned)prompt, (unsigned)result);
}

#include "actor_assets.h"
#include "area_loading.h"
#include "ayame_scene.h"
#include "draw_list.h"
#include "effects.h"
#include "message_window.h"
#include "resource.h"
#include "rikimaru_scene.h"
#include "stage_layers.h"
#include "tesshu_scene.h"

extern ApiMatrix boundsTransform;
extern int effectViewIndex;
void updateResourceRead(void *);
void tickPrompt(void *);

static_assert(sizeof(RikimaruScene) == 188 && sizeof(AyameScene) == 208);
static_assert(__builtin_offsetof(AyameScene, finished) == 59 && __builtin_offsetof(AyameScene, water) == 108);
static_assert(__builtin_offsetof(TesshuScene, background) == 96 && sizeof(StageDrawNode) == 0x1a518);
static_assert(sizeof(RikimaruCamera) == 176 && sizeof(FlowerCamera) == 100);
static_assert(sizeof(RikimaruBackdrop) == 472 && sizeof(Crow) == 456 && sizeof(Feather) == 880);

namespace {
template <unsigned Kind> void defeat(void *task);
const TaskCallback callbacks[] = {defeat<0>, defeat<1>, defeat<2>, defeat<3>, defeat<4>,
                                  defeat<5>, defeat<6>, defeat<7>, defeat<8>};

void openDefeat(int *result, unsigned hero) {
    request(HostOpenDefeat, (unsigned)result, hero, (unsigned)callbacks[hero]);
}

template <unsigned Kind> void defeat(void *task) {
    MotionScene motion(nullptr, 0);
    DrawWorld world;
    Figure figure;
    EffectFrame effects;
    static const WindowLayout dialog{0, 48, 184, 544, 112, 0x04ffffff};
    struct {
        unsigned language, pressed, confirm, cancel;
        const void *flags, *signals, *camera, *mesh;
        unsigned stride;
        const void *device, *root, *backdrop, *grass, *files, *cloth, *bounds;
        const void *sources, *motion, *world, *effects, *layout, *callbacks;
        TaskCallback text, prompt, read;
    } input{gameLanguage, pressedButtons[0], confirmButton, cancelButton, &gameFlags, &stageSignals,
            primaryCamera, areaMeshes, sizeof(StageMesh), graphicsDevice, mediaRoot,
            "stg_model\\gameover3\\gameover3.bgm", "stg_model\\gameover3\\susuki.bgm", legacyFiles,
            activeCloth, &boundsTransform, &figure, &motion, &world, &effects, &dialog, callbacks,
            text, tickPrompt, updateResourceRead};
    unsigned action = request(HostDefeatScene, (unsigned)task, Kind, (unsigned)&input);
    if (!action) return;
    if (Kind == 0) {
        auto *shot = (RikimaruCamera *)action;
        auto *job = (RikimaruScene *)task;
        for (int i = 0; i < 3; ++i) createLeafVortex(&shot->target, &job->finished, i);
        createLeafFall(&shot->target, &job->finished);
        request(HostDefeatScene, (unsigned)task, Kind, (unsigned)&input, action);
        startSceneSmoke(&shot->start, &job->offset, &job->smoke, 0);
    } else if (Kind == 1) {
        auto *job = (AyameScene *)task;
        if (action == 1) {
            job->water = createWater(&identity, job);
            request(HostDefeatScene, (unsigned)task, Kind, (unsigned)&input, action);
        } else closeWater(job->water);
    } else if (Kind == 2) {
        if (action == 1) selectStageLayers(28);
        else effectViewIndex = effects.split;
    } else if (Kind == 4) {
        auto *job = (AyameScene *)action;
        const int paths[] = {0, 5, 7, 8, 9};
        for (int i = 0; i < 5; ++i) job->flowers[i + 1] = createFlower(job, i, paths[i]);
    }
}
}
