// Stage scripts still hold draw nodes and the original SMP binding buffers.
// Map changes and scheduling are owned by the Rust loader.
#include "host.h"
#include "area_loading.h"
#include "fade.h"
#include "model_frame.h"
#include "pause.h"
#include "resource.h"
#include "screen.h"
#include "stage.h"
#include "stage_maps.h"
#include "stage_resources.h"

extern void *graphicsDevice;
AreaSlot areaSlots[8];
AreaBinding areaBindingBuffers[8][32];
StageMesh *areaDrawMeshes[8];
StageDrawNode areaDrawNodes[8];
unsigned short areaDrawModes[8];
int stageLoadStep;
signed char stageSlotIndex, areaLoadActive, pendingArea;
unsigned char areaLoadStep;
AreaGeometry *pendingGeometry;
static signed char ready;

struct Transfer {
    unsigned stage, layout, flags, available, step, index;
    float playerX;
    AreaSlot *slots;
    unsigned char loaded[8];
    unsigned short modes[8];
    int phase, pending, slot, offset, draw, checkpoint;
    char path[64];
};

void setAreaMeshNames() {
    char directory[64];
    request(HostAreaDirectory, currentStage, (unsigned)directory);
    for (auto &mesh : areaMeshes) mesh.setName(directory);
}
void initAreaLoading() {
    request(HostResetAreas, (unsigned)loadedAreas);
    areaLoadStep = areaLoadActive = 0;
    pendingArea = -1;
}

enum { CloseMesh = 2, OpenMesh, ReadBindings };
static int advance(Service operation, int id = -1) {
    Transfer io = {};
    io.stage = currentStage;
    io.layout = stageLayout;
    io.flags = displayFlags;
    io.available = ready;
    io.step = stageLoadStep;
    io.index = stageSlotIndex;
    io.playerX = mission && mission->player ? mission->player->position.x : 0;
    io.slots = areaSlots;
    memcpy(io.loaded, loadedAreas, sizeof(loadedAreas));
    memcpy(io.modes, areaDrawModes, sizeof(areaDrawModes));
    int action = request(operation, (unsigned)&io, id, (unsigned)pendingGeometry, areaLoadStep);
    if (action == CloseMesh) areaMeshes[io.slot].close();
    if (action == OpenMesh || action == CloseMesh) {
        if (areaMeshes[io.slot].open(graphicsDevice, io.path))
            request(HostAreaOpened, (unsigned)&io);
    } else if (action == ReadBindings) {
        readResource(stageMapPaths[currentStage], areaSlots[io.slot].bindings, io.offset, 256, &ready);
    }
    if (io.draw >= 0) {
        auto *mesh = &areaMeshes[io.slot];
        areaDrawMeshes[io.draw] = mesh;
        initStageDraw(&areaDrawNodes[io.draw], mesh, io.modes[io.draw] == 2);
    }
    stageLoadStep = io.step;
    stageSlotIndex = io.index;
    areaLoadStep = io.phase;
    pendingArea = io.pending;
    areaLoadActive = io.pending != -1;
    memcpy(loadedAreas, io.loaded, sizeof(loadedAreas));
    memcpy(areaDrawModes, io.modes, sizeof(areaDrawModes));
    if (io.checkpoint) requestCheckpoint();
    return action == 1;
}

int loadInitialAreas() { return advance(HostInitialAreas); }
int loadAreaGeometry() { return advance(HostReplaceArea); }
void requestArea(signed char area) { advance(HostAreaRequest, area); }
void updateAreaLoad(signed char) { advance(HostAreaUpdate); }
void finishAreaLoad() { advance(HostAreaUpdate); }
signed char areaQueueEmpty() { return request(HostAreaEmpty); }
int waitForAreaLoads() {
    advance(HostAreaUpdate);
    return !areaLoadActive && areaQueueEmpty();
}
void checkAreaTransition(signed char destination) {
    int fade = request(HostAreaTransition, currentStage, destination, (unsigned)loadedAreas, (unsigned)&gameFlags);
    if (fade) startFade(15, (FadeMode)fade);
}
