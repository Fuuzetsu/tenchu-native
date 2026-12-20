#include "host.h"
#include "effects.h"
#include "audio.h"
#include "blood_effects.h"
#include "frame_effects.h"
#include "game_state.h"
#include "hit_action.h"
#include "model_motion.h"
#include "replay_effects.h"
#include "joint_flames.h"
#include "vanish.h"
#include "model_draw.h"
#include "ofuda_flight.h"
#include "charm_shots.h"
#include "body_list.h"
#include "projection.h"
#include "stage_collision.h"
#include "settings.h"

short modelSounds[7][4];
short *soundGroups[7];
void initializeModelSounds() {
    request(HostModelSounds, (unsigned)modelSounds);
    for (int i = 0; i < 7; ++i) soundGroups[i] = modelSounds[i];
}

int modelHasCutSound(int model) { return request(HostCutSound, model); }
int selectModelSound(Actor *actor, int index) {
    return request(HostSelectSound, actor->lighting.modelId, index);
}
int chooseModelSound(Actor *actor, int common, int alternate) {
    return request(HostChooseSound, actor->lighting.modelId, common, alternate);
}

namespace {
enum Cue { Cut = 1, Blow = 2, Burn = 4, Gun = 8, Global = 16, Health = 32 };

struct Impact {
    unsigned cues, joint, flags;
    int sound;
    Vec4 direction;
    void apply(Actor *actor, CollisionBody *source = nullptr) {
        Vec4 point;
        if (cues & Cut)
            createCutEffect(actor, &actor->lighting, joint, &direction, flags);
        if (cues & Blow) {
            jointPosition(&point, &actor->lighting, joint);
            createBlowEffect(&point, &((Actor *)source)->lighting);
        }
        if (cues & Burn) startBurning(&actor->lighting);
        if (cues & Gun) {
            jointPosition(&point, &actor->lighting, joint);
            createGunHit(&point,true);
        }
        if (sound != -1) {
            if (cues & Global) playEffect(sound, 0);
            else playActorSound(sound, actor);
        }
        if (cues & Health)
            queueHealthDisplay(actor->shotTarget->playerIndex != 0, actor, 0, actorEffect(actor) != 0);
    }
};
}

void applyFrameEffect(Actor *actor, unsigned short effect, unsigned short value) {
    Impact impact;
    switch (effect) {
    case 1: stepJointEffect(actor, value); break;
    case 2: dustyJointEffect(actor, value); break;
    case 3: rippleJointEffect(actor, value); break;
    case 4: splashActorEffect(actor, value); break;
    case 7: requestModelEffect(&actor->lighting, value); break;
    default:
        request(HostFrameImpact, (unsigned)&actor->lighting, (unsigned)actor->shotTarget,
                effect | ((unsigned)value << 16), (unsigned)&impact);
        impact.apply(actor);
        break;
    }
}

void playHitEffects(Actor *actor, CollisionBody *source, int joint) {
    Impact impact;
    unsigned context[] = {(unsigned)actor->action, actor->changeFlags, (unsigned)joint};
    request(HostHitImpact, (unsigned)&actor->lighting, (unsigned)source, (unsigned)context, (unsigned)&impact);
    impact.apply(actor, source);
}

void updateAttackerEffect(Actor *actor, CollisionBody *source) {
    int enable = request(HostImpactAttacker, actor->lighting.modelId, (unsigned)source);
    if (enable != -1) requestModelEffect(&((Actor *)source)->lighting, enable);
}

void breakModelApart(ModelLighting *model) {
    unsigned cut = request(HostBreakApart, (unsigned)model, regionalEffectMode, getGameMode() == InMission);
    if (cut) createForwardCut(nullptr, model, 10, cut - 1);
}

static_assert(__builtin_offsetof(Actor, stateFlags) == 0x320);
static_assert(__builtin_offsetof(CollisionBody, damageFlags) == 148);
static_assert(__builtin_offsetof(CollisionBody, category) == 132);
static_assert(__builtin_offsetof(CollisionBody, segmentEnd) == 112);
static_assert(__builtin_offsetof(ModelLighting, flags) == 76);
static_assert(__builtin_offsetof(ModelLighting, viewDetail) == 380);

static_assert(__builtin_offsetof(JointFlames, life) == 2834);
static_assert(sizeof(BurningManager) == 92 && sizeof(JointFlames) == 2840);
static_assert(__builtin_offsetof(ModelLighting, lightScale) == 160);

namespace {
void burningList(void *task) {
    request(HostPollBurning, (unsigned)task, stageSignals & EndStage);
}
void jointFire(void *task, bool advance) {
    EffectFrame frame;
    unsigned flags = advance | ((stageSignals & EndStage) ? 2u : 0);
    request(HostStepJointFire, (unsigned)task, (unsigned)&frame, flags, renderFrame);
}
void tickFire(void *task) { jointFire(task, true); }
void drawFire(void *task) { jointFire(task, false); }
const TaskCallback fireCallbacks[] = {tickFire, drawFire};
}

BurningManager *createBurningManager() {
    return (BurningManager *)request(HostBurningManager, (unsigned)burningList);
}
Task *startBurning(ModelLighting *model) {
    return (Task *)request(HostStartJointFire, (unsigned)fireCallbacks, (unsigned)model);
}

static_assert(sizeof(FlyingOfuda) == 10692 && sizeof(OfudaSphere) == 1028);
static_assert(sizeof(FallingOfuda) == 1868);
extern int effectViewIndex;

namespace {
void ofuda(void *task, bool advance, Service operation = HostStepOfuda) {
    EffectFrame frame;
    unsigned flags = advance | ((stageSignals & EndStage) ? 2u : 0);
    auto *work = (CollisionWork *)spriteBuffer;
    if (request(operation, (unsigned)task, (unsigned)&frame, flags, (unsigned)&work->best[0].index))
        effectViewIndex = frame.split;
}
void tickOfuda(void *task) { ofuda(task, true); }
void drawOfuda(void *task) { ofuda(task, false); }
void tickFlight(void *task) { ofuda(task, true, HostStepFlight); }
void drawFlight(void *task) { ofuda(task, false, HostStepFlight); }
void tickSphere(void *task) { ofuda(task, true, HostStepOfudaSphere); }
void drawSphere(void *task) { ofuda(task, false, HostStepOfudaSphere); }
const TaskCallback ofudaCallbacks[] = {tickOfuda, drawOfuda, tickFlight, drawFlight, tickSphere, drawSphere};
}

Task *createDeathAura(ModelLighting *model) {
    return (Task *)request(HostStartDeathAura, (unsigned)model, (unsigned)ofudaCallbacks);
}
Task *createVanish(ModelLighting *model) {
    return (Task *)request(HostStartVanish, (unsigned)model);
}
void createDarkSpout(Vec4 *point) {
    request(HostDarkSpout, (unsigned)point);
}
Task *createOfudaEnd(Vec4 *point, short mode) {
    return (Task *)request(HostFallingOfuda, (unsigned)ofudaCallbacks, (unsigned)point, mode);
}
Task *createKWarp(ModelLighting *model) {
    return (Task *)request(HostStartJointFire, (unsigned)fireCallbacks, (unsigned)model,
                           (unsigned)ofudaCallbacks);
}

Task *createOfuda(Vec4 *point, Vec4 *direction, short mode) {
    return (Task *)request(HostFlyingOfuda, (unsigned)ofudaCallbacks, (unsigned)point, (unsigned)direction, mode);
}
void advanceOfuda(FlyingOfuda **effect) {
    if (request(HostAdvanceOfuda, (unsigned)*effect)) *effect = nullptr;
}

static_assert(sizeof(CharmCircle) == 228 && sizeof(CharmCounter) == 176);
static_assert(__builtin_offsetof(CharmCircle, positions) == 48 && __builtin_offsetof(CharmCounter, registered) == 169);
void updateCharmCircle(void *task) {
    request(HostStepCounterCircle, (unsigned)task, (unsigned)&projection, !!(stageSignals & EndStage), 1);
}
void positionCharmCircle(void *task) {
    request(HostStepCounterCircle, (unsigned)task, (unsigned)&projection, !!(stageSignals & EndStage));
}
static void counterBody(void *data, bool advance) {
    auto *body = (CharmCounter *)data;
    unsigned result = request(HostStepCounterBody, (unsigned)data, advance, !!(stageSignals & EndStage));
    if (result & 1) registerActor(body);
    if (result & 2) unregisterActor(body);
    if (result & 4) destroyTask(body);
}
void pauseCharmCounter(void *task) { counterBody(task, false); }
void updateCharmCounter(void *task) { counterBody(task, true); }
static const TaskCallback guardCallbacks[] = {updateCharmCircle, positionCharmCircle, updateCharmCounter, pauseCharmCounter};
CharmCircle *createCharmCircle(Actor *actor) {
    return (CharmCircle *)request(HostCounterCircle, (unsigned)actor, (unsigned)guardCallbacks, (unsigned)ofudaCallbacks);
}
CharmCounter *createCharmCounter(Actor *actor) {
    return (CharmCounter *)request(HostCounterBody, (unsigned)actor, (unsigned)guardCallbacks, (unsigned)ofudaCallbacks);
}
