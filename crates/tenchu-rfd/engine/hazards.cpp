// Stage task callbacks, camera and audio services for the ceiling, spring and wall strips.
#include "scenery_frame.h"
#include "stage_hazards.h"

namespace {
void ceiling(void *);
void animate(void *);
void retire(void *);

unsigned hazard(unsigned action, void *task = nullptr) {
    MotionScene motion(nullptr, 0);
    DrawWorld draw;
    SceneryFrame s;
    s.motion = (unsigned)&motion;
    s.world = (unsigned)&draw;
    struct {
        TaskCallback callbacks[7] = {updateHotSpring, updateWallHazard, updateFixedHazard,
                                     releaseHazard, ceiling, animate, retire};
        unsigned short *status = playerStatus;
        float *before = healthBeforeChange, *after = healthAfterChange;
    } frame;
    return request(HostStageHazards, (unsigned)&s, (unsigned)&frame, (unsigned)task, action);
}
void ceiling(void *task) {
    auto result = hazard(6, task);
    auto *model = (ModelLighting *)((char *)task + 48);
    if (result & 1) startCameraEvent(0, 11, (unsigned char *)task + 38, &stage7CameraEye, 0);
    if (result & 2) playEffect(0x3f4, 0);
    if (result & 4) playEffect(0xca2, 0);
    if (result & 8) shakeCamera(-1, 0, 0, &model->position);
    if (result & 16) shakeCamera(-1, 1, 0, &model->position);
    if (result & 32) shakeCamera(-1, 2, 0, &model->position);
    if (result & 64) playEffect(0xc9e, 0);
    if (result & 128) playEffect(0xca2, 0);
    if (result & 256) playEffect(0xca3, 0);
    if (result & 512) endCameraEvent(0);
    if (result & 1024) hazard(7, task);
}
void animate(void *task) { hazard(8, task); }
void retire(void *task) { hazard(9, task); }
}
void createCeilingTrap() { hazard(5); }
HotSpring *startHotSpring() { return (HotSpring *)hazard(0); }
void updateHotSpring(void *task) { hazard(1, task); }
void startStage3Hazards() {
    for (unsigned i = 0; i < 4; ++i)
        if (auto *body = (CollisionBody *)hazard(2, (void *)i)) registerActor(body);
}
void updateWallHazard(void *task) {
    if (hazard(3, task)) unregisterActor((CollisionBody *)task);
}
void updateFixedHazard(void *task) { updateWallHazard(task); }
void releaseHazard(void *task) {
    if (hazard(4, task)) unregisterActor((CollisionBody *)task);
}
