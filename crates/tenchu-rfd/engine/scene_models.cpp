#include "host.h"
#include "controller.h"
#include "input.h"
#include "model_frame.h"
#include "model_motion.h"
#include "model_render.h"
#include "screen.h"
#include "screen_capture.h"
#include "skill_demo.h"
#include "stage.h"
#include "weapon_effects.h"
#include "wind.h"

unsigned deviceAddress();
unsigned textureId(Texture *);
extern ApiMatrix boundsTransform;
ModelLights actorLights, legacyLights;
int modelFade;

void clearModelFade() { modelFade = 0; }
void setModelFade(int value) { modelFade = value < 0 ? 0 : value > 256 ? 256 : value; }

struct ActorView {
    unsigned lights, scratch, mode, demo;
};

static ActorView actorView() {
    return {(unsigned)&actorLights, (unsigned)&modelViewTransform, gameMode, (unsigned)demoFlags};
}

void Model::drawMesh() {
    ActorView view = actorView();
    request(HostDrawActorMesh, (unsigned)this, deviceAddress(), (unsigned)&view);
}

void renderActorModel(ModelLighting *model, int mode) {
    unsigned player = 0;
    for (int i = 0; i < 2; ++i) {
        auto *actor = playerActors[i];
        if (actor && &actor->lighting == model)
            player = (actor->stateFlags & StateOnWall) ? 2 : 1;
    }
    struct {
        ActorView view;
        unsigned resources, bounds, stage, index, flags, mission, fade, player, white, host, wind, weapon;
        unsigned shadow, texture, width, height;
    } scene = {actorView(), (unsigned)modelResources, (unsigned)&boundsTransform, (unsigned)currentStage,
               (unsigned)modelView, gameFlags, missionFlags, (unsigned)modelFade, player,
               unsigned(heldButtons[0] & WhiteButton), unsigned(isSessionHost()),
               stageWind != nullptr, weaponMaster != nullptr, (unsigned)&shadowDirection,
               textureId(captureTexture), __builtin_bit_cast(unsigned, captureWidth),
               __builtin_bit_cast(unsigned, captureHeight)};
    request(HostRenderActor, (unsigned)model, deviceAddress(), mode, (unsigned)&scene);
}

void renderLegacyModel(ModelLighting *model, int) {
    unsigned scene[] = {(unsigned)modelResources, (unsigned)&legacyLights, (unsigned)drawCamera,
                        (unsigned)modelView, gameMode, previousModelId, (unsigned)&modelBufferIndex};
    if (request(HostRenderProp, (unsigned)model, deviceAddress(), (unsigned)scene))
        model->legacy->draw();
}

static_assert(__builtin_offsetof(Model, outsideHostView) == 0x92);
static_assert(__builtin_offsetof(ModelResource, detailParts) == 32);
static_assert(__builtin_offsetof(Camera, focalLength) == 80);
