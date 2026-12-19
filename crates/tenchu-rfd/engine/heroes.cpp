#include "actor_assets.h"
#include "arm_effect.h"
#include "body_list.h"
#include "character.h"
#include "eye_glow.h"
#include "inventory.h"
#include "oni_effect.h"
#include "player_camera.h"

Actor *playerActors[2];
float healthBeforeChange[2], healthAfterChange[2];

Actor *createPlayer(unsigned char player, short type) {
    return (Actor *)request(HostCreatePlayer, player, (unsigned)actorTypes[type], (unsigned)loadPlayer);
}
int activateActor(Actor *actor) {
    return request(HostActivateActor, (unsigned)actor);
}
void restoreHealth(unsigned short player) {
    request(HostRestoreHealth, player, (unsigned)playerActors,
            (unsigned)healthBeforeChange, (unsigned)healthAfterChange);
}
void clearActiveSkills() {
    request(HostClearSkills, (unsigned)activeSkills);
}
void releasePlayer(void *task) {
    unsigned scene[]{(unsigned)playerActors, (unsigned)activeCloth,
                     (unsigned)inventoryStorage.players, (unsigned)loadouts};
    request(HostReleasePlayer, (unsigned)task, (unsigned)scene);
}
void removePlayer(Actor *actor) {
    request(HostRemovePlayer, (unsigned)actor, (unsigned)releasePlayer,
            (unsigned)playerBodies, (unsigned)playerCameras);
}

void startPlayerEffects(Actor *actor) {
    switch (request(HostPlayerEffects, (unsigned)actor)) {
    case 1:
        createOniEffects(&actor->lighting, &actor->health);
        createOniAura(&actor->lighting);
        break;
    case 2:
        createEyeEffect(&actor->lighting, &actor->health);
        createArmEffect(&actor->lighting, &actor->health);
        break;
    }
}

#include "player_load.h"
#include "attachment_dust.h"
#include "bees.h"
#include "camera_control.h"
#include "clear_event.h"
#include "model_effects.h"
#include "muramasa.h"
#include "player_frame.h"
#include "results.h"
#include "save.h"
#include "session_join.h"
#include "smoke.h"
#include "sinm.h"
#include "snowfall.h"
#include "stage_drips.h"
#include "stage_hazards.h"
#include "stage_hud.h"
#include "stage_items.h"
#include "stage_rain.h"
#include "stage_ripple.h"
#include "stage_snow.h"
#include "stage_traps.h"
#include "thunder.h"
#include "trap_hands.h"
#include "view.h"

extern int checkpointPending;
DirectionHistory playerDirections[2];
static_assert(sizeof(DirectionHistory) == 256 && __builtin_offsetof(Camera, angles) == 16);

void loadPlayer(void *task) {
    auto *actor = (Actor *)task;
    struct {
        Figure model;
        WeaponBindings weapon;
        unsigned owner[2], stage = (unsigned)currentStage, checkpoint = (unsigned)&checkpointPending;
        unsigned defeat = (unsigned)&defeatSource, stats = (unsigned)missionStats, loadoutsPtr = (unsigned)loadouts;
        unsigned skills = (unsigned)activeSkills, progressPtr = (unsigned)&progress;
        unsigned online = onlineSessionActive(), remoteSkills = (unsigned)onlineSkills;
        unsigned players = (unsigned)playerActors, directions = (unsigned)playerDirections;
        unsigned before = (unsigned)healthBeforeChange, after = (unsigned)healthAfterChange;
        unsigned idle = (unsigned)idleActor, bodies = (unsigned)playerBodies;
        unsigned local[2] = {(unsigned)updateStagePlayer, (unsigned)redrawStagePlayer};
        unsigned remote[2] = {(unsigned)updateClientPlayer, (unsigned)redrawClientPlayer};
        unsigned views[2] = {(unsigned)&primaryCamera, (unsigned)&secondaryCamera};
        unsigned cameraType = 0;
    } scene;
    scene.owner[0] = (unsigned)actor;
    scene.owner[1] = (unsigned)&actor->lighting;
    unsigned step = 0;
    int slot = actor->playerIndex;
    for (;;) {
        step = request(HostLoadPlayer, (unsigned)actor, (unsigned)&scene, step);
        switch (step) {
        case 0: return;
        case 1: measureLocalAnchor(actor); break;
        case 2:
            createCameraController(slot, &actor->lighting.position, actor->lighting.rotation.y, scene.cameraType);
            break;
        case 3: startPlayerInfo(slot); break;
        case 4: scatterLoadout(slot); break;
        case 5: createMuramasa((EquipmentAttachment *)actor->attachment); break;
        case 6: createTimedAura(&actor->lighting, &actor->enrageTime); break;
        case 7: createClearEvent(); createDeathManager(); break;
        case 8: createNegative(slot); break;
        case 9: playerCameras[slot] = createPlayerCamera(actor); break;
        case 10: playActorAnimation(actor, actor->animation, 0); break;
        case 11: startPlayerStorm(actor); break;
        case 12:
            createBreath(&actor->lighting, &actor->health);
            createRippleSource(&actor->lighting);
            startHotSpring();
            startPlayerSnow(actor);
            break;
        case 13: createThunder(&actor->lighting); break;
        case 14: startStage3Hazards(); break;
        case 15: startStageHives(); break;
        case 16: startStageDrips((DripOrigin *)&actor->stagePosition); break;
        case 17: startHandTrap(); break;
        case 18: startStageTraps(); break;
        case 19: createStageMist(); break;
        case 20: startStageHaze(); break;
        case 21:
            createRippleSource(&actor->lighting);
            createAttachmentSpray((EquipmentAttachment *)actor->attachment, &actor->flags, 1);
            break;
        case 22: startPlayerEffects(actor); break;
        case 23: createBubbles(&actor->lighting, &actor->health); return;
        default: fail("Invalid RFD player startup", step);
        }
    }
}
