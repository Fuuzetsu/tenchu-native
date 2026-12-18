// The remaining task scheduler and menus exchange progress and sprite IDs
// with the Rust save system. No file handles or filesystem paths cross here.
#include "host.h"
#include "input.h"
#include "packet_api.h"
#include "save_task.h"

SaveBuffer gameSave;
SaveData newGame;
GameProgress progress, retryProgress;
Task *activeSaveTask;
int autoLoadResult;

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
    int result, phase, message, buttons, height, finished;
};

void sprite(int id, int height) {
    if (id < 0) return;
    SpritePacket packet;
    auto &layout = saveMessages[id];
    buildSprite(&packet, &layout);
    if (height) {
        for (int i = 0; i < 2; ++i) {
            packet.corners[i].x += 16 << 4;
            packet.corners[i].y -= height << 3;
        }
    }
    setPacketTexture(0, layout.texture);
    submitSprite(packetCursor, &packet);
}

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
    if (out.height >= 0) {
        setPacketBlend(0, PacketTranslucent);
        sprite(out.message, out.height);
        sprite(out.buttons, out.height);
    }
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
