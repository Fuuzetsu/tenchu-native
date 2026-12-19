#include "host.h"
#include "actor_animation.h"
#include "scene_actor.h"
#include "controller.h"
#include "game_state.h"
#include "ground_effects.h"
#include "model_motion.h"
#include "model_pool.h"
#include "stage_collision.h"
#include "resource.h"
#include "screen.h"
#include "native_tools.h"

unsigned deviceAddress();

void updateJointBounds(ModelLighting *model) { request(HostJointBounds, (unsigned)model); }

extern ApiMatrix boundsTransform;

namespace {
struct Scene {
    unsigned gameMode, device, scratch, flags, active, display;
    unsigned index, resources, files, bounds;
    int frames;
};

unsigned run(Service service, ModelLighting *model, unsigned bank = 0, unsigned clip = 0,
             int frames = 0) {
    auto *work = (CollisionWork *)spriteBuffer;
    Scene scene = {(unsigned)gameMode, deviceAddress(), (unsigned)&modelViewTransform,
                   gameFlags, nativeActiveModel(model->instance), displayFlags,
                   (unsigned)&work->best[0].index,
                   (unsigned)modelResources, (unsigned)modelFiles, (unsigned)&boundsTransform, frames};
    unsigned result = request(service, (unsigned)model, (unsigned)&scene, bank, clip);
    for (unsigned dust = result & ~1u; dust; dust &= dust - 1)
        createGroundDust2(&model->joints[__builtin_ctz(dust)].position);
    return result & 1;
}
}

int updateModelBlend(ModelLighting *model) { return run(HostPose, model); }
int advanceModelAnimation(ModelLighting *model) { return run(HostAdvanceModel, model); }

void initModelAnimation(ModelLighting *model, int bank, int clip) {
    run(HostInitMotion, model, bank, clip);
}
void initExternalMotion(ModelLighting *model, unsigned char *bank, unsigned index) {
    run(HostExternalMotion, model, (unsigned)bank, index);
}
void initMotionAtOffset(ModelLighting *model, unsigned char *bank, unsigned offset) {
    run(HostOffsetMotion, model, (unsigned)bank, offset);
}
void initBaseMotion(ModelLighting *model, unsigned offset) {
    run(HostBaseMotion, model, 0, offset);
}
int blendModelAnimation(ModelLighting *model, int bank, unsigned offset, int frames) {
    return run(HostBlendMotion, model, bank, offset, frames);
}
int blendExternalMotion(ModelLighting *model, unsigned char *bank, unsigned index, int frames) {
    return run(HostBlendExternal, model, (unsigned)bank, index, frames);
}

void setJointMatrices(ModelLighting *model) { request(HostResetJoints, (unsigned)model); }
void resetJointWorld(ModelLighting *model) { setJointMatrices(model); }
void jointPosition(Vec4 *out, ModelLighting *model, int joint) {
    request(HostJointPosition, (unsigned)out, (unsigned)model, joint);
}
void attachmentMatrix(Matrix4 *out, ModelLighting *parent, int joint, int mode) {
    unsigned params[] = {displayFlags, (unsigned)modelResources, (unsigned)mode};
    request(HostAttachmentMatrix, (unsigned)out, (unsigned)parent, joint, (unsigned)params);
}

static_assert(sizeof(ModelResource) == 0x110 && sizeof(ModelFiles) == 16);
static_assert(__builtin_offsetof(ModelLighting, parent) == 68);
static_assert(__builtin_offsetof(ModelLighting, frame) == 96);
static_assert(__builtin_offsetof(ModelLighting, origin) == 144);
static_assert(__builtin_offsetof(ModelLighting, attachmentMode) == 218);
static_assert(__builtin_offsetof(ModelLighting, slowFrames) == 360);
static_assert(__builtin_offsetof(ModelLighting, format) == 364);

int boundsOutsideView(const ApiVector3 &minimum, const ApiVector3 &maximum) {
    return request(HostBoundsOutsideView, deviceAddress(), (unsigned)&minimum, (unsigned)&maximum);
}

void Model::rotateJoint(float x, float y, float z, int joint) {
    float angles[] = {x, y, z};
    request(HostRotateJoint, (unsigned)this, joint, (unsigned)angles,
            (unsigned)&modelViewTransform);
}

static_assert(sizeof(Model) == 0x18f0 && sizeof(ModelGroup) == 2792);
static_assert(__builtin_offsetof(ModelPool, groups) == 667520);
static_assert(__builtin_offsetof(Model, textures) == 0x278);
static_assert(__builtin_offsetof(Model, meshPhase) == 0x61);

ApiMatrix modelViewTransform;
extern void *graphicsDevice;

Model *acquireModel() {
    return (Model *)request(HostAcquireModel, (unsigned)&modelPool);
}
void releaseModel(Model *m) { request(HostReleaseModel, (unsigned)m); }
int Model::releaseAttachments() { return request(HostReleaseAttachments, (unsigned)this); }
void copyModelParts(Model *out, const Model *source) {
    request(HostCopyMesh, (unsigned)out, (unsigned)source, (unsigned)&modelPool);
}

static int openCharacter(Service service, Model *m, const char *file, void *device) {
    unsigned scene[] = {(unsigned)&modelPool, (unsigned)activeCloth, (unsigned)device};
    return request(service, (unsigned)m, (unsigned)file, (unsigned)scene);
}
int Model::open(void *device, const char *file) {
    return openCharacter(HostOpenModel, this, file, device);
}
int Model::loadMotion(const char *file, int) {
    return openCharacter(HostOpenMotion, this, file, graphicsDevice);
}

float fitAnimationPose(JointPose *saved, ModelLighting *model, int id) {
    request(HostFitPose, (unsigned)saved, (unsigned)model, id, (unsigned)modelResources);
    return 0;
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
static_assert(__builtin_offsetof(Model, groups) == 0x88);
static_assert(__builtin_offsetof(ModelLighting, modelId) == 216);

AnimationChange playerAnimationChanges[2];
int jointLeader;

static void play(Actor *actor, int animation, int frames, Service service) {
    unsigned report[] = {(unsigned)playerActors, (unsigned)&stageActors,
                         (unsigned)playerAnimationChanges, (unsigned)actorAnimationChanges,
                         (unsigned)jointPlayback, (unsigned)jointLeader};
    run(service, &actor->lighting, animation,
        onlineSessionActive() && isSessionHost() ? (unsigned)report : 0, frames);
}
void playActorAnimation(Actor *actor, int animation, int frames) {
    play(actor, animation, frames, HostPlayActor);
}
void playSharedAnimation(Actor *actor, int animation, int frames) {
    play(actor, animation, frames, HostPlayShared);
}

void updateActorAnimation(Actor *actor) {
    unsigned next[3] = {0, 0, ~0u};
    ModelLighting *model = &actor->lighting;
    if (run(HostActorPlayback, model, (unsigned)next))
        initModelAnimation(model, next[0], next[1]);
    if (next[2] != ~0u)
        fitAnimationPose((JointPose *)spriteBuffer, model, next[2]);
}

static_assert(sizeof(ActorAnimation) == 6 && sizeof(AnimationChange) == 6);
static_assert(__builtin_offsetof(Actor, lighting) == 160);
static_assert(__builtin_offsetof(Actor, animation) == 792);
static_assert(__builtin_offsetof(Actor, flags) == 796);
static_assert(__builtin_offsetof(Actor, sharedAnimations) == 820);
static_assert(__builtin_offsetof(Actor, playerIndex) == 915);
static_assert(__builtin_offsetof(Actor, animationEndFrame) == 916);
static_assert(__builtin_offsetof(Actor, shotTarget) == 1164);
static_assert(__builtin_offsetof(Actor, animations) == 1172);
static_assert(__builtin_offsetof(Actor, eventIndex) == 1214);
static_assert(__builtin_offsetof(Actor, actorIndex) == 1220);
static_assert(__builtin_offsetof(Actor, combatFlags) == 1228);
static_assert(__builtin_offsetof(Actor, changeFlags) == 1408);
static_assert(__builtin_offsetof(StageActors, count) == 704);

ModelResource modelResources[ModelResourceCount];
int modelView;

void resetModelResources() { request(HostModelSlots, (unsigned)modelResources); }
unsigned char *animationBank(int id) {
    return (unsigned char *)request(HostAnimationBank, (unsigned)modelResources, id);
}
Model *getModel(unsigned id) {
    return (Model *)request(HostModelMesh, (unsigned)modelResources, id);
}
int modelReady(int id) { return request(HostModelReady, (unsigned)modelResources, id); }
void swapModelResources(int first, int second) {
    request(HostSwapModels, (unsigned)modelResources, first, second);
}
int releaseModelResource(int id) {
    request(HostDropModel, (unsigned)modelResources, id);
    return 1;
}
