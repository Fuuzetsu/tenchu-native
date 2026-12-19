#include "host.h"
#include "model_pool.h"
#include "model_motion.h"
#include "model_render.h"
#include "legacy_files.h"
#include "render.h"
#include "wind.h"
#include "weapon_effects.h"
#include "game_state.h"

void ModelAttachment::step() {
    // The first vertex of a grid can read the preceding 24-byte vertex.
    // Use the Xbox neighbors even when the host globals are reordered.
    unsigned preceding = (unsigned)this - sizeof(ClothVertex);
    if (this == stageCloth) preceding = (unsigned)&legacyEquipment[35].materialCount;
    if (this == activeCloth) preceding = (unsigned)&actorLights.radiusScale;
    request(HostClothStep, (unsigned)this, preceding);
}

static_assert(sizeof(ClothVertex) == 24 && sizeof(AttachmentVertex) == 64);
static_assert(sizeof(ModelAttachment) == 0x32c0);
static_assert(__builtin_offsetof(ModelAttachment, movement) == 0x3230);
static_assert(__builtin_offsetof(ModelLights, radiusScale) == 0x98);
static_assert(__builtin_offsetof(LegacyModel, materialCount) + 24 == sizeof(LegacyModel));

void clearActiveAttachments() { request(HostClothReset, (unsigned)activeCloth); }
void Model::setCloth(int enabled) {
    request(HostClothEnable, (unsigned)activeCloth, (unsigned)this, enabled);
}
void Model::updateAttachments() {
    request(HostClothAttachments, (unsigned)this, (unsigned)&modelViewTransform);
}

void ModelAttachment::makeGrid(int columns, int rows, float dx, float dy) {
    float spacing[]{dx, dy};
    request(HostClothGrid, (unsigned)this, columns, rows, (unsigned)spacing);
}
void ModelAttachment::init(void *graphicsDevice) {
    request(HostClothInit, (unsigned)this, (unsigned)graphicsDevice);
}
int ModelAttachment::load(void *, const unsigned char *data) {
    return request(HostClothLoad, (unsigned)this, (unsigned)data);
}
void ModelAttachment::setFloor(float height) {
    request(HostClothFloor, (unsigned)this, __builtin_bit_cast(unsigned, height));
}
void ModelAttachment::movePins(const ApiMatrix *palette) {
    request(HostClothPins, (unsigned)this, (unsigned)palette);
}
void ModelAttachment::moveWorld(const ApiMatrix *world) {
    request(HostClothWorld, (unsigned)this, (unsigned)world);
}
void ModelAttachment::setCorners(const ApiVector3 *left, const ApiVector3 *right) {
    request(HostClothCorners, (unsigned)this, (unsigned)left, (unsigned)right);
}

void ModelAttachment::shade(const Vec4 *ambient, const Vec4 *color0, const ApiVector4 *pos0,
                            const Vec4 *color1, const ApiVector4 *pos1, const Vec4 *, const ApiVector4 *) {
    // The cloth shader takes three lights but evaluates only the first two.
    const void *lights[]{color0, pos0, color1, pos1};
    request(HostClothLight, (unsigned)this, (unsigned)ambient, (unsigned)lights);
}
void ModelAttachment::flipNormals() { request(HostClothFlip, (unsigned)this); }

static_assert(__builtin_offsetof(Model, floorHeight) == 0x84);
static_assert(__builtin_offsetof(Model, clothEnabled) == 0x93);
static_assert(__builtin_offsetof(Model, attachmentCount) == 0x94);
static_assert(__builtin_offsetof(Model, attachments) == 0x98);
static_assert(__builtin_offsetof(ModelAttachment, unknown3214) == 0x3214);
static_assert(__builtin_offsetof(ModelAttachment, owner) == 0x3294);

unsigned deviceAddress();
extern "C" Texture *uploadTexture(const void *, unsigned, unsigned);

int stageClothCount, stageClothFile;

int loadStageCloth(int stage) {
    struct {
        unsigned char *file, *data;
        unsigned bytes, count;
    } texture;
    int state[] = {stageClothCount, stageClothFile};
    if (!request(HostLoadStageCloth, stage, (unsigned)stageCloth, (unsigned)state, (unsigned)&texture)) return 1;
    auto *resource = uploadTexture(texture.data, texture.bytes, 0);
    request(HostBindStageCloth, (unsigned)&stageCloth[stageClothCount], texture.count,
            (unsigned)resource, (unsigned)texture.file);
    stageClothCount += texture.count;
    ++stageClothFile;
    return 0;
}

void releaseStageCloth() {
    Texture *textures[20];
    unsigned count = request(HostReleaseStageCloth, (unsigned)stageCloth, stageClothCount, (unsigned)textures);
    for (unsigned i = 0; i < count; ++i) releaseGraphicsResource(textures[i]);
    stageClothCount = stageClothFile = 0;
}

static void stageAttachments(bool draw) {
    unsigned scene[] = {deviceAddress(), (unsigned)&legacyLights,
                        (unsigned)&legacyEquipment[35].materialCount, gameMode,
                        stageWind != nullptr, weaponMaster != nullptr};
    request(HostStageCloth, (unsigned)stageCloth, stageClothCount, (unsigned)scene, draw);
}
void updateStageCloth() { stageAttachments(false); }
void drawStageCloth() { stageAttachments(true); }
