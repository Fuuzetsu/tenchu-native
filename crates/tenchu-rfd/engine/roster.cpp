#include "host.h"
#include "attachment.h"
#include "body_list.h"
#include "enemy.h"
#include "item_manager.h"
#include "model_pool.h"
#include "stage_resources.h"

EnemyBank enemyBank;
EnemyRead enemyRead;
static_assert(sizeof(EnemyBank) == 20 && sizeof(EnemyRead) == 16);

int loadEnemyStageData(int stage) {
    alignas(16) static unsigned char fixed[4096];
    unsigned scene[]{(unsigned)stage, stageLayout, (unsigned)enemyLayout};
    return request(HostLoadPatrols, (unsigned)&enemyBank, (unsigned)&enemyRead, (unsigned)scene, (unsigned)fixed);
}
void releaseEnemyStageData() { request(HostReleasePatrols, (unsigned)&enemyBank); }

int enemyShutdown, enemyMode;
Actor *pendingDefeatSource;
// Stage 9 also scans the roster for the first hero's first layout.
short stageEnemyCounts[3][3][10];

static_assert(sizeof(Actor) == 2008 && sizeof(EnemyMaster) == 36 && sizeof(StageActors) == 732);

void initEnemies(int) {
    unsigned scene[]{(unsigned)&stageActors, (unsigned)currentStage, stageLayout, (unsigned)enemyLayout,
                     (unsigned)enemyBank.placements, (unsigned)stageEnemyCounts, (unsigned)updateEnemyMaster,
                     (unsigned)idleTask, (unsigned)updateEnemy, (unsigned)&pendingDefeatSource,
                     (unsigned)debugText};
    request(HostEnemyRoster, 0, (unsigned)scene);
    enemyShutdown = enemyMode = 0;
}
void stopEnemies(int) { enemyShutdown = 1; }

static unsigned retire(Actor *actor, Service service) {
    unsigned scene[]{(unsigned)&stageActors, (unsigned)itemManager, (unsigned)actorBodies, (unsigned)&actorBodyCount,
                     (unsigned)activeCloth, (unsigned)retireAttachment, (unsigned)releaseEnemy};
    return request(service, (unsigned)actor, (unsigned)scene);
}

int removeEnemy(Actor *actor) { return retire(actor, HostRemoveEnemy); }
void releaseEnemy(void *actor) { retire((Actor *)actor, HostReleaseEnemy); }
void destroyEnemy(Actor *actor) { retire(actor, HostDestroyEnemy); }

#include "save.h"
static_assert(__builtin_offsetof(Actor, enemyGroup) == 1902);
static_assert(__builtin_offsetof(Actor, funds) == 1404);
static_assert(__builtin_offsetof(EnemyPlacement, scripts) == 52);

struct Placement {
    unsigned stage = (unsigned)currentStage, actors = (unsigned)&stageActors, types = (unsigned)actorTypes;
    unsigned update = (unsigned)updateEnemy, normal = (unsigned)runEnemy, alternate = (unsigned)drawEnemy;
    unsigned debug = (unsigned)debugText, difficulty = (unsigned)gameSave.data.difficulty;
    unsigned layout = 0, index = 0, position = 0, id = 0;
    float heading = 0;
};

int spawnPlacedEnemy(int index) {
    Placement scene;
    scene.layout = (unsigned)enemyBank.placements;
    scene.index = index;
    return request(HostPlaceEnemy, 0, (unsigned)&scene);
}

int spawnEnemy(int type, unsigned short id, float heading, const Vec4 *position) {
    Placement scene;
    scene.index = type;
    scene.id = id;
    scene.heading = heading;
    scene.position = (unsigned)position;
    return request(HostPlaceEnemy, 0, (unsigned)&scene);
}

#include "actor_assets.h"
#include "results.h"
bool nativeSpawn(Actor *);
unsigned enemyLayerMap();

void clearCollectedFunds(Actor *actor) {
    request(HostClearCollected, (unsigned)actor, (unsigned)missionStats);
}

void updateEnemy(void *task) {
    auto *actor = (Actor *)task;
    struct {
        Placement placement;
        unsigned shutdown = (unsigned)enemyShutdown, player = (unsigned)playerActors[0];
        unsigned stats = (unsigned)missionStats, map = enemyLayerMap();
        unsigned wait = (unsigned)waitForMission, idle = (unsigned)idleActor;
        unsigned online[2] = {(unsigned)runRemoteEnemy, (unsigned)drawRemoteEnemy};
        unsigned bank = (unsigned)enemyBank.header, manual = 0;
        Figure model;
        WeaponBindings weapon;
        unsigned owner[2], clip[2];
    } scene;
    scene.placement.layout = (unsigned)enemyBank.placements;
    scene.placement.index = actor->actorIndex;
    scene.owner[0] = (unsigned)actor;
    scene.owner[1] = (unsigned)&actor->lighting;
    unsigned step = 0;
    for (;;) {
        step = request(HostActivateEnemy, (unsigned)actor, (unsigned)&scene, step);
        switch (step) {
        case 0: return;
        case 1: measureLocalAnchor(actor); break;
        case 2:
            registerActor(actor);
            scene.manual = nativeSpawn(actor);
            break;
        case 3:
            initModelAnimation(&actor->lighting, scene.clip[0], scene.clip[1]);
            advanceModelAnimation(&actor->lighting);
            break;
        case 4: startEnemyEffects(actor); break;
        default: fail("Invalid RFD enemy startup", step);
        }
    }
}
