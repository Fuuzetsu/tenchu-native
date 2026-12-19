#include "host.h"
#include "activity.h"
#include "enchantment.h"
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

static_assert(sizeof(Enchantment) == 3680 && sizeof(EnchantBurst) == 1304);
static unsigned enchant(ModelLighting *model, short joint, Vec4 *source, bool burst) {
    TaskCallback update = burst ? updateEnchantBurst : model ? updateEnchantment : updateEnchant;
    unsigned callbacks[] = {(unsigned)update, (unsigned)(burst ? drawEnchantBurst : drawEnchantment),
                            burst ? 0u : (unsigned)movingGlow};
    return request(HostCreateEnchant, (unsigned)model, joint, (unsigned)source, (unsigned)callbacks);
}
Enchantment *createEnchantment(ModelLighting *model, short joint) {
    return (Enchantment *)enchant(model, joint, nullptr, false);
}
Task *createEnchant(Vec4 *source) { return (Task *)enchant(nullptr, 0, source, false); }
Task *endEnchantment(ModelLighting *model, short joint) { return (Task *)enchant(model, joint, nullptr, true); }
Task *endEnchant(Vec4 *source) { return (Task *)enchant(nullptr, 0, source, true); }
void changeEnchantment(Enchantment *effect, short mode) { request(HostChangeEnchant, (unsigned)effect, mode, 60); }
void changeEnchant(Enchantment *effect, short mode) { request(HostChangeEnchant, (unsigned)effect, mode, 30); }

static void drawEnchant(void *task, bool update, bool burst) {
    EffectFrame frame;
    unsigned flags = update | (stageSignals & EndStage ? 2 : 0)
                   | (currentStage == 6 && !(missionFlags & SceneRunning) ? 4 : 0)
                   | (burst ? 8 : 0);
    request(HostEnchantFrame, (unsigned)task, (unsigned)&frame, flags);
}
void updateEnchantment(void *data) { drawEnchant(data, true, false); }
void updateEnchant(void *data) { drawEnchant(data, true, false); }
void drawEnchantment(void *data) { drawEnchant(data, false, false); }
void updateEnchantBurst(void *data) { drawEnchant(data, true, true); }
void drawEnchantBurst(void *data) { drawEnchant(data, false, true); }

#include "cut_lights.h"

extern int effectViewIndex;

static_assert(sizeof(JointLight) == 64 && sizeof(HealingLights) == 208);

static void trackLight(void *task, unsigned mode) {
    unsigned flags = (stageSignals & EndStage ? 1u : 0u) | (missionFlags & SceneRunning ? 2u : 0u);
    request(HostTrackJointLight, (unsigned)task, mode, (unsigned)(unsigned short)eventCut | (flags << 16), (unsigned)movingGlow);
}
void updateJewel(void *task) { trackLight(task, 0); }
void updateJointLight(void *task) { trackLight(task, 1); }
void updateBellFlash(void *task) { trackLight(task, 2); }
void updateGrowingBell(void *task) { trackLight(task, 3); }
void updateHealingLights(void *task) { trackLight(task, 5); }

static void *light(ModelLighting *model, short value, unsigned kind, TaskCallback update) {
    unsigned scene[]{(unsigned)update, (unsigned)eventCut, (unsigned)movingGlow};
    return (void *)request(HostMakeJointLight, (unsigned)model, value, kind, (unsigned)scene);
}
JointLight *growJewel(ModelLighting *model, short joint) {
    return (JointLight *)light(model, joint, 0, updateJewel);
}
JointLight *lightJewel(ModelLighting *model, short joint) {
    return (JointLight *)light(model, joint, 1, updateJointLight);
}
JointLight *flashBell(ModelLighting *model, short joint) {
    return (JointLight *)light(model, joint, 2, updateBellFlash);
}
JointLight *growBell(ModelLighting *model, short joint) {
    return (JointLight *)light(model, joint, 3, updateGrowingBell);
}
JointLight *lightBell(ModelLighting *model, short joint) {
    return (JointLight *)light(model, joint, 4, updateJointLight);
}
HealingLights *createHealingLights(ModelLighting *model, short time) {
    return (HealingLights *)light(model, time, 5, updateHealingLights);
}
HealingLights *createWarmHealingLights(ModelLighting *model, short time) {
    return (HealingLights *)light(model, time, 6, updateHealingLights);
}

void updateWandLight(void *data);
void drawWandLight(void *data);
Task *createWandLight(ActorAttachment *item) {
    unsigned scene[]{(unsigned)updateWandLight, (unsigned)drawWandLight, (unsigned)movingGlow};
    return (Task *)request(HostWandLight, (unsigned)item, eventCut, (unsigned)scene);
}
static void wandLight(void *task, bool advance) {
    EffectFrame frame;
    unsigned flags = advance | (stageSignals & EndStage ? 2u : 0u);
    if (request(HostStepWandLight, (unsigned)task, eventCut, (unsigned)&frame, flags))
        effectViewIndex = frame.split;
}
void updateWandLight(void *data) { wandLight(data, true); }
void drawWandLight(void *data) { wandLight(data, false); }
