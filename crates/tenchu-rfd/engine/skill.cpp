#include "host.h"
#include "camera_control.h"
#include "character.h"
#include "clear_event.h"
#include "controller.h"
#include "effects.h"
#include "environment.h"
#include "game_state.h"
#include "player_camera.h"
#include "scene_actor.h"
#include "skill_demo.h"
#include "draw_queue.h"

void loadScenePlayer(void *);
void releaseScenePlayer(void *);

unsigned demoFlags;
SkillDisplay *skillDisplay;

namespace {
void submit(void *data, bool update) {
    EffectFrame frame;
    TexturedPacket packet;
    unsigned flags = (stageSignals & EndStage) | (gameFlags & Timing50Hz) | (update ? 2 : 0);
    unsigned slot = request(HostSkillEffect, (unsigned)data, (unsigned)&frame, (unsigned)&packet, flags);
    if (slot) {
        drawQueue.resetBlend();
        drawQueue.selectTexture(slot);
        drawQueue.texturedQuad(&packet);
    }
}
void step(void *data) { submit(data, true); }
void draw(void *data) { submit(data, false); }

struct Context {
    unsigned flags = gameFlags;
    unsigned end = stageSignals & EndStage;
    unsigned pressed = pressedButtons[0];
    int stage = currentStage;
    unsigned hero = missionStats[0].character;
    unsigned short *skills = activeSkills;
    unsigned *timer = &timerFlags;
    unsigned *demo = &demoFlags;
    int *check = &forceControllerCheck;
    SkillDisplay **display = &skillDisplay;
    TaskCallback main = updateSkillDisplay, update = step, redraw = draw;
    Actor *player = playerActors[0];
    PlayerCamera *camera = playerCameras[0];
    unsigned actorSize = sizeof(Actor);
    TaskCallback load = loadScenePlayer, release = releaseScenePlayer;
};
}

void updateSkillDisplay(void *data) {
    Context context;
    request(HostSkillDisplay, (unsigned)&context, (unsigned)data);
}

void updateSkillDemo(void *data) {
    auto *sequence = (SkillDemo *)data;
    Context context;
    unsigned action = 0;
    for (;;) {
        action = request(HostSkillDemo, (unsigned)&context, (unsigned)data, action);
        auto *actor = sequence->actor;
        switch (action) {
        case 0: return;
        case 1: unlockPlayerView(context.player->playerIndex); break;
        case 2:
            startCameraShot(0, 9, 0, &actor->lighting.position, &actor->lighting.position,
                            &actor->lighting.rotation.y, &actor->lighting.rotation.y,
                            &actor->lighting.position);
            break;
        case 3: disableShotCollision(0); break;
        case 4: setEnvironment(201); break;
        case 5: setEnvironment(currentStage); break;
        case 6:
            enableClearEvent();
            changeGameMode(InMission);
            break;
        case 7:
            updatePlayerCamera(0, &actor->lighting.position, actor->lighting.rotation.y, 0);
            return;
        default: fail("Invalid skill demo", action);
        }
    }
}

static_assert(sizeof(TexturedPacket) == 160 && __builtin_offsetof(TexturedPacket, uv) == 128);
static_assert(sizeof(SkillDemo) == 44 && __builtin_offsetof(SkillDemo, remaining) == 38);
static_assert(sizeof(SkillDisplay) == 112 && __builtin_offsetof(SkillDisplay, frame) == 56);
static_assert(__builtin_offsetof(Context, actorSize) == 60);
static_assert(__builtin_offsetof(Actor, requests) == 760);
static_assert(__builtin_offsetof(Actor, lighting.position) == 272);
static_assert(__builtin_offsetof(Actor, lighting.lightScale) == 320);
static_assert(__builtin_offsetof(PlayerCamera, mode) == 44);
