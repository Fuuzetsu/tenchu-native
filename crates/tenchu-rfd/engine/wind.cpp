// The task system still passes a Wind pointer to stage effects.
#include "host.h"
#include "crystal.h"
#include "cut_actions.h"
#include "foliage.h"
#include "view.h"
#include "stage.h"
#include "stage_resources.h"
#include "weapon_effects.h"


Wind *stageWind;

Wind *startWind(float horizontal, float vertical, int period) {
    return (Wind *)request(HostStartWind, __builtin_bit_cast(unsigned, horizontal),
                           __builtin_bit_cast(unsigned, vertical),period);
}

Wind *startStageWind(int stage) {
    return (Wind *)request(HostWindStage,stage,stageLayout,(unsigned)primaryCamera);
}

void createGust(const Vec4 *center, float strength, float radius, float step) {
    if (weaponMaster)
        request(HostCreateGust, (unsigned)center, __builtin_bit_cast(unsigned, strength),
                __builtin_bit_cast(unsigned, radius), __builtin_bit_cast(unsigned, step));
}
