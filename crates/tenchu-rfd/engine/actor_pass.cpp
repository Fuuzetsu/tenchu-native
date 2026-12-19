#include "host.h"
#include "game_state.h"
#include "model_motion.h"
#include "model_frame.h"
#include "model_render.h"

unsigned deviceAddress();

static_assert(sizeof(ModelGroup) == 2792 && __builtin_offsetof(ModelGroup, materials) == 512);
static_assert(__builtin_offsetof(Model, queryPending) == 0x56);
static_assert(__builtin_offsetof(Model, showAxes) == 0x59);
static_assert(__builtin_offsetof(Model, minimum) == 0x6c);
static_assert(__builtin_offsetof(BoneDescription, parent) == 204 && sizeof(BoneDescription) == 224);
static_assert(__builtin_offsetof(Model, drawEnabled) == 0x5a);
static_assert(__builtin_offsetof(Model, useDetail) == 0x64);
static_assert(__builtin_offsetof(Model, blendMode) == 0x90);
static_assert(__builtin_offsetof(Model, rootPosition) == 0x18b0);
static_assert(__builtin_offsetof(Model, paletteCount) == 0x32a);
static_assert(__builtin_offsetof(Model, palette) == 0x330);

void Model::drawJointAxes() {
    request(HostDrawJointAxes, (unsigned)this, deviceAddress(), (unsigned)&modelViewTransform);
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
