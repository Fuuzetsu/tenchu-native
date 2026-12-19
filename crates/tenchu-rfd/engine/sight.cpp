// The model and task adapters supply joint positions and live actor identities.
#include "host.h"
#include "enemy_behavior.h"
#include "body_list.h"
#include "item_manager.h"
#include "fade.h"
#include "native_tools.h"
#include "model_draw.h"
#include "results.h"
#include "screen.h"
#include "stage_collision.h"

static unsigned traceIndex() {
    auto *work = (CollisionWork *)spriteBuffer;
    return (unsigned)&work->best[0].index;
}

static_assert(__builtin_offsetof(Actor, noticedFallen) == 1296);
static_assert(__builtin_offsetof(ActorType, sightRange) == 80);
int findNearbyFallen(Vec4 *out, Actor *actor) {
    return request(HostNoticeFallen, (unsigned)actor, (unsigned)out, traceIndex());
}

static_assert(__builtin_offsetof(Actor, ateBait) == 1346);
static_assert(__builtin_offsetof(CollisionBody, queryDistanceSquared) == 92);
void resetNoticeableItems() { request(HostClearNoticeable); }
int registerNoticeableItem(CollisionBody *item) {
    if (request(HostAddNoticeable, (unsigned)item)) registerActor(item);
    return -1;
}
void unregisterNoticeableItem(CollisionBody *item) {
    request(HostRemoveNoticeable, (unsigned)item);
    unregisterActor(item);
}
int facingObject(Actor *actor, CollisionBody *object, float limit) {
    return request(HostFacingObject, (unsigned)actor, (unsigned)object, __builtin_bit_cast(unsigned, limit));
}
int findNearbyObject(Vec4 *out, Actor *actor) {
    return request(HostNoticeItem, (unsigned)actor, (unsigned)out, traceIndex());
}

struct Point {
    float x, y, z;
};
static Point point(const Vec4 &v) { return {v.x, v.y, v.z}; }

int canSeeActor(float *distance, Actor *a, Actor *target, unsigned previous) {
    if (screenFadeAlpha == 128 || nativeUndetected()) return 0;
    Vec4 joint;
    jointPosition(&joint, &target->lighting, 9);
    auto *type = a->type;
    struct {
        Point origin, joint;
        float height, yaw, heading, range, horizontal, vertical;
        unsigned character, category, state, combat, targetCombat, alert, stageAlert,
                 defeat, effect, mission, previous;
    } observation = {
        point(a->stagePosition), point(joint), a->height, a->rotation.y,
        target->lighting.rotation.y, type->sightRange, type->horizontalFov,
        type->verticalFov, type->character, type->category, target->stateFlags, a->combatFlags,
        target->combatFlags, a->alertState, stageActors.alertLevel, (unsigned)defeatState(target),
        (unsigned)actorEffectLevel(target), missionFlags, previous
    };
    static_assert(sizeof(observation) == 92);
    unsigned result = request(HostEnemySight, (unsigned)&observation, (unsigned)a,
                              (unsigned)distance, traceIndex());
    if (result & 2) a->combatFlags |= IgnoreTarget;
    else a->combatFlags &= ~IgnoreTarget;
    return result & 1;
}

static int visible(Actor *actor, const Vec4 *target, bool atPoint) {
    Vec4 eye;
    jointPosition(&eye, &actor->lighting, atPoint ? 11 : 9);
    return request(HostEnemyObject, (unsigned)&eye, (unsigned)target, atPoint, traceIndex());
}
int canSeeObject(Actor *actor, CollisionBody *object) {
    return visible(actor, &object->position, false);
}
int canSeePoint(Actor *actor, const Vec4 *target) { return visible(actor, target, true); }

int checkForwardPath(Actor *actor, float distance, Vec4 *hit) {
    struct { Vec4 position; float height, yaw; } body = {actor->position, actor->height, actor->rotation.y};
    int result = request(HostEnemyForward, (unsigned)&body,
                         __builtin_bit_cast(unsigned, distance), (unsigned)hit);
    if (result) actor->combatFlags |= ForwardPathBlocked;
    return result;
}

int nearestScriptPoint(Actor *actor) {
    return request(HostEnemyWaypoint, (unsigned)&actor->position,
                   (unsigned)actor->enemyScripts[actor->scriptIndex]);
}

int checkEnemyTarget(Actor *a) {
    return request(HostEnemyAcquired, a->enemyTarget->stateFlags,
                   __builtin_bit_cast(unsigned, a->targetDistance),
                   __builtin_bit_cast(unsigned, a->type->sightRange), a->combatFlags);
}

void selectEnemyTarget(Actor *a) {
    struct {
        Point origin, players[2], stage;
        float distance[2];
        unsigned slot, frame, previous, split;
        int map;
        unsigned combat, alert;
        int model;
        unsigned special;
    } selection = {
        point(a->position), {}, {}, {a->playerDistance[0], a->playerDistance[1]},
        a->actorIndex, renderFrame, 0,
        gameFlags & SplitScreen, currentStage, a->combatFlags, a->alertState, a->lighting.modelId,
        (unsigned)a->flags9c
    };
    static_assert(sizeof(selection) == 92);
    if (selection.split && (a->combatFlags & TargetVisible) && a->alertState == 8) {
        selection.previous = a->enemyTarget->playerIndex;
        if (currentStage == 24) {
            selection.stage = point(stageActors.actors[0]->position);
            for (int i = 0; i < 2; ++i) selection.players[i] = point(playerActors[i]->position);
        }
    }
    unsigned which = request(HostEnemyTarget, (unsigned)&selection);
    if (which < 2) a->enemyTarget = playerActors[which];
    if (which == 2) a->enemyTarget = stageActors.actors[0];
    if (which == 3) {
        struct { Point position; unsigned flags, state; } candidates[128] = {};
        for (int i = 0; i < stageActors.count && i < 128; ++i) {
            auto *other = stageActors.actors[i];
            if (other && other != a)
                candidates[i] = {point(other->position), other->flags, other->stateFlags};
        }
        unsigned slot = request(HostEnemyNearest, (unsigned)&selection, (unsigned)candidates);
        a->enemyTarget = slot < 128 ? stageActors.actors[slot] : playerActors[0];
    }
}

void setEnemyAlert(Actor *a, int level) {
    struct {
        int level, category;
        unsigned combat;
        unsigned short reaction, count;
    } state = {level, a->category, a->combatFlags, 25, missionStats[0].timesSpotted};
    if (level == 8 && (a->combatFlags & (TargetVisible | 1)) == TargetVisible && a->animations)
        state.reaction = a->animations[223].offset;
    if (request(HostEnemyAlert, (unsigned)&state, missionFlags, (unsigned)a)) {
        a->alertState = state.level;
        a->combatFlags = state.combat;
        missionStats[0].timesSpotted = state.count;
    }
}

unsigned activeEnemyVolumes;
int checkEnemyLight(Actor *a) {
    unsigned result = request(HostEnemyLight, (unsigned)&a->position, currentStage, activeEnemyVolumes);
    if (!result) return 0;
    if (result & 1) {
        a->combatFlags |= 4;
        a->behaviorPhase = 0;
    }
    if (result & 2) a->combatFlags |= InLightVolume;
    else a->combatFlags &= ~InLightVolume;
    return result & 1;
}
