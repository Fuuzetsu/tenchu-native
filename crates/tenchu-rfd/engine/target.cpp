#include "host.h"
#include "combo.h"
#include "attack_selection.h"
#include "three_hit.h"
#include "bs10_actions.h"
#include "weapon_wave.h"
#include "settings.h"
#include "actor_fall.h"
#include "attack_target.h"
#include "body_list.h"
#include "character.h"
#include "enemy.h"
#include "item_use.h"
#include "knockdown.h"
#include "save.h"
#include "screen.h"
#include "stealth.h"

namespace {
unsigned bits(float value) { return __builtin_bit_cast(unsigned, value); }
}

float headingFromOffset(float x, float z) {
    return __builtin_bit_cast(float, request(HostOffsetHeading, bits(x), bits(z)));
}
float headingTo(float x, float z, float fromX, float fromZ) {
    return headingFromOffset(x - fromX, z - fromZ);
}

void turnAimNegative(Actor *a) { request(HostStepAim, (unsigned)a, 0, (unsigned)idleActor); }
void turnAimPositive(Actor *a) { request(HostStepAim, (unsigned)a, 1, (unsigned)idleActor); }
int turnToAim(Actor *a) {
    return request(HostStartAim, (unsigned)a, (unsigned)turnAimNegative, (unsigned)turnAimPositive);
}
void approachEnemyHeading(Actor *a, float limit) {
    request(HostAimEnemy, (unsigned)a, (unsigned)a->enemyTarget, bits(limit), gameFlags & Timing50Hz);
}
Actor *findGetUpTarget(Actor *a) {
    return (Actor *)request(HostGetUpTarget, (unsigned)a, currentStage);
}
void faceGetUpTarget(Actor *a, Actor *target, float step) {
    request(HostFaceTarget, (unsigned)a, (unsigned)target, bits(step), gameFlags & Timing50Hz);
}
void updatePlayerLockOn(Actor *a) {
    request(HostUpdateLock, (unsigned)a, currentStage, stageActors.alertLevel);
}
int turnToLockTarget(Actor *a, float rate) {
    return request(HostTurnLock, (unsigned)a, bits(rate), gameFlags & Timing50Hz);
}
int aimAtLockTarget(Actor *a, float tolerance, float *heading, const Vec4 *origin) {
    return request(HostWarpAim, (unsigned)a, bits(tolerance), (unsigned)heading, (unsigned)origin);
}

void turnAttackPositive(Actor *a) {
    request(HostTurnAttack, (unsigned)a, 1, gameFlags & Timing50Hz, (unsigned)idleActor);
}
void turnAttackNegative(Actor *a) {
    request(HostTurnAttack, (unsigned)a, 0, gameFlags & Timing50Hz, (unsigned)idleActor);
}
void turnTowardStick(Actor *a, float limit) {
    request(HostStickTurn, (unsigned)a, bits(limit));
}
void checkAttackContact(Actor *a) { request(HostAttackContact, (unsigned)a); }
CollisionBody *findAttackTarget(Actor *a) {
    return (CollisionBody *)request(HostAttackTarget, (unsigned)a, currentStage);
}
void aimPlayerAttack(Actor *a) {
    request(HostAttackTarget, (unsigned)a, currentStage,
            (unsigned)turnAttackNegative, (unsigned)turnAttackPositive);
}

Actor *tryAirStealthAttack(Actor *a) {
    if (!request(HostAirAttack, (unsigned)a, currentStage, gameSave.data.settings[0],
                 gameFlags & SplitScreen)) return nullptr;
    return tryStealthAttack(a, (Actor **)actorBodies, actorBodyCount);
}
int proneTargetAhead(Actor *a) { return request(HostProneAttack, (unsigned)a); }
int tryJumpAttack(Actor *a) {
    return isPlayerActor(a) && (tryAirStealthAttack(a) || request(HostProneAttack, (unsigned)a, 1));
}

static_assert(__builtin_offsetof(Actor, attack.target) == 1744);
static_assert(__builtin_offsetof(Actor, turnGoal) == 860);
static_assert(__builtin_offsetof(Actor, lockPhase) == 932);
static_assert(__builtin_offsetof(Actor, lockTarget) == 1156);
static_assert(__builtin_offsetof(Actor, stickHeading) == 836);
static_assert(__builtin_offsetof(Actor, contact) == 140);
static_assert(__builtin_offsetof(Actor, postAction) == 784);

static_assert(__builtin_offsetof(Actor, queuedInput) == 1196 && __builtin_offsetof(Actor, attack.followup) == 1805);
static_assert(__builtin_offsetof(Actor, lastStickHeading) == 928);
static int chainInput(Service op, Actor *actor) {
    return request(op, (unsigned)actor, (unsigned)idleActor);
}
int tryChainMovement(Actor *actor) { return chainInput(HostChainMovement, actor); }
int tryChainAction(Actor *actor) { return chainInput(HostChainAction, actor); }
int tryChainButtons(Actor *actor) { return chainInput(HostChainButtons, actor); }
int tryQueuedChain(Actor *actor) { return chainInput(HostChainQueued, actor); }
void readQueuedChain(Actor *actor) { chainInput(HostReadQueuedChain, actor); }
void readChainButtons(Actor *actor) { chainInput(HostReadChainButtons, actor); }
void pollChainButtons(Actor *actor) { tryChainButtons(actor); }
void pollChainAction(Actor *actor) { tryChainAction(actor); }

int attackStickBeyond(Actor *actor, float angle) {
    return request(HostAttackStick, (unsigned)actor, bits(angle));
}
int useDirectionalAttack(Actor *actor) {
    return request(HostDirectionalAttack, (unsigned)actor, releaseLanguage == Japanese);
}
int useReverseAttack(Actor *actor) { return request(HostReverseAttack, (unsigned)actor); }

static void chooseStrike(Actor *actor, ActorAction normal, ActorAction alternate,
                         ActorAction fifth = nullptr, ActorAction directional = nullptr, bool first = false) {
    const ActorAction actions[]{normal, alternate, fifth, directional};
    if (request(HostSelectStrike, (unsigned)actor, (unsigned)actions, releaseLanguage == Japanese, first))
        actor->updateAction(actor);
}
void selectBs02Special(Actor *a) { chooseStrike(a, bs02Special, alternateCombo); }
void selectBs02Combo(Actor *a) { chooseStrike(a, bs02Combo, alternateCombo); }
void selectBs02Attack58(Actor *a) { chooseStrike(a, bs02Attack58, alternateDoubleStrike); }
void selectBs05Attack58(Actor *a) { chooseStrike(a, weaponWaveAction, alternateDoubleStrike); }
void selectBs05Special(Actor *a) { chooseStrike(a, bs05Strike, alternateCombo); }
void selectBs05Attack59(Actor *a) { chooseStrike(a, bs05Strike, alternateSingleStrike); }
void selectBs06Attack58(Actor *a) { chooseStrike(a, bs06Attack58, alternateDoubleStrike); }
void selectBs06Special(Actor *a) { chooseStrike(a, bs06Special, alternateCombo); }
void selectBs06AirAttack(Actor *a) { chooseStrike(a, bs06AirAttack, airAttack); }
void selectBs18Attack58(Actor *a) { chooseStrike(a, bs18Attack58, alternateDoubleStrike); }
void selectBs18Grab(Actor *a) { chooseStrike(a, bs18Grab, standardEnemyGrab); }
void selectBs18Combo(Actor *a) { chooseStrike(a, bs18Combo, alternateCombo); }
void selectBs18Attack59(Actor *a) { chooseStrike(a, bs18Attack59, alternateSingleStrike); }
void selectBs08Attack59(Actor *a) { chooseStrike(a, bs08Attack59, alternateSingleStrike); }
void selectBs08Special(Actor *a) { chooseStrike(a, bs08Special, alternateCombo); }
void selectBs10Attack59(Actor *a) { chooseStrike(a, bs10Attack59, alternateSingleStrike); }
void selectBs19Attack59(Actor *a) { chooseStrike(a, bs19Attack59, alternateSingleStrike); }
void selectBs19Attack58(Actor *a) { chooseStrike(a, bs19Attack58, alternateDoubleStrike); }
void selectBs19Combo(Actor *a) { chooseStrike(a, bs19Combo, alternateCombo); }
void selectBs21Grab(Actor *a) { chooseStrike(a, bs21Grab, standardEnemyGrab); }
void selectBs21Combo(Actor *a) { chooseStrike(a, bs21Combo, alternateCombo); }
void selectBs21Attack59(Actor *a) { chooseStrike(a, bs21Attack59, alternateSingleStrike); }
void selectBs21Attack58(Actor *a) { chooseStrike(a, bs21Attack58, alternateDoubleStrike); }
void selectBs22Grab(Actor *a) { chooseStrike(a, bs22Grab, standardEnemyGrab); }
void selectBs22Combo(Actor *a) { chooseStrike(a, bs22Combo, alternateCombo); }
void selectBs22Attack59(Actor *a) { chooseStrike(a, bs22Attack59, alternateSingleStrike); }
void selectBs22Attack58(Actor *a) { chooseStrike(a, bs22Attack58, alternateDoubleStrike); }
void selectEm04Special(Actor *a) { chooseStrike(a, em04Special, alternateCombo); }
void selectEm04Type98Combo(Actor *a) { chooseStrike(a, em04Type98Combo, alternateCombo); }
void selectEm04Type99Combo(Actor *a) { chooseStrike(a, em04Type99Combo, alternateCombo); }
void selectEm28Combo(Actor *a) { chooseStrike(a, em28Combo, alternateCombo); }
void selectEm23Combo(Actor *a) { chooseStrike(a, em23Combo, alternateCombo); }
void selectEm23Attack58(Actor *a) { chooseStrike(a, em23Attack58, alternateDoubleStrike); }
void selectEm23Special(Actor *a) { chooseStrike(a, em23Special, alternateCombo); }
void selectEm23Attack59(Actor *a) { chooseStrike(a, em23Attack59, alternateSingleStrike); }
void selectPlayerAttack58(Actor *a) { chooseStrike(a, playerAttack58, alternateDoubleStrike); }
void selectEnemyAttack58(Actor *a) { chooseStrike(a, enemyAttack58, alternateDoubleStrike); }
void selectEnemyAttack59(Actor *a) { chooseStrike(a, slidingStrike, alternateSingleStrike); }
void selectRikimaruSpecial(Actor *a) { chooseStrike(a, playerSpecial, selectRikimaruCombo); }
void selectProneStrike(Actor *a) { chooseStrike(a, proneStrike, alternateCombo); }
void selectAyameCombo(Actor *a) { chooseStrike(a, ayameCombo, alternateCombo); }
void selectAyameSpecial(Actor *a) { chooseStrike(a, playerSpecial, selectAyameCombo); }
void selectTesshuCombo(Actor *a) { chooseStrike(a, tesshuCombo, alternateCombo); }
void selectTesshuSpecial(Actor *a) { chooseStrike(a, playerSpecial, selectTesshuCombo); }
void tesshuAttack58(Actor *a) { chooseStrike(a, upperStraightCombo, alternateDoubleStrike); }
void tesshuAttack59(Actor *a) { chooseStrike(a, tesshuSlidingStrike, alternateSingleStrike); }
void selectBs01Combo(Actor *a) { chooseStrike(a, bs01Combo, alternateCombo, nullptr, bs01DirectionalAttack); }
void selectBs05Combo(Actor *a) { chooseStrike(a, bs05Combo, alternateCombo, nullptr, weaponWaveAction); }
void selectBs10Attack(Actor *a) { chooseStrike(a, bs08Combo, alternateCombo, nullptr, bs10Bow, true); }
void selectBs08Combo(Actor *a) { chooseStrike(a, bs08Combo, alternateCombo, nullptr, bs08DirectionalAttack); }
void selectBs01Attack58(Actor *a) { chooseStrike(a, nullptr, alternateDoubleStrike); }
void selectRikimaruCombo(Actor *a) { chooseStrike(a, rikimaruCombo, alternateCombo, rikimaruComboWithWeapon5); }
void selectPlayerAttack59(Actor *a) { chooseStrike(a, slidingStrike, alternateSingleStrike, slidingStrikeWithWeapon5); }

int tryPlayerChainAction(Actor *actor) { return chainInput(HostPlayerChainAction, actor); }
void readPlayerChainAction(Actor *actor) { tryPlayerChainAction(actor); }
