// The shot and follow tasks can pass their input coordinates as outputs.
#include "host.h"
#include "camera_control.h"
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
