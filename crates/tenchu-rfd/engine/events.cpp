// The task scheduler, scene player and resource buffers still use the
// original layout. Rust selects the scenes and controls their loading.
#include "host.h"
#include "area_loading.h"
#include "block_pool.h"
#include "clear_event.h"
#include "doors.h"
#include "fade.h"
#include "mission_event.h"
#include "resource.h"
#include "screen.h"
#include "stage.h"
#include "stage_control.h"
#include "stage_transition.h"

unsigned short previousEventMode;
signed char stageEventCount;
unsigned char sceneFlags;
unsigned captionCount;

void startEvents() {
    resetMissionScript();
    if (!request(HostEventStart, currentStage, stageLayout, eventRoute[stageLayout],
                 eventVoice | (eventText << 16))) return;
    auto *manager = (EventManager *)createTask(loadEvent, 60, sizeof(EventManager), "EMng");
    if (manager) manager->phase = 0;
}

struct Transfer {
    unsigned offset, bytes, count, captions;
    char path[64];
};

void loadEvent(void *task) {
    auto *manager = (EventManager *)task;
    eventState = 1;
    unsigned status = (areaLoadActive == 1) | (eventReady ? 2 : 0) | ((stageSignals & EndStage) ? 4 : 0);
    Transfer io;
    unsigned action = request(HostEventLoad, (unsigned)&io, stageEventIndex, status);
    switch (action) {
    case 1:
        prepareResource(0);
        eventReady = 0;
        eventCut = 0;
        if (io.offset) {
            eventCapacity = io.offset;
            resourcePool.allocate((void **)&eventScene, eventCapacity);
            stageEventCount = io.count;
        }
        eventCapacity = io.bytes;
        break;
    case 2:
        allocateResource(io.path, (void **)&eventCaptions, io.offset, io.bytes, &eventReady, 0);
        break;
    case 3:
        if (io.captions) captionCount = ((unsigned *)eventCaptions)[1];
        readResourceFile(io.path, eventScene, io.bytes, &eventReady);
        break;
    case 4:
    case 5:
        sceneFlags = eventScene[0x1c];
        if (eventFlags & 2) gameFlags &= ~0x1800000;
        if (action == 5) {
            if (eventCaptions) resourcePool.release((void **)&eventCaptions);
            eventCaptions = 0;
            resourcePool.release((void **)&eventScene);
            eventScene = 0;
            destroyTask(manager);
        } else {
            manager->update = checkEvent;
        }
        break;
    }
    updateEventMusic();
}

struct Context {
    float x, y, z, yaw;
    unsigned short stage, layout, flags, state;
    short delay;
    signed char index, area, swaps;
    unsigned char wall, pending, cutscene, pal, effects;
    unsigned short transition;
};
static_assert(sizeof(Context) == 36);

static int evaluate() {
    Context c = {};
    if (mission && mission->player) memcpy(&c.x, &mission->player->position, 12);
    if (Actor *actor = playerActors[0]) {
        c.yaw = actor->lighting.rotation.y;
        c.wall = !!(actor->stateFlags & StateOnWall);
    }
    c.stage = currentStage;
    c.layout = stageLayout;
    c.flags = stageEventFlags;
    c.state = eventState;
    c.delay = eventDelay;
    c.index = stageEventIndex;
    c.area = currentArea;
    c.swaps = stageSwapCount;
    if (currentStage == 2 && !stageLayout && stageEventIndex == 1 &&
        (currentArea == 40 || (stageEventFlags & 0x400))) c.pending = stage2DefeatPending();
    c.cutscene = getGameMode() == InCutscene;
    c.pal = !!(gameFlags & Timing50Hz);
    int value = request(HostEventTrigger, (unsigned)&c);
    stageEventFlags = c.flags;
    eventDelay = c.delay;
    if (c.effects & 1) resetDoorLocks();
    if (c.effects & 2) enableClearEvent();
    stageSwapCount = c.swaps;
    if (c.effects & 4) disableClearEvent();
    if (c.transition) beginAreaTransition(c.transition, 0, 0);
    return value;
}

static void enter(EventManager *manager) {
    manager->phase = 0;
    previousEventMode = changeGameMode(InCutscene);
    manager->update = beginEvent;
}
void checkEvent(void *task) {
    auto *manager = (EventManager *)task;
    eventState = 2;
    if (releaseEvent(manager)) return;
    updateEventMusic();
    unsigned trigger = (eventRequests & 1) ? 0 : evaluate();
    if (!trigger && !(eventRequests & 1)) return;
    unsigned action = request(HostEventResolve, trigger, eventEligibility(playerActors[0]), (unsigned)&eventRequests);
    if (!action) return;
    if (action != 3) {
        disableClearEvent();
        timerFlags |= 1;
    }
    if (action == 1) {
        controlLocks |= 9;
        startFade(gameFlags & Timing50Hz ? 25 : 30, ToBlack);
        manager->phase = 0;
        manager->update = waitForEventFade;
    } else enter(manager);
}

void waitForEventFade(void *task) {
    auto *manager = (EventManager *)task;
    if (!releaseEvent(manager) && fadeComplete() == 1) enter(manager);
}

int stage5EventGate(int gate) {
    return request(HostEventGate, stageEventFlags, gate);
}
static int door(Service service, const Vec4 *point, const DoorZone *zone) {
    if (!zone) return 1;
    auto *actor = playerActors[0];
    return request(service, (unsigned)zone, (unsigned)point,
                   (unsigned)&actor->lighting.rotation.y, actor->stateFlags & StateOnWall);
}
int approachDoor(const Vec4 *point, const DoorZone *zone) {
    return door(HostDoorApproach, point, zone);
}
int insideDoorZone(const Vec4 *point, const DoorZone *zone) {
    return door(HostDoorInside, point, zone);
}

signed char stage29AreaAt(const Vec4 *point, signed char) {
    return request(HostBonusRoom, 29, stageLayout, stageEventIndex, (unsigned)point);
}
signed char stage30AreaAt(const Vec4 *point, signed char) {
    return request(HostBonusRoom, 30, stageLayout, stageEventIndex, (unsigned)point);
}
