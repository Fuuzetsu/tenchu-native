// Platform callbacks and resource entry points used by the application.
#include "host.h"
#include "application.h"
#include "audio.h"
#include "debug_text.h"
#include "dialog.h"
#include "effect_playback.h"
#include "effect_queue.h"
#include "file_queue.h"
#include "input.h"
#include "model_frame.h"
#include "movie.h"
#include "resource.h"
#include "save_task.h"
#include "screen.h"
#include "screen_capture.h"
#include "settings.h"
#include "stage_resources.h"
#include "task.h"
#include "texture_cache.h"
#include "view.h"

GammaRamp normalRamp, invertedRamp;
int requestedRamp, appliedRamp;
SpritePacket spritePackets[256], *spriteBuffer;
signed char storyMovie;
short storyMoviePlaying;
void clearCameraControllers();
unsigned deviceAddress();
void bindModelPaths();

GameApplication::GameApplication() {
    activePort = &combined;
    queryOnlineState();
}

int launchDashboard(int) {
    releaseStartupResources();
    closeMovie();
    fileQueue.shutdown();
    request(HostExit);
    return (int)0x80004005;
}

int GameApplication::initialize() {
    Clear(0, 0, ClearColor | 1, 0, 1.0f, 0);
    request(HostBootVideo, deviceAddress(), (unsigned)&normalRamp, (unsigned)&invertedRamp, (unsigned)playerPort);
    initWarningTexture();
    spriteBuffer = spritePackets;
    resourcePool.init(resourceMemory, ResourceBytes, nullptr, ResourceBlockSize, nullptr, ResourceSlots);
    fileQueue.init(&resourcePool);
    initScreenCapture();
    textureCache.open(device, "D:\\Media\\t.con");
    stageArchive.loadIndex("D:\\Media\\g.con", &resourcePool);

    initializeSaveState();
    initLanguages();
    setGameMode(0);
    initTimers();
    initTasks();
    resetText();
    initCameras();
    initInput();
    initAudio();
    initMusic();
    initModelDrawList();
    bindModelPaths();
    resetModelResources();
    initializeDrawing();
    drawQueue.initialize();
    request(HostPauseTask, (unsigned)updatePauseTask);
    createMission(0, 0);
    clearCameraControllers();
    resetEffectQueue();
    resetMovie();
    initResourceReads(0, 0, 0);
    return 0;
}

namespace {
struct Application {
    unsigned flags = gameFlags, check = checkBothPads;
    int *ports = playerPort;
    float *left = leftMotor, *right = rightMotor;
    unsigned graphics = deviceAddress();
    const ProjectionSettings *screens = viewports;
    Camera *camera[2] = {primaryCamera, secondaryCamera};
    ApiMatrix *view[2] = {&firstViewMatrix, &secondViewMatrix};
    ApiMatrix *projection[2] = {&firstProjection, &secondProjection};
    ApiMatrix *ortho[2] = {&firstOrtho, &secondOrtho};
    signed char *story = &storyMovie;
    short *playing = &storyMoviePlaying;
    signed char *stop = &movieStopRequested;
    float *time = &movieTime;
    int *full = &movieFullScreen;
    MovieRect *rectangle = &movieRect;
    unsigned *state = &gameFlags;
    GammaRamp *normal = &normalRamp;
};
static_assert(sizeof(Application)==23*4);
static_assert(sizeof(ProjectionSettings)==164 && __builtin_offsetof(Camera, target)==64);
enum Callback {
    Stop,
#define ACTION(name) name,
#include "application.def"
#undef ACTION
};
}

int GameApplication::update() {
    pollResourceReads();
    clearRecordedEffects();
    Application state;
    unsigned resume=0, result=0;
    while ((resume=request(HostFrameUpdate, (unsigned)&state, resume, result))) {
        result=0;
        switch (resume) {
        case OPEN_VIDEO: result = openStreamedMovie(storyMovies[storyMovie - 1]); break;
        case MOVIE_25: setCaptureSize(640, 240); setMovieRate(25); break;
        case MOVIE_30: setCaptureSize(640, 240); setMovieRate(30); break;
        case ADVANCE_VIDEO: result = advanceMovie(); break;
        case CLOSE_VIDEO: setCaptureSize(1280, 480); closeMovie(); break;
        default: fail("Invalid application command", resume);
        }
    }
    releaseStartupResources();
    return 0;
}
