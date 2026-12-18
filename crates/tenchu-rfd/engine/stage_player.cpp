// Stage and passage controllers use different masks during camera changes.
#include "host.h"
#include "player_frame.h"
#include "actor_commands.h"
#include "camera_control.h"
#include "enemy.h"
#include "equipment.h"
#include "model_draw.h"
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
