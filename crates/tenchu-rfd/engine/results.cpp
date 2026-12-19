// The backdrop and the Monzen animation still share the ready and skip bytes.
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
        void *data[5];
    } input{&missionStats[player], &gameSave.data.flags, &gameFlags, &progress,
            &loadouts[player], &inventoryStorage.players[player], &progress.inventory[hero],
            currentStage, missionNumber, enemyLayout, gameSave.data.difficulty, activeSkills[player],
            gameLanguage, releaseLanguage, pressedButtons[0], confirmButton, cancelButton,
            &screen->ready, &screen->skip, stepAward, backdrop, sizeof(RewardDisplay), sizeof(ResultBackdrop)};
    unsigned scene = request(HostStepResults, (unsigned)task, (unsigned)&input);
    if (scene == 6) {
        auto *bg = (MonzenTask *)createTask(showMonzen, 29990, sizeof(MonzenTask), "monze");
        bg->screen = screen;
        bg->choice = screen->choice;
        bg->phase = 0;
        bg->camera = (unsigned char *)input.data[0];
        bg->motion = (unsigned char *)input.data[1];
        bg->scene = (unsigned char *)input.data[2];
        bg->doors = (unsigned char *)input.data[3];
        bg->textures = (unsigned char *)input.data[4];
    } else if (scene == 7) {
        setFog(4000, 5000, 0, 0, 0, 0, 1);
    }
}
