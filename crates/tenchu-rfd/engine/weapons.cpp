#include "host.h"
#include "actor_events.h"
#include "attachment.h"
#include "body_list.h"
#include "camera_control.h"
#include "enemy.h"
#include "fire_effect.h"
#include "model.h"
#include "model_draw.h"
#include "model_motion.h"
#include "projection.h"
#include "replay_effects.h"
#include "screen.h"
#include "stage.h"
#include "stage_collision.h"
#include "weapon_effects.h"

WeaponMaster *weaponMaster;
void playActorSoundAt(unsigned short id, CollisionBody *body, const Vec4 *position);
extern ApiMatrix boundsTransform;

void drawFlyingModel(WeaponEffect *effect) {
    if (request(HostDrawFlyingModel, (unsigned)effect, (unsigned)&boundsTransform,
                enemyShutdown, (unsigned)cancelWeaponEffect))
        drawModel(&effect->model, 0x1002);
}

static void flight(void *data, unsigned kind) {
    auto *effect = (WeaponEffect *)data;
    auto *work = (CollisionWork *)spriteBuffer;
    struct {
        WeaponMaster *master;
        TaskCallback embed, burst, cancel;
        unsigned display;
        ModelResource *resources;
        int shutdown;
        ApiMatrix *projection;
        int *index;
        unsigned sound;
        Vec4 point;
        int registration, flash, explosion;
    } scene{weaponMaster, updateEmbeddedArrow, burstFireArrow, cancelWeaponEffect,
            displayFlags, modelResources, enemyShutdown, &projection, &work->best[0].index};
    if (kind < 2 && request(HostReadyArrow, (unsigned)data)) {
        registerActor(effect);
        playActorSound(3004, effect);
    }
    bool draw = request(HostArrowFlight, (unsigned)data, kind, (unsigned)&scene);
    if (scene.sound) playActorSoundAt(scene.sound, effect, &scene.point);
    if (scene.explosion) {
        Vec4 *position = &effect->model.position;
        recordNoise(position, 6250000);
        shakeCamera(-1, 1, 0, position);
        createFireBurst(position);
        playActorSound(28, effect);
        createGust(position, 10, 100, 20);
    }
    if (scene.flash == 1) createItemLight(&effect->position);
    if (scene.registration > 0) registerActor(effect);
    if (scene.registration < 0) unregisterActor(effect);
    if (scene.flash == 2) createItemLight(&effect->position);
    if (draw) drawFlyingModel(effect);
}

void updateArrow(void *data) { flight(data, 0); }
void updateFireArrow(void *data) { flight(data, 1); }
void updateEmbeddedArrow(void *data) { flight(data, 2); }
void burstFireArrow(void *data) { flight(data, 3); }

static void launchArrow(void *data, bool fire) {
    auto *effect = (WeaponEffect *)data;
    struct {
        TaskCallback arrow, fire, redraw;
        unsigned display;
        ModelResource *resources;
        ApiMatrix *bounds;
        int shutdown;
    } scene{updateArrow, updateFireArrow, redrawPairedAttachment, displayFlags,
            modelResources, &boundsTransform, enemyShutdown};
    if (request(HostLaunchArrow, (unsigned)data, (unsigned)&scene, fire)) {
        initBaseMotion(&effect->model, 0);
        request(HostLaunchArrow, (unsigned)data, (unsigned)&scene, fire, 1);
    }
    drawFlyingModel(effect);
}
void initFlyingEffect(void *data) { launchArrow(data, true); }
void updateLooseEffect(void *data) { launchArrow(data, false); }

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

void highlightModel(ModelLighting *model) { model->highlighted = 1; }

static_assert(__builtin_offsetof(ActorAttachment, sweep) == 596);
static_assert(__builtin_offsetof(EquipmentAttachment, trail) == 664);

void updateAttackSegment(ActorAttachment *item) {
    request(HostAttackSegment, (unsigned)item, renderFrame, 0);
}
void updateTwinSegment(EquipmentAttachment *item) {
    request(HostAttackSegment, (unsigned)item, renderFrame, 1);
}
