#pragma once
#include "model_draw.h"

struct FrameList {
    ModelDrawNode *head = &drawHead, *tail = &drawTail;
    ModelDrawNode *markers = layerMarkers, *ends = layerEnds;
    Vec4 *vectors = layerVectors;
    int *requests = &modelDrawRequests, *skipped = &skippedModels;
    short *last = &lastModelId;
};
