#include "host.h"
#include "effects.h"
#include "game_state.h"
#include "snowfall.h"
#include "stage_collision.h"
#include "stage_rain.h"
#include "stage_resources.h"
#include "stage_snow.h"

namespace {
void step(void *task, bool advance) {
    struct {
        EffectFrame frame;
        int stage, layout, event;
        unsigned mission, player, index;
    } state;
    state.stage = currentStage;
    state.layout = stageLayout;
    state.event = stageEventIndex;
    state.mission = missionFlags;
    state.player = (unsigned)playerActors[0];
    state.index = (unsigned)&((CollisionWork *)spriteBuffer)->best[0].index;
    unsigned flags = advance | ((stageSignals & EndStage) ? 2u : 0);
    if (request(HostDrawWeather, (unsigned)task, (unsigned)&state, flags))
        destroyTask((Task *)task);
}
void tick(void *task) { step(task, true); }
void draw(void *task) { step(task, false); }

enum Kind { Mist, Haze, Snow, Spray, Powder };
unsigned start(Kind kind, unsigned data = 0, int extra = 0) {
    unsigned callbacks[] = {(unsigned)tick, (unsigned)draw};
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
