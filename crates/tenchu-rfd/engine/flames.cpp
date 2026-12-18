// The legacy task pool still owns the task and its block reservations.
// Only the live position list and the shared effect queue cross the boundary.
#include "host.h"
#include "controller.h"
#include "effect_render.h"
#include "flame_effects.h"
#include "screen.h"
#include "screen_capture.h"
#include "wind.h"

void nativeNewFlame(FlameTask *task) {
    unsigned kind = task->alternate == drawCandles ? 0 : task->alternate == drawTorches ? 1 : 2;
    request(HostStartFlames, (unsigned)task, kind, task->capacity, (unsigned short)task->flags);
}

void nativeDropFlame(FlameTask *task) { request(HostDropFlames, (unsigned)task); }

void nativeFlames(FlameTask *task, bool update) {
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
        task->positions, task->lightIds, *task->count,
        stageWind ? &stageWind->velocity : 0,
        (gameFlags & SplitScreen) != 0, (unsigned)onlineSessionActive(),
        captureWidth, captureHeight,
        {&firstViewMatrix, &secondViewMatrix}, {&firstProjection, &secondProjection},
        effectWords, effectOffsets, effectWordCount, effectCount,
        EFFECT_ADDRESS(drawTextureQuad<BlendOne>),
        EFFECT_ADDRESS(drawTextureQuad<InverseSourceAlpha>),
        EFFECT_ADDRESS(drawCaptureQuad)
    };
    request(HostFlames, (unsigned)task, (unsigned)&frame, update);
}
