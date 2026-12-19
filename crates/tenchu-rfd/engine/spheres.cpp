#include "host.h"
#include "activity.h"
#include "cut_actions.h"
#include "mission_event.h"
#include "game_state.h"
#include "effects.h"
#include "sphere_glow.h"
#include "screen.h"

static_assert(sizeof(FixedSphere) == 128 && sizeof(SphereGlow) == 132);
static_assert(__builtin_offsetof(SphereGlow, alpha) == 124);

static const TaskCallback movingGlow[] = {updateSphereGlow, drawSphereGlow};
static const TaskCallback fixedGlow[] = {updateFixedSphere, drawFixedSphere};

static unsigned sphere(const Vec4 *position, float radius, int rgba, short variant, bool moving) {
    unsigned setup[] = {__builtin_bit_cast(unsigned, radius), (unsigned)rgba, (unsigned)variant, moving};
    return request(HostCreateSphere, (unsigned)position, (unsigned)(moving ? movingGlow : fixedGlow), (unsigned)setup);
}
SphereGlow *createSphereGlow(Vec4 *source, float radius, int rgba, short variant) {
    return (SphereGlow *)sphere(source, radius, rgba, variant, true);
}
FixedSphere *createFixedSphere(const Vec4 *position, float radius, int rgba, short variant) {
    return (FixedSphere *)sphere(position, radius, rgba, variant, false);
}

static void draw(void *data, bool moving, bool update) {
    EffectFrame frame;
    AreaActivity query;
    unsigned flags = moving | (update ? 2 : 0) | (stageSignals & EndStage ? 4 : 0);
    request(HostSphereFrame, (unsigned)data, (unsigned)&frame, flags, (unsigned)&query);
}
void updateSphereGlow(void *data) { draw(data, true, true); }
void drawSphereGlow(void *data) { draw(data, true, false); }
void updateFixedSphere(void *data) { draw(data, false, true); }
void drawFixedSphere(void *data) { draw(data, false, false); }

extern int effectViewIndex;
FixedSphere *cutSphere;

void startCutSphere() {
    cutSphere = (FixedSphere *)request(HostCutSphere, currentStage, (unsigned)fixedGlow);
}

static void sceneLight(void *task, unsigned kind) {
    EffectFrame frame;
    unsigned scene[] = {(unsigned)cutSphere, (unsigned)eventCut,
                        (stageSignals & EndStage) || !(missionFlags & SceneRunning)};
    if (request(HostStepSceneLight, (unsigned)task, kind, (unsigned)scene, (unsigned)&frame))
        effectViewIndex = frame.split;
}
static void updateWindCocoon(void *data) { sceneLight(data, 0); }
static void updateEyeFlare(void *data) { sceneLight(data, 1); }
static void updateSpherePulse(void *data) { sceneLight(data, 2); }

Task *createWindCocoon() {
    return (Task *)request(HostSceneLight, 0, (unsigned)updateWindCocoon, eventCut, (unsigned)cutSphere);
}
Task *createEyeFlare(const Vec4 *position) {
    return (Task *)request(HostSceneLight, 1, (unsigned)updateEyeFlare, eventCut, (unsigned)position);
}
Task *createPulse() {
    return (Task *)request(HostSceneLight, 2, (unsigned)updateSpherePulse, eventCut);
}
