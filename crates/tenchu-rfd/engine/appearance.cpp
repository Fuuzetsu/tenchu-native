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
    request(HostInitFileProp, (unsigned)model, (unsigned)graphicsDevice, (unsigned)path, mode);
}
void initLegacyItem(ModelLighting *model, const int *offset, unsigned variant, int file, signed char mode) {
    initLegacyFile(model, offset, variant, legacyFiles[file], mode);
}

struct Figure {
    ModelAttachment *cloth=activeCloth;
    void *device=graphicsDevice;
    ModelResource *slots=modelResources;
    const ModelFiles *files=modelFiles;
    unsigned split=gameFlags & SplitScreen;
};

int loadActorModel(ModelLighting *model, int id, int) {
    Figure scene;
    return request(HostBeginAppearance, (unsigned)model, id, (unsigned)&scene);
}
int setActorAppearance(ModelLighting *model, int id) {
    Figure scene;
    return request(HostChangeAppearance, (unsigned)model, id, (unsigned)&scene);
}
void releaseActorModel(ModelLighting *model) {
    request(HostDropAppearance, (unsigned)model, (unsigned)activeCloth);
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
