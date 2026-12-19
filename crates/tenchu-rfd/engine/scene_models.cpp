#include "controller.h"
#include "draw_list.h"
#include "effect_queue.h"
#include "environment.h"
#include "game_state.h"
#include "host.h"
#include "input.h"
#include "legacy_files.h"
#include "mission_event.h"
#include "model_frame.h"
#include "model_motion.h"
#include "model_render.h"
#include "recorded_frame.h"
#include "screen.h"
#include "screen_capture.h"
#include "skill_demo.h"
#include "sky_render.h"
#include "stage.h"
#include "stage_moon.h"
#include "stage_resources.h"
#include "view.h"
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


extern "C" int sprintf(char *, const char *, ...);
char debugText[256];
unsigned short modelDrawFlags, previousModelId;
int modelPacketBank, modelBufferIndex;
Camera *drawCamera;

struct Port {
    Camera *camera;
    ApiMatrix *view, *projection, *ortho;
    EffectWord *words;
    unsigned *offsets;
    int count;
};

static Port cameraPort(int index) {
    return {index ? secondaryCamera : primaryCamera,
            index ? &secondViewMatrix : &firstViewMatrix,
            index ? &secondProjection : &firstProjection,
            index ? &secondOrtho : &firstOrtho, EFFECT_WORDS(index), EFFECT_OFFSETS(index), readyEffects[index]};
}

void setModelViewport(int view) {
    auto port = cameraPort(view == 1);
    request(HostModelViewport, deviceAddress(), (unsigned)&port, view);
}

void drawModelFrame() {
    if (displayFlags & 64)
        sprintf(debugText, "%d / %d", modelDrawRequests - skippedModels, modelDrawRequests);
    previousModelId = 0x800;
    modelBufferIndex = modelView = 0;
    lastModelId = -1;
    activeView = &primaryView;
    Clear(0, 0, ClearColor | 1, (unsigned(savedFogColor.a) << 24) | (savedFogColor.r << 16) |
          (savedFogColor.g << 8) | savedFogColor.b, 1.0f, 0);
    applyBufferScale();
    captureEffectCounts();
    struct {
        FrameList list;
        ActorView draw;
        unsigned resources, bounds, stage, index, flags, mission, fade, player, white, host, wind, weapon;
        unsigned shadow, texture, width, height;
        unsigned legacy, actor, scratch, mode, highlight, level, items, equipment;
        Port ports[2];
        unsigned device, display, modelFlags, connected, online, suspended, moon, layout, screen;
        unsigned cameras, cloth, count, preceding, buffer, previous;
        unsigned players[2][2];
        unsigned active, effect, camera;
    } frame = {{}, actorView(), (unsigned)modelResources, (unsigned)&boundsTransform,
               (unsigned)currentStage, 0, gameFlags, missionFlags, (unsigned)modelFade, 0,
               unsigned(heldButtons[0] & WhiteButton), unsigned(isSessionHost()),
               stageWind != nullptr, weaponMaster != nullptr, (unsigned)&shadowDirection,
               textureId(captureTexture), __builtin_bit_cast(unsigned, captureWidth),
               __builtin_bit_cast(unsigned, captureHeight),
               (unsigned)&legacyLights, (unsigned)&actorLights, (unsigned)&modelViewTransform,
               gameMode, (unsigned)modelHighlight, (unsigned)highlightLevel,
               (unsigned)legacyItems, (unsigned)legacyEquipment, {cameraPort(0), cameraPort(1)},
               deviceAddress(), displayFlags, modelDrawFlags, unsigned(isSessionConnected()),
               unsigned(onlineSessionActive()), unsigned(gameplaySuspended()), unsigned(moonActive),
               unsigned(stageLayout), screenEffects, (unsigned)viewports,
               (unsigned)stageCloth, unsigned(stageClothCount), (unsigned)&legacyEquipment[35].materialCount,
               (unsigned)&modelBufferIndex, previousModelId, {}, 0, (unsigned)effectViewIndex, (unsigned)drawCamera};
    for (unsigned i = 0; i < 2; ++i) {
        if (auto player = playerActors[i]) {
            frame.players[i][0] = (unsigned)&player->lighting;
            frame.players[i][1] = (player->stateFlags & StateOnWall) ? 2 : 1;
        }
    }
    request(HostModelFrame, (unsigned)&frame);
    modelDrawFlags &= ~0x100;
    modelView = frame.index;
    activeView = frame.active ? &secondaryView : &primaryView;
    drawCamera = (Camera *)frame.camera;
    modelHighlight = frame.highlight;
    highlightLevel = frame.level;
    effectViewIndex = frame.effect;
    if (frame.connected && !frame.host) drawRemoteEffects();
    request(HostFinishModelFrame, (unsigned)&frame);
    remoteEffectCount = 0;
    resetEffectQueue();
    packRecordedFrame();
}

static_assert(sizeof(ProjectionSettings) == 164 && __builtin_offsetof(Camera, target) == 64);

static_assert(__builtin_offsetof(Model, outsideHostView) == 0x92);
static_assert(__builtin_offsetof(ModelResource, detailParts) == 32);
static_assert(__builtin_offsetof(Camera, focalLength) == 80);
