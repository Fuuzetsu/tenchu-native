#include "host.h"
#include "input.h"
#include "task.h"

static_assert(sizeof(Task) == 32);
Task *taskHead;
int freezeTasks;

void idleTask(void *) {}
void emptyTask(void *) {}

int initTasks() {
    taskHead = (Task *)request(HostInitTasks, (unsigned)idleTask);
    freezeTasks = 0;
    return 0;
}

Task *createTask(TaskCallback callback, short priority, unsigned size, const char *name) {
    return (Task *)request(HostCreateTask, (unsigned)callback, priority, size, (unsigned)name);
}

void destroyTask(Task *task) { request(HostDestroyTask, (unsigned)task); }
void setActorSuspension(short value) { request(HostSuspendActors, value); }
void setGameplaySuspension(short value) { request(HostSuspendGameplay, value); }
short gameplaySuspended() { return request(HostGameplaySuspended); }

int runTasks(int alternate) {
    freezeTasks = request(HostBeginTasks, alternate, freezeTasks, repeatButtons[0]);
    Task *task;
    while (auto callback = (TaskCallback)request(HostNextTask, (unsigned)&task))
        callback(task);
    return 0;
}
