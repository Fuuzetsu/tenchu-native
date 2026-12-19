// The roster and character-specific actions still refer to original tasks.
#include "host.h"
#include "body_list.h"
#include "doors.h"
#include "enemy_behavior.h"
#include "gero.h"
#include "screen.h"

int (*selectEnemyLayer)(const Vec4 *, int);
int enemyAreaLayer(const Vec4 *p, int layer) {
    return selectEnemyLayer ? selectEnemyLayer(p, layer) : layer;
}
int stage2EnemyLayer(const Vec4 *p, int layer) {
    return request(HostEnemyLayer, 2, (unsigned)p, layer);
}
int stage9EnemyLayer(const Vec4 *p, int layer) {
    return request(HostEnemyLayer, 9, (unsigned)p, layer);
}

Actor *nearbyFallen[64];
float fallenDistance[64];

int registerFallenActor(Actor *actor) {
    return request(HostAddFallen, (unsigned)actor);
}
void unregisterFallenActor(Actor *actor) {
    request(HostRemoveFallen, (unsigned)actor);
}
void resetFallenActors() {
    request(HostClearFallen);
}
int findFallenActors(Actor ***actors, float **distances, Actor *center, float squared) {
    int count = request(HostFindFallen, (unsigned)nearbyFallen, (unsigned)fallenDistance,
                        (unsigned)&center->position, __builtin_bit_cast(unsigned, squared));
    if (count < 0) return 0;
    *actors = nearbyFallen;
    *distances = fallenDistance;
    return count;
}

int enemyInRange(Actor *actor, float limit, int includeAlert) {
    unsigned flags = (actor->enemyMode ? 1 : 0) | (actor->alertState ? 2 : 0);
    return request(HostEnemyRange, (unsigned)actor->playerDistance, __builtin_bit_cast(unsigned, limit),
                   flags, includeAlert);
}

int updateEnemyArea(Actor *actor) {
    int active = areaIsActive(&actor->stagePosition, &actor->areaLayer);
    struct {
        unsigned flags, combat;
        short category, grace;
        unsigned short alert, visible;
    } area = {actor->flags, actor->combatFlags, actor->category, actor->areaGrace, actor->alertState, 0};
    unsigned action = request(HostEnemyArea, (unsigned)&area, active);
    actor->areaGrace = area.grace;
    switch (action & 7) {
    case 1: registerActor(actor); break;
    case 2: unregisterActor(actor); break;
    case 3: registerFallenActor(actor); break;
    case 4: unregisterFallenActor(actor); break;
    }
    actor->flags = area.flags;
    actor->combatFlags = area.combat;
    if (action & 8) exitEnemyAction(actor);
    return area.visible;
}

void drawEnemy(void *task) {
    auto *actor = (Actor *)task;
    if (!updateEnemyArea(actor)) return;
    if (currentStage != 3 && gameplaySuspended()) return;
    if (enemyInRange(actor, 3500.0f, 0)) drawActorModel(&actor->lighting, 3);
}

unsigned chooseEnemyInput(Actor *actor) {
    struct {
        unsigned combat, enemy, script, queued, mission, render;
        unsigned short alert;
        short history, recovery;
        unsigned short phase, route, command;
        int model, animation;
        unsigned char action94, player, second, showWeapon;
    } state = {
        actor->combatFlags, actor->enemyFlags, actor->scriptFlags, actor->queuedInput,
        missionFlags, actor->lighting.renderFlags, actor->alertState, actor->alertHistory,
        actor->recoveryFrames, actor->behaviorPhase, actor->scriptIndex, actor->commandIndex,
        actor->lighting.modelId, actor->animation,
    };
    static_assert(sizeof(state) == 48);
    if (actor->alertState == 8) {
        if (actor->combatFlags & AlertStance) {
            state.action94 = actor->flags9c && actor->animations[224].offset != 25 &&
                             actor->enemyTarget == playerActors[0];
        } else {
            state.player = playerActors[0] && eventEligibility(playerActors[0]) != 2;
            state.second = (gameFlags & SplitScreen) && playerActors[1] &&
                           eventEligibility(playerActors[1]) != 2;
        }
    }
    int choice = request(HostEnemyChoice, (unsigned)&state);
    actor->combatFlags = state.combat;
    actor->enemyFlags = state.enemy;
    actor->scriptFlags = state.script;
    actor->queuedInput = state.queued;
    actor->alertHistory = state.history;
    actor->recoveryFrames = state.recovery;
    actor->behaviorPhase = state.phase;
    actor->scriptIndex = state.route;
    actor->commandIndex = state.command;
    if (state.showWeapon) setAttachmentVisibility(&actor->lighting, 1, 0);
    auto &actions = enemyResponses[actor->enemyId];
    switch (choice) {
    case 1: return actions.patrol(actor);
    case 2: return actions.startSearch(actor);
    case 3: return actions.watchTarget(actor);
    case 4: return actions.searchArea(actor);
    case 5: return actions.assessThreat(actor);
    case 6: return actions.combat(actor);
    case 7: return returnToRoutePoint(actor);
    case 8: return investigateFallen(actor);
    case 9: return investigateObject(actor);
    case 10: return followEnemyTarget(actor);
    case 11: return reactToItemEffect(actor);
    case 12: return reactToLight(actor);
    case 13: return playEnemyScript(actor);
    default: return choice;
    }
}

void updateEnemyInput(Actor *actor) { actor->buttons = chooseEnemyInput(actor); }
void advanceEnemy(Actor *actor) { actor->buttons = Up; }
void holdEnemy(Actor *actor) { actor->buttons = 0; }

void chooseEnemyClashInput(Actor *actor) {
    struct {
        unsigned short phase, attempt, behavior, minimum, range;
        short follow, frame, reserved;
        int presses;
        unsigned buttons;
    } clash = {
        (unsigned short)actor->phase, actor->clashAttempt, actor->behaviorPhase,
        actor->type->clashMinPresses, actor->type->clashPressRange, actor->type->clashFollowFrame,
        actor->lighting.frame, 0, actor->clash.presses, actor->buttons
    };
    request(HostEnemyClash, (unsigned)&clash);
    actor->clashAttempt = clash.attempt;
    actor->behaviorPhase = clash.behavior;
    actor->clash.presses = clash.presses;
    actor->buttons = clash.buttons;
}

// Character animation, target turning and anchor callbacks still use Actor.
void geroAction(Actor *a) {
    struct {
        short phase, elapsed;
        int frame;
        unsigned flags, state, combat, render;
    } pose = {a->phase, a->phaseFrame, a->lighting.frame, a->flags, a->stateFlags,
              a->combatFlags, a->lighting.renderFlags};
    unsigned calls = request(HostActorPoison, (unsigned)&pose);
    a->phase = pose.phase;
    a->phaseFrame = pose.elapsed;
    a->flags = pose.flags;
    a->stateFlags = pose.state;
    a->combatFlags = pose.combat;
    a->lighting.renderFlags = pose.render;
    if (calls & 1) {
        setActorAnchors(a, 0);
        playActorAnimation(a, 117, 10);
    }
    if (calls & 2) playActorAnimation(a, 118, 6);
    if (calls & 4) turnTowardTarget(a);
    if (calls & 8) createGeroContact(a, 8, 0);
    if (calls & 16) playActorAnimation(a, 119, 6);
    if (calls & 32) {
        releaseHorizontalAnchors(a);
        finishActorAction(a, 23);
    }
}

#include "actor_events.h"
unsigned fallMap();
unsigned enemyLayerMap();
static_assert(__builtin_offsetof(Actor, retreatState) == 1374);
static_assert(__builtin_offsetof(Actor, retreatFrame) == 1372);
static_assert(__builtin_offsetof(Actor, blockedFrames) == 1330);
static_assert(__builtin_offsetof(Actor, areaLayer) == 1348);

int hitPlayerBody(Actor *a) { return request(HostEnemyContact, (unsigned)a); }
void movePointForward(Vec4 *point, float heading, float distance) {
    request(HostEnemyAdvancePoint, (unsigned)point, __builtin_bit_cast(unsigned, heading),
            __builtin_bit_cast(unsigned, distance));
}
void turnTowardTargetAtRate(Actor *a, float rate) {
    request(HostEnemyTrackSpeed, (unsigned)a, __builtin_bit_cast(unsigned, rate), gameFlags & Timing50Hz);
}
unsigned targetAttackMask(Actor *a) { return request(HostEnemyMask, (unsigned)a); }
int waitOnRestrictedGround(Actor *a) { return request(HostEnemyWait, (unsigned)a, gameFlags & Timing50Hz); }
void turnAwayFromTarget(Actor *a) { request(HostEnemyTurnAway, (unsigned)a, gameFlags & Timing50Hz); }
int glancingContact(Actor *a) { return request(HostEnemyGlance, (unsigned)a); }
int rankNearbyEnemy(Actor *a) { return request(HostEnemyRank, (unsigned)a, (unsigned)stageActors.nearbyEnemies); }
float floorHeightAhead(Actor *a, float distance) {
    return __builtin_bit_cast(float, request(HostEnemyHeight, (unsigned)a, __builtin_bit_cast(unsigned, distance)));
}
int fallZoneAhead(Actor *a, float distance) {
    return request(HostEnemyPit, (unsigned)a, __builtin_bit_cast(unsigned, distance), enemyLayerMap(), fallMap());
}
unsigned retreatFromTarget(Actor *a) { return request(HostEnemyRetreat, (unsigned)a, gameFlags & Timing50Hz); }
unsigned tryLowHealthRetreat(Actor *a) {
    unsigned result = request(HostEnemyRetreat, (unsigned)a, gameFlags & Timing50Hz, 1, missionFlags);
    if (result >> 16) playActorSound(result >> 16, a);
    return result & 0xffff;
}

#include "fire_breath.h"
#include "gatotu.h"
#include "kim_to.h"
#include "oni_effect.h"
#include "poison_effect.h"
#include "save.h"

static_assert(__builtin_offsetof(KimTo, stop) == 54);
static_assert(__builtin_offsetof(PoisonCloud, life) == 3112);
static_assert(__builtin_offsetof(Gatotu, phase) == 48);
static_assert(__builtin_offsetof(OniAura, enabled) == 548);
void exitEnemyAction(Actor *actor) {
    struct {
        OniAura *auras[2];
        Gatotu *charges[2];
        FireBreathManager *breath;
        unsigned *locks;
        int music;
    } scene{{oniAuras[0], oniAuras[1]}, {gatotuSlots[0], gatotuSlots[1]}, fireBreaths,
            &controlLocks, gameSave.data.musicVolume};
    if (request(HostEnemyExit, (unsigned)actor, actor->type->character, (unsigned)&scene))
        unregisterActor(&actor->attackBody);
}

#include "model_draw.h"
static_assert(__builtin_offsetof(Actor, commandId) == 1244);
static_assert(__builtin_offsetof(Actor, enemyMode) == 1302);
static_assert(__builtin_offsetof(StageActors, groupActive) == 0x2d4);

void rememberEnemyTarget(Actor *actor) { request(HostRememberTarget, (unsigned)actor); }
void playEnemyAmbient(Actor *actor) {
    unsigned sound = request(HostEnemyAmbient, (unsigned)actor, renderFrame);
    if (sound) playActorSound(sound, actor);
}
int checkEnemyNoise(Actor *actor) {
    unsigned result = request(HostEnemyHear, (unsigned)actor, (unsigned)&stageActors, gameFlags & Timing50Hz);
    if (result == 2) playActorVoice(actor, 0);
    return result != 0;
}
int facingTarget(Actor *actor, float limit) {
    return request(HostEnemyFacing, (unsigned)actor, __builtin_bit_cast(unsigned, limit));
}
void aimAtTarget(Actor *actor, const Vec4 *point) {
    request(HostEnemyAim, (unsigned)actor, (unsigned)point, enemyMode);
}

#include "stage_props.h"
static_assert(__builtin_offsetof(Actor, behaviorInput) == 1292);
static_assert(__builtin_offsetof(Actor, homePosition) == 712);
static_assert(__builtin_offsetof(Actor, homeRadiusSquared) == 1256);
static_assert(__builtin_offsetof(Actor, bag.slots) == 1864);

void switchEnemyBehavior(Actor *a, int type, int id) {
    unsigned context[]{(unsigned)actorTypes, (unsigned)currentStage, stageLayout};
    request(HostEnemySwitch, (unsigned)a, type, id, (unsigned)context);
}
unsigned jumpIntoCombat(Actor *a) {
    unsigned buttons = request(HostEnemyJumpCombat, (unsigned)a, currentStage, stageLayout);
    if (buttons) playActorSound(3461, a);
    return buttons;
}
int turnToFaceTarget(Actor *a, float limit) {
    return request(HostEnemyFace, (unsigned)a, gameFlags & Timing50Hz, __builtin_bit_cast(unsigned, limit));
}
static int attempt(Actor *a, Service op) {
    unsigned result = request(op, (unsigned)a, gameFlags & Timing50Hz, (unsigned)stageActors.nearbyEnemies);
    if (result & 2) {
        useEnemyItem(a);
        if (op == HostEnemyEngage) request(op, (unsigned)a, gameFlags & Timing50Hz);
    }
    return result & 1;
}
void tryEnemyItemAtRange(Actor *a) { attempt(a, HostEnemyRangedItem); }
int holdEnemyPosition(Actor *a) { return attempt(a, HostEnemyHold); }
int canEngageTarget(Actor *a) { return attempt(a, HostEnemyEngage); }

#include "model.h"
#include "projection.h"

void resetDefeatSource(Actor *actor) {
    request(HostResetDefeatSource, (unsigned)actor, (unsigned)modelResources, (unsigned)modelFiles);
}
void reviveEnemy(Actor *actor) {
    request(HostReviveEnemy, (unsigned)actor);
    reattachActor(actor);
    request(HostReviveEnemy, (unsigned)actor, (unsigned)modelResources, (unsigned)modelFiles, 1);
}
int playDefeatResponse(Actor *actor, int delay) {
    if (!actor->behaviorPhase) startDefeatShot(playerActors[0], actor, 49, 23);
    unsigned context[]{(unsigned)modelResources, (unsigned)modelFiles, (unsigned)&projection,
                       (unsigned)playerActors[0], (unsigned)&pendingDefeatSource};
    if (request(HostDefeatResponse, (unsigned)actor, (unsigned)context, delay)) exitEnemyAction(actor);
    return 0;
}
