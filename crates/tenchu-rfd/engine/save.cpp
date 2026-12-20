// Share the current save buffer and task lifecycle with the original menus.
#include "host.h"
#include "input.h"
#include "settings.h"
#include "save_task.h"

SaveBuffer gameSave;
SaveData newGame;
GameProgress progress, retryProgress;
Task *activeSaveTask;
int autoLoadResult;

unsigned short releaseLanguage, gameLanguage, defaultVoice;
unsigned short textLanguage, voiceLanguage, regionalEffectMode;
static void settings(Service command) {
    unsigned short state[]{releaseLanguage, gameLanguage, defaultVoice,
        textLanguage, voiceLanguage, regionalEffectMode};
    request(command, (unsigned)&gameSave.data, (unsigned)state);
    releaseLanguage = state[0];
    gameLanguage = state[1];
    defaultVoice = state[2];
    textLanguage = state[3];
    voiceLanguage = state[4];
    regionalEffectMode = state[5];
}
void initLanguages() { settings(HostInitLanguages); }
void applyRegionalEffects() { settings(HostRegionalEffects); }
void applySettings() { settings(HostApplySettings); }

void restoreProgress() { progress = gameSave.data.progress; }
void restoreRetryInventory() {
    memcpy(progress.inventory, retryProgress.inventory, sizeof(progress.inventory));
}
void resetSaveData() {
    gameSave.data = newGame;
    restoreProgress();
}
void initializeSaveState() {
    request(HostNewGame, (unsigned)&newGame, sizeof(newGame));
    resetSaveData();
}

namespace {
enum Kind { Automatic, Load, Save, Warning, Space };
struct Display {
    int result, phase, finished;
};

void update(void *data) {
    auto *task = (SaveTask *)data;
    bool dialog = task->unknown21;
    if (dialog && task->phase > 0 && !drawDialog(&warningBox)) return;
    Display out;
    if (request(HostUpdateTransfer, dialog ? sharedPressed : pressedButtons[0],
                (unsigned)&gameSave.data, (unsigned)&out))
        restoreProgress();
    autoLoadResult = out.result;
    task->phase = out.phase;
    if (out.finished) {
        activeSaveTask = nullptr;
        destroyTask(task);
    }
}

void begin(Kind kind, signed char confirmExit = 0) {
    Display out;
    request(HostBeginTransfer, kind, confirmExit, (unsigned)&out);
    autoLoadResult = out.result;
    auto *task = (SaveTask *)createTask(update, 31000, sizeof(SaveTask),
        kind == Automatic || kind == Warning ? "MCGALOAD" : "MCGSAVE");
    activeSaveTask = task;
    task->phase = out.phase;
    task->unknown21 = kind == Warning || kind == Space;
    if (task->unknown21) openDialog(&warningBox, warningLayouts, 0x8fffffd, 10);
}
}

void beginAutoLoad() { begin(Automatic); }
void beginLoadWarning() { begin(Warning); }
void beginSpaceWarning() { begin(Space); }
void beginLoad(signed char confirmExit) { begin(Load, confirmExit); }
void beginSave(signed char confirmExit) {
    gameSave.data.progress = progress;
    begin(Save, confirmExit);
}
