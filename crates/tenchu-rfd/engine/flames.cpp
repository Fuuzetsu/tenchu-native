// The legacy task pool still owns the task and its block reservations.
#include "host.h"
#include "body_list.h"
#include "controller.h"
#include "effect_render.h"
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

static void submit(Task *task, bool update, Vec4 **eyes = nullptr) {
    struct Frame {
        Vec4 *wind;
        unsigned split, online;
        float width, height;
        Matrix4 *view[2], *projection[2];
        EffectWord *words;
        unsigned *offsets, *length, *countByView;
        unsigned additive, alpha, capture;
    } frame = {
        stageWind ? &stageWind->velocity : 0,
        (gameFlags & SplitScreen) != 0, (unsigned)onlineSessionActive(),
        captureWidth, captureHeight,
        {&firstViewMatrix, &secondViewMatrix}, {&firstProjection, &secondProjection},
        effectWords, effectOffsets, effectWordCount, effectCount,
        EFFECT_ADDRESS(drawTextureQuad<BlendOne>),
        EFFECT_ADDRESS(drawTextureQuad<InverseSourceAlpha>),
        EFFECT_ADDRESS(drawCaptureQuad)
    };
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
