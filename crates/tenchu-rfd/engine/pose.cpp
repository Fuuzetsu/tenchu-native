#include "host.h"
#include "game_state.h"
#include "ground_effects.h"
#include "model_motion.h"
#include "stage_collision.h"
#include "resource.h"

void updateJointBounds(ModelLighting *model) { request(HostJointBounds, (unsigned)model); }

int updateModelPose(ModelLighting *model) {
    auto *work = (CollisionWork *)spriteBuffer;
    unsigned index = (unsigned)&work->best[0].index;
    if (request(HostPreparePose, (unsigned)model, gameMode, index))
        model->instance->advanceMotion();
    unsigned result = request(HostPose, (unsigned)model, (unsigned)jointToBone, index);
    for (unsigned dust = result & ~1u; dust; dust &= dust - 1)
        createGroundDust2(&model->joints[__builtin_ctz(dust)].position);
    return result & 1;
}

static_assert(__builtin_offsetof(Model, specialPose) == 0x5e);
static_assert(__builtin_offsetof(Model, floorHeight) == 0x84);
static_assert(__builtin_offsetof(Model, frameCount) == 0x18a8);
static_assert(__builtin_offsetof(Model, animation) == 0x930);
static_assert(__builtin_offsetof(Model, blending) == 0x18ad);
static_assert(__builtin_offsetof(ModelLighting, localMin) == 224);
static_assert(__builtin_offsetof(ModelLighting, motionFlags) == 80);
static_assert(__builtin_offsetof(ModelLighting, instance) == 384);
static_assert(__builtin_offsetof(Model, world) == 16);
static_assert(__builtin_offsetof(Model, palette) == 0x330);
static_assert(__builtin_offsetof(Model, skeleton) == 0x938);
static_assert(__builtin_offsetof(Model, bones) == 0x940);
static_assert(sizeof(ModelBone) == 112 && sizeof(BoneDescription) == 224);
static_assert(__builtin_offsetof(BoneDescription, paletteIndex) == 207);
