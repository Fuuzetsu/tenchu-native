// Callbacks retained for the shared task list and save/options objects.
#include "host.h"
#include "environment.h"
#include "save_task.h"
#include "title.h"

namespace {
struct TitleInput {
    unsigned short *mode = &gameMode, *previous = &previousGameMode;
    unsigned *flags = &gameFlags, *timer = &timerFlags;
    int *frames = frameTimers;
    int *ports = playerPort, *returning = &titleReturn;
    signed char *next = &mission->nextMode;
    short *stage = &currentStage;
    VersusRecord *record = &versusRecord;
    unsigned saving = activeSaveTask != nullptr;
    unsigned limit = progress.missions[0][12].rank[0] >= 0 ? 5 : 4;
    unsigned held = sharedButtons | sharedStickButtons, *pressed = &sharedPressed;
    unsigned directions = sharedMenuButtons, confirm = confirmButton, cancel = cancelButton;
    TaskCallback run[2] = {runLocalizedTitle, runJapaneseTitle};
    TaskCallback draw = drawJapaneseTitle;
    TaskCallback layers[6] = {updateTitleBackground, updateTitleFlash, updateTitleGlyph,
                              updateTitleLettering, updateTitleShadow, updateStartPrompt};
};
static_assert(sizeof(TitleInput) == 26*4 && sizeof(TitleTask) == 1280 && sizeof(TitleLayer) == 192);
static_assert(__builtin_offsetof(TitleTask, sprites) == 128);
enum Action {
    None,
#define ACTION(a) a,
#include "title.def"
#undef ACTION
};
void tick(void *data, Service op, unsigned japanese) {
    TitleInput input;
    auto *task = (TitleTask *)data;
    switch (request(op, (unsigned)task, (unsigned)&input, japanese)) {
    case TITLE_FOG: setFog(7000, 10000, 0, 0, 0, 0, 1); break;
    case LOAD_WARNING: beginLoadWarning(); break;
    case SPACE_WARNING: beginSpaceWarning(); break;
    case OPTIONS: openOptions(&task->submenu); break;
    case TUTORIAL: openTutorialMenu(&task->submenu); break;
    }
}
}

void updateLocalizedTitle(void *t) { tick(t, HostInitTitle, 0); }
void updateJapaneseTitle(void *t) { tick(t, HostInitTitle, 1); }
void runLocalizedTitle(void *t) { tick(t, HostRunTitle, 0); }
void runJapaneseTitle(void *t) { tick(t, HostRunTitle, 1); }
void drawJapaneseTitle(void *t) { tick(t, HostDrawTitle, 1); }

#define LAYER(kind, id, alternate) \
    void update##kind(void *t) { \
        request(HostTickLogo, (unsigned)t, id, (unsigned)alternate, titleReturn); \
    } \
    void draw##kind(void *t) { request(HostDrawLogo, (unsigned)t, id); }
LAYER(TitleBackground, 0, drawTitleBackground)
LAYER(TitleFlash, 1, drawTitleFlash)
LAYER(TitleGlyph, 2, drawTitleGlyph)
LAYER(TitleLettering, 3, drawTitleLettering)
LAYER(TitleShadow, 4, drawTitleShadow)
LAYER(StartPrompt, 5, drawTitleLettering)
#undef LAYER

#include "loading.h"
#include "screen.h"
#include "stage_resources.h"

static_assert(sizeof(LoadingScreen) == 4688);
int loadingScreenActive;
LoadingScreen *openLoadingScreen(int *status, unsigned stage) {
    return (LoadingScreen *)request(HostStartLoading, (unsigned)updateLoadingScreen,
                                    (unsigned)status, stage, stageLayout);
}
void updateLoadingScreen(void *task) {
    loadingScreenActive = request(HostUpdateLoading, (unsigned)task, currentStage,
                                  (unsigned)&gameFlags, (unsigned)&indicatorGrayscale);
}
