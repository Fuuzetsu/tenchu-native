#include "host.h"
#include "controller.h"
#include "input.h"
#include "model_frame.h"
#include "model_motion.h"
#include "model_render.h"
#include "screen.h"
#include "skill_demo.h"
#include "stage.h"
#include "weapon_effects.h"
#include "wind.h"

unsigned deviceAddress();
extern ApiMatrix boundsTransform;
ModelLights actorLights, legacyLights;
int modelFade;

void clearModelFade() { modelFade = 0; }
void setModelFade(int value) { modelFade = value < 0 ? 0 : value > 256 ? 256 : value; }

void renderActorModel(ModelLighting *model, int mode) {
    unsigned player = 0;
    for (int i = 0; i < 2; ++i) {
        auto *actor = playerActors[i];
        if (actor && &actor->lighting == model)
            player = (actor->stateFlags & StateOnWall) ? 2 : 1;
    }
    unsigned scene[] = {(unsigned)modelResources, (unsigned)&actorLights, (unsigned)&boundsTransform,
                        (unsigned)&modelViewTransform, (unsigned)currentStage, (unsigned)modelView,
                        gameMode, gameFlags, missionFlags, (unsigned)demoFlags, (unsigned)modelFade,
                        player, unsigned(heldButtons[0] & WhiteButton), unsigned(isSessionHost()),
                        stageWind != nullptr, weaponMaster != nullptr};
    unsigned passes = request(HostRenderActor, (unsigned)model, deviceAddress(), mode, (unsigned)scene);
    Model *mesh = model->instance;
    if (passes & 8) mesh->queryResult();
    if (passes & 1) mesh->drawShadowVolume();
    if (passes & 2) mesh->drawMesh();
    if (passes & 4) mesh->drawCamouflaged();
    if (passes & 8) mesh->beginQuery();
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
