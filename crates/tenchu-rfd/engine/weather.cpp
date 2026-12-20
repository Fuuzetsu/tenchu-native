#include "host.h"
#include "effects.h"
#include "activity.h"
#include "crystal.h"
#include "foliage.h"
#include "stage3_dust.h"
#include "view.h"
#include "projection.h"
#include "smoke.h"

#include "game_state.h"
#include "snowfall.h"
#include "screen.h"
#include "model_draw.h"
#include "model_rain.h"
#include "stage_control.h"
#include "thunder.h"
#include "stage_collision.h"
#include "stage_rain.h"
#include "stage_resources.h"
#include "stage_snow.h"

extern const TaskCallback stageRings[];

extern const TaskCallback weatherCallbacks[2];

namespace {
void step(Service op, void *task, bool advance) {
    struct {
        EffectFrame frame;
        int stage, layout, mode, event;
        unsigned rendering, mission, player, index;
        AreaActivity activity;
        unsigned matrix, destination;
    } state;
    state.matrix = (unsigned)&primaryView.viewProjection;
    state.destination = (unsigned)&projection;
    state.stage = currentStage;
    state.layout = stageLayout;
    state.mode = stageViewMode;
    state.rendering = renderFrame;
    state.event = stageEventIndex;
    state.mission = missionFlags;
    state.player = (unsigned)playerActors[0];
    state.index = (unsigned)&((CollisionWork *)spriteBuffer)->best[0].index;
    unsigned flags = advance | ((stageSignals & EndStage) ? 2u : 0);
    if (request(op, (unsigned)task, (unsigned)&state, flags, (unsigned)stageRings))
        destroyTask((Task *)task);
}
template<Service Op> void tick(void *task) { step(Op, task, true); }
template<Service Op> void draw(void *task) { step(Op, task, false); }

enum Kind { Mist, Haze, Snow, Spray, Powder, Petals, Maples, Motes, CaveWind, Temple, Draft, SceneCloud };
unsigned start(Kind kind, unsigned data = 0, int extra = 0) {
    return request(HostStartWeather, kind, (unsigned)weatherCallbacks, data, extra);
}
}

const TaskCallback weatherCallbacks[] = {tick<HostDrawWeather>, draw<HostDrawWeather>};

static_assert(sizeof(CherryPetals) == 1028 && sizeof(MapleLeaves) == 804);
CherryPetals *startCherryPetals() {
    return (CherryPetals *)start(Petals, (unsigned)primaryCamera);
}
MapleLeaves *startMapleLeaves() { return (MapleLeaves *)start(Maples); }

static_assert(sizeof(Stage3Dust) == 36 && sizeof(Stage3DustGroup) == 272);
void createStage3Dust() { start(Motes); }
static_assert(sizeof(CrystalWind) == 2144 && sizeof(Stage6Wind) == 6752);
CrystalWind *startCrystalWind() { return (CrystalWind *)start(CaveWind); }
Stage6Wind *startStage6Wind() { return (Stage6Wind *)start(Temple); }

StageMist *createStageMist() { return (StageMist *)start(Mist); }
StageHaze *startStageHaze() { return (StageHaze *)start(Haze); }
void startPlayerSnow(Actor *) { start(Snow, (unsigned)playerActors[0], stageLayout); }
void createSnowSpray(Actor *actor, Vec4 *p, int spread) {
    if (actorMaterial(actor) == 11) start(Spray, (unsigned)p, spread);
}
void createFineSnow(Actor *actor, Vec4 *p) {
    if (actorMaterial(actor) == 11) start(Powder, (unsigned)p);
}
int snowRegion(const Vec4 *point) { return request(HostSnowRegion, (unsigned)point); }

static_assert(sizeof(SmokeWind) == 100 && sizeof(SmokeEmitter) == 1120);
SmokeWind *createSmokeWind(unsigned flags) {
    return (SmokeWind *)start(Draft, flags, (int)emptyTask);
}
int startSceneSmoke(const Vec4 *anchor, const Vec4 *, SceneSmoke *out, int) {
    out->wind = createSmokeWind(0);
    out->emitter = (SmokeEmitter *)start(SceneCloud, (unsigned)anchor, (int)out->wind);
    return 1;
}
void startPlayerStorm(Actor *actor) {
    createSmokeWind(3);
    createRain(12, &actor->lighting);
    startStageRain();
    createThunder(&actor->lighting);
}

StageRain *startStageRain() {
    return (StageRain *)request(HostStartRain, (unsigned)tick<HostDrawRain>, (unsigned)draw<HostDrawRain>);
}
void endStageRain() { request(HostEndRain); }
extern const TaskCallback modelRainCallbacks[] = {tick<HostDrawRain>, draw<HostDrawRain>};

Task *createRain(int amount, ModelLighting *model) {
    if (gameFlags & SplitScreen) return nullptr;
    return (Task *)request(HostStartRain, (unsigned)modelRainCallbacks[0], (unsigned)modelRainCallbacks[1], (unsigned)model, amount);
}
int weatherRegion(int stage, const Vec4 *point) {
    return request(HostWeatherRegion, stage, currentStage, (unsigned)point);
}

Thunder *createThunder(ModelLighting *source) {
    return (Thunder *)request(HostStartLightning, (unsigned)tick<HostLightning>,
                              (unsigned)draw<HostLightning>, (unsigned)source);
}
Task *createIzuThunder(const Vec4 *p) {
    return (Task *)request(HostStartLightning, (unsigned)tick<HostLightning>,
                           (unsigned)draw<HostLightning>, 0, (unsigned)p);
}
int thunderFlashActive() { return request(HostFlashing); }
