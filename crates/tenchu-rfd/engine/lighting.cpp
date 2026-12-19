#include "host.h"
#include "area_lights.h"
#include "camera_control.h"
#include "light_patch.h"
#include "model_render.h"
#include "screen.h"

RaisedArea stage3RaisedAreas[3];
void initializeLighting() {
    request(HostRaisedAreas, (unsigned)stage3RaisedAreas);
}

void clearViewBoxes() { request(HostClearViews); }
int buildViewBoxes(float distance, int count) {
    Vec4 frames[4] = {primaryCamera->eye, primaryCamera->target};
    bool split = (gameFlags & SplitScreen) != 0;
    if (split) {
        frames[2] = secondaryCamera->eye;
        frames[3] = secondaryCamera->target;
    }
    return request(HostBuildViews, (unsigned)frames, split, __builtin_bit_cast(unsigned, distance), count);
}
int viewBoxIndex(int player, const Vec4 *p) {
    return request(HostViewIndex, player, (unsigned)p);
}

static_assert(sizeof(Light) == 48 && sizeof(LightPreset) == 32 && sizeof(ModelLights) == 172);
ApiVector4 shadowDirection;

void resetLights() { request(HostResetLights); }
void loadStageLighting(int stage) { request(HostLoadLighting, stage); }
void clearDynamicLights() { request(HostClearDynamic); }

static int submit(Service operation, int id, const Vec4 *p, const Vec4 *color,
                  float radius, int enabled, unsigned flags) {
    float data[] = {p->x, p->y, p->z, color->x, color->y, color->z, radius};
    return request(operation, id, (unsigned)data, enabled, flags);
}
int addDynamicLight(const Vec4 *p, const Vec4 *color, float radius, int enabled, unsigned flags) {
    return submit(HostAddLight, 0, p, color, radius, enabled, flags);
}
int setLight(int id, const Vec4 *p, const Vec4 *color, float radius, int enabled, unsigned flags) {
    return submit(HostSetLight, id, p, color, radius, enabled, flags);
}
int setLightColor(int id, const Vec4 *color) { return request(HostSetLightColor, id, (unsigned)color); }
int enableLight(int id, int enabled) { return request(HostEnableLight, id, enabled); }
int setAmbientColor(int id, const Vec4 *color) { return request(HostAmbientColor, id, (unsigned)color); }
int loadLight(int id, const LightPreset *p) { return request(HostLoadLight, id, (unsigned)p); }
void clearAreaLights() { request(HostDisableLights, FirstAreaLight); }
void disableRemainingLights(int *index) {
    request(HostDisableLights, *index);
    if (*index < AreaLightEnd) *index = AreaLightEnd;
}
int inLightVolume(const Vec4 *position) { return request(HostInsideLight, (unsigned)position); }
void nativeRoomAmbient(int stage, int slot) { request(HostRoomAmbient, stage, slot); }
int nativeFixedLights(int stage, int start) { return request(HostRoomFixed, stage, start); }
void nativeBeginLights(int group) { request(HostRoomBegin, group); }
int nativeRoomLights(int stage, int set, const Vec4 *focus, int first) {
    return request(HostRoomSelect, stage, set, (unsigned)focus, first);
}
void applyAreaLights() {
    unsigned mask = 0;
    for (int i = 0; i < stage4GroupCount; ++i) mask |= stage4Groups[i].mask;
    request(HostRoomApply, mask);
}
