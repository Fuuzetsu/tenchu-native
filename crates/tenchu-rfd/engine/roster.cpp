#include "host.h"
#include "attachment.h"
#include "body_list.h"
#include "enemy.h"
#include "item_manager.h"
#include "model_pool.h"
#include "stage_resources.h"

int enemyShutdown, enemyMode;
Actor *pendingDefeatSource;
// Stage 9 also scans the roster for the first hero's first layout.
short stageEnemyCounts[3][3][10];

static_assert(sizeof(Actor) == 2008 && sizeof(EnemyMaster) == 36 && sizeof(StageActors) == 732);

void initEnemies(int) {
    unsigned scene[]{(unsigned)&stageActors, (unsigned)currentStage, stageLayout, (unsigned)enemyLayout,
                     (unsigned)stageEnemyPlacements(), (unsigned)stageEnemyCounts, (unsigned)updateEnemyMaster,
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

bool nativeInitialEnemy(Actor *actor, EnemyPlacement *layout) {
    Placement scene;
    scene.layout = (unsigned)layout;
    scene.index = actor->actorIndex;
    return request(HostPlaceEnemy, (unsigned)actor, (unsigned)&scene);
}

int spawnPlacedEnemy(int index) {
    Placement scene;
    scene.layout = (unsigned)(currentStage == 16 ? stage16Enemies : stageEnemyPlacements());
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
