// Scene fields still shared with actor tracks and mission resource tasks.
#include "host.h"
#include "controller.h"
#include "credits.h"
#include "environment.h"
#include "event_props.h"
#include "results.h"
#include "save.h"
#include "screen.h"
#include "settings.h"
#include "stage_callbacks.h"
#include "stage_props.h"
#include "view.h"

float eventOrigin[3];
unsigned char sceneOptions[3];
short eventCutCount;
int previousEventFrame;
unsigned short eventChoice;

namespace {
struct Scene {
    unsigned stage = currentStage, layout = stageLayout, flags = gameFlags, bank = sceneFlags;
    unsigned japanese = releaseLanguage == Japanese, subtitles = captionsEnabled;
    unsigned held = heldButtons[0], released = releasedButtons[0], keys = pressedButtons[0] | stickButtons[0];
    unsigned char *data = eventScene, *captions = eventCaptions;
    unsigned captionGroups = captionCount;
    unsigned *mission = &missionFlags, *effects = &screenEffects, *blend = &frameBlend;
    unsigned short *status = &eventFlags, *step = &eventCameraStep;
    unsigned mask = eventMask;
    signed char *index = &stageEventIndex, *count = &stageEventCount;
    short *cut = &eventCut, *frame = &eventFrame, *cuts = &eventCutCount;
    int *previous = &previousEventFrame, *force = &forceControllerCheck;
    float *origin = eventOrigin, *camera = eventCamera, *old = previousEventCamera;
    Camera *view = primaryCamera;
    unsigned char *channels = eventChannels, *route = eventRoute, *options = sceneOptions;
    signed char *progress = ::progress.flags;
    unsigned short *choice = &eventChoice;
    Actor *player = playerActors[0];
    unsigned *time = player ? &missionStats[player->playerIndex].time : nullptr;
    unsigned elapsed = frameTimers[MissionFrames];
    signed char *action = &eventMusicAction, *musicStep = &eventMusicStep, *once = &eventOneShot;
    signed char *queued = &queuedMusicAction, *queuedOnce = &queuedOneShot, *queuedId = &queuedTrack;
    unsigned short *song = &eventTrack;
    EventPropType *props = eventPropTypes[currentStage][stageLayout];
    TaskCallback prop = drawSceneProp;
    unsigned propSize = sizeof(EventProp);
    TaskCallback finish = finishEvent, exit = exitEvent;
};
static_assert(sizeof(Scene)==49*4 && sizeof(EventManager)==0x134);
static_assert(__builtin_offsetof(EventManager, commands)==0x5c);
static_assert(__builtin_offsetof(EventProp, placement)==56);
static_assert(__builtin_offsetof(Camera, nearMargin)==108);
}

void playEvent(void *data) {
    eventState = 8;
    auto *manager = (EventManager *)data;
    if (releaseEvent(manager)) return;
    Scene scene;
    unsigned resume = 0;
    while ((resume = request(HostPlayScene, (unsigned)manager, (unsigned)&scene, resume))) {
        switch (resume & 255) {
        case 1: setEnvironment(currentStage); break;
        case 2: startCredits(&manager->ready, stageLayout ? 0 : (int)stage9EventBindings); break;
        }
    }
    updateEventMusic();
}

int eventCutTrack(unsigned char **track, int cut, int index) {
    return request(HostSceneTrack, (unsigned)eventScene, (unsigned)track, cut, index);
}
void drawEventBlackout(EventManager *manager) { request(HostStoryBlackout, (unsigned)manager); }
