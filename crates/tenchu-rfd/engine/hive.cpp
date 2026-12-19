// Stage task callbacks and access to the shared mesh and collision registries.
#include "scenery_frame.h"
#include "actor_events.h"
#include "bees.h"
#include "model.h"

namespace {
unsigned swarm(unsigned action, void *data = nullptr) {
    MotionScene motion(nullptr, 0);
    DrawWorld draw;
    SceneryFrame s;
    s.motion = (unsigned)&motion;
    s.world = (unsigned)&draw;
    struct {
        TaskCallback callbacks[5] = {loadHive, updateHive, redrawHive, waitForHive, releaseHive};
        LegacyModel *bee = &legacyItems[64], *hive = &legacyItems[65];
        unsigned split = gameFlags & SplitScreen;
        struct { unsigned op; CollisionBody *body; } commands[8];
    } frame;
    auto count = request(HostHives, (unsigned)&s, (unsigned)&frame, (unsigned)data, action);
    if (!action) return count;
    for (unsigned i = 0; i < count; ++i) {
        auto c = frame.commands[i];
        switch (c.op) {
        case 1: registerActor(c.body); break;
        case 2: unregisterActor(c.body); break;
        case 3: playActorSound(0xef5, c.body); break;
        }
    }
    return 0;
}
}
BeeHive *startStageHives() { return (BeeHive *)swarm(0); }
void loadHive(void *task) { swarm(1, task); }
void updateHive(void *task) { swarm(2, task); }
void redrawHive(void *task) { swarm(3, task); }
void waitForHive(void *task) { swarm(4, task); }
void releaseHive(void *task) { swarm(5, task); }
