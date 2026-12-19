// Storage shared by the remaining actor, camera and scenery tasks.
#include "host.h"
#include "area_lights.h"
#include "area_loading.h"
#include "bamboo.h"
#include "camera_data.h"
#include "continue.h"
#include "enemy.h"
#include "enemy_data.h"
#include "environment.h"
#include "fade.h"
#include "mission_event.h"
#include "model_draw.h"
#include "model_frame.h"
#include "player_camera.h"
#include "screen.h"
#include "stage_control.h"
#include "stage_maps.h"
#include "stage_resources.h"
#include "doors.h"

short currentStage, missionNumber, enemyLayout, screenFadeAlpha;
float fogStart, fogEnd, fogScale, fogRangeSquared;
int fogRangeLimit, stageValue674;
FogColorBytes fogColor, savedFogColor;
unsigned renderFrame;
Vec4 skyBounds[2];
ModelRequest previousRequests[100];

static_assert(sizeof(AreaSlot)==8 && sizeof(AreaBinding)==8);
static_assert(__builtin_offsetof(ModelLighting, lightIndex) == 356);
int stageActive, stageMeshReserve, stage4GroupCount;
unsigned short stageViewMode;
unsigned stage7AreaFlags;
signed char stage5LastArea, stage5EnteredArea, stage7CurrentArea;
Stage4Group stage4Groups[2];

void setStageActive(int active) { stageActive = active; }
void updateActorLights(Actor *actor) {
    unsigned context[] = {gameFlags, missionFlags, (unsigned)stageActive, (unsigned)currentStage};
    request(HostUpdateActorLights, (unsigned)actor, (unsigned)context);
}
int inStageBox() {
    Vec4 position;
    return queryStageBox(&position);
}
int queryStageBox(Vec4 *position) {
    int context[] = {currentArea, stageLayout, (int)missionFlags};
    return request(HostStageBox, mission && mission->player ? (unsigned)&mission->player->position : 0,
                   (unsigned)position, 0, (unsigned)context);
}
int checkStageZone() {
    return request(HostStageZone, mission && mission->player ? (unsigned)&mission->player->position : 0, currentArea, (unsigned)&stageEffectFlags);
}
int releaseStage() {
    unsigned context[] = {(unsigned)currentStage, (unsigned)&stageActive, (unsigned)areaLoadActive,
        (unsigned)eventScene, (unsigned)eventCaptions, (unsigned)areaMeshes, sizeof(StageMesh),
        (unsigned)areaDrawMeshes, (unsigned)&stageLoadStep, (unsigned)&stage4GroupCount};
    unsigned result = request(HostReleaseStage, (unsigned)context);
    if (result == 2) finishAreaLoad();
    return result == 1;
}
void resetStageResources() {
    unsigned state[] = {(unsigned)&stageActive, (unsigned)&stageMeshReserve, (unsigned)&stage7AreaFlags,
        (unsigned)&stageEffectFlags, (unsigned)&bambooCount, (unsigned)&stage4GroupCount,
        (unsigned)&stage4Groups[0].first, (unsigned)&stage4Groups[1].first,
        (unsigned)&activeEnemyVolumes, (unsigned)&stage5LastArea, (unsigned)&stage5EnteredArea,
        (unsigned)&currentArea, (unsigned)areaSlots, (unsigned)areaBindingBuffers};
    request(HostResetStage, (unsigned)state);
    stageFallZone = nullptr;
    selectEnemyLayer = nullptr;
    drawStageModel = nullptr;
    stageActorResponse = nullptr;
}
void initStage() {
    stageViewMode = stageView = cameraZone = 0;
    stage7CurrentArea = 0;
    initAreaLoading();
    resetStageResources();
    resetMissionScript();
}
void resetStage() { initStage(); }
