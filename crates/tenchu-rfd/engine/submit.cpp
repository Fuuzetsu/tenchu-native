#include "host.h"
#include "fade.h"
#include "model.h"
#include "model_draw.h"
#include "model_motion.h"
#include "stealth.h"
#include "projection.h"
#include "screen.h"
#include "view.h"

ModelDrawNode drawHead, drawTail;
ModelDrawNode layerMarkers[DrawLayers], layerEnds[DrawLayers];
Vec4 layerVectors[DrawLayers];
int modelDrawRequests, skippedModels;
short lastModelId;
ApiMatrix boundsTransform;

namespace {
struct List {
    ModelDrawNode *head = &drawHead, *tail = &drawTail;
    ModelDrawNode *markers = layerMarkers, *ends = layerEnds;
    Vec4 *vectors = layerVectors;
    int *requests = &modelDrawRequests, *skipped = &skippedModels;
    short *last = &lastModelId;
};

struct World {
    List list;
    ModelResource *resources = modelResources;
    ApiMatrix *projectionMatrix = &projection, *bounds = &boundsTransform;
    unsigned frame = renderFrame;
    int fade = screenFadeAlpha;
    unsigned split = gameFlags & SplitScreen;
    unsigned display = displayFlags, end = stageSignals & EndStage;
};

int submit(ModelLighting *model, int mode, bool actor) {
    World world;
    unsigned key = request(HostDrawModel, (unsigned)&world, (unsigned)model, mode, actor);
    if (key == 0x80000000) {
        setActorAppearance(model, model->modelId);
        model->flags |= 0x1000;
        return -1;
    }
    return (int)key;
}
}

void initModelDrawList() {
    List list;
    request(HostInitModelList, (unsigned)&list);
}
void insertModelMarker(ModelDrawNode *node) {
    List list;
    request(HostInsertModelMarker, (unsigned)&list, (unsigned)node);
}
int submitModelNode(ModelDrawNode *node, int mode) {
    List list;
    return request(HostSubmitModelNode, (unsigned)&list, (unsigned)node, mode);
}
void saveModelProjection() {
    request(HostSaveModelProjection, (unsigned)&primaryView.viewProjection,
            (unsigned)&secondaryView.viewProjection, gameFlags & GamePaused);
    activeView = &primaryView;
}
void setBoundsTransform(const Matrix4 *transform) {
    memcpy(&boundsTransform, transform, sizeof(boundsTransform));
}
void updateModelBounds(ModelLighting *model) {
    request(HostModelBounds, (unsigned)model, (unsigned)&boundsTransform);
}
void setModelLights(ModelLighting *model, unsigned short a, unsigned short b,
                    unsigned short c, unsigned short d, unsigned short ambient) {
    unsigned short lights[] = {a, b, c, d, ambient};
    request(HostModelLights, (unsigned)model, (unsigned)lights);
}
void attachModel(ModelLighting *model, ModelLighting *parent, int joint, int mode) {
    request(HostAttachModel, (unsigned)model, (unsigned)parent, joint, mode);
}
int drawActorModel(ModelLighting *model, int mode) { return submit(model, mode, true); }
int drawModel(ModelLighting *model, int mode) { return submit(model, mode, false); }

static_assert(sizeof(ModelDrawNode) == 16 && __builtin_offsetof(ModelDrawNode, previous) == 12);
static_assert(__builtin_offsetof(ModelLighting, nearest) == 352);
static_assert(__builtin_offsetof(ModelLighting, worldMin) == 256);
static_assert(__builtin_offsetof(ModelLighting, requestedFrame) == 372);
static_assert(__builtin_offsetof(ModelLighting, submittedFrame) == 376);
static_assert(__builtin_offsetof(ModelLighting, ambientIndex) == 382);

StealthNeedle *createStealthNeedle(Actor *actor, short joint) {
    return (StealthNeedle *)request(HostStartNeedle, (unsigned)actor, joint,
                                    (unsigned)updateStealthNeedle);
}

void updateStealthNeedle(void *task) {
    auto *needle = (StealthNeedle *)task;
    World world;
    unsigned resume = 0;
    for (;;) {
        resume = request(HostStepNeedle, (unsigned)task, (unsigned)&world, resume);
        switch (resume) {
        case 0: return;
        case 1: initLegacyItem(&needle->model, nullptr, 0, 6, 0); break;
        case 2: releaseLegacyModel(&needle->model); break;
        default: fail("Invalid stealth needle", resume);
        }
    }
}

static_assert(sizeof(StealthNeedle) == 456 && __builtin_offsetof(StealthNeedle, actor) == 440);
static_assert(__builtin_offsetof(ModelLighting, unknown166) == 358);
static_assert(__builtin_offsetof(ModelLighting, viewDetail) == 380);
