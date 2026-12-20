#include "host.h"
#include "effects.h"
#include "attachment_dust.h"
#include "arm_effect.h"
#include "enemy.h"
#include "enemy_aura.h"
#include "eye_glow.h"
#include "flying_effects.h"
#include "model_effects.h"
#include "oni_effect.h"
#include "screen.h"
#include "stage_resources.h"

static_assert(sizeof(FlyEffect) == 104);
static_assert(__builtin_offsetof(Actor, enemyEffects) == 1376);

static void actorEffects(Actor *actor, bool enemy) {
    struct {
        unsigned stage = (unsigned)currentStage, layout = stageLayout, split = gameFlags & SplitScreen;
        unsigned jobs[3];
    } scene;
    request(HostCharacterEffects, (unsigned)actor, (unsigned)&scene, enemy);
    auto *model = &actor->lighting;
    auto *hp = &actor->health;
    for (auto job : scene.jobs) {
        switch (job) {
        case 0: return;
        case 1: createOniEffects(model, hp); break;
        case 2: createOniAura(model); break;
        case 3: createAttachmentDust((EquipmentAttachment *)actor->attachment, &actor->flags, 1); break;
        case 4: createEyeEffect(model, hp); break;
        case 5: createArmEffect(model, hp); break;
        case 6: createSecondAura(model, hp); break;
        case 7: createSkullAura(model, hp); break;
        case 8: createHeadEffect(model, hp); break;
        default:
            createAura(model, hp, job);
            createAuraBreath(model, hp, job);
            break;
        }
    }
}

void startEnemyEffects(Actor *actor) { actorEffects(actor, true); }
void startPlayerEffects(Actor *actor) { actorEffects(actor, false); }

static_assert(sizeof(EyeGlow) == 180);

EyeGlow *createEyeEffect(ModelLighting *model, float *health) {
    return (EyeGlow *)request(HostCreateEyes, (unsigned)model, (unsigned)health,
                              (unsigned)updateEyeGlow, (unsigned)drawEyeGlow);
}

static void eyeGlow(void *data, bool advance) {
    struct {
        EffectFrame frame;
        unsigned display = displayFlags;
    } scene;
    request(HostStepEyes, (unsigned)data, (unsigned)&scene, advance, stageSignals & EndStage);
}
void updateEyeGlow(void *data) { eyeGlow(data, true); }
void drawEyeGlow(void *data) { eyeGlow(data, false); }

#include "controller.h"
#include "effect_playback.h"
#include "recorded_frame.h"

extern int effectViewIndex;
static_assert(sizeof(ArmEffect) == 912 && sizeof(ArmSpark) == 3704);

Task *createArmSpark(ModelLighting *model, ModelLighting *target) {
    return (Task *)request(HostArmSpark, (unsigned)model, (unsigned)target,
                           (unsigned)updateArmSpark, (unsigned)drawArmSpark);
}
Task *createArmEffect(ModelLighting *model, float *health) {
    return (Task *)request(HostArmEffect, (unsigned)model, (unsigned)health,
                           (unsigned)updateArmEffect, (unsigned)drawArmEffect);
}
static void arm(Service op, void *data, bool advance) {
    EffectFrame frame;
    if (request(op, (unsigned)data, (unsigned)&frame, advance, stageSignals & EndStage))
        effectViewIndex = frame.split;
}
void updateArmSpark(void *data) { arm(HostStepArmSpark, data, true); }
void drawArmSpark(void *data) { arm(HostStepArmSpark, data, false); }
void updateArmEffect(void *data) { arm(HostStepArmEffect, data, true); }
void drawArmEffect(void *data) { arm(HostStepArmEffect, data, false); }

#include "cut_lights.h"
#include "mission_event.h"

#include "model_render.h"
#include "tracked_effects.h"

static_assert(sizeof(Fuse) == 1748);

Task *createFuse(ModelLighting *model, Vec4 *position) {
    auto *fuse = (Fuse *)request(HostFuse, (unsigned)model, (unsigned)position,
                                (unsigned)updateFuse, (unsigned)drawFuse);
    return fuse;
}

static void fuseFrame(Fuse *fuse, bool advance) {
    EffectFrame frame;
    unsigned state = request(HostStepFuse, (unsigned)fuse, (unsigned)&frame, advance, stageSignals & EndStage);
    if (state) effectViewIndex = frame.split;

}
void updateFuse(void *data) { fuseFrame((Fuse *)data, true); }
void drawFuse(void *data) { fuseFrame((Fuse *)data, false); }

#include "damage_contact.h"
#include "special_damage.h"

static_assert(sizeof(SpecialDamage) == 768);

static Task *damageEffect(ModelLighting *model, short scale, short duration, unsigned variant) {
    unsigned scene[]{(unsigned)updateSpecialDamage, (unsigned)drawSpecialDamage,
                     0, (unsigned)eventCut, variant};
    return (Task *)request(HostDamageEffect, (unsigned)model, scale, duration, (unsigned)scene);
}
Task *createSpecialDamage(ModelLighting *model, short scale, short duration) {
    return damageEffect(model, scale, duration, 0);
}
Task *startBreathHitEffect(ModelLighting *model, short duration) {
    return damageEffect(model, 1, duration, 1);
}
static void drawDamage(void *data, bool advance) {
    EffectFrame frame;
    request(HostStepDamageEffect, (unsigned)data, (unsigned)&frame, advance, stageSignals & EndStage);
}
void updateSpecialDamage(void *data) { drawDamage(data, true); }
void drawSpecialDamage(void *data) { drawDamage(data, false); }

#include "model_draw.h"
#include "sphere_glow.h"

static_assert(sizeof(SkullAura) == 2024 && sizeof(HeadOrigin) + sizeof(HeadLayers) == 772);
static_assert(__builtin_offsetof(ModelLighting, submittedFrame) == 376);
static_assert(__builtin_offsetof(ModelLighting, viewDetail) == 380);

Task *createSkullAura(ModelLighting *model, float *health) {
    return (Task *)request(HostSkullAura, (unsigned)model, (unsigned)health,
                           (unsigned)updateSkullAura, (unsigned)drawSkullAura);
}
Task *createHeadEffect(ModelLighting *model, float *health) {
    unsigned callbacks[]{(unsigned)updateHeadEffect, (unsigned)drawHeadEffect};
    return (Task *)request(HostHeadEffect, (unsigned)model, (unsigned)health, (unsigned)callbacks);
}
static void auraFrame(Service service, void *data, bool advance) {
    EffectFrame frame;
    request(service, (unsigned)data, (unsigned)&frame, renderFrame, advance | (stageSignals & EndStage ? 2u : 0u));
}
void updateSkullAura(void *data) { auraFrame(HostStepSkullAura, data, true); }
void drawSkullAura(void *data) { auraFrame(HostStepSkullAura, data, false); }
void updateHeadEffect(void *data) { auraFrame(HostStepHeadEffect, data, true); }
void drawHeadEffect(void *data) { auraFrame(HostStepHeadEffect, data, false); }

static_assert(sizeof(Aura) == 11840);
Task *createAura(ModelLighting *model, float *health, unsigned color) {
    unsigned callbacks[]{(unsigned)updateAura, (unsigned)drawAura};
    return (Task *)request(HostBodyAura, (unsigned)model, (unsigned)health, color, (unsigned)callbacks);
}
static void bodyAura(void *data, bool advance) {
    EffectFrame frame;
    unsigned scene[]{renderFrame, missionFlags, (unsigned)eventCut};
    if (request(HostStepBodyAura, (unsigned)data, (unsigned)&frame, (unsigned)scene,
                advance | (stageSignals & EndStage ? 2u : 0u)))
        effectViewIndex = frame.split;
}
void updateAura(void *data) { bodyAura(data, true); }
void drawAura(void *data) { bodyAura(data, false); }

#include "settings.h"

static_assert(sizeof(SecondAura) == 5088 && sizeof(AuraBreath) == 488 && sizeof(AuraSmoke) == 400);

Task *createSecondAura(ModelLighting *model, float *health) {
    return (Task *)request(HostSecondAura, (unsigned)model, (unsigned)health,
                           (unsigned)updateSecondAura, (unsigned)drawSecondAura);
}
Task *createAuraBreath(ModelLighting *model, float *health, unsigned color) {
    unsigned callbacks[]{(unsigned)updateAuraBreath, (unsigned)drawAuraBreath};
    return (Task *)request(HostAuraBreath, (unsigned)model, (unsigned)health, color, (unsigned)callbacks);
}
static void heat(void *data, bool advance) {
    EffectFrame frame;
    unsigned scene[]{renderFrame, regionalEffectMode, (unsigned)eventCut, (unsigned)updateAuraSmoke, (unsigned)drawAuraSmoke};
    request(HostStepSecondAura, (unsigned)data, (unsigned)&frame, (unsigned)scene,
            advance | (stageSignals & EndStage ? 2u : 0u));
}
static void breathAura(void *data, bool advance) {
    EffectFrame frame;
    unsigned scene[]{renderFrame, missionFlags, (unsigned)eventCut, displayFlags};
    request(HostStepAuraBreath, (unsigned)data, (unsigned)&frame, (unsigned)scene,
            advance | (stageSignals & EndStage ? 2u : 0u));
}
void updateSecondAura(void *data) { heat(data, true); }
void drawSecondAura(void *data) { heat(data, false); }
void updateAuraSmoke(void *data) { auraFrame(HostStepAuraSmoke, data, true); }
void drawAuraSmoke(void *data) { auraFrame(HostStepAuraSmoke, data, false); }
void updateAuraBreath(void *data) { breathAura(data, true); }
void drawAuraBreath(void *data) { breathAura(data, false); }

#include "sinm.h"
#include "poison_effect.h"

Task *createSinm(Vec4 *p) { return (Task *)request(HostStartSinm, (unsigned)p); }
Task *createVioletSinm(Vec4 *p) { return (Task *)request(HostStartSinm, (unsigned)p, 1); }
Task *attachSinm(Vec4 *p, ModelLighting *model, int duration, Task **link) {
    return (Task *)request(HostStartRedSinm, (unsigned)p, (unsigned)model, duration, (unsigned)link);
}
Task *attachGoldSinm(Vec4 *p, ModelLighting *model, int duration, Task **link) {
    return (Task *)request(HostStartGoldSinm, (unsigned)p, (unsigned)model, duration, (unsigned)link);
}
PowerAura *createTimedAura(ModelLighting *model, short *timer) {
    return (PowerAura *)request(HostStartTimedAura, (unsigned)model, (unsigned)timer);
}
Task *createPoison(ModelLighting *model, int duration) {
    return (Task *)request(HostStartPoisonCloud, (unsigned)model, duration);
}
void stopPoison(PoisonCloud *cloud) { cloud->life = 60; }
Task *createKaryu(Vec4 *p) { return (Task *)request(HostStartKaryu, (unsigned)p); }
void createKekkai(Vec4 *p, short duration) { request(HostStartKekkai, (unsigned)p, duration); }
