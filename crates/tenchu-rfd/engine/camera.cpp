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

#include "controller.h"
#include "screen.h"
#include "stage_props.h"
#include "character.h"
#include "camera_data.h"
#include "activity.h"
#include "resource.h"
#include "results.h"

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
    unsigned released = 0;
    int joint = 0;
    const AreaActivity *activity = nullptr;
};
static_assert(sizeof(ViewChange)==72 && sizeof(Tracking)==80);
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
void clearCameraData() { request(HostClearCameras); }
void releaseCameraData() { request(HostReleaseCameras); }
int loadCameraData() {
    unsigned actors[] = {missionStats[0].character, missionStats[1].character, gameFlags & SplitScreen};
    return request(HostLoadCameras, (unsigned)&resourceLoadStep, (unsigned)&resourceReady,
                   currentStage, (unsigned)actors);
}

static void sequence(CameraController *c, Service operation, unsigned a=0, unsigned b=0, unsigned d=0) {
    Tracking track = {c};
    track.joint = stageActors.jointSceneActive;
    track.released = releasedButtons[c->player];
    if (currentStage == 4) {
        AreaActivity activity;
        track.activity = &activity;
        request(operation, (unsigned)&track, a, b, d);
    } else {
        request(operation, (unsigned)&track, a, b, d);
    }
}
void updateCameraSequence(void *task) {
    auto *c = (CameraController *)task;
    if (c->mode == EventCamera || c->mode == ShotCamera) sequence(c, HostRunCameraSequence);
}
void startCameraShot(int player, int id, int, const Vec4 *first, const Vec4 *second,
                     const float *firstHeading, const float *secondHeading, const Vec4 *alternate) {
    const void *anchors[] = {first, second, firstHeading, secondHeading, alternate};
    sequence(cameraControllers[player], HostStartShot, (unsigned)anchors, id);
}
void disableShotCollision(int player) {
    request(HostDisableShotCollision, (unsigned)cameraControllers[player]);
}
void startCameraEvent(int player, int id, unsigned char *finished, Vec4 *eye, unsigned char skip) {
    void *out[] = {finished, eye};
    sequence(cameraControllers[player], HostStartCameraEvent, id, (unsigned)out, skip);
}
void endCameraEvent(int player) {
    sequence(cameraControllers[player], HostEndCameraEvent);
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

#include "projection.h"
#include "environment.h"

static_assert(sizeof(Camera)==432 && sizeof(ViewState)==256 && sizeof(ProjectionSettings)==164);
Camera cameras[4], *primaryCamera, *secondaryCamera;
ViewState primaryView, secondaryView, *activeView;
ProjectionSettings viewports[3];
Matrix4 identity;
float projectionDepthMax;
int stageValue1d8;

static void projectView(Camera *camera, ViewState *state, int index) {
    struct {
        Camera *camera;
        ViewState *state;
        ProjectionSettings *viewport;
        Matrix4 *output;
        const Matrix4 *primary;
        float maxDepth;
        int index;
    } view = {camera, state, &viewports[index], &projection,
              &primaryView.viewProjection, projectionDepthMax, index};
    request(HostProjectView, (unsigned)&view);
}
void updatePrimaryView(Camera *camera) {
    projectView(camera, &primaryView, (gameFlags & SplitScreen) ? 1 : 0);
}
void updateSecondaryView(Camera *camera) {
    projectView(camera, &secondaryView, 2);
}
void initCameras() {
    primaryCamera = &cameras[0];
    secondaryCamera = &cameras[3];
    stageValue1d8 = 0;
    projectionDepthMax = 230000000.0f;
    request(HostInitViews, (unsigned)cameras, (unsigned)viewports);
    updatePrimaryView(primaryCamera);
    selectClipBounds(0);
}
void makeScreenProjection(Matrix4 *out, float focal, float sx, float sy, float x, float y,
                          float minimum, float maximum, float nearPlane, float farPlane) {
    float params[] = {focal, sx, sy, x, y, minimum, maximum, nearPlane, farPlane};
    request(HostScreenProjection, (unsigned)out, (unsigned)params);
}
