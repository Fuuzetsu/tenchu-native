#include "host.h"
#include "actor_events.h"
#include "audio.h"
#include "camera_control.h"
#include "screen.h"
#include "settings.h"
#include "stealth.h"
#include "xray.h"
#include "actor_assets.h"
#include "draw_list.h"
#include "model.h"
#include "game_state.h"
#include "view.h"
#include "input.h"
#include "actor_animation.h"

Task *createXRay(short type) {
    return (Task *)request(HostXRay, type, (unsigned)updateXRay, (unsigned)drawXRay,
                           gameFlags & SplitScreen ? 0 : (unsigned)&timerFlags);
}
void updateXRay(void *task) {
    request(HostStepXRay, (unsigned)task, (unsigned)&timerFlags,
            __builtin_bit_cast(unsigned, viewports[0].scaleY),
            (stageSignals & EndStage) || (remapButtons(releasedButtons[0], 0) & ButtonB));
}
void drawXRay(void *task) {
    request(HostStepXRay, (unsigned)task, 0, __builtin_bit_cast(unsigned, viewports[0].scaleY));
}
void drawAimMarker(int visible, int valid, int player) {
    if (visible) request(HostAimMarker, player, valid, gameFlags & SplitScreen);
}


int playFrameEvents(Actor *actor, ActorFrameEvent *events) {
    struct {
        ActorFrameEvent *event;
        Actor *target;
        unsigned value, param;
        Vec4 vector;
    } call = {};
    static_assert(sizeof(call) == 32);
    for (;;) {
        unsigned result = request(HostActorFrame, (unsigned)actor, (unsigned)events, (unsigned)&call,
                                  !releaseLanguage && !(gameFlags & SplitScreen));
        if (result < 2) return result;
        auto [event, target, value, param, vector] = call;
        switch (result - 1) {
        case FrameSound: playActorSound(value, target); break;
        case FrameFootstep: playFootstep(target, value); break;
        case FrameGlobalSound: playEffect(value, 0); break;
        case FrameVoice: playActorVoice(target, value); break;
        case FrameEffect: applyFrameEffect(target, value, param); break;
        case FrameBeginAttack: beginAttack(target, target->damage, value, param, target->impactTime); break;
        case FrameShake: shakeCamera(-1, value, param, &target->stagePosition); break;
        case FrameCallback: ((ActorAction)value)(target); break;
        case FrameParamCallback: ((ActorParamAction)value)(target, &event->param); break;
        case FrameJointEffect: startJointDischarge(target, (float)value); break;
        case FrameBreakApart: breakModelApart(&target->lighting); break;
        case FrameVibrate: {
            Pulse pulse = event->type == FrameSubjectVibrate ? Pulse::Grab :
                          event->type == FrameOriginalVibrate ? Pulse::BossStep : Pulse::Attack;
            vibrate(pulse, target->playerIndex, 1, value, param);
            break;
        }
        case FrameCutEffect: createCutEffect(target, &target->lighting, value, &vector, param); break;
        case FrameHealTarget: healAttacker(target, (float)value); break;
        case FrameModelEffect: setModelEffect(&target->lighting, value, param); break;
        case FrameNegative: startNegative(target, value, param); break;
        case FrameStopNegative: stopNegative(value); break;
        case FrameHeart: createHeart(target, value, (float)param); break;
        case FrameXRay: createXRay(value); break;
        case FrameMaterialEffect: spawnMaterialEffect(target, &vector); break;
        case FramePoem: createPoem(); break;
        default: fail("Invalid frame callback", result - 1);
        }
    }
}

static_assert(sizeof(ActorFrameEvent) == 12);
static_assert(__builtin_offsetof(Actor, shotSubject) == 1160);
static_assert(__builtin_offsetof(Actor, shotTarget) == 1164);
static_assert(__builtin_offsetof(Actor, original) == 1268);
static_assert(__builtin_offsetof(Actor, cameraMode) == 768);
static_assert(__builtin_offsetof(Actor, shotId) == 772);
static_assert(__builtin_offsetof(Actor, playerIndex) == 915);
static_assert(__builtin_offsetof(Actor, changeFlags) == 1408);

static_assert(__builtin_offsetof(Actor, foot) == 1369);
void recordNoise(const Vec4 *point, float squared) {
    request(HostRecordNoise, (unsigned)&stageActors, gameFlags & Timing50Hz,
            (unsigned)point, __builtin_bit_cast(unsigned, squared));
}
void playActorCue(Actor *actor, unsigned sound) {
    if (sound & 0x10000) playEffect((unsigned short)sound, 0);
    else playActorSound((unsigned short)sound, actor);
}
void playActorVoice(Actor *actor, int voice) {
    unsigned sound = request(HostActorVoice, (unsigned)actor, voice, (unsigned)stageActors.voiceCooldowns);
    if (sound != 0xffff) playActorCue(actor, sound);
}
void playFootstep(Actor *actor, int step) {
    unsigned sound = request(HostStepSound, (unsigned)actor, step, (unsigned)&stageActors,
                             currentStage | (gameFlags & Timing50Hz ? 0x100 : 0));
    playActorCue(actor, sound);
}

extern ApiMatrix boundsTransform;
extern const TaskCallback bleedCallbacks[2];
static_assert(sizeof(HeartEffect) == 472 && __builtin_offsetof(HeartEffect, actor) == 440);
static_assert(__builtin_offsetof(ModelLighting, unknown166) == 358);

Task *createHeart(Actor *actor, int joint, float duration) {
    unsigned options[]{(unsigned)updateHeart, regionalEffectMode, gameFlags & Timing50Hz};
    return (Task *)request(HostHeart, (unsigned)actor, joint, __builtin_bit_cast(unsigned, duration), (unsigned)options);
}

static void heart(void *data, bool update) {
    DrawWorld world;
    MotionScene motion(&((HeartEffect *)data)->model,0);
    unsigned input[]{(unsigned)&world, (unsigned)&motion, (unsigned)&boundsTransform,
                     (unsigned)activeCloth, (unsigned)graphicsDevice, (unsigned)legacyFiles[70],
                     (unsigned)&primaryCamera->eye, (unsigned)bleedCallbacks, displayFlags,
                     regionalEffectMode, stageSignals & EndStage, (unsigned)redrawHeart};
    request(HostStepHeart, (unsigned)data, (unsigned)input, update);
}

void updateHeart(void *data) { heart(data,true); }
void redrawHeart(void *data) { heart(data,false); }
