// Stage and passage controllers use different masks during camera changes.
#include "host.h"
#include "player_frame.h"
#include "actor_commands.h"
#include "camera_control.h"
#include "enemy.h"
#include "equipment.h"
#include "model_draw.h"
#include "model.h"
#include "model_pool.h"
#include "pause.h"
#include "revival.h"
#include "save.h"
#include "scene_actor.h"
#include "screen.h"
#include "stage_control.h"

bool readStagePad(Actor *actor, bool crawl) {
    const unsigned id = actor->playerIndex;
    bool replay = false;
    bool manual = !crawl && gameSave.data.manualCamera[playerPort[id]];
    if (!crawl && onlineSessionActive()) {
        manual = false;
        if (controlLocks & (1 << id)) {
            if (playerFramesReady) {
                if (++playerReadIndex >= PlaybackFrames) playerReadIndex = 0;
                --playerFramesReady;
            }
            ++playerFrameSteps;
        } else if (isSessionHost()) {
            if (!remotePlayback) return false;
            replay = id == 1;
            ++playerFrameSteps;
        } else {
            replay = true;
        }
    }
    struct {
        unsigned buttons[3], axes;
        float heading;
        short speed;
        unsigned char manual, joint;
        unsigned locks;
        signed char *layout;
        int suppressed, camera, cut;
    } pad{{stickButtons[id], recentStickButtons[id], stickPressed[id]}, sticks[id].all,
          stickHeading[id], stickSpeed[id], (unsigned char)manual, (unsigned char)jointPlayback,
          controlLocks, replay ? nullptr : gameSave.data.controls[playerPort[id]],
          suppressMenuRepeat(), cameraState(id), cameraRegionChanged(id)};
    static_assert(sizeof(pad) == 44);
    if (request(HostStagePad, (unsigned)actor, (unsigned)&pad, crawl)) {
        pressedButtons[id] = 0;
        menuButtons[id] = 0;
    }
    return true;
}

static_assert(__builtin_offsetof(Actor, holdCameraHeading) == 1288);
static_assert(__builtin_offsetof(Actor, whiteButtonLatched) == 1244);
static_assert(__builtin_offsetof(Actor, stickCameraHeading) == 1204);
static_assert(__builtin_offsetof(Actor, buttonBWindow) == 846);
static_assert(__builtin_offsetof(Actor, ceilingStamina) == 1358);
static_assert(__builtin_offsetof(ActorType, impactDuration) == 94);

void rechargeActor(Actor *actor) {
    request(HostActorRecharge, (unsigned)actor, gameFlags & Timing50Hz);
}
void updateButtonB(Actor *actor) {
    request(HostButtonWindow, (unsigned)actor, gameFlags & Timing50Hz);
}
void updateEffectAction(Actor *actor) {
    request(HostActorEffectAction, (unsigned)actor, gameFlags & Timing50Hz);
}
int applyEnemyInput(Actor *actor) { return request(HostEnemyCommand, (unsigned)actor); }
void drainEquipmentHealth(Actor *actor) {
    unsigned meters[] = {(unsigned)playerStatus, (unsigned)healthBeforeChange, (unsigned)healthAfterChange};
    request(HostEquipmentDrain, (unsigned)actor, gameFlags & Timing50Hz, (unsigned)meters);
}
int checkActorItem(Actor *actor) { return checkItemContact(actor); }
int clearMovement(Actor *actor) { actor->movement = {}; return 0; }
int inEffectAction(Actor *actor) { return actor->action == 76 || actor->action == 77; }
void setActorTimer(Actor *actor, short frames) { actor->grabGrace = frames; }
void setDamageGrace(Actor *actor, short frames) { actor->damageGrace = frames; }
void resetGrabGrace(Actor *actor, short frames) {
    actor->grabGrace = frames;
    actor->effectPhase = 0;
}

void requestMode12Action(Actor *actor) {
    if (getGameMode() == 12) actor->requests |= 65;
}

static_assert(__builtin_offsetof(Actor, eventPhase) == 1904);
static_assert(__builtin_offsetof(Actor, viewHeight) == 872);

namespace {
enum Mode { Stage, Passage, Revive };

void playerTick(void *data, Mode mode, bool redraw) {
    auto *actor = (Actor *)data;
    unsigned id = actor->playerIndex;
    if (redraw && mode == Stage && onlineSessionActive() && jointPlayback && isSessionHost()) {
        if (!remotePlayback) return;
        if (id == 1) {
            actor->recentButtons = playerInputFrames[playerReadIndex].recent;
            recentButtons[id] = actor->recentButtons;
        } else {
            actor->recentButtons = remapButtons(recentStickButtons[id], id);
        }
        ++playerFrameSteps;
    }
    struct {
        unsigned mode, redraw, pal, game;
        int stage;
        unsigned *mission;
        TaskCallback normal[2], event;
        unsigned short *status;
        float *before, *after;
        ModelResource *resources;
        const ModelFiles *files;
    } scene{mode, redraw, gameFlags & Timing50Hz, getGameMode(), currentStage, &missionFlags,
            {updateStagePlayer, redrawStagePlayer}, updateEventPlayer, playerStatus,
            healthBeforeChange, healthAfterChange, modelResources, modelFiles};
    static_assert(sizeof(scene) == 56);
    unsigned command = 0, reply = 0;
    for (;;) {
        command = request(HostPlayerTick, (unsigned)actor, (unsigned)&scene, command, reply);
        switch (command) {
        case 0: return;
        case 1: if (!readStagePad(actor, mode == Passage)) return; break;
        case 2: playEnemyAmbient(actor); break;
        case 3: updateActorTimers(actor); break;
        case 4: reply = checkStageResponse(actor); break;
        case 5: reply = checkActorDamage(actor); break;
        case 6: reply = checkActorEffect(actor); break;
        case 7: reply = checkItemContact(actor); break;
        case 8: reply = checkBladeClash(actor); break;
        case 9: readDirectionInput(actor, id); break;
        case 10:
            if (auto exit = enemyExitActions[actor->type->character]) exit(actor);
            break;
        case 11:
            updatePlayerLockOn(actor);
            [[fallthrough]];
        case 12:
            actor->preAction(actor);
            actor->updateAction(actor);
            actor->postAction(actor);
            updateActorAnimation(actor);
            updateActorPosition(actor);
            break;
        case 13:
            actor->updateAction(actor);
            updateActorAnimation(actor);
            break;
        case 14:
            resolvePlayerContacts(actor);
            if (mode == Stage) updateFallingActor(actor);
            break;
        case 15: moveOnTerrain(actor); break;
        case 16: updateActorLights(actor); break;
        case 17: drawActorModel(&actor->lighting, 2); break;
        case 18: drawActorModel(&actor->lighting, 0x3002); break;
        case 19: updateStage(actor); break;
        case 20: saveCheckpoint(); return;
        default: fail("Invalid stage player step", command);
        }
    }
}
}

void updateStagePlayer(void *data) { playerTick(data, Stage, false); }
void redrawStagePlayer(void *data) { playerTick(data, Stage, true); }
void updatePassagePlayer(void *data) { playerTick(data, Passage, false); }
void redrawPassagePlayer(void *data) { playerTick(data, Passage, true); }
void updateRevivingPlayer(void *data) { playerTick(data, Revive, false); }
void redrawRevivingPlayer(void *data) { playerTick(data, Revive, true); }
