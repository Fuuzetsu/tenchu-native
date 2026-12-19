// The model and task adapters supply joint positions and live actor identities.
#include "host.h"
#include "enemy_behavior.h"
#include "item_use.h"
#include "mission_event.h"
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
                 defeat, effect, mission, previous, player;
    } observation = {
        point(a->stagePosition), point(joint), a->height, a->rotation.y,
        target->lighting.rotation.y, type->sightRange, type->horizontalFov,
        type->verticalFov, type->character, type->category, target->stateFlags, a->combatFlags,
        target->combatFlags, a->alertState, stageActors.alertLevel, (unsigned)defeatState(target),
        (unsigned)actorEffectLevel(target), missionFlags, previous, target->playerIndex
    };
    static_assert(sizeof(observation) == 96);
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
    return request(HostEnemyForward, (unsigned)actor,
                   __builtin_bit_cast(unsigned, distance), (unsigned)hit);
}

int nearestScriptPoint(Actor *actor) {
    return request(HostEnemyWaypoint, (unsigned)actor);
}

int checkEnemyTarget(Actor *a) {
    return request(HostEnemyAcquired, (unsigned)a);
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
    request(HostEnemyAlert, (unsigned)a, level, missionFlags, (unsigned)&missionStats[0].timesSpotted);
}

unsigned activeEnemyVolumes;
int checkEnemyLight(Actor *a) {
    return request(HostEnemyLight, (unsigned)a, currentStage, activeEnemyVolumes);
}

int checkPatrolInterrupts(Actor *actor) {
    unsigned context[]{(unsigned)currentStage, activeEnemyVolumes, (unsigned)itemManager,
                       renderFrame, traceIndex()};
    return request(HostEnemyInterrupt, (unsigned)actor, (unsigned)context);
}

#include "actor_events.h"
#include "enemy_responses.h"
static_assert(__builtin_offsetof(StageActors, playerEventFlags) == 0x2ca);
static_assert(__builtin_offsetof(StageActors, alertLevel) == 0x29a);
static_assert(__builtin_offsetof(Actor, alertRange) == 1260);
#include "model.h"
static unsigned threat(Actor *actor, Service op) {
    int voice = -1;
    unsigned context[]{(unsigned)&stageActors, missionFlags,
                       (unsigned)&missionStats[0].timesSpotted, gameFlags & Timing50Hz,
                       (unsigned)itemManager, (unsigned)modelResources, (unsigned)modelFiles,
                       (unsigned)&voice};
    if (op == HostBossWatchTarget) playActorVoice(actor, 0);
    unsigned input = request(op, (unsigned)actor, (unsigned)context);
    if (voice >= 0) playActorVoice(actor, voice);
    return input;
}
unsigned guardStartSearch(Actor *a) { return threat(a, HostGuardStartSearch); }
unsigned guardAssessThreat(Actor *a) { return threat(a, HostGuardAssessThreat); }
unsigned patrolBoss(Actor *a) { return threat(a, HostPatrolBoss); }
unsigned bossStartSearch(Actor *a) { return threat(a, HostBossStartSearch); }
unsigned bossWatchTarget(Actor *a) { return threat(a, HostBossWatchTarget); }
unsigned bossAssessThreat(Actor *a) { return threat(a, HostBossAssessThreat); }
static_assert(__builtin_offsetof(Actor, commandCounter) == 1320);
static_assert(__builtin_offsetof(Actor, obstacleTimer) == 1284);
static_assert(__builtin_offsetof(Actor, routeStep) == 1288);
unsigned guardWatchTarget(Actor *a) { return threat(a, HostGuardWatchTarget); }
unsigned bossSearchArea(Actor *a) { return threat(a, HostBossSearchArea); }
unsigned guardSearchArea(Actor *a) { return threat(a, HostGuardSearchArea); }

static_assert(__builtin_offsetof(Actor, enemyScripts) == 1236);
static_assert(__builtin_offsetof(Actor, scriptFlags) == 1248);
static_assert(__builtin_offsetof(Actor, routeHeading) == 1252);
int turnInput(Actor *actor, float heading) {
    return request(HostEnemyTurnInput, (unsigned)actor, __builtin_bit_cast(unsigned, heading));
}
void startEnemyCommand(Actor *actor) {
    request(HostEnemyStartCommand, (unsigned)actor, (unsigned)&stageActors.scriptSignal);
}

static_assert(__builtin_offsetof(StageActors, scriptSignal) == 0x294);
unsigned enemyLayerMap();
unsigned fallMap();
static unsigned patrolInput(Actor *actor, Service service, bool civilian) {
    unsigned sound = 0;
    unsigned context[]{(unsigned)currentStage, activeEnemyVolumes, (unsigned)itemManager, renderFrame,
                       traceIndex(), (unsigned)&stageActors, gameFlags & Timing50Hz,
                       (unsigned)modelResources, (unsigned)modelFiles, (unsigned)&sound,
                       enemyLayerMap(), fallMap(), missionFlags, (unsigned)playerActors[0],
                       (unsigned)frameTimers[UnpausedFrames]};
    unsigned input = request(service, (unsigned)actor, (unsigned)context, civilian);
    if (sound) {
        if (civilian) playActorVoice(actor, 0);
        else playActorSound(sound, actor);
    }
    return input;
}
unsigned playEnemyScript(Actor *actor) { return patrolInput(actor, HostEnemyScript, false); }
unsigned patrolGuard(Actor *actor) { return patrolInput(actor, HostEnemyPatrol, false); }
unsigned wanderCivilian(Actor *actor) { return patrolInput(actor, HostEnemyPatrol, true); }

#include "stage_props.h"
static_assert(__builtin_offsetof(Actor, group) == 26);
static_assert(__builtin_offsetof(Actor, enemyVariant) == 1300);
static_assert(__builtin_offsetof(Actor, hitFlags) == 1336);
static_assert(__builtin_offsetof(Actor, conversation.gesture) == 1770);
static_assert(__builtin_offsetof(Actor, conversation.pause) == 1784);
static_assert(__builtin_offsetof(Actor, conversation.frame) == 1806);
static_assert(__builtin_offsetof(Actor, conversation.visibleFrames) == 1824);
static_assert(__builtin_offsetof(StageActors, hitFlags) == 0x290);
static_assert(__builtin_offsetof(StageActors, dialogueStarted) == 0x2c8);

static unsigned dialogue(Actor *actor, Service service, bool interrupt) {
    unsigned context[]{(unsigned)currentStage, stageLayout, (unsigned)stageEventIndex,
                       (unsigned)&stageActors, renderFrame, traceIndex(), gameFlags & Timing50Hz,
                       (unsigned)modelResources, (unsigned)modelFiles};
    unsigned sound = request(service, (unsigned)actor, (unsigned)context, interrupt);
    if (sound) playActorSound(sound, actor);
    return 0;
}
unsigned playGuardDialogue(Actor *a) { return dialogue(a, HostGuardDialogue, false); }
unsigned interruptGuardDialogue(Actor *a) { return dialogue(a, HostGuardDialogue, true); }
unsigned playSceneryDialogue(Actor *a) { return dialogue(a, HostSceneryDialogue, false); }
unsigned interruptSceneryDialogue(Actor *a) { return dialogue(a, HostSceneryDialogue, true); }
unsigned idleStageGuard(Actor *a) { return dialogue(a, HostIdleStageGuard, false); }
unsigned interruptIdleGuard(Actor *a) { return dialogue(a, HostIdleStageGuard, true); }

static_assert(__builtin_offsetof(Actor, recoveryFrames) == 1332);
static unsigned investigate(Actor *actor, unsigned reason) {
    unsigned context[]{stageActors.alertLevel, renderFrame, traceIndex(), gameFlags & Timing50Hz};
    return request(HostEnemyInvestigate, (unsigned)actor, reason, (unsigned)context);
}
unsigned investigateObject(Actor *actor) { return investigate(actor, FoundObject); }
unsigned returnToRoutePoint(Actor *actor) { return investigate(actor, ReturnToPoint); }
unsigned investigateFallen(Actor *actor) { return investigate(actor, FoundFallen); }
unsigned followEnemyTarget(Actor *actor) { return investigate(actor, FollowingTarget); }

static_assert(sizeof(TacticWeights) == 20 && sizeof(RangeTactics) == 60);
static_assert(__builtin_offsetof(Actor, lostTargetFrames) == 1340);
int rollTactic(TacticWeights *table) { return request(HostRollTactic, (unsigned)table); }
int selectRangeTactic(Actor *a, RangeTactics *table, float nearRange, float farRange) {
    return request(HostRangeTactic, (unsigned)a, (unsigned)table, __builtin_bit_cast(unsigned, nearRange),
                   __builtin_bit_cast(unsigned, farRange));
}
void startEnemyTactic(Actor *a, int tactic, int frames) {
    request(HostStartTactic, (unsigned)a, tactic, frames, gameFlags & Timing50Hz);
}
int respondToTargetAim(Actor *a, float range, short timeout, int options) {
    unsigned context[]{gameFlags & Timing50Hz, (unsigned)heldButtons, (unsigned)options,
                       (unsigned)frameTimers[UnpausedFrames], missionFlags & SceneRunning, (unsigned)standByAction};
    int input = request(HostReactToAim, (unsigned)a, __builtin_bit_cast(unsigned, range), timeout, (unsigned)context);
    if (input == -1) playActorVoice(a, 2);
    return input;
}
static unsigned reaction(Actor *a, unsigned reason) {
    unsigned context[]{stageActors.alertLevel, gameFlags & Timing50Hz, (unsigned)itemManager,
                       (unsigned)modelResources, (unsigned)modelFiles};
    return request(HostEnemyReaction, (unsigned)a, reason, (unsigned)context);
}
unsigned reactToItemEffect(Actor *a) { return reaction(a, ReactingToItem); }
unsigned reactToLight(Actor *a) { return reaction(a, ReactingToLight); }

static unsigned pursue(Actor *a, bool boss, int allowJump, float range) {
    unsigned context[]{boss, (unsigned)allowJump, gameFlags & Timing50Hz};
    unsigned input = request(HostEnemyPursuit, (unsigned)a, __builtin_bit_cast(unsigned, range), (unsigned)context);
    if (input == 0x10000) {
        useEnemyItem(a);
        return request(HostEnemyPursuit, (unsigned)a, 0, 0, 1);
    }
    if (input == 0x20000) {
        bool visible = canSeeActor(&a->targetDistance, a, a->enemyTarget, 0);
        return request(HostEnemyPursuit, (unsigned)a, 0, 0, 2 + visible);
    }
    return input;
}
int useWatchmanShuriken(Actor *actor, unsigned tick);
unsigned fightGuard(Actor *actor) {
    struct {
        unsigned pal, held, options, frame, scene, standby, mission, events;
        unsigned sound, voice;
        float pursuit;
        unsigned jump, boss, shuriken;
    } call{gameFlags & Timing50Hz, (unsigned)heldButtons, 3,
           (unsigned)frameTimers[UnpausedFrames], missionFlags & SceneRunning,
           (unsigned)standByAction, missionFlags, (unsigned)stageActors.playerEventFlags};
    unsigned id = actor->enemyId;
    if (id == 45 && request(HostGuardFight, (unsigned)actor, id, (unsigned)&call, 2)) return 0;
    unsigned buttons = request(HostGuardFight, (unsigned)actor, id, (unsigned)&call, canEngageTarget(actor));
    if (call.shuriken) useWatchmanShuriken(actor, call.frame);
    if (call.sound) playActorSound(call.sound, actor);
    if (call.voice) playActorVoice(actor, call.voice);
    if (call.pursuit) return pursue(actor, call.boss, call.jump, call.pursuit);
    return buttons;
}

unsigned fightBoss(Actor *actor) {
    struct {
        unsigned pal, held, options, frame, scene, standby, mission, events;
        unsigned sound, voice;
        float pursuit;
        unsigned jump, boss, item;
        unsigned stage, split, pending;
    } call{gameFlags & Timing50Hz, (unsigned)heldButtons, 3,
           (unsigned)frameTimers[UnpausedFrames], missionFlags & SceneRunning,
           (unsigned)standByAction, missionFlags, (unsigned)stageActors.playerEventFlags,
           0, 0, 0, 0, 1, 0, (unsigned)currentStage, gameFlags & SplitScreen,
           (unsigned)&pendingDefeatSource};
    unsigned id = actor->enemyId;
    auto run = [&](unsigned step) {
        return request(HostBossFight, (unsigned)actor, id, (unsigned)&call, step);
    };
    unsigned check = run(0);
    if (!check || (check == 1 && !canEngageTarget(actor))) return 0;
    unsigned buttons = run(1);
    if (call.voice) playActorVoice(actor, call.voice);
    if (call.pursuit) return pursue(actor, true, call.jump, call.pursuit);
    if (call.item) {
        if (call.item & 0x100) finishActorAction(actor, 69);
        run(2);
        useEnemyItem(actor);
        run(3);
    }
    return buttons;
}

unsigned pursueAsBoss(Actor *a, int jump, float range) { return pursue(a, true, jump, range); }
unsigned pursueAsGuard(Actor *a, int jump, float range) { return pursue(a, false, jump, range); }

static_assert(__builtin_offsetof(StageActors, nearbyEnemies) == 0x200);
static_assert(__builtin_offsetof(StageActors, voiceCooldowns) == 0x2b0);
void playActorCue(Actor *, unsigned);
static unsigned civilianInput(Actor *a, Service service) {
    unsigned response[3]{};
    unsigned context[]{(unsigned)&stageActors, gameFlags & Timing50Hz};
    unsigned input = request(service, (unsigned)a, (unsigned)context, (unsigned)response);
    for (int i = 0; i < 2; ++i) {
        if (response[i] != 0xffff) playActorCue(a, response[i]);
    }
    if (response[2]) {
        bool visible = canSeeActor(&a->targetDistance, a, a->enemyTarget, 0);
        request(service, (unsigned)a, 0, 0, 1 + visible);
    }
    return input;
}
unsigned startCivilianSearch(Actor *a) { return civilianInput(a, HostCivilianStart); }
unsigned watchCivilianTarget(Actor *a) { return civilianInput(a, HostCivilianWatch); }
unsigned searchCivilianArea(Actor *a) { return civilianInput(a, HostCivilianSearch); }
unsigned checkCivilianThreat(Actor *a) { return civilianInput(a, HostCivilianThreat); }
unsigned fleeCivilianTarget(Actor *a) { return civilianInput(a, HostCivilianFlee); }
