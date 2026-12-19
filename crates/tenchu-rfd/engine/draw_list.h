#pragma once
#include "model_draw.h"

struct FrameList {
    ModelDrawNode *head = &drawHead, *tail = &drawTail;
    ModelDrawNode *markers = layerMarkers, *ends = layerEnds;
    Vec4 *vectors = layerVectors;
    int *requests = &modelDrawRequests, *skipped = &skippedModels;
    short *last = &lastModelId;
};

struct MotionScene {
    unsigned gameMode, device, scratch, flags, active, display;
    unsigned index, resources, files, bounds;
    int frames;
    MotionScene(ModelLighting *model, int frames);
};

struct DrawWorld {
    FrameList list;
    struct ModelResource *resources;
    Matrix4 *projectionMatrix, *bounds;
    unsigned frame;
    int fade;
    unsigned split, display, end;
    DrawWorld();
};
