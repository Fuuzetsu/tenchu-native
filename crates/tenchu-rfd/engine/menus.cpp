// Bridge the shared movie targets, mission globals and item room.
#include "host.h"
#include "audio.h"
#include "character.h"
#include "input.h"
#include "inventory.h"
#include "item_selection.h"
#include "mission_selection.h"
#include "movie.h"
#include "save.h"
#include "screen.h"
#include "stage_props.h"
#include "title.h"
#include "enemy_data.h"

struct MenuKeys {
    unsigned codes;
    unsigned short directions, pressed, confirm, cancel;
};
static MenuKeys keys() {
    return {inputCodes, (unsigned short)menuButtons[0], (unsigned short)pressedButtons[0],
            (unsigned short)confirmButton, (unsigned short)cancelButton};
}

#include "game_state.h"
#include "mission_preview.h"
#include "settings.h"
#include "stage_resources.h"

MissionSelection *openMissionSelection(unsigned *choice) {
    return (MissionSelection *)request(HostStartMissionMap, (unsigned)updateMissionSelection,
                                       (unsigned)choice, sizeof(MissionSelection));
}
void updateMissionSelection(void *task) {
    struct {
        MenuKeys pad;
        unsigned *flags;
        void *records;
        unsigned hero, mode;
        short *stage, *layout;
        MovieRect *rectangle;
    } input{keys(), &gameFlags, progress.missions[stageLayout], stageLayout, gameMode,
            &currentStage, &enemyLayout, &movieRect};
    unsigned movie = request(HostSelectMission, (unsigned)task, (unsigned)&input);
    inputCodes = input.pad.codes;
    if (movie & 1) closeMovie();
    if (movie & 2) {
        openMovie(mapPreviewMovies[movie >> 8], 1);
        setMovieRate(gameFlags & Timing50Hz ? 25 : 30);
        movieFullScreen = 0;
    }
    if (movie & 4) advanceMovie();
}

MissionPreview *openMissionPreview(unsigned *choice, int) {
    return (MissionPreview *)request(HostStartPreview, (unsigned)runMissionPreview,
                                     (unsigned)choice, sizeof(MissionPreview));
}
void runMissionPreview(void *task) {
    struct {
        unsigned *flags, mode, stage, hero, number, text, voice, japanese, pressed;
    } input{&gameFlags, gameMode, (unsigned)currentStage, stageLayout, (unsigned)missionNumber,
            textLanguage, voiceLanguage, releaseLanguage == Japanese, pressedButtons[0]};
    request(HostStepPreview, (unsigned)task, (unsigned)&input);
}

#include "area_loading.h"
#include "doors.h"
#include "draw_list.h"
#include "effects.h"
#include "legacy_files.h"
#include "loadout.h"
#include "model_pool.h"
#include "resource.h"
#include "sky.h"
#include "stage.h"
#include "stage_control.h"
#include "view.h"

extern void updateResourceRead(void *);
extern void nativeEquipmentFlames();
extern void *graphicsDevice;

ItemSelection *openItemSelection(unsigned *choice) {
    return (ItemSelection *)request(HostStartItemRoom, (unsigned)loadItemSelection,
                                    (unsigned)choice, sizeof(ItemSelection));
}

void loadItemSelection(void *data) {
    auto *task = (ItemSelection *)data;
    EffectFrame frame;
    MotionScene animation(nullptr, 0);
    DrawWorld world;
    struct {
        MenuKeys keys;
        unsigned hero, language, region;
        unsigned *flags;
        void *stage, *bag, *owned, *extra, *saved, *backup;
        void *camera, *mesh;
        unsigned stride;
        void *models, *tree, *room;
        const void *files, *device, *root, *path, *cloth;
        TaskCallback fileRead;
        EffectFrame *frame;
        MotionScene *animation;
        DrawWorld *world;
        Matrix4 *view, *projection;
    } input{keys(), stageLayout, gameLanguage, releaseLanguage, &gameFlags, &currentStage,
            loadouts, inventoryStorage.players, extraItems, &progress.inventory[stageLayout],
            inventoryStorage.backup, primaryCamera, areaMeshes, sizeof(StageMesh),
            task->models, &task->tree, &task->room, legacyFiles, graphicsDevice, mediaRoot,
            "stg_model\\itemselect\\item.bgm", activeCloth, updateResourceRead, &frame,
            &animation, &world, frame.view[0], frame.projection[0]};
    unsigned action = request(HostStepItemRoom, (unsigned)task, (unsigned)&input);
    inputCodes = input.keys.codes;
    if (action == 1) {
        nativeEquipmentFlames();
        startSkyPreset(1);
        task->window = startItemWindow();
    } else if (action == 2) {
        updateStageArea = nullptr;
        drawStageModel = nullptr;
        stageActive = 0;
        stopSky();
        stopItemWindow(task->window);
    }
}

void drawFunds(int x, int y, short width, short height, int amount) {
    int args[] = {x, y, width, height, amount};
    request(HostDrawFunds, (unsigned)args);
}
