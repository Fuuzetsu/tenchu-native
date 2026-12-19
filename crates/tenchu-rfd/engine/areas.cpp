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
    int action = request(operation, (unsigned)&io, id);
    if (action == CloseMesh) areaMeshes[io.slot].close();
    if (action == OpenMesh || action == CloseMesh) {
        if (areaMeshes[io.slot].open(graphicsDevice, io.path))
            request(HostAreaOpened, (unsigned)&io);
    } else if (action == ReadBindings) {
        request(HostReadBindings, currentStage, io.offset, (unsigned)areaSlots[io.slot].bindings, (unsigned)&ready);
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

#include "camera_control.h"
#include "camera_data.h"
#include "continue.h"
#include "doors.h"
#include "enemy.h"
#include "light_patch.h"
#include "native_tools.h"
#include "player_camera.h"
#include "stage_callbacks.h"
#include "stage_control.h"
#include "stage_props.h"
#include "stage_transition.h"
#include "results.h"

unsigned short stage5AreaLayer, stageEventFlags;
unsigned *stage5DrawTable, stage5DrawMasks[18];
AreaBinding *stage9EventBindings;
float heightMapSpacing;

namespace {
signed char mapReady, swapReady, cameraStep;
struct Hooks {
    decltype(updateStageArea) room = updateStageArea;
    decltype(stageBoxQuery) bounds = stageBoxQuery;
    decltype(stageFallZone) fall = stageFallZone;
    decltype(selectEnemyLayer) enemy = selectEnemyLayer;
    decltype(drawStageModel) draw = drawStageModel;
    decltype(stageActorResponse) response = stageActorResponse;
    decltype(stageZoneCheck) zone = stageZoneCheck;
    decltype(alternateLighting) light = alternateLighting;
};
const struct Functions {
    decltype(updateStageArea) rooms[16];
    decltype(stageBoxQuery) bounds[8];
    decltype(stageFallZone) falls[8];
    decltype(selectEnemyLayer) enemies[2];
    decltype(drawStageModel) draw;
    decltype(stageActorResponse) response;
    decltype(stageZoneCheck) zone;
    decltype(alternateLighting) lights[11];
} functions = {
    {updateStage0Area, updateStage1Area, updateStage2Area, updateStage3Area, updateStage4Area,
     updateStage5Area, updateStage6Area, updateStage7Area, updateStage8Area, updateStage9Area,
     updateStage16Area, updateStage17Area, updateStage18Area, updateStage26Area, updateStage29Area, updateStage30Area},
    {queryStage0Box, queryStage1Box, queryStage2Box, queryStage3Box, queryStage4Box, queryStage6Box,
     queryStage17Box, queryStage29Box},
    {stage1FallZone, stage2FallZone, stage4FallZone, stage6FallZone, stage7FallZone, stage8FallZone,
     stage9FallZone, stage30FallZone},
    {stage2EnemyLayer, stage9EnemyLayer}, animateStageModel, stage7ActorResponse, checkStage7Zone,
    {stage0Lighting, stage1Lighting, stage2Lighting, stage3Lighting, stage4Lighting, stage5Lighting,
     stage6Lighting, stage7Lighting, stage17Lighting, stage26Lighting, alwaysAlternateLighting}
};
void install() {
    Hooks hooks;
    unsigned layer[] = {stageLayout, (unsigned)&stage5AreaLayer, (unsigned)stage5DrawMasks};
    if (request(HostMountScene, currentStage, (unsigned)&hooks, (unsigned)&functions, (unsigned)layer))
        stage5DrawTable = stage5DrawMasks;
    updateStageArea = hooks.room;
    stageBoxQuery = hooks.bounds;
    stageFallZone = hooks.fall;
    selectEnemyLayer = hooks.enemy;
    drawStageModel = hooks.draw;
    stageActorResponse = hooks.response;
    stageZoneCheck = hooks.zone;
    alternateLighting = hooks.light;
}
}

int loadStage() {
    unsigned io[] = {(unsigned)currentStage, stageLayout, gameFlags & SplitScreen, (unsigned)&stageLoadStep,
                     (unsigned)&cameraStep, (unsigned)&mapReady, (unsigned)&heightMapSpacing};
    unsigned actors[] = {missionStats[0].character, missionStats[1].character, gameFlags & SplitScreen};
    unsigned action;
    while ((action = request(HostLoadStage, (unsigned)io, (unsigned)actors)) == 2)
        resetMissionScript();
    if (!action) return 0;
    clearViewBoxes();
    if (action == 3) {
        setAreaMeshNames();
        install();
    }
    if (!loadInitialAreas()) return 0;
    unsigned jobs = request(HostStageReady, currentStage, stageLayout);
    if (jobs & 1) createDoors();
    if (jobs & 2) initShardSlots();
    if (jobs & 4) createStage4Gate();
    if (jobs & 8) createStage30Gate();
    if (jobs & 16) nativePlaceFlames(10);
    if (jobs & 32) nativePlaceFlames(12);
    if (jobs & 64) stage9EventBindings = areaSlots[1].bindings;
    if (jobs & 128) stage9EventBindings = nullptr;
    return 1;
}
void nativeReleaseMaps(int heights) { request(HostReleaseMaps, heights); }
int nativeSwapHeights(int index) {
    return request(HostReplaceHeights, currentStage, index, (unsigned)&swapReady, (unsigned)&missionFlags);
}
int nativeChangeArea(int stage, int index) {
    unsigned io[] = {(unsigned)&missionFlags, (unsigned)loadedAreas};
    unsigned result = 0;
    for (;;) {
        unsigned action = request(HostSwitchAreas, stage, index, (unsigned)io, result);
        if (action < 2) return action;
        if (action == 3) areaLoadStep = 0;
        result = 1 + (action == 2 ? waitForAreaLoads() : loadAreaGeometry());
    }
}
int finishAreaTransition() {
    if (!request(HostEndTransition, (unsigned)&gameFlags, (unsigned)&missionFlags, (unsigned)&timerFlags, fadeComplete()))
        return 0;
    setPlayerControlLock(0);
    return 1;
}
void nativeArrive(int stage, int index) {
    auto *p = mission->player;
    unsigned io[] = {(unsigned)&p->cameraMode, (unsigned)&p->stagePosition, (unsigned)&p->lighting.rotation.y,
                     (unsigned)&p->previousPosition, (unsigned)&p->lighting.position, (unsigned)&p->position,
                     (unsigned)&stageEventFlags, (unsigned)&missionFlags, gameFlags & Timing50Hz};
    unsigned action = request(HostRelocate, stage, index, (unsigned)io);
    if (action & 0x100)
        resetCameraController(cameraControllers[0], &playerActors[0]->stagePosition,
                              playerActors[0]->lighting.rotation.y, 0);
    if (action & 255) startFade(action & 255, FromBlack);
}
void relocateStage0Player() { nativeArrive(0, 0); }
