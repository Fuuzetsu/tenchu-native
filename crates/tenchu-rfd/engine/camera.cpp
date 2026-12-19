// The shot and follow tasks can pass their input coordinates as outputs.
#include "host.h"
#include "camera_control.h"
#include "player_camera.h"

static_assert(__builtin_offsetof(CameraController, mode) == 524);
static_assert(__builtin_offsetof(CameraController, state) == 540);
static_assert(__builtin_offsetof(CameraController, stateOverride) == 547);
static_assert(__builtin_offsetof(PlayerCamera, owner) == 32);
int cameraState(int player) {
    return request(HostCameraState, (unsigned)cameraControllers[player]);
}
void bindCameraSubject(short player, Actor *actor, int mode, int shot) {
    request(HostBindCameraSubject, (unsigned)playerCameras[player], (unsigned)actor, mode, shot);
}
void restoreCameraSubject(short player) {
    request(HostRestoreCameraSubject, (unsigned)playerCameras[player]);
}
static void lockView(unsigned player, bool lock) {
    if (player < 2)
        request(HostPlayerViewLock, (unsigned)playerCameras[player], (unsigned)cameraControllers[player], lock);
}
void unlockPlayerView(short player) { lockView(player, false); }
void lockPlayerView(short player) { lockView(player, true); }
#include "stage.h"
#include "stage_collision.h"

struct CameraProbe {
    Vec4 eye, target, anchor, offset, position;
    float radius, heading, rotation, clip;
    int stage, active;
};

int clipCameraShot(CameraController *c, const Vec4 *target, const Vec4 *eye,
                   Vec4 *out, Vec4 *normal, int enabled) {
    if (!enabled) { *out = *eye; return 0; }
    CameraProbe p = {*eye, *target, c->anchor, c->baseOffset, c->position, c->radius,
                     c->currentHeading, c->rotation.y, c->clipRadius, currentStage};
    if (currentStage == 4) {
        const Vec4 region = {11620, -3569, -7410, 1};
        p.active = areaIsActive(&region, nullptr);
    }
    int result = request(HostCameraShot, (unsigned)&p, (unsigned)normal);
    c->position = p.position;
    *out = p.eye;
    return result;
}
#include "controller.h"
#include "screen.h"
#include "stage_props.h"
#include "character.h"
#include "camera_data.h"

PlayerCamera *playerCameras[2];
unsigned short stageView;

namespace {
struct ViewChange {
    CameraController **controllers = cameraControllers;
    unsigned stage = currentStage, kind = stageView;
    unsigned player, mode, shot, view;
    float heading;
    Vec4 start;
    const Vec4 *first, *second;
    const float *firstHeading, *secondHeading;
    const Vec4 *alternate;
    unsigned flags = gameFlags;
};
struct Tracking {
    CameraController *control;
    Actor *actor;
    const Vec4 *position;
    float heading;
    int view;
    unsigned sticksMask;
    float focal[2] = {cameraFocalLengths[0], cameraFocalLengths[1]};
    int mode = 0, param = 0, reset = 0;
    unsigned flags = gameFlags, locks = controlLocks, skills = 0;
    unsigned stage = currentStage, zone = cameraZone;
    CollisionResult *work = &((CollisionWork *)spriteBuffer)->result;
};
static_assert(sizeof(ViewChange)==72 && sizeof(Tracking)==68);
static_assert(__builtin_offsetof(CameraController, eyeHistory)==160 && sizeof(CameraController)==680);
static_assert(__builtin_offsetof(Actor, viewType)==910 && __builtin_offsetof(Actor, passage.viewDistance)==1768);
}

void updatePlayerView(void *data) {
    auto *binding = (PlayerCamera *)data;
    ViewChange change;
    switch (request(HostPlayerCamera, (unsigned)binding, (unsigned)&change, missionFlags)) {
    case 0: return;
    case 2:
        changeCameraMode(change.player, change.mode, change.shot, &change.start, change.heading, change.view, 0);
        break;
    case 3:
        startCameraShot(change.player, change.shot, 0, change.first, change.second,
                        change.firstHeading, change.secondHeading, change.alternate);
        break;
    }
    binding->mode = change.mode;
    updatePlayerCamera(change.player, &change.start, change.heading, change.view);
}

PlayerCamera *createPlayerCamera(Actor *owner) {
    return (PlayerCamera *)request(HostNewPlayerCamera, (unsigned)owner, (unsigned)updatePlayerView,
                                 (unsigned)emptyTask);
}
void refreshPlayerCamera(short player) { request(HostRefreshView, (unsigned)playerCameras, player); }

CameraController *cameraControllers[2];
float cameraFocalLengths[2]={500.0f,500.0f};
unsigned short cameraZone;

void updatePlayerCamera(int player, Vec4 *subject, float heading, int viewType) {
    Tracking track = {cameraControllers[player], playerActors[player], subject, heading, viewType, sticks[player].all};
    track.skills = activeSkills[player];
    request(HostCameraTracking, (unsigned)&track);
}
void changeCameraMode(int player, int mode, int param, const Vec4 *subject, float heading, int, int reset) {
    Tracking track = {cameraControllers[player], nullptr, subject, heading};
    track.mode = mode;
    track.param = param;
    track.reset = reset;
    request(HostChangeView, (unsigned)&track);
}
void resetCameraController(CameraController *c, const Vec4 *position, float heading, int mode) {
    Tracking track = {c, nullptr, position, heading};
    track.reset = mode;
    request(HostResetController, (unsigned)&track);
}
void updateCameraSequence(void *task) {
    auto *control = (CameraController *)task;
    if (control->mode == EventCamera) updateCameraEvent(control);
    else if (control->mode == ShotCamera) updateCameraShot(control);
    else return;
    applyCameraShake(control);
}
void createCameraController(int player, const Vec4 *position, float heading, int character) {
    auto *view = &cameras[player+2];
    (player ? secondaryCamera : primaryCamera) = view;
    int viewport = player ? 2 : (gameFlags & SplitScreen) ? 1 : 0;
    Tracking track = {nullptr, nullptr, position, heading};
    track.mode = player;
    track.param = character;
    cameraControllers[player] = (CameraController *)request(HostNewController, (unsigned)&track,
        (unsigned)updateCameraSequence, (unsigned)view, (unsigned)&viewports[viewport]);
}
void clearCameraControllers() {
    cameraControllers[0] = cameraControllers[1] = nullptr;
}
void releaseCameraControllers() {
    for (auto *c : cameraControllers) if (c) destroyTask(c);
    clearCameraControllers();
    primaryCamera = &cameras[0];
}
int cameraRegionChanged(int player) { return cameraControllers[player]->regionChanged; }
void applyCameraShake(CameraController *c) { request(HostCameraShake, (unsigned)c, gameFlags); }
void shakePlayerView(int player) { applyCameraShake(cameraControllers[player]); }
void resetCameraShake(int player) {
    for (int i = 0; i < 2; ++i)
        if ((player == -1 || player == i) && cameraControllers[i])
            request(HostStopShake, (unsigned)cameraControllers[i], gameFlags);
}
void shakeCamera(int player, int index, int type, const Vec4 *source) {
    for (int i = 0; i < 2; ++i)
        if ((player == -1 || player == i) && cameraControllers[i])
            request(HostStartShake, (unsigned)cameraControllers[i], index, type, (unsigned)source);
}
