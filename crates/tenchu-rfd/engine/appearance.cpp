#include "host.h"
#include "legacy_files.h"
#include "model_motion.h"
#include "model_pool.h"
#include "screen.h"

extern void *graphicsDevice;

void initSharedModel(ModelLighting *model, const int *, unsigned, LegacyModel *mesh, int) {
    request(HostInitProp, (unsigned)model, (unsigned)mesh, 1, 1);
}

void initStageProp(ModelLighting *model, const int *, unsigned, LegacyModel *mesh, int) {
    request(HostInitProp, (unsigned)model, (unsigned)mesh, 1, 0);
}

void initLegacyFile(ModelLighting *model, const int *, unsigned, const char *path, signed char mode) {
    request(HostInitProp, (unsigned)model, 0, 0, 1);
    LegacyModel *mesh = acquireLegacyInstance();
    mesh->open(graphicsDevice, path, mode);
    model->legacy = mesh;
}

void initLegacyItem(ModelLighting *model, const int *offset, unsigned variant, int file, signed char mode) {
    initLegacyFile(model, offset, variant, legacyFiles[file], mode);
}

int loadActorModel(ModelLighting *model, int id, int) {
    if (!request(HostBeginAppearance, (unsigned)model, id, (unsigned)modelResources,
                 gameFlags & SplitScreen)) return 0;
    auto *source = modelResources[id].model;
    auto *instance = model->instance = acquireModel();
    if (!instance->open(graphicsDevice, modelFiles[source->resourceId].mesh)
        || (modelFiles[id].motion && modelResources[id].animations
            && !instance->loadMotion(modelFiles[id].motion, 0))) {
        releaseModel(instance);
        return 0;
    }
    return request(HostFinishAppearance, (unsigned)model, id, (unsigned)modelResources, 1);
}

int setActorAppearance(ModelLighting *model, int id) {
    if (!request(HostChangeAppearance, (unsigned)model, id, (unsigned)modelResources)) return 0;
    model->instance->releaseAttachments();
    copyModelParts(model->instance, modelResources[id].model);
    return request(HostFinishAppearance, (unsigned)model, id, (unsigned)modelResources);
}

void releaseActorModel(ModelLighting *model) {
    switch (request(HostDropAppearance, (unsigned)model)) {
    case 1:
        releaseModel(model->instance);
        clearActiveAttachments();
        break;
    case 2:
        model->legacy->close(0);
        releaseLegacyInstance(model->legacy);
        break;
    }
}

void releaseLegacyModel(ModelLighting *model) { releaseActorModel(model); }

static_assert(sizeof(ModelLighting) == 408 && __builtin_offsetof(ModelLighting, legacyShared) == 404);
static_assert(__builtin_offsetof(Model, animation) == 0x930 && sizeof(JointPose) == 208);
