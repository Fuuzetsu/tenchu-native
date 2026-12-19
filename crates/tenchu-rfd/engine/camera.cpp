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

static int probe(Service service, CameraController *c, const Vec4 *target, const Vec4 *eye,
                 Vec4 *out, Vec4 *normal, unsigned option) {
    CameraProbe p = {*eye, target ? *target : Vec4{}, c->anchor, c->baseOffset, c->position,
                     c->radius, c->currentHeading, c->rotation.y, c->clipRadius, currentStage};
    if (service == HostCameraShot && option && currentStage == 4) {
        const Vec4 region = {11620, -3569, -7410, 1};
        p.active = areaIsActive(&region, nullptr);
    }
    auto *work = (CollisionWork *)spriteBuffer;
    int result = request(service, (unsigned)&p, (unsigned)normal, option, (unsigned)&work->result);
    c->position = p.position;
    c->rotation.y = p.rotation;
    c->clipRadius = p.clip;
    *out = p.eye;
    if (service == HostCameraFollow) *normal = p.target;
    return result;
}

int clipCameraLine(CameraController *c, const Vec4 *target, const Vec4 *eye, Vec4 *out, Vec4 *normal) {
    return probe(HostCameraLine, c, target, eye, out, normal, 0);
}
int clipCameraShot(CameraController *c, const Vec4 *target, const Vec4 *eye,
                   Vec4 *out, Vec4 *normal, int enabled) {
    return probe(HostCameraShot, c, target, eye, out, normal, enabled);
}
int clipCameraRadius(CameraController *c, const Vec4 *eye, float radius, Vec4 *out) {
    return probe(HostCameraRadius, c, nullptr, eye, out, nullptr, __builtin_bit_cast(unsigned,radius));
}
int clipFollowCamera(CameraController *c, Vec4 *eye, Vec4 *target,
                     const Vec4 *inputEye, const Vec4 *inputTarget) {
    return probe(HostCameraFollow, c, inputTarget, inputEye, eye, target, 0);
}
#include "controller.h"
#include "screen.h"
#include "stage_props.h"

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
    Vec4 *position;
    float heading;
    unsigned view, sticks;
    float focal;
    int mode, reset;
};
static_assert(sizeof(ViewChange)==72 && sizeof(Tracking)==36);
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

void updatePlayerCamera(int player, Vec4 *subject, float heading, int viewType) {
    auto *c = cameraControllers[player];
    Tracking track = {c, playerActors[player], subject, heading, (unsigned)viewType, sticks[player].all, cameraFocalLengths[0]};
    unsigned step = 0;
    while ((step = request(HostCameraTracking, (unsigned)&track, step))) {
        switch (step & 255) {
        case 1: updateRegionCamera(c, subject, heading, track.reset); break;
        case 2: resetCameraController(c, &c->anchor, c->regionHeading, 0); break;
        case 3: changeCameraMode(player, track.mode, 0, &c->anchor, c->heading, track.view, 0); break;
        case 4: resetCameraController(c, subject, heading, 0); break;
        case 5: changeCameraMode(player, FollowCamera, 0, subject, heading, track.view, 0); break;
        case 6: updateFollowCamera(c); break;
        case 7: updateSwayCamera(c, subject, heading); break;
        case 8: updateTremorCamera(c, subject, heading); break;
        case 9: updateVerticalCamera(c, subject, heading); break;
        case 10: applyCameraShake(c); break;
        }
    }
}

void selectCameraPose(CameraController *control, int index) {
    request(HostSelectPose, (unsigned)control, index);
}
