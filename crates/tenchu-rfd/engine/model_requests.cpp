#include "host.h"
#include "model_pool.h"
#include "stage_resources.h"
#include "controller.h"
#include "loadout.h"
#include "model_draw.h"
#include "save.h"
#include "screen.h"
#include "settings.h"

extern void *graphicsDevice;
int playerModels[3] = {2,6,9};

struct ModelSources {
    ModelPool *pool=&modelPool;
    ModelAttachment *cloth=activeCloth;
    void *device=graphicsDevice;
    ModelResource *slots=modelResources;
    const ModelFiles *files=modelFiles;
    ModelLocation *base=modelLocations, *extra=extraModelLocations;
    LegacyModel *items=legacyItems, *equipment=legacyEquipment;
    const char **itemPaths=itemFiles, **equipmentPaths=equipmentFiles;
    Loadout *bags=loadouts;
    unsigned layout=stageLayout, flags=progress.flags[1], split=gameFlags & SplitScreen;
    unsigned language=gameLanguage, online=onlineSessionActive();
};

static_assert(__builtin_offsetof(StageLoad, modelPhase) == 0x32);
static_assert(sizeof(ModelSources)==68 && sizeof(ModelLocation)==24);

int loadModelAs(StageLoad *load, int source, int slot, int flags) {
    ModelSources scene;
    unsigned entry[]={unsigned(source), unsigned(slot), unsigned(flags)};
    return request(HostLoadModelSlot, (unsigned)&scene, (unsigned)load, (unsigned)entry);
}
int loadModelSlot(StageLoad *load, int slot, int flags) {
    return loadModelAs(load, slot, slot, flags);
}
int loadSelectedModel(StageLoad *load, int, int slot, int flags) {
    return loadModelSlot(load, slot, flags);
}

int loadModelRequests(StageLoad *load, const ModelRequest *list) {
    ModelSources scene;
    return request(HostLoadModelList, (unsigned)&scene, (unsigned)load, (unsigned)list);
}
int releaseModelRequests(const ModelRequest *list) {
    return request(HostReleaseModelList, (unsigned)modelResources, (unsigned)list);
}
void mergeModelRequests(ModelRequest *dest, const ModelRequest *left, const ModelRequest *right) {
    request(HostMergeModelLists, (unsigned)dest, (unsigned)left, (unsigned)right);
}
