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

extern const TaskCallback modelRainCallbacks[];
static_assert(sizeof(FlyEffect) == 104);
static_assert(__builtin_offsetof(Actor, enemyEffects) == 1376);

static void actorEffects(Actor *actor, bool enemy) {
    struct {
        unsigned stage = (unsigned)currentStage, layout = stageLayout, split = gameFlags & SplitScreen;
        unsigned rain[2] = {(unsigned)modelRainCallbacks[0], (unsigned)modelRainCallbacks[1]};
        unsigned breath[2] = {(unsigned)updateBreath, (unsigned)drawBreath}, bubbles = (unsigned)updateBubbles;
        unsigned fly[2] = {(unsigned)updateFly, (unsigned)drawFly};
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

static void fly(void *data, bool advance) {
    EffectFrame frame;
    request(HostStepFly, (unsigned)data, (unsigned)&frame, advance, stageSignals & EndStage);
}
void updateFly(void *data) { fly(data, true); }
void drawFly(void *data) { fly(data, false); }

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
