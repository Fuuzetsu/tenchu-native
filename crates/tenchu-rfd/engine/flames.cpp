// The legacy task pool still owns the task and its block reservations.
#include "host.h"
#include "activity.h"
#include "arrow_fire.h"
#include "fire_effect.h"
#include "item_light.h"
#include "body_list.h"
#include "controller.h"
#include "effects.h"
#include "fixed_flames.h"
#include "flame_effects.h"
#include "game_state.h"
#include "mission_event.h"
#include "screen.h"
#include "screen_capture.h"
#include "stage.h"
#include "stage_props.h"
#include "view.h"
#include "wind.h"

struct Batch {
    short count, kind, flags;
    unsigned char slot, dynamic, lit, contact;
};

static void contact(short count, bool torches);

static void start(const Batch &batch) {
    FlameTask *task = nullptr;
    switch (batch.kind) {
    case 0: task = createCandles(nullptr, nullptr, nullptr, batch.count, batch.flags); break;
    case 1: task = createTorches(nullptr, nullptr, nullptr, batch.count, batch.flags); break;
    case 2: task = createLanterns(nullptr, nullptr, nullptr, batch.count, batch.flags); break;
    }
    if (task) request(HostStartFlames, (unsigned)task, (unsigned)&batch);
    if (batch.contact) contact(batch.count, true);
}

void nativePlaceFlames(unsigned stage) {
    Batch batches[13];
    unsigned total = request(HostPlaceFlames, stage, stageLayout, (unsigned)batches);
    for (unsigned i = 0; i < total; ++i) start(batches[i]);
}

void nativeEquipmentFlames() {
    Batch batches[2];
    request(HostEquipmentFlames, (unsigned)batches);
    for (auto &batch : batches) start(batch);
}

void nativeClearFlames(unsigned mask) { request(HostClearFlames, mask); }
void clearFlameLights() { request(HostClearFlameLights); }
void reserveFlameContacts(short count) { request(HostReserveFlames, count); }

void startFlameContacts() {
    int count = request(HostFlameCapacity);
    if (count >= 0) contact((short)count, false);
}

void setupFlames(unsigned short group, short count, signed char type, signed char hit, short flags) {
    short setup[] = {(short)group, count, type, hit, flags};
    Batch batch;
    request(HostSetupFlames, (unsigned)setup, (unsigned)&batch);
    start(batch);
}

void setupCandles(short count, short flags) { setupFlames(2, count, 0, 0, flags); }

void loadEventLights(EventManager *manager) {
    request(HostEventLights, manager->flags, (unsigned)manager->lights);
}

void nativeVisibleFlames(unsigned stage, int selector) {
    struct {
        unsigned stage, areas, layout, mission;
        int event, selector;
    } query = {stage, activeAreaMask, stageLayout, missionFlags, stageEventIndex, selector};
    request(HostVisibleFlames, (unsigned)&query);
}

#define STAGE(ID) \
    void placeStage##ID##Flames() { nativePlaceFlames(ID); } \
    void updateStage##ID##Flames() { nativeVisibleFlames(ID, 0); }
STAGE(3)
STAGE(5)
STAGE(6)
STAGE(7)
STAGE(8)
STAGE(9)
STAGE(29)
STAGE(30)
#undef STAGE

void nativeDropFlame(FlameTask *task) { request(HostDropFlames, (unsigned)task); }

EffectFrame::EffectFrame()
    : wind(stageWind ? &stageWind->velocity : nullptr),
      split((gameFlags & SplitScreen) != 0), online(onlineSessionActive()),
      width(captureWidth), height(captureHeight),
      view{&firstViewMatrix, &secondViewMatrix}, projection{&firstProjection, &secondProjection},
      words(effectWords), offsets(effectOffsets), length(effectWordCount), countByView(effectCount),
      cameras{(unsigned)primaryCamera, (unsigned)secondaryCamera} {}

static_assert(sizeof(FireEffect) == 56 && sizeof(FireSprites) == 264 && sizeof(FireSmoke) == 276);
static_assert(sizeof(FireFlash) == 56 && sizeof(FireTrail) == 816);

FireEffect *createFireEffect(const Vec4 *point) {
    return (FireEffect *)request(HostStartFireEffect, (unsigned)point, (unsigned)updateFireEffect);
}
void stopFireEffect(FireEffect *fire) { fire->stop = 1; }
void updateFireEffect(void *data) {
    static const TaskCallback callbacks[] = {updateFireParticles, drawFireParticles, updateFireSmoke, drawFireSmoke,
                                           updateFireFlash, drawFireFlash, updateFireTrail, drawFireTrail};
    request(HostFireEffect, (unsigned)data, (unsigned)callbacks, stageSignals & EndStage);
}
static void fireLayer(void *data, unsigned layer, bool update) {
    EffectFrame frame;
    AreaActivity activity;
    unsigned flags = layer | (update ? 4 : 0) | (stageSignals & EndStage ? 8 : 0);
    request(HostFireLayer, (unsigned)data, (unsigned)&frame, flags, (unsigned)&activity);
}
void updateFireParticles(void *data) { fireLayer(data, 0, true); }
void drawFireParticles(void *data) { fireLayer(data, 0, false); }
void updateFireSmoke(void *data) { fireLayer(data, 1, true); }
void drawFireSmoke(void *data) { fireLayer(data, 1, false); }
void updateFireFlash(void *data) { fireLayer(data, 2, true); }
void drawFireFlash(void *data) { fireLayer(data, 2, false); }
void updateFireTrail(void *data) { fireLayer(data, 3, true); }
void drawFireTrail(void *data) { fireLayer(data, 3, false); }

static_assert(sizeof(ArrowFire) == 68 && sizeof(ArrowFireCloud) == 468);

ArrowFire *startArrowFire(ModelLighting *model, float seconds, short side) {
    const unsigned flags = (unsigned short)side | (gameFlags & Timing50Hz ? 0x10000 : 0);
    return (ArrowFire *)request(HostStartArrowFire, (unsigned)model, __builtin_bit_cast(unsigned, seconds),
                                flags, (unsigned)updateArrowFire);
}
void updateArrowFire(void *data) {
    const unsigned callbacks[] = {(unsigned)updateArrowSmoke, (unsigned)drawArrowSmoke,
                                  (unsigned)updateArrowFlames, (unsigned)drawArrowFlames};
    request(HostArrowFire, (unsigned)data, (unsigned)callbacks, stageSignals & EndStage);
}
static void arrowCloud(void *data, bool flames, bool update) {
    EffectFrame frame;
    const unsigned flags = flames | (update ? 2 : 0) | (stageSignals & EndStage ? 4 : 0);
    request(HostArrowCloud, (unsigned)data, (unsigned)&frame, flags);
}
void updateArrowSmoke(void *data) { arrowCloud(data, false, true); }
void drawArrowSmoke(void *data) { arrowCloud(data, false, false); }
void updateArrowFlames(void *data) { arrowCloud(data, true, true); }
void drawArrowFlames(void *data) { arrowCloud(data, true, false); }

void drawScreenQuad(int depth, unsigned color, int blend, int) {
    EffectFrame frame;
    request(HostScreenQuad, (unsigned)&frame, depth, color, blend);
}

static void submit(Task *task, bool update, Vec4 **eyes = nullptr) {
    EffectFrame frame;
    request(HostFlames, (unsigned)task, (unsigned)&frame, update, (unsigned)eyes);
}

void nativeFlames(FlameTask *task, bool update) {
    submit(task, update);
}

void createStage6Fire() {
    auto *fire = (Campfire *)createTask(updateCampfire, 23000, sizeof(Campfire), "CmpFr");
    if (!fire) return;
    fire->alternate = drawCampfire;
    fire->group = 17;
    request(HostStartCampfire, (unsigned)fire, (unsigned)&fire->center);
}

static void campfire(Campfire *fire, bool update) {
    if (!positionIsActive(&fire->center)) return;
    Vec4 *eyes[] = {&primaryCamera->eye, &secondaryCamera->eye};
    submit(fire, update, eyes);
}

void updateCampfire(void *data) {
    if (stageSignals & EndStage) {
        request(HostDropFlames, (unsigned)data);
        destroyTask((Task *)data);
        return;
    }
    campfire((Campfire *)data, true);
}

void drawCampfire(void *data) { campfire((Campfire *)data, false); }

static void contact(short count, bool torches) {
    auto *body = (FlameContact *)createTask(updateFlameContact, 20000, sizeof(FlameContact), "KA_HIT");
    if (!body) return;
    request(HostBodyStartFlame, (unsigned)body, count, torches);
    registerActor(body);
    body->alternate = emptyTask;
    body->group = 17;
}

void updateFlameContact(void *data) {
    auto *body = (FlameContact *)data;
    if (stageSignals & EndStage) {
        unregisterActor(body);
        destroyTask(body);
        return;
    }
    request(HostBodyStepFlame, (unsigned)body);
}

extern int effectViewIndex;
static_assert(sizeof(ItemFlash) == 60 && sizeof(ItemSmoke) == 268);
static_assert(sizeof(ItemSparks) == 1752 && sizeof(ItemFragments) == 600);
static_assert(__builtin_offsetof(ItemFragments, phase) == 560);

extern const TaskCallback itemImpacts[] = {updateItemFlash, drawItemFlash, updateItemSmoke, drawItemSmoke,
                                          updateItemSparks, drawItemSparks, updateItemFragments, drawItemFragments};
void createItemLight(Vec4 *position) {
    request(HostItemLight, (unsigned)position, (unsigned)itemImpacts);
}

static void itemParticle(void *data, unsigned kind, bool update) {
    EffectFrame frame;
    if (request(HostItemParticle, (unsigned)data, kind, (unsigned)&frame,
                update ? 1 | (stageSignals & EndStage ? 2 : 0) : 0))
        effectViewIndex = frame.split;
}
void updateItemFlash(void *data) { itemParticle(data, 0, true); }
void drawItemFlash(void *data) { itemParticle(data, 0, false); }
void updateItemSmoke(void *data) { itemParticle(data, 1, true); }
void drawItemSmoke(void *data) { itemParticle(data, 1, false); }
void updateItemSparks(void *data) { itemParticle(data, 2, true); }
void drawItemSparks(void *data) { itemParticle(data, 2, false); }
void updateItemFragments(void *data) { itemParticle(data, 3, true); }
void drawItemFragments(void *data) { itemParticle(data, 3, false); }
