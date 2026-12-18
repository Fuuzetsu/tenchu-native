#include "host.h"
#include "effects.h"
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

namespace {
void step(Service op, void *task, bool advance) {
    struct {
        EffectFrame frame;
        int stage, layout, mode, event;
        unsigned rendering, mission, player, index;
    } state;
    state.stage = currentStage;
    state.layout = stageLayout;
    state.mode = stageViewMode;
    state.rendering = renderFrame;
    state.event = stageEventIndex;
    state.mission = missionFlags;
    state.player = (unsigned)playerActors[0];
    state.index = (unsigned)&((CollisionWork *)spriteBuffer)->best[0].index;
    unsigned flags = advance | ((stageSignals & EndStage) ? 2u : 0);
    if (request(op, (unsigned)task, (unsigned)&state, flags))
        destroyTask((Task *)task);
}
template<Service Op> void tick(void *task) { step(Op, task, true); }
template<Service Op> void draw(void *task) { step(Op, task, false); }

enum Kind { Mist, Haze, Snow, Spray, Powder };
unsigned start(Kind kind, unsigned data = 0, int extra = 0) {
    unsigned callbacks[] = {(unsigned)tick<HostDrawWeather>, (unsigned)draw<HostDrawWeather>};
    return request(HostStartWeather, kind, (unsigned)callbacks, data, extra);
}
}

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

StageRain *startStageRain() {
    return (StageRain *)request(HostStartRain, (unsigned)tick<HostDrawRain>, (unsigned)draw<HostDrawRain>);
}
void endStageRain() { request(HostEndRain); }
Task *createRain(int amount, ModelLighting *model) {
    if (gameFlags & SplitScreen) return nullptr;
    return (Task *)request(HostStartRain, (unsigned)tick<HostDrawRain>, (unsigned)draw<HostDrawRain>, (unsigned)model, amount);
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
