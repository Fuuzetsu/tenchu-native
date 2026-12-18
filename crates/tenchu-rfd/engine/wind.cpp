// The task system still passes a Wind pointer to stage effects.
#include "host.h"
#include "crystal.h"
#include "cut_actions.h"
#include "foliage.h"
#include "lava.h"
#include "stage.h"
#include "stage_resources.h"
#include "weapon_effects.h"

Wind *stageWind;
WeaponMaster *weaponMaster;

Wind *startWind(float horizontal, float vertical, int period) {
    if (stageWind) destroyTask(stageWind);
    auto *wind = (Wind *)createTask(updateWind, 0, sizeof(Wind), "wind");
    wind->group = 17;
    zeroVector(&wind->velocity);
    request(HostWindStart, __builtin_bit_cast(unsigned, horizontal), __builtin_bit_cast(unsigned, vertical), period);
    return stageWind = wind;
}

Wind *startStageWind(int stage) {
    struct Conditions {
        float horizontal, vertical;
        int period;
        unsigned effects;
        Vec4 portal;
        float angle;
    } plan;
    request(HostWindStage, stage, stageLayout, (unsigned)&plan);
    auto *wind = startWind(plan.horizontal, plan.vertical, plan.period);
    if (plan.effects & 1) startCherryPetals();
    if (plan.effects & 2) {
        startGlisten();
        startWaterDrops();
        startCrystalWind();
    }
    if (plan.effects & 4) {
        startMapleLeaves();
        startStage6Wind();
    }
    if (plan.effects & 8) startLavaDoors();
    if (plan.effects & 16) createPortal(&plan.portal, plan.angle);
    return stageWind = wind;
}

void updateWind(void *data) {
    if (stageSignals & 1) {
        stageWind = nullptr;
        destroyTask((Task *)data);
        return;
    }
    request(HostWindTick, (unsigned)&((Wind *)data)->velocity);
}

void nativeClearGusts() { request(HostClearGusts); }
void nativeDecayGusts() { request(HostDecayGusts); }

void createGust(const Vec4 *center, float strength, float radius, float step) {
    if (weaponMaster)
        request(HostCreateGust, (unsigned)center, __builtin_bit_cast(unsigned, strength),
                __builtin_bit_cast(unsigned, radius), __builtin_bit_cast(unsigned, step));
}

void sampleClothWind(const Vec4 *position, Vec4 *result) {
    request(HostWindCloth, (unsigned)position, (unsigned)result, stageWind != nullptr, weaponMaster != nullptr);
}
