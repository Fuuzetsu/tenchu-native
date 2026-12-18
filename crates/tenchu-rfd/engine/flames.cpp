// The legacy task pool still owns the task and its block reservations.
// Only the live position list and the shared effect queue cross the boundary.
#include "host.h"
#include "controller.h"
#include "effect_render.h"
#include "flame_effects.h"
#include "screen.h"
#include "screen_capture.h"
#include "stage.h"
#include "view.h"
#include "wind.h"

void nativeNewFlame(FlameTask *task) {
    unsigned kind = task->alternate == drawCandles ? 0 : task->alternate == drawTorches ? 1 : 2;
    request(HostStartFlames, (unsigned)task, kind, task->capacity, (unsigned short)task->flags);
}

void nativeDropFlame(FlameTask *task) { request(HostDropFlames, (unsigned)task); }

static void submit(Task *task, Vec4 *sites, short *lights, int count, bool update, Vec4 **eyes = nullptr) {
    struct Frame {
        Vec4 *sites;
        short *lights;
        int count;
        Vec4 *wind;
        unsigned split, online;
        float width, height;
        Matrix4 *view[2], *projection[2];
        EffectWord *words;
        unsigned *offsets, *length, *countByView;
        unsigned additive, alpha, capture;
    } frame = {
        sites, lights, count,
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
    submit(task, task->positions, task->lightIds, *task->count, update);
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
    submit(fire, &fire->center, nullptr, 1, update, eyes);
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
