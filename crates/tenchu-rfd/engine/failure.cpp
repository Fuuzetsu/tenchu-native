#include "host.h"
#include "body_list.h"
#include "clear_event.h"
#include "enemy.h"
#include "environment.h"
#include "fade.h"
#include "game_over.h"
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

void runGameOver(void *data) {
    auto *flow = (Mission *)data;
    unsigned previous = 0, result = 0;
    for (;;) {
        unsigned flags = stageLayout | (unsigned(gameMode) << 16);
        if (gameFlags & Timing50Hz) flags |= 256;
        if (!(gameFlags & SplitScreen) && gameSave.data.difficulty <= 1) flags |= 512;
        if (flow->phase == 3 && flow->player && flow->player->health < 1.0f) flags |= 1024;
        previous = request(HostGameOver, (unsigned)data, flags, previous, result);
        switch (previous) {
        case 2:
            cameras[2].farMargin = cameras[2].nearMargin = 1;
            return;
        case 3:
            startFade(flow->frames, ToBlack);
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
            startGameOver((int *)&flow->menuChoice);
            return;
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
