#include "host.h"
#include "game_state.h"
#include "model_motion.h"
#include "model_frame.h"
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

static_assert(sizeof(LegacyModel) == 2132 && sizeof(LegacyMaterial) == 124);

static void legacyDraw(Service op, unsigned value) {
    unsigned scene[] = {(unsigned)&legacyLights, (unsigned)&actorLights,
                        (unsigned)&modelViewTransform, gameMode,
                        (unsigned)modelHighlight, (unsigned)highlightLevel,
                        (unsigned)legacyItems, (unsigned)legacyEquipment};
    request(op, value, deviceAddress(), (unsigned)scene);
}

void LegacyModel::draw() { legacyDraw(HostDrawLegacyMesh, (unsigned)this); }
void drawLegacyItem(int id) { legacyDraw(HostDrawLegacyItem, id); }
