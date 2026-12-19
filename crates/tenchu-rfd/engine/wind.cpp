// The task system still passes a Wind pointer to stage effects.
#include "host.h"
#include "crystal.h"
#include "cut_actions.h"
#include "foliage.h"
#include "lava.h"
#include "stage.h"
#include "stage_resources.h"
#include "weapon_effects.h"
#include "fire_effect.h"
#include "model.h"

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

static_assert(sizeof(WeaponPreset) == 48 && sizeof(WeaponEffect) == 636);
static_assert(sizeof(WeaponMaster) == 20656 && __builtin_offsetof(WeaponMaster, effects) == 48);
static_assert(__builtin_offsetof(WeaponEffect, active) == 592);
WeaponPreset weaponPresets[36];

void initializeWeaponProfiles() {
    request(HostWeaponProfiles, (unsigned)weaponPresets);
}

void initWeaponEffects() {
    weaponMaster = (WeaponMaster *)request(HostStartWeapons, (unsigned)updateWeaponEffects,
                                           (unsigned)drawWeaponEffects, (unsigned)&legacyEquipment[23]);
}
void stopWeaponEffects() {
    request(HostStopWeapons, (unsigned)weaponMaster, (unsigned)releaseWeaponEffects);
}
void releaseWeaponEffects(void *data) {
    if (request(HostReleaseWeapons, (unsigned)data)) weaponMaster = nullptr;
}

static void eachWeapon(void *data, bool alternate) {
    unsigned slot = 0;
    while (auto *effect = (WeaponEffect *)request(HostNextWeapon, (unsigned)data, (unsigned)&slot, alternate)) {
        auto callback = alternate ? effect->alternate : effect->update;
        callback(effect);
    }
}
void updateWeaponEffects(void *data) { eachWeapon(data, false); }
void drawWeaponEffects(void *data) { eachWeapon(data, true); }

WeaponEffect *allocateWeaponEffect(int preset, unsigned short joint, ModelLighting *parent, Actor *owner) {
    struct {
        ModelResource *resources;
        TaskCallback fly, loose, fire;
        Actor *owner;
        ModelLighting *parent;
    } bindings{modelResources, initFlyingEffect, updateLooseEffect, updateFireEffect, owner, parent};
    return (WeaponEffect *)request(HostAllocateWeapon, (unsigned)weaponMaster, preset, joint, (unsigned)&bindings);
}

void createGust(const Vec4 *center, float strength, float radius, float step) {
    if (weaponMaster)
        request(HostCreateGust, (unsigned)center, __builtin_bit_cast(unsigned, strength),
                __builtin_bit_cast(unsigned, radius), __builtin_bit_cast(unsigned, step));
}

void sampleClothWind(const Vec4 *position, Vec4 *result) {
    request(HostWindCloth, (unsigned)position, (unsigned)result, stageWind != nullptr, weaponMaster != nullptr);
}
