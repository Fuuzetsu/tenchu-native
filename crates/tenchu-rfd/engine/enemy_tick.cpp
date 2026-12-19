// The actor's type selects several callbacks that still use the stage ABI.
#include "host.h"
#include "actor_commands.h"
#include "actor_events.h"
#include "input.h"
#include "enemy.h"
#include "enemy_playback.h"
#include "model_draw.h"
#include "model_frame.h"
#include "scene_actor.h"
#include "screen.h"
#include "skill_demo.h"
#include "stage_control.h"
#include "stage_collision.h"

void runActorActions(Actor *);
unsigned changeCallbacks();
static_assert(__builtin_offsetof(Actor, hoverGround) == 1312);
static_assert(__builtin_offsetof(Actor, unusedCountdown) == 1328);

static void tick(Actor *actor, bool remote, bool redraw) {
    struct {
        unsigned players[2] = {(unsigned)playerActors[0], (unsigned)playerActors[1]};
        unsigned stage = (unsigned)&stageActors, mission = (unsigned)&missionFlags, locks = (unsigned)&controlLocks;
        unsigned frame = renderFrame, demo = (unsigned)&demoFlags, shutdown = (unsigned)enemyShutdown;
        unsigned split = gameFlags & SplitScreen, pal = gameFlags & Timing50Hz;
        int level = currentStage, mode = enemyMode;
        unsigned manual[3] = {heldButtons[1], recentButtons[1], pressedButtons[1]};
        unsigned playback = remotePlayback || jointPlayback, cloud = changeCallbacks();
        unsigned guest, draw, reaction = 0;
        unsigned types = (unsigned)actorTypes, status = (unsigned)playerStatus;
        unsigned index = (unsigned)&((CollisionWork *)spriteBuffer)->best[0].index;
    } scene;
    scene.guest = remote;
    scene.draw = redraw;
    static_assert(sizeof(scene) == 92);
    unsigned command = 0, reply = 0;
    for (;;) {
        command = request(HostEnemyTick, (unsigned)actor, (unsigned)&scene, command, reply);
        switch (command) {
        case 0: return;
        case 1: reply = removeEnemy(actor); break;
        case 2:
            if (!redraw) updateActorLights(actor);
            if (!updateEnemyArea(actor)) return;
            break;
        case 3: updateActorTimers(actor); break;
        case 4: reply = checkStageResponse(actor); break;
        case 5: reply = checkActorDamage(actor); break;
        case 6: reply = checkActorEffect(actor); break;
        case 7: reply = checkItemContact(actor); break;
        case 8: exitEnemyAction(actor); break;
        case 9: readActorInput(actor, 1); break;
        case 10: actor->behavior(actor); break;
        case 11: playActorVoice(actor, 0); break;
        case 12: runActorActions(actor); break;
        case 13: playEnemyAmbient(actor); break;
        case 14: updateFallingActor(actor); break;
        case 15: moveOnTerrain(actor); break;
        case 16:
            selectEnemyTarget(actor);
            reply = canSeeActor(&actor->targetDistance, actor, actor->enemyTarget,
                                actor->combatFlags & TargetVisible);
            break;
        case 17:
            if (drawActorModel(&actor->lighting, 3) != -1 && remote) {
                int effect = enemyFrames[actor->actorIndex][playbackFrame].attachment;
                if (effect & 0x8000) queueRemoteEffect(&actor->lighting, effect & 0x7fff);
            }
            break;
        case 18: playEnemyFrame(actor, actor->actorIndex); break;
        case 19: updateActorAnimation(actor); break;
        default: fail("Invalid enemy tick", command);
        }
    }
}

void runEnemy(void *task) { tick((Actor *)task, false, false); }
void drawEnemy(void *task) { tick((Actor *)task, false, true); }
void runRemoteEnemy(void *task) { tick((Actor *)task, true, false); }
void drawRemoteEnemy(void *task) { tick((Actor *)task, true, true); }
