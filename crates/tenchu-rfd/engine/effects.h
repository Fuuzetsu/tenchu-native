#pragma once
#include "effect_render.h"

void createGunHit(Vec4 *point, bool body);

struct EffectFrame {
    EffectFrame();
    Vec4 *wind;
    unsigned split, online;
    float width, height;
    Matrix4 *view[2], *projection[2];
    EffectWord *words;
    unsigned *offsets, *length, *countByView;
    unsigned cameras[2];
};
