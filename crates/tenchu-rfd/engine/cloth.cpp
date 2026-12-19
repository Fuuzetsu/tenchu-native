#include "host.h"
#include "model_pool.h"
#include "model_motion.h"
#include "model_render.h"
#include "legacy_files.h"
#include "render.h"
#include "wind.h"
#include "weapon_effects.h"
#include "game_state.h"
#include "controller.h"
#include "screen_capture.h"
#include "skill_demo.h"

unsigned textureId(Texture *);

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

static_assert(__builtin_offsetof(ModelGroup, textures) == 152);
static_assert(__builtin_offsetof(Model, textureSet) == 0x329);
static_assert(__builtin_offsetof(Model, bones) == 0x940 && sizeof(ModelBone) == 112);

void Model::drawAttachments() {
    if (demoFlags & 1) return;
    saveModelStates(device);
    request(HostDrawAttachments, (unsigned)this, deviceAddress(),
            (unsigned)&actorLights, (unsigned)&modelViewTransform);
    restoreModelStates(device);
}

void drawCamouflageCloth() {
    unsigned active = request(HostPrepareCamouflage, (unsigned)activeCloth,
                              (unsigned)&modelViewTransform, (unsigned)&actorLights.radiusScale,
                              gameFlags & GamePaused);
    bool split = (gameFlags & SplitScreen) && !isSessionConnected();
    for (int view = 0; view < (split ? 2 : 1); ++view) {
        for (int i = 0; i < 2; ++i) {
            if (!(active & (1u << i))) continue;
            ModelAttachment &part = activeCloth[i];
            if (split) setModelViewport(view);
            part.viewCount = split ? 2 : 0;
            part.rightView = view;
            part.owner->drawMesh();
            saveModelStates(part.device);
            float size[] = {captureWidth, captureHeight};
            request(HostDrawCamouflage, (unsigned)&part, deviceAddress(),
                    textureId(captureTexture), (unsigned)size);
            restoreModelStates(part.device);
            if (split) setModelViewport(-1);
        }
    }
}
