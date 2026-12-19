#include "host.h"
#include "game_state.h"
#include "model_motion.h"
#include "model_render.h"
#include "screen_capture.h"

unsigned deviceAddress();
unsigned textureId(Texture *);

static_assert(sizeof(ModelGroup) == 2792 && __builtin_offsetof(ModelGroup, materials) == 512);
static_assert(__builtin_offsetof(Model, drawEnabled) == 0x5a);
static_assert(__builtin_offsetof(Model, useDetail) == 0x64);
static_assert(__builtin_offsetof(Model, blendMode) == 0x90);
static_assert(__builtin_offsetof(Model, rootPosition) == 0x18b0);
static_assert(__builtin_offsetof(Model, paletteCount) == 0x32a);
static_assert(__builtin_offsetof(Model, palette) == 0x330);

void Model::enableDetail(signed char enabled) { useDetail = enabled; }
void Model::forceDetail(signed char level) { detail = level; detailOverride = 1; }
void Model::setTextureSet(int set) { textureSet = set; }

void Model::drawMesh() {
    unsigned scene[] = {(unsigned)&actorLights, gameMode};
    if (!request(HostDrawActorMesh, (unsigned)this, deviceAddress(),
                 (unsigned)&modelViewTransform, (unsigned)scene)) return;
    if (showAxes) drawJointAxes();
    drawAttachments();
}

void Model::drawShadowVolume() {
    unsigned scene[] = {(unsigned)&actorLights, (unsigned)&shadowDirection};
    request(HostDrawActorShadow, (unsigned)this, deviceAddress(),
            (unsigned)&modelViewTransform, (unsigned)scene);
}

void Model::drawCamouflaged() {
    unsigned capture[] = {textureId(captureTexture), __builtin_bit_cast(unsigned, captureWidth),
                          __builtin_bit_cast(unsigned, captureHeight)};
    request(HostDrawActorCapture, (unsigned)this, deviceAddress(),
            (unsigned)&modelViewTransform, (unsigned)capture);
}

void uploadLegacyLights(void *, const ModelLights *settings, const ApiMatrix *world) {
    request(HostLegacyConstants, (unsigned)world, deviceAddress(),
            (unsigned)&modelViewTransform, (unsigned)settings);
}
