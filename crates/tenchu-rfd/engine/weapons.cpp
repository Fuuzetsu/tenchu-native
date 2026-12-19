#include "host.h"
#include "actor_events.h"
#include "attachment.h"
#include "body_list.h"
#include "camera_control.h"
#include "enemy.h"
#include "effects.h"
#include "fire_effect.h"
#include "model.h"
#include "model_draw.h"
#include "model_motion.h"
#include "projection.h"
#include "replay_effects.h"
#include "screen.h"
#include "settings.h"
#include "skill_demo.h"
#include "blood_effects.h"
#include "stage.h"
#include "stage_collision.h"
#include "weapon_effects.h"

extern int effectViewIndex;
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

namespace {
struct Held {
    unsigned frame = renderFrame;
    unsigned shutdown = enemyShutdown;
    unsigned demo = demoFlags;
    unsigned region = regionalEffectMode;
    ApiMatrix *matrix = &projection;
    unsigned kind, remote;
    LegacyModel *mesh;
    TaskCallback redraw;
    unsigned visible = 0, active = 0, ribbon = 0, blood = 0;
    int flash = 0, count = 0, sparks = 0;
    Vec4 point{};

    Held(AttachedBody *item, unsigned type, bool client = false)
        : kind(type), remote(client), mesh(&legacyEquipment[item->id]),
          redraw(client ? emptyTask : type == 0 ? redrawModelAttachment : redrawPairedAttachment) {}
};

void trail(EquipmentAttachment *item, unsigned command) {
    if (!command) return;
    EffectFrame frame;
    if (request(HostBladeRibbon, (unsigned)item, command, (unsigned)&frame, stageSignals & 1))
        effectViewIndex = frame.split;
}

void held(void *data, unsigned type, bool remote) {
    auto *item = (ActorAttachment *)data;
    auto *equipment = (EquipmentAttachment *)data;
    Held scene(item, type, remote);
    unsigned step = request(HostPrepareHeld, (unsigned)data, (unsigned)&scene);
    if (step == 1) {
        initBaseMotion(&item->lighting, 0);
        step = request(HostPrepareHeld, (unsigned)data, (unsigned)&scene, 1);
    }
    switch (step) {
    case 2: advanceModelAnimation(&item->lighting); break;
    case 3: break;
    case 4: releaseLegacyModel(&item->lighting); return;
    case 5: releaseLegacyModel(&item->lighting); [[fallthrough]];
    case 6: destroyTask(item); return;
    default: return;
    }
    if (request(HostPlaceHeld, (unsigned)data, (unsigned)&scene))
        drawModel(&item->lighting, 0x1002);
    trail(equipment, scene.ribbon);
    if (scene.blood) updateAttachmentBlood(equipment);
    if (request(HostFinishHeld, (unsigned)data, (unsigned)&scene)) {
        if (scene.flash) {
            Vec4 light{200, 255, 240, 130};
            Vec4 color = scene.flash == 1 ? Vec4{32, 64, 140, 0} : Vec4{220, 60, 0, 0};
            createGEffect(scene.count, &scene.point, &light, &color);
        }
        if (scene.sparks) createTuba(equipment);
    }
}
}

void updateModelAttachment(void *data) { held(data, 0, false); }
void updatePairedAttachment(void *data) { held(data, 1, false); }
void updateEmptyAttachment(void *data) { held(data, 2, false); }
void updateRemoteAttachment(void *data) { held(data, 0, true); }
void updateRemotePair(void *data) { held(data, 1, true); }
void updateRemoteEmpty(void *data) { held(data, 2, true); }

void redrawPairedAttachment(void *data) {
    auto *item = (AttachedBody *)data;
    if (request(HostShowPair, (unsigned)data, renderFrame))
        drawModel(&item->lighting, 0x1002);
}

void redrawModelAttachment(void *data) {
    auto *item = (EquipmentAttachment *)data;
    if (!areaIsActive(&item->owner->position, &item->area)) return;
    Held scene(item, 0);
    if (!request(HostRedrawHeld, (unsigned)data, (unsigned)&scene)) return;
    advanceModelAnimation(&item->lighting);
    if (request(HostShowPair, (unsigned)data, renderFrame)) {
        if (drawModel(&item->lighting, 0x1002) != -1)
            trail(item, request(HostRedrawHeld, (unsigned)data, (unsigned)&scene, 1));
        if (bloodEffectMode() == 1) drawAttachmentBlood(item);
    }
}
