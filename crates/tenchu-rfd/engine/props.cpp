#include "host.h"
#include "block_pool.h"
#include "legacy_files.h"
#include "model.h"
#include "render.h"
#include "texture_cache.h"

extern void *graphicsDevice;
extern "C" void *uploadGraphicsBuffer(const void *, unsigned);
static_assert(sizeof(TextureSlot) == 40 && __builtin_offsetof(TextureSlot, texture) == 36);
static_assert(__builtin_offsetof(LegacyModel, slot) == 2124);

namespace {
struct Upload {
    LegacyModel *mesh;
    void *file;
    const void *vertices, *indices;
    unsigned vertexBytes, indexBytes;
    void finish() {
        if (!file) return;
        mesh->vertices = (GraphicsBuffer *)uploadGraphicsBuffer(vertices, vertexBytes);
        mesh->indices = uploadGraphicsBuffer(indices, indexBytes);
        resourcePool.release(&file);
    }
};
bool propsReady;
}

int LegacyModel::open(void *gpu, const char *name, int meshMode) {
    Upload upload{};
    unsigned context[] = {(unsigned)gpu, (unsigned)textureCache.slots, (unsigned)name, (unsigned)meshMode};
    if (!request(HostOpenLegacy, (unsigned)this, (unsigned)context, (unsigned)&upload)) return 0;
    upload.finish();
    return 1;
}

int LegacyModel::close(int all) {
    void *buffers[2] = {};
    request(HostCloseLegacy, (unsigned)this, all, (unsigned)buffers);
    for (auto *buffer : buffers) releaseGraphicsResource(buffer);
    return 1;
}

int loadStageProps(int stage) {
    if (propsReady) return 1;
    Upload upload{};
    unsigned context[] = {(unsigned)graphicsDevice, (unsigned)textureCache.slots, (unsigned)legacyStageLists,
                          (unsigned)legacyFiles, (unsigned)legacyNormalIds};
    if (request(HostNextStageProp, stage, (unsigned)stageProps, (unsigned)context, (unsigned)&upload)) {
        upload.finish();
        return 0;
    }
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
