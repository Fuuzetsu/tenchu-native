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

#include "tutorial.h"
#include "controller.h"

static void playPreview(unsigned movie, bool lesson) {
    if (movie & 1) closeMovie();
    if (movie & 2) {
        unsigned index=movie>>8;
        openMovie(lesson ? tutorialMovies[index / 9][index % 9] : mapPreviewMovies[index], 1);
        setMovieRate(!lesson && (gameFlags & Timing50Hz) ? 25 : 30);
        movieFullScreen = 0;
    }
    if (movie & 4) advanceMovie();
}

static void drawMenuBackdrop(void *task) {
    request(HostStepPaper, (unsigned)task);
}

TutorialMenu *openTutorialMenu(int *result) {
    return (TutorialMenu *)request(HostStartTutorial, (unsigned)runTutorial, (unsigned)result, sizeof(TutorialMenu));
}

void runTutorial(void *task) {
    struct {
        MenuKeys pad;
        unsigned *flags;
        int *ports;
        short *stage;
        MovieRect *rectangle;
        unsigned mode, language;
        TaskCallback backdrop;
        unsigned size;
    } input{{inputCodes, (unsigned short)sharedMenuButtons, (unsigned short)sharedPressed,
             (unsigned short)confirmButton, (unsigned short)cancelButton},
            &gameFlags, playerPort, &currentStage, &movieRect, gameMode,
            gameLanguage, drawMenuBackdrop, sizeof(TutorialBackground)};
    playPreview(request(HostStepTutorial, (unsigned)task, (unsigned)&input), true);
}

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
    playPreview(movie, false);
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
        request(HostStageFocus, 0);
        drawStageModel = nullptr;
        stageActive = 0;
        stopSky();
        stopItemWindow(task->window);
    }
}

#include "actor_assets.h"
#include "character_menu.h"
#include "portrait_flame.h"
#include "projection.h"

extern ApiMatrix boundsTransform;

static void drawCharacterPart(void *data);

CharacterMenu *openCharacterSelection(unsigned *choice, int) {
    auto *menu = (CharacterMenu *)request(HostStartHeroes, (unsigned)loadCharacterMenu,
        (unsigned)choice, sizeof(CharacterMenu), (progress.unlocks & 4) ? 1 : (gameLanguage ? 2 : 0));
    menu->flame = menu->haze = nullptr;
    startWind(0.1f, 0, 3000);
    return menu;
}

static void characterPart(void *data, bool redraw) {
    EffectFrame frame;
    Figure sources;
    MotionScene animation(nullptr, 0);
    DrawWorld world;
    struct {
        TaskCallback step, redraw, fileRead;
        unsigned sizes[9], offsets[3];
        unsigned *flags, mode, language, region, pressed, confirm, cancel, time;
        unsigned short *layout;
        Wind **wind;
        void *camera, *view, *projection, *bounds;
        const void *files, *device, *cloth, *frame, *sources, *animation, *world;
        Vec4 origin;
        float width;
        unsigned count, haze;
    } input{loadCharacterMenu, drawCharacterPart, updateResourceRead,
            {sizeof(SelectionScenery), sizeof(SelectionWave), sizeof(SelectionCamera),
             sizeof(SelectionLabels), sizeof(SelectionLights), sizeof(SelectionShadow),
             sizeof(CharacterFigure), sizeof(SelectionEquipment), sizeof(SelectionSound)},
            {__builtin_offsetof(SelectionScenery, model), __builtin_offsetof(CharacterFigure, model),
             __builtin_offsetof(SelectionEquipment, model)},
            &gameFlags, (unsigned)gameMode, gameLanguage, releaseLanguage,
            pressedButtons[0] | stickPressed[0], confirmButton, cancelButton,
            (unsigned)getTimer(UnpausedFrames), &stageLayout, &stageWind, primaryCamera,
            &primaryView.viewProjection, &projection, &boundsTransform, legacyFiles,
            graphicsDevice, activeCloth, &frame, &sources, &animation, &world};
    unsigned action = request(HostStepHeroes, (unsigned)data, (unsigned)&input, redraw);
    if (action) {
        auto *menu = (CharacterMenu *)data;
        if (menu->flame) destroyTask(menu->flame);
        if (action == 1) menu->flame = startPortraitFlame(&input.origin, input.width, input.count);
        if (menu->haze) destroyTask(menu->haze);
        if (action == 1) menu->haze = startPortraitHaze(&input.origin, input.width, input.haze);
    }
}
void loadCharacterMenu(void *data) { characterPart(data, false); }
static void drawCharacterPart(void *data) { characterPart(data, true); }

#include "options.h"
#include "save_task.h"

static void optionSound(void *task) {
    request(HostStepOptionSound, (unsigned)task, sharedButtons | sharedStickButtons);
}

OptionsTask *openOptions(int *result) {
    return (OptionsTask *)request(HostStartOptions, (unsigned)runLocalizedOptions,
                                  (unsigned)result, sizeof(OptionsTask));
}

void runLocalizedOptions(void *task) {
    struct {
        MenuKeys shared, primary;
        unsigned held, edge, stick;
        unsigned *flags;
        int *ports;
        SaveData *save;
        GameProgress *progress;
        unsigned mode, language, region, saving;
        TaskCallback background;
        unsigned backgroundSize;
        TaskCallback repeat;
        unsigned repeatSize;
    } input{{inputCodes, (unsigned short)sharedMenuButtons, (unsigned short)sharedPressed,
            (unsigned short)confirmButton, (unsigned short)cancelButton}, keys(),
            sharedButtons | sharedStickButtons, sharedPressed | sharedStickPressed,
            pressedButtons[0] | stickPressed[0], &gameFlags, playerPort, &gameSave.data,
            &progress, gameMode, gameLanguage, releaseLanguage, activeSaveTask != nullptr,
            drawMenuBackdrop, sizeof(OptionsBackground), optionSound, sizeof(OptionSound)};
    unsigned action = request(HostStepOptions, (unsigned)task, (unsigned)&input);
    if (action & 1) beginSave(0);
    if (action & 2) beginLoad(0);
    if (action & 4) applySettings();
    if (action & 8) applyRegionalEffects();
    if (action & 16) {
        gameAudio->closeSceneBank();
        gameAudio->closePlayerBanks();
        gameAudio->closeStageBank();
        gameAudio->clearBankCache();
    }
    if (action & 32) {
        stopVibration(0);
        stopVibration(1);
    }
}

#include "multiplayer_menu.h"
#include "results.h"

signed char sessionCharacterFlags, sessionStageRanks[6];
unsigned sessionRosterMask;
short versusTimeChoice;
extern SpriteLayout warningLayouts[10];
static DialogBox missingController;
static void runSelection(void *data);

MultiplayerMenu *openMultiplayerMenu(unsigned *result) {
    return (MultiplayerMenu *)request(HostStartRoster, (unsigned)loadMultiplayerMenu,
                                      (unsigned)result, sizeof(MultiplayerMenu));
}

static void drawSelectionPart(void *data) {
    request(HostStepRosterPart, (unsigned)data);
}

void loadMultiplayerMenu(void *data) {
    auto *menu = (MultiplayerMenu *)data;
    request(HostLoadRoster);
    startWind(.1f, 0, 3000);
    menu->smoke = startMenuSmoke(0xff200);
    menu->flames[0] = menu->flames[1] = nullptr;
    menu->update = runSelection;
    runSelection(data);
}

static void runSelection(void *data) {
    auto *menu = (MultiplayerMenu *)data;
    struct {
        MenuKeys pad[2];
        unsigned mode, *flags;
        GameProgress *progress;
        int *both, missing;
        DialogBox *dialog;
        SpriteLayout *warning;
        TaskCallback draw;
        unsigned backdrop, panel;
        void *camera;
        short *stage, *time;
        unsigned short *characters[2];
        Vec4 flames[2];
    } input{{keys(), {0, (unsigned short)menuButtons[1], (unsigned short)pressedButtons[1],
               (unsigned short)confirmButton, (unsigned short)cancelButton}},
            gameMode, &gameFlags, &progress, &checkBothPads, playerPort[1] == UnassignedPort,
            &missingController, warningLayouts, drawSelectionPart, sizeof(MultiplayerBackdrop),
            sizeof(FallingPanel), primaryCamera, &currentStage, &versusTimeChoice,
            {&missionStats[0].character, &missionStats[1].character}, {}};
    if (menuInputBlocked()) {
        for (auto &pad : input.pad) pad.directions = pad.pressed = 0;
    }
    unsigned actions = request(HostStepRoster, (unsigned)&input);
    inputCodes = input.pad[0].codes;
    for (int i = 0; i < 2; ++i) {
        auto &flame = menu->flames[i];
        if ((actions & (1 << i)) && flame) {
            destroyTask(flame);
            flame = nullptr;
        }
        if (actions & (4 << i)) flame = startPortraitFlame(&input.flames[i], 14.5f, 180);
        if (flame && (actions & 16)) flame->origin.x += input.flames[i].x;
    }
    if (actions & 32) changeGameMode(MissionScreen);
    if (actions & 64) setMenuRepeatBlock(0);
    if (actions & 128) stopMenuSmoke(menu->smoke);
    if (actions & 256) {
        destroyTask(stageWind);
        stageWind = nullptr;
    }
}

#include "menu_smoke.h"
static_assert(sizeof(MenuSmoke) == 0xdd8 && sizeof(PortraitFlame) == 0x63dc);

namespace {
template <unsigned Kind, bool Advance> void portrait(void *task) {
    EffectFrame frame;
    unsigned flags = Advance | ((stageSignals & EndStage) ? 2u : 0);
    request(HostStepHeroLayer, (unsigned)task, Kind, flags, (unsigned)&frame);
}

template <unsigned Kind> unsigned layer(const Vec4 *origin, float width, unsigned count) {
    struct {
        TaskCallback update, draw;
        const Vec4 *origin;
        float width;
        unsigned count;
    } input{portrait<Kind,true>, portrait<Kind,false>, origin, width, count};
    return request(HostHeroLayer, (unsigned)&input, Kind);
}
}

PortraitFlame *startPortraitFlame(const Vec4 *origin, float width, int count) {
    return (PortraitFlame *)layer<0>(origin, width, count);
}
PortraitFlame *startPortraitHaze(const Vec4 *origin, float width, int count) {
    return (PortraitFlame *)layer<1>(origin, width, count);
}
MenuSmoke *startMenuSmoke(int depth) {
    return (MenuSmoke *)layer<2>(nullptr, 0, depth);
}
void stopMenuSmoke(MenuSmoke *smoke) { smoke->stop = 1; }

#include "activity.h"
#include "item_window.h"
#include "mission_event.h"
#include "spotlight.h"

extern int effectViewIndex;
static_assert(sizeof(WindowPane) == 44 && sizeof(StageWindow) == 48 && sizeof(ItemWindow) == 48);
static_assert(sizeof(Spotlight) == 584 && __builtin_offsetof(Spotlight, spin) == 580);

namespace {
template <unsigned Kind, bool Advance> void lighting(void *task) {
    struct {
        EffectFrame frame;
        AreaActivity activity;
        unsigned signals, mission;
        int event, cut;
    } input;
    input.signals = stageSignals;
    input.mission = missionFlags;
    input.event = stageEventIndex;
    input.cut = eventCut;
    if (request(HostStepWindow, (unsigned)task, Kind, Advance, (unsigned)&input))
        effectViewIndex = input.frame.split;
}
const TaskCallback windowCallbacks[] = {lighting<0,true>, lighting<0,false>, lighting<1,true>,
                               lighting<1,false>, lighting<2,true>, lighting<2,false>};
}

Task *startWindowLights() {
    return (Task *)request(HostStartWindows, (unsigned)windowCallbacks, currentStage);
}
ItemWindow *startItemWindow() {
    return (ItemWindow *)request(HostStartWindows, (unsigned)windowCallbacks, 0, 1);
}
void stopItemWindow(ItemWindow *window) { window->closing = 1; }
Spotlight *createSpotlight(const Vec4 *from, const Vec4 *to, float nearRadius, float farRadius, unsigned color) {
    struct {
        Vec4 from, to;
        float radii[2];
        unsigned color;
    } input{*from, *to, {nearRadius, farRadius}, color};
    return (Spotlight *)request(HostStartSpot, (unsigned)windowCallbacks, (unsigned)&input);
}
void stopSpotlight(Spotlight *light) { light->stop = 1; }
