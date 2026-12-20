#include "host.h"
#include "actor_events.h"
#include "camera_control.h"
#include "controller.h"
#include "damage_contact.h"
#include "enemy.h"
#include "effects.h"
#include "game_state.h"
#include "model.h"
#include "paired_effect.h"
#include "player_camera.h"
#include "projection.h"
#include "resource.h"
#include "results.h"
#include "scene_actor.h"
#include "screen.h"
#include "stage_collision.h"

int jointPlayback;
JointScene *jointScene;
static ActorFrameEvent events[32];

int startPairedScene(Actor *attacker, Actor *target) {
    struct {
        int stage;
        Actor *helper;
        signed char *active;
        unsigned *locks, *timer;
        TaskCallback update;
        ActorAction idle;
        ActorFrameEvent *wolf, *boss;
    } setup{currentStage, pendingDefeatSource, &stageActors.jointSceneActive,
            &controlLocks, &timerFlags, updatePairedScene, idleActor, em15PairedEvents, bs05PairedEvents};
    return request(HostStartEnemyPair, (unsigned)attacker, (unsigned)target, (unsigned)&setup);
}

int tryJointKill(Actor *attacker, Actor *victim) {
    struct {
        int stage;
        Actor *players[2];
        int *leader;
        void *index;
        signed char *active;
        unsigned *locks, *timer;
        TaskCallback callback;
        ActorFrameEvent *events;
        unsigned capacity;
    } setup{currentStage, {playerActors[0], playerActors[1]}, &jointLeader,
            &((CollisionWork *)spriteBuffer)->best[0].index, &stageActors.jointSceneActive,
            &controlLocks, &timerFlags, updateJointScene, events, sizeof(events)};
    auto *task = (JointScene *)request(HostTryJoint, (unsigned)attacker, (unsigned)victim, (unsigned)&setup);
    if (task) jointScene = task;
    return task != nullptr;
}

Actor *jointPlayer(int player) {
    return jointPlayback ? (Actor *)request(HostJointPlayer, (unsigned)jointScene, player) : nullptr;
}
Actor *jointTarget() {
    return jointPlayback ? (Actor *)request(HostJointTarget, (unsigned)jointScene) : nullptr;
}

static_assert(sizeof(JointScene) == 104 && __builtin_offsetof(JointScene, events) == 100);

void releaseJoint(void *);

static void playback(void *data, bool enemy) {
    auto *scene = (JointScene *)data;
    struct {
        unsigned size = sizeof(Actor);
        TaskCallback load = loadJointActor, release = releaseJoint;
        int *playing = &jointPlayback, *stage = &stageActive;
        signed char *active = &stageActors.jointSceneActive;
        unsigned *locks = &controlLocks, *timer = &timerFlags;
        MissionStats *stats = missionStats;
        PlayerCamera *cameras[2] = {playerCameras[0], playerCameras[1]};
        ModelResource *resources = modelResources;
        const ModelFiles *files = modelFiles;
        unsigned buttons = 0;
        TaskCallback mist = updatePlayerJointEffect, redraw = drawPlayerJointEffect;
        unsigned mistSize = sizeof(PlayerJointEffect);
        EffectFrame frame;
    } world;
    if (enemy) {
        world.mist = updateKaguraWolfEffect;
        world.redraw = drawKaguraWolfEffect;
        world.mistSize = sizeof(KaguraWolfEffect);
    } else if (scene->phase == 4) {
        world.buttons = remapButtons(recentButtons[0], 0);
        world.buttons |= onlineSessionActive() ? recentButtons[1] : remapButtons(recentButtons[1], 1);
    }
    unsigned resume = 0;
    for (;;) {
        resume = request(HostJointScene, (unsigned)scene, (unsigned)&world, resume, enemy);
        switch (resume) {
        case 0: return;
        case 1: {
            auto *actor = scene->actors[scene->index];
            auto *original = scene->original[scene->index];
            actor->attachment = createAttachment(original->attachment->id, 5, &actor->lighting, actor);
            setAttachmentVisibility(&actor->lighting, !(original->lighting.renderFlags & 0x100000), 0);
            break;
        }
        case 2: queueHealthDisplay(2, scene->original[2], 0, 0); return;
        default: fail("Invalid joint scene", resume);
        }
    }
}

void updateJointScene(void *data) { playback(data, false); }
void updatePairedScene(void *data) { playback(data, true); }

namespace {
void role(Actor *actor, unsigned clip) {
    unsigned world[] = {(unsigned)modelResources, (unsigned)modelFiles,
                        (unsigned)&projection, (unsigned)drawSceneActor};
    switch (request(HostJointAction, (unsigned)actor, clip, (unsigned)world)) {
    case 1: {
        auto *victim = actor->shotSubject;
        startCameraShot(actor->playerIndex, actor->shotId, 0,
                        &actor->lighting.position, &victim->lighting.position,
                        &actor->lighting.rotation.y, &victim->lighting.rotation.y,
                        &victim->lighting.position);
        break;
    }
    case 2: playFrameEvents(actor, actor->events); break;
    }
}
}

template <int Clip, void (*Play)(Actor *, int, int)>
void jointAttacker(Actor *actor) { role(actor, Clip); }
template <int Clip>
void jointVictim(Actor *actor) { role(actor, Clip); }

void pairedLeadAction(Actor *actor) { role(actor, 164); }
void pairedHelperAction(Actor *actor) { role(actor, 165); }
void pairedVictimAction(Actor *actor) { role(actor, 166); }

#define JOINT_ROLES(first, second, victim) \
    template void jointAttacker<first, playActorAnimation>(Actor *); \
    template void jointAttacker<second, playSharedAnimation>(Actor *); \
    template void jointVictim<victim>(Actor *);
JOINT_ROLES(9, 10, 11)
JOINT_ROLES(12, 13, 14)
JOINT_ROLES(20, 21, 22)
JOINT_ROLES(110, 111, 112)
#undef JOINT_ROLES

static_assert(__builtin_offsetof(Actor, shotId) == 772);
static_assert(__builtin_offsetof(Actor, original) == 1268);
static_assert(__builtin_offsetof(Actor, actorIndex) == 1220);
static_assert(sizeof(MissionStats) == 28 && __builtin_offsetof(MissionStats, jointStealthKills) == 24);

static_assert(__builtin_offsetof(Actor, impact.reaction) == 1780);
static_assert(__builtin_offsetof(KaguraWolfEffect, glow) == 1052 && sizeof(KaguraWolfEffect) == 1084);

static void kagura(void *data, bool update) {
    EffectFrame frame;
    bool active = !(stageSignals & EndStage) && stageActors.jointSceneActive;
    request(HostKaguraMist, (unsigned)data, (unsigned)&frame, update,
            active | (gameFlags & Timing50Hz ? 2u : 0u));
}

void updateKaguraWolfEffect(void *data) { kagura(data, true); }
void drawKaguraWolfEffect(void *data) { kagura(data, false); }

extern int effectViewIndex;

static void mist(void *data, bool update) {
    EffectFrame frame;
    bool active = !(stageSignals & EndStage) && stageActors.jointSceneActive;
    if (request(HostJointMist, (unsigned)data, (unsigned)&frame, update, active))
        effectViewIndex = 1;
}

void updatePlayerJointEffect(void *data) { mist(data, true); }
void drawPlayerJointEffect(void *data) { mist(data, false); }

void resetJointPlaybackMist() { request(HostJointMist); }
void updateJointPlaybackMist() {
    EffectFrame frame;
    effectViewIndex = 1;
    request(HostJointMist, 0, (unsigned)&frame);
}
