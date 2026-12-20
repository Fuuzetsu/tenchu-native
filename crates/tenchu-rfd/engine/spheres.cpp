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

FixedSphere *createFixedSphere(const Vec4 *position, float radius, int rgba, short variant) {
    return (FixedSphere *)request(HostCreateSphere, (unsigned)position, __builtin_bit_cast(unsigned,radius), rgba, variant);
}

extern int effectViewIndex;
FixedSphere *cutSphere;

void startCutSphere() {
    cutSphere = (FixedSphere *)request(HostCutSphere, currentStage);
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
                            burst ? 0u : 1u};
    return request(HostCreateEnchant, (unsigned)model, joint, (unsigned)source, (unsigned)callbacks);
}
Task *createEnchant(Vec4 *source) { return (Task *)enchant(nullptr, 0, source, false); }
Task *endEnchant(Vec4 *source) { return (Task *)enchant(nullptr, 0, source, true); }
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
