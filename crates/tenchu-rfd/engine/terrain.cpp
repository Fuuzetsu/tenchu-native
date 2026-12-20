// Stage resource callbacks supply complete, unrelocated grid data.
#include "host.h"
#include "activity.h"
#include "stage.h"
#include "game_state.h"
#include "stage_maps.h"
#include "stage_callbacks.h"
#include "stage_resources.h"
#include "native_tools.h"

Mission *mission;

unsigned char loadedAreas[8];
unsigned activeAreaMask;

AreaActivity::AreaActivity()
    : player{}, stage(currentStage), active(stageActive), flags(missionFlags), mask(activeAreaMask),
      loaded(loadedAreas[0]), present(mission && mission->player), suspended(gameplaySuspended()) {
    if (present) player = mission->player->position;
}

signed char areaIsActive(const Vec4 *point, int *layer) {
    AreaActivity query;
    return request(HostActiveArea, (unsigned)point, (unsigned)layer, (unsigned)&query);
}
unsigned char positionIsActive(const Vec4 *point) { return areaIsActive(point, nullptr); }
