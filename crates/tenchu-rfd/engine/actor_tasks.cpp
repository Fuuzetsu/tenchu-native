#include "host.h"
#include "screen.h"
#include "stage.h"

static void suspension(unsigned changes) {
    if (changes & 4) setActorSuspension(1);
    if (changes & 8) setActorSuspension(0);
}
void pauseActors() { suspension(request(HostActorPause, 1)); }
void resumeActors() { suspension(request(HostActorPause, -1)); }
short actorPauses() { return request(HostActorPause); }

int deathSlotActive(Actor *actor) {
    return request(HostDeathActive, (unsigned)actor, actor->flags, actor->stateFlags);
}
void trackDeath(Actor *actor) {
    if (request(HostDeathTrack, (unsigned)actor)) actor->flags |= 0x40000000;
}

static void endDeaths(void *task) {
    if (stageSignals & EndStage) {
        request(HostDeathReset);
        destroyTask((Task *)task);
    }
}
static void updateDeaths(void *task) {
    if (stageSignals & EndStage) endDeaths(task);
    else request(HostDeathAdvance);
}
Task *createDeathManager() {
    // Preserve the scheduler pool allocation for the old 16-entry list.
    Task *task = createTask(updateDeaths, 150, 100, "DeadM");
    request(HostDeathReset, task != nullptr);
    if (task) task->alternate = endDeaths;
    return task;
}

struct NegativeTask : Task {
    Actor *actor;
    short player;
};
static NegativeTask *negativeTasks[2];

static unsigned viewport(int player) { return player | (gameFlags & SplitScreen ? 2 : 0); }

static void ramp(NegativeTask *task, unsigned changes, Actor *actor = nullptr) {
    switch (changes & 3) {
    case 1:
    case 2:
        task->actor = actor;
        enableRamp(task->player);
        if ((changes & 3) == 2) task->group = 17;
        break;
    case 3:
        disableRamp(task->player);
        task->actor = nullptr;
        task->group = 3;
        break;
    }
    suspension(changes);
}

void startNegative(Actor *actor, unsigned short pause, int frames) {
    int player = actor->playerIndex == 1;
    if (auto *task = negativeTasks[player])
        ramp(task, request(HostNegativeStart, viewport(player), actor->action, frames, pause), actor);
}
void stopNegative(int player) {
    if (auto *task = negativeTasks[player])
        ramp(task, request(HostNegativeStop, viewport(player)));
    else disableRamp(player);
}
static void endNegative(void *data) {
    if (stageSignals & EndStage) {
        auto *task = (NegativeTask *)data;
        int player = task->player;
        stopNegative(player);
        destroyTask(task);
        negativeTasks[player] = nullptr;
    }
}
static void updateNegative(void *data) {
    auto *task = (NegativeTask *)data;
    if (stageSignals & EndStage) endNegative(data);
    else if (task->actor)
        ramp(task, request(HostNegativeUpdate, viewport(task->player), task->actor->action));
}
Task *createNegative(int player) {
    // The source asks for a pointer-sized allocation and gets a whole pool block.
    auto *task = (NegativeTask *)createTask(updateNegative, 150, sizeof(NegativeTask *), "NEGATE");
    negativeTasks[player] = task;
    request(HostNegativeReset, player);
    if (task) {
        task->group = 3;
        task->alternate = endNegative;
        task->actor = nullptr;
        task->player = player;
    }
    return task;
}
