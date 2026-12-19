#include "host.h"
#include "block_pool.h"
#include "legacy_files.h"
#include "model.h"
#include "render.h"
#include "texture_cache.h"

extern void *graphicsDevice;
static_assert(__builtin_offsetof(LegacyModel, slot) == 2124);

static bool propsReady;

int LegacyModel::open(void *gpu, const char *name, int meshMode) {
    return request(HostOpenLegacy, (unsigned)this, (unsigned)gpu, (unsigned)name, meshMode);
}
int LegacyModel::close(int all) {
    return request(HostCloseLegacy, (unsigned)this, all);
}

int loadStageProps(int stage) {
    if (propsReady) return 1;
    unsigned context[] = {(unsigned)graphicsDevice, (unsigned)legacyStageLists, (unsigned)legacyFiles,
                          (unsigned)legacyNormalIds};
    if (request(HostNextStageProp, stage, (unsigned)stageProps, (unsigned)context)) return 0;
    propsReady = loadStageCloth(stage);
    return propsReady;
}

void releaseStageProps() {
    unsigned count = request(HostResetStageProps);
    for (unsigned i = 0; i < count; ++i) stageProps[i].close(1);
    releaseStageCloth();
    propsReady = false;
}

int legacyFileIndex(const LegacyModel *model) {
    return request(HostLegacyIndex, (unsigned)model->path, (unsigned)legacyFiles);
}

LegacyModel *acquireLegacyInstance() {
    static LegacyModel instances[100];
    return (LegacyModel *)request(HostAcquireLegacy, (unsigned)instances);
}
void releaseLegacyInstance(LegacyModel *model) { memset(model, 0, sizeof(*model)); }
