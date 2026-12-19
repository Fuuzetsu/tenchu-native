// Pointers into the shared stage, actor and task records.
#include "host.h"
#include "area_loading.h"
#include "block_pool.h"
#include "clear_event.h"
#include "controller.h"
#include "health_display.h"
#include "mission_event.h"
#include "model.h"
#include "save.h"
#include "screen.h"
#include "stage_props.h"
#include "settings.h"
#include "stage.h"
#include "stage_control.h"
#include "stage_transition.h"

unsigned short eventState, eventRequests, eventFlags, eventMask;
short eventCut, eventDelay, eventFrame;
unsigned eventCapacity;
signed char eventReady, stageSwapCount;
unsigned short eventCameraStep, captionsEnabled, eventVoice, eventText;
float eventCamera[3], previousEventCamera[3];
unsigned char *eventScene, *eventCaptions, eventRoute[4], eventChannels[24];

namespace {
struct Story {
    unsigned short *mode = &gameMode, *previous = &previousGameMode;
    unsigned *flags = &gameFlags, *timer = &timerFlags;
    int *frames = frameTimers;
    unsigned *mission = &missionFlags, *locks = &controlLocks;
    unsigned short *state = &eventState, *requests = &eventRequests, *stageFlags = &stageEventFlags;
    unsigned short *status = &eventFlags, *mask = &eventMask, *step = &eventCameraStep;
    short *cut = &eventCut, *delay = &eventDelay, *frame = &eventFrame;
    signed char *index = &stageEventIndex, *ready = &eventReady, *swaps = &stageSwapCount;
    unsigned *capacity = &eventCapacity;
    unsigned char **captions = &eventCaptions, *route = eventRoute, *channels = eventChannels;
    float *camera = eventCamera, *oldCamera = previousEventCamera;
    unsigned short *enabled = &captionsEnabled, *voice = &eventVoice, *text = &eventText;
    signed char *progress = ::progress.flags;
    unsigned stage = currentStage, layout = stageLayout;
    unsigned language = voiceLanguage, subtitles = textLanguage;
    unsigned scene = sceneFlags, count = stageEventCount, resume = previousEventMode;
    unsigned busy = areaLoadActive == 1;
    unsigned *pending = &pendingHealth.count, *health = &healthLists[0].count;
    unsigned short *controls = &controllerFlags;
    short *clear = clearEvent ? &clearEvent->enabled : nullptr;
    Actor **players = playerActors;
    float *before = healthBeforeChange, *after = healthAfterChange;
    ModelResource *models = modelResources;
    TaskCallback prepare = prepareEvent, play = playEvent, idle = idleTask;
    TaskCallback done = idleEvent, load = loadEvent;
};
static_assert(sizeof(Story)==50*4);
static_assert(__builtin_offsetof(Actor, requests)==760 && __builtin_offsetof(Actor, statusFlags)==914);

unsigned advance(Service service, void *task = nullptr) {
    Story story;
    return request(service, (unsigned)&story, (unsigned)task);
}
}

void resetMissionScript() { advance(HostStoryReset); }
int stageScriptReleased() {
    return request(HostStoryReleased, currentStage, (unsigned)eventScene, (unsigned)eventCaptions);
}
int releaseEvent(Task *task) {
    if (!(stageSignals & EndStage) && gameMode != 12) return 0;
    if (eventCaptions) resourcePool.release((void **)&eventCaptions);
    eventCaptions = nullptr;
    resourcePool.release((void **)&eventScene);
    eventScene = nullptr;
    destroyTask(task);
    return 1;
}

void startStageAmbience() { request(HostStoryAmbience, currentStage, 1); }
void stopStageAmbience() { request(HostStoryAmbience, currentStage); }
void restoreStageMusic() { request(HostRestoreScore); }
void updateEventMusic() { request(HostStoryScore, gameMode, gameFlags & Timing50Hz); }

void beginEvent(void *task) {
    if (advance(HostStoryBegin, task) && waitForAreaLoads())
        advance(HostStoryReady, task);
}
void prepareEvent(void *task) { advance(HostStoryPrepare, task); }
void finishEvent(void *task) { advance(HostStoryFinish, task); }
void exitEvent(void *task) {
    if (advance(HostStoryExit, task)) releaseEvent((Task *)task);
}
void idleEvent(void *task) {
    eventState = 32;
    if (!releaseEvent((Task *)task)) updateEventMusic();
}
