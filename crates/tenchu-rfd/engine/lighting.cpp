// The remaining room callbacks select a region query by function pointer.
#include "host.h"
#include "camera_control.h"
#include "light_patch.h"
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

static int alternate(unsigned stage, Actor *a) {
    return request(HostAlternateLight, stage, (unsigned)&a->stagePosition, a->areaLayer, missionFlags);
}
int stage0Lighting(Actor *a) { return alternate(0, a); }
int stage1Lighting(Actor *a) { return alternate(1, a); }
int stage2Lighting(Actor *a) { return alternate(2, a); }
int stage3Lighting(Actor *a) { return alternate(3, a); }
int stage4Lighting(Actor *a) { return alternate(4, a); }
int stage5Lighting(Actor *a) { return alternate(5, a); }
int stage6Lighting(Actor *a) { return alternate(6, a); }
int stage7Lighting(Actor *a) { return alternate(7, a); }
int stage17Lighting(Actor *a) { return alternate(17, a); }
int stage26Lighting(Actor *a) { return alternate(26, a); }
int alwaysAlternateLighting(Actor *) { return 1; }
