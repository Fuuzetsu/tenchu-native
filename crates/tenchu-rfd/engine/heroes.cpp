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
