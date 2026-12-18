#include "host.h"
#include "game_state.h"
#include "ground_effects.h"
#include "model_motion.h"
#include "stage_collision.h"
#include "resource.h"
#include "screen.h"
#include "native_tools.h"

unsigned deviceAddress();

void updateJointBounds(ModelLighting *model) { request(HostJointBounds, (unsigned)model); }

int updateModelPose(ModelLighting *model) {
    auto *work = (CollisionWork *)spriteBuffer;
    unsigned index = (unsigned)&work->best[0].index;
    unsigned view[] = {(unsigned)gameMode, deviceAddress(), (unsigned)&modelViewTransform,
                       gameFlags & SplitScreen, nativeActiveModel(model->instance)};
    unsigned result = request(HostPose, (unsigned)model, (unsigned)jointToBone, index, (unsigned)view);
    for (unsigned dust = result & ~1u; dust; dust &= dust - 1)
        createGroundDust2(&model->joints[__builtin_ctz(dust)].position);
    return result & 1;
}

int boundsOutsideView(const ApiVector3 &minimum, const ApiVector3 &maximum) {
    return request(HostBoundsOutsideView, deviceAddress(), (unsigned)&minimum, (unsigned)&maximum);
}

void Model::rotateJoint(float x, float y, float z, int joint) {
    float angles[] = {x, y, z};
    request(HostRotateJoint, (unsigned)this, jointToBone[joint], (unsigned)angles,
            (unsigned)&modelViewTransform);
}

void attachBonePosition(ModelBone *bones, const BoneDescription *skeleton, int index) {
    request(HostAttachBone, (unsigned)bones, (unsigned)&skeleton[index], index);
}

int actorMotionPosition(Vec4 *out, int bank, ModelLighting *, int clip, int frame) {
    request(HostSampleMotion, (unsigned)out, (unsigned)modelResources[bank].animations, clip, frame);
    return 1;
}

static_assert(__builtin_offsetof(Model, boneCount) == 0x1890);
static_assert(__builtin_offsetof(Model, minimum) == 0x6c);
static_assert(__builtin_offsetof(Model, externalMotion) == 0x18d4);
static_assert(__builtin_offsetof(ModelBone, adjustment) == 88);
static_assert(sizeof(MotionHeader) == 16 && sizeof(MotionKey) == 8);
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
