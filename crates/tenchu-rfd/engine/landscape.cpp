#include "host.h"
#include "legacy_files.h"
#include "model_frame.h"
#include "model_render.h"
#include "screen.h"
#include "resource.h"
#include "skill_demo.h"
#include "stage.h"

int modelHighlight, highlightLevel;
ModelLighting *remoteEffectModels[32];
int remoteEffectIds[32], remoteEffectCount;

static_assert(sizeof(StagePart) == 80);
static_assert(__builtin_offsetof(StageMesh, animatedTexture) == 0x18c);
static_assert(__builtin_offsetof(StageMesh, visible) == 0x1c0);
static_assert(__builtin_offsetof(StageMesh, vertices) == 0x1c8);
static_assert(__builtin_offsetof(StageMesh, textures) == 0x1f8);
static_assert(__builtin_offsetof(StageMesh, lastGroup) == 0x2520);
static_assert(__builtin_offsetof(StageMesh, parts) == 0x2588);
static_assert(__builtin_offsetof(StageMesh, partCount) == 0x25808);
static_assert(__builtin_offsetof(StageDrawNode, mesh) == 0x1a514);

static_assert(__builtin_offsetof(StageMesh, textureGroup) == 0x8c);
static_assert(__builtin_offsetof(StageMesh, vertexCount) == 0x2524);
static_assert(__builtin_offsetof(StageMesh, indexCount) == 0x253c);
static_assert(__builtin_offsetof(StageMesh, textureCount) == 0x2554);

StageMesh::StageMesh() { memset(this, 0, sizeof(*this)); }
StageMesh::~StageMesh() { close(); }
void StageMesh::setName(const char *path) { strcpy(name, path); }
int StageMesh::open(void *gpu, const char *filename) {
    return request(HostOpenArea, (unsigned)this, (unsigned)gpu, (unsigned)filename, (unsigned)mediaRoot);
}
int StageMesh::close() { return request(HostCloseArea, (unsigned)this); }

void initStageDraw(StageDrawNode *node, StageMesh *mesh, int) {
    request(HostInitStageDraw, (unsigned)node, (unsigned)mesh);
}

void queueRemoteEffect(ModelLighting *model, int id) {
    if (remoteEffectCount >= 32) return;
    remoteEffectModels[remoteEffectCount] = model;
    remoteEffectIds[remoteEffectCount++] = id;
}
