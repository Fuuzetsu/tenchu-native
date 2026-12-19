#include "host.h"
#include "character.h"
#include "environment.h"
#include "enemy_data.h"
#include "game_state.h"
#include "input.h"
#include "inventory.h"
#include "result_task.h"
#include "save.h"
#include "settings.h"
#include "stage.h"
#include "stage_resources.h"

MissionStats missionStats[2];

int missionScore(int player) {
    return request(HostScore, (unsigned)&missionStats[player]);
}

ResultTask *openResults(unsigned *choice, int player) {
    auto *task = (ResultTask *)request(HostStartResults, (unsigned)updateResults,
                                      (unsigned)choice, sizeof(ResultTask));
    task->choice = choice;
    task->player = player;
    return task;
}

static void backdrop(void *task) { request(HostStepBackdrop, (unsigned)task); }

static void stepAward(void *task) { request(HostStepReward, (unsigned)task); }

#include "actor_assets.h"
#include "area_loading.h"
#include "draw_list.h"
#include "resource.h"
#include "sky.h"
#include "view.h"

extern ApiMatrix boundsTransform;
unsigned environmentBindings();

void showMonzen(void *data) {
    auto *task = (MonzenTask *)data;
    MotionScene motion(nullptr, 0);
    DrawWorld world;
    Figure figure;
    TaskCallback sky[] = {updateSky, emptyTask};
    struct {
        void *actor, *left, *right, *node;
        void *camera, *mesh;
        unsigned stride;
        const void *files, *device, *root, *path, *cloth, *bounds, *sources, *motion, *world;
        unsigned environment, stage, layout;
        void *sky;
    } input{&task->actor, &task->leftDoor, &task->rightDoor, &task->stage,
            primaryCamera, areaMeshes, sizeof(StageMesh), legacyFiles, graphicsDevice, mediaRoot,
            "stg_model\\monzenbarai\\monzen.bgm", activeCloth, &boundsTransform, &figure, &motion, &world,
            environmentBindings(), (unsigned)currentStage, stageLayout, sky};
    request(HostStepMonzen, (unsigned)task, (unsigned)&input);
}

void updateResults(void *task) {
    auto *screen = (ResultTask *)task;
    int player = screen->player;
    unsigned hero = missionStats[player].character;
    struct {
        void *stats, *save, *flags, *progress, *bag, *stock, *saved;
        unsigned stage, mission, layout, difficulty, skills, language, region;
        unsigned pressed, confirm, cancel;
        void *ready, *skip;
        TaskCallback reward, background;
        unsigned size, backgroundSize;
        TaskCallback monzen;
        unsigned monzenSize;
    } input{&missionStats[player], &gameSave.data.flags, &gameFlags, &progress,
            &loadouts[player], &inventoryStorage.players[player], &progress.inventory[hero],
            currentStage, missionNumber, enemyLayout, gameSave.data.difficulty, activeSkills[player],
            gameLanguage, releaseLanguage, pressedButtons[0], confirmButton, cancelButton,
            &screen->ready, &screen->skip, stepAward, backdrop, sizeof(RewardDisplay), sizeof(ResultBackdrop),
            showMonzen, sizeof(MonzenTask)};
    unsigned scene = request(HostStepResults, (unsigned)task, (unsigned)&input);
    if (scene == 7) {
        setFog(4000, 5000, 0, 0, 0, 0, 1);
    }
}

#include "credits.h"
#include "screen.h"

Credits *startCredits(unsigned *finished, int) {
    return (Credits *)request(HostStartRoll, (unsigned)updateCredits, (unsigned)finished, sizeof(Credits));
}

void updateCredits(void *task) {
    unsigned input[] = {(unsigned)getTimer(UnpausedFrames), pressedButtons[0], (unsigned)gameMode,
                        gameFlags & Timing50Hz, environmentBindings()};
    request(HostStepRoll, (unsigned)task, (unsigned)input);
}
