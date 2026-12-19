#include "host.h"
#include "block_pool.h"
#include "legacy_files.h"
#include "model.h"
#include "render.h"
#include "texture_cache.h"

extern void *graphicsDevice;
static_assert(__builtin_offsetof(LegacyModel, slot) == 2124);

int LegacyModel::open(void *gpu, const char *name, int meshMode) {
    return request(HostOpenLegacy, (unsigned)this, (unsigned)gpu, (unsigned)name, meshMode);
}
int LegacyModel::close(int all) {
    return request(HostCloseLegacy, (unsigned)this, all);
}

int legacyFileIndex(const LegacyModel *model) {
    return request(HostLegacyIndex, (unsigned)model->path, (unsigned)legacyFiles);
}
