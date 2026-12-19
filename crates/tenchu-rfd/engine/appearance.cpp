#include "host.h"
#include "attachment.h"
#include "controller.h"
#include "enemy.h"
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

static_assert(sizeof(ActorAttachment) == 660 && sizeof(EquipmentAttachment) == 2064);
static_assert(__builtin_offsetof(EquipmentAttachment, blood) == 1180);
static_assert(__builtin_offsetof(ActorAttachment, lighting.rotation) == 296);
static_assert(__builtin_offsetof(ActorAttachment, trailFrame) == 584);

struct WeaponBindings {
    TaskCallback local[3] = {updateModelAttachment, updatePairedAttachment, updateEmptyAttachment};
    TaskCallback remote[3] = {updateRemoteAttachment, updateRemotePair, updateRemoteEmpty};
    TaskCallback retire = retireAttachment;
    int *shutdown = &enemyShutdown;
    unsigned client = onlineSessionActive() && !isSessionHost();
};

ActorAttachment *createAttachment(int id, int mode, ModelLighting *model, Actor *actor) {
    WeaponBindings callbacks;
    void *owner[] = {actor, model};
    return (ActorAttachment *)request(HostCreateAttachment, (unsigned)owner, (unsigned)&callbacks, id, mode);
}
ActorAttachment *replaceAttachment(int id, int mode, ActorAttachment *current) {
    WeaponBindings callbacks;
    return (ActorAttachment *)request(HostReplaceAttachment, (unsigned)current, (unsigned)&callbacks, id, mode);
}
void freeAttachment(ActorAttachment *item) {
    request(HostFreeAttachment, (unsigned)item, (unsigned)retireAttachment);
}
void retireAttachment(void *data) {
    auto *item = (ActorAttachment *)data;
    if (request(HostRetireAttachment, (unsigned)item)) {
        releaseLegacyModel(&item->lighting);
        destroyTask(item);
    }
}

static_assert(sizeof(ModelLighting) == 408 && __builtin_offsetof(ModelLighting, legacyShared) == 404);
static_assert(__builtin_offsetof(Model, animation) == 0x930 && sizeof(JointPose) == 208);
