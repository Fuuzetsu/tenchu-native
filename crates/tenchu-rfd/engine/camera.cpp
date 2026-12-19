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
