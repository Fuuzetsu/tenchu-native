#pragma once
#include "effect_render.h"

struct EffectFrame {
    EffectFrame();
    Vec4 *wind;
    unsigned split, online;
    float width, height;
    Matrix4 *view[2], *projection[2];
    EffectWord *words;
    unsigned *offsets, *length, *countByView;
    unsigned additive, alpha, capture, transformed;
    unsigned overlay[2], cameras[2];
    unsigned fan, points, lines, ortho[2], subtract;
};
