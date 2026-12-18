// Stage resource callbacks supply complete, unrelocated grid data.
#include "host.h"
#include "activity.h"
#include "stage.h"
#include "game_state.h"
#include "stage_maps.h"
#include "stage_callbacks.h"
#include "stage_resources.h"
#include "native_tools.h"

AreaMap *areaMaps[16];
Mission *mission;

int testPlayerBox(const StageBox *box, int inside) {
    return request(HostPlayerBox, (unsigned)&mission->player->position, (unsigned)box, inside);
}
static int stageBox(unsigned stage, Vec4 *point) {
    int context[] = {currentArea, stageLayout, (int)missionFlags};
    return request(HostStageBox, (unsigned)&mission->player->position, (unsigned)point,
                   stage, (unsigned)context);
}
int queryStage0Box(Vec4 *point) { return stageBox(0, point); }
int queryStage1Box(Vec4 *point) { return stageBox(1, point); }
int queryStage2Box(Vec4 *point) { return stageBox(2, point); }
int queryStage3Box(Vec4 *point) { return stageBox(3, point); }
int queryStage4Box(Vec4 *point) { return stageBox(4, point); }
int queryStage6Box(Vec4 *point) { return stageBox(6, point); }
int queryStage17Box(Vec4 *point) { return stageBox(17, point); }
int queryStage29Box(Vec4 *point) { return stageBox(29, point); }

void setTerrainMap(int selector) { request(HostSetTerrain, selector); }
void setAlternateGround(bool enabled) { request(HostSetAlternate, enabled); }
void clearTerrainMaps() { request(HostClearMaps); }
void loadAreaMap(int slot, const void *data, int length) {
    request(HostLoadArea, slot, (unsigned)data, length);
}
void loadGroundMap(int slot, const void *data, int length) {
    request(HostLoadGround, slot, (unsigned)data, length);
}
signed char lookupArea(const Vec4 *point, signed char map) {
    return request(HostLookupArea, (unsigned)point, map);
}
signed char stageArea(const Vec4 *point, signed char map) {
    return request(HostLookupArea, (unsigned)point, map, 1);
}
int pointPlaneSide(const Vec4 *point, const Vec4 *origin, const Vec4 *normal) {
    return request(HostPlaneSide, (unsigned)point, (unsigned)origin, (unsigned)normal);
}
int waterRegion(const Vec4 *point, float *height) {
    return request(HostWaterRegion, (unsigned)point, (unsigned)height, currentStage);
}
float terrainHeight(const Vec4 *point) {
    return __builtin_bit_cast(float, request(HostTerrainHeight, (unsigned)point));
}
float terrainMaterialHeight(const Vec4 *point, unsigned char *material) {
    return __builtin_bit_cast(float, request(HostMaterialHeight, (unsigned)point, (unsigned)material));
}
int terrainTriangleSide(const Vec4 *point, Vec4 *a, Vec4 *b, Vec4 *c, int *side) {
    Vec4 *out[] = {a, b, c};
    return request(HostTerrainTriangle, (unsigned)point, (unsigned)out, (unsigned)side);
}
int terrainTriangle(const Vec4 *point, Vec4 *a, Vec4 *b, Vec4 *c) {
    return terrainTriangleSide(point, a, b, c, nullptr);
}
int terrainQuadMaterial(const Vec4 *point, Vec4 *corners, unsigned char *material) {
    return request(HostTerrainQuad, (unsigned)point, (unsigned)corners, (unsigned)material);
}
int terrainQuad(const Vec4 *point, Vec4 *corners) {
    return terrainQuadMaterial(point, corners, nullptr);
}
int clipStageLine(const Vec4 *start, const Vec4 *end, Vec4 *out, Vec4 *normal, int) {
    return request(HostClipLine, (unsigned)start, (unsigned)end, (unsigned)out, (unsigned)normal);
}
int clipStageDiagonals(const Vec4 *start, const Vec4 *end, Vec4 *out, Vec4 *normal, int) {
    return request(HostClipDiagonal, (unsigned)start, (unsigned)end, (unsigned)out, (unsigned)normal);
}
int clipStageRadius(const Vec4 *position, float radius, const Vec4 *offset, Vec4 *out, int) {
    return request(HostClipRadius, (unsigned)position, __builtin_bit_cast(unsigned, radius),
                   (unsigned)offset, (unsigned)out);
}
float terrainContactHeight(const Vec4 *point, Vec4 *normal, int *steep, unsigned char *material) {
    unsigned data[] = {(unsigned)steep, (unsigned)material};
    return __builtin_bit_cast(float, request(HostTerrainContact, (unsigned)point, (unsigned)normal,
                                             (unsigned)data, __builtin_bit_cast(unsigned, heightMapSpacing)));
}
int terrainEdges(const Vec4 *point, Vec4 *crossing, Vec4 *normal, int axes) {
    *crossing = *point;
    return request(HostTerrainEdges, (unsigned)crossing, (unsigned)normal, axes,
                   __builtin_bit_cast(unsigned, heightMapSpacing));
}

unsigned char loadedAreas[8];
unsigned activeAreaMask;

unsigned nativeGardenMask(int area) { return request(HostGardenMask, area); }
signed char stage6Area(const Vec4 *point) { return request(HostHighArea, (unsigned)point); }
signed char stage7Floor(const Vec4 *point) { return request(HostStageFloor, (unsigned)point); }
signed char stage7Area(const Vec4 *point, int *layer) {
    return request(HostStairArea, (unsigned)point, (unsigned)layer);
}

AreaActivity::AreaActivity()
    : player{}, stage(currentStage), active(stageActive), flags(missionFlags), mask(activeAreaMask),
      loaded(loadedAreas[0]), present(mission && mission->player), suspended(gameplaySuspended()) {
    if (present) player = mission->player->position;
}

signed char areaIsActive(const Vec4 *point, int *layer) {
    AreaActivity query;
    return request(HostActiveArea, (unsigned)point, (unsigned)layer, (unsigned)&query);
}
unsigned char positionIsActive(const Vec4 *point) { return areaIsActive(point, nullptr); }
