#include "host.h"
#include "model_pool.h"
#include "model_render.h"
#include "legacy_files.h"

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
