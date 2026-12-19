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
