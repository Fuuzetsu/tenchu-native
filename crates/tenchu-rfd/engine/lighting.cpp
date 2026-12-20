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

static_assert(sizeof(Light) == 48 && sizeof(LightPreset) == 32 && sizeof(ModelLights) == 172);
ApiVector4 shadowDirection;

void resetLights() { request(HostResetLights); }
void loadStageLighting(int stage) { request(HostLoadLighting, stage); }
void clearDynamicLights() { request(HostClearDynamic); }
