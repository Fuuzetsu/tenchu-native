// Stage callbacks share the streaming queue and the camera lock with events.
#include "host.h"
#include "screen.h"
#include "enemy.h"
#include "save.h"
#include "stage_hud.h"
#include "stage9_boss.h"
#include "results.h"
#include "game_state.h"
#include "bamboo.h"
#include "controller.h"
#include "mission_event.h"
#include "sky.h"
#include "stage_rain.h"
#include "area_update.h"
#include "camera_control.h"
#include "camera_data.h"
#include "continue.h"
#include "fade.h"
#include "model_frame.h"
#include "native_tools.h"
#include "player_camera.h"
#include "stage_callbacks.h"
#include "stage_control.h"
#include "stage_resources.h"

unsigned stageEventMask;
void resetAreaDraws() { request(HostResetRoomDraws, (unsigned)areaMeshes, sizeof(StageMesh)); }
unsigned environmentBindings();
int getStageSwapCount() { return stageSwapCount; }

namespace {
signed char swapReady;
struct Room {
    unsigned stage, layout = stageLayout;
    int event = stageEventIndex;
    unsigned *missionFlags = &::missionFlags;
    Vec4 *focus;
    Actor *leader = mission ? mission->player : nullptr, *player = playerActors[0];
    signed char *area = &currentArea, *sector = &stage7CurrentArea;
    signed char *last = &stage5LastArea, *entered = &stage5EnteredArea;
    unsigned *latch = &stage7AreaFlags, *effects = &stageEffectFlags, *mask = &activeAreaMask;
    unsigned *events = &stageEventMask, *garden = stage5DrawTable;
    unsigned short *view = &stageView, *zone = &cameraZone, *mode = &stageViewMode;
    unsigned short *delay = &areaFadeFrames, *index = &areaChangeIndex, *flags = &stageEventFlags;
    unsigned layer = stage5AreaLayer, lights = 0;
    unsigned char *loaded = loadedAreas;
    unsigned short *modes = areaDrawModes;
    StageMesh **meshes = areaDrawMeshes;
    AreaSlot *slots = areaSlots;
    unsigned suspended = gameplaySuspended(), pal = gameFlags & Timing50Hz;
    signed char *slot = &stageSlotIndex;
    unsigned state = eventState, alternate = 0;
    unsigned short *controller = &controllerFlags;
    Actor **nearby = stageActors.nearbyEnemies[0];
    unsigned *game = &gameFlags, route = eventRoute[0];
    signed char *swaps = &stageSwapCount, *ready = &swapReady;
    Actor **actors = stageActors.actors;
    int capacity = stageEnemyCounts[0][0][9], cut = eventCut;
    unsigned char *overlay = &hideOverlay;
    signed char *progress = &::progress.flags[3];
    unsigned *locks = &controlLocks;
    unsigned char *playerLock = &stageActors.playerLockFlags;
    unsigned environment = 0;
    MissionStats *stats = missionStats;
    unsigned frames = getTimer(MissionFrames);
    unsigned selector = 0, visible = 0, count = 0;
    unsigned args[6] = {}, draws[8] = {};
};
void room(unsigned stage, Vec4 *focus, unsigned alternate = 0) {
    Room s;
    s.stage = stage;
    s.alternate = alternate;
    s.focus = focus;
    for (int i = 0; i < stage4GroupCount; ++i) s.lights |= stage4Groups[i].mask;
    if (stage != 18) resetAreaDraws();
    if (stage == 26) s.environment = environmentBindings();
    if (stage != 10 && stage != 12 && stage != 18) buildViewBoxes(5000.0f, 5);
    unsigned action = 0, result = 0;
    for (;;) {
        action = request(HostStepRoom, (unsigned)&s, action, result);
        auto *a = s.args;
        switch (action) {
        case 0:
            for (unsigned i = 0; i < s.count; ++i)
                submitModelNode(&areaDrawNodes[s.draws[i] >> 16], s.draws[i] & 0xffff);
            return;
        case 1: finishAreaTransition(); break;
        case 2: result = nativeChangeArea(stage, a[0]); break;
        case 3: result = beginAreaTransition(a[0], a[1], a[2]); break;
        case 4:
            if (a[0]) checkAreaTransition(a[1]);
            if (a[2]) requestArea(a[3]);
            break;
        case 5:
            if (a[0]) startFade(a[0], FromBlack);
            setPlayerControlLock(0);
            return;
        case 6:
            if (a[0]) resetCameraController(cameraControllers[0], &s.player->stagePosition,
                                            s.player->lighting.rotation.y, 0);
            if (a[1]) {
                setActorAction(s.leader, 0);
                playActorAnimation(s.leader, 0, 0);
            }
            startFade(a[2], FromBlack);
            break;
        case 7: updateStageArea = updateStage0Alternate; return;
        case 8: result = nativeSwapHeights(a[0]); break;
        case 9: endStageRain(); break;
        case 10: nativeArrive(stage, a[0]); break;
        case 11: updateBamboo(); break;
        case 12: selectSky(1); break;
        case 13: updateStageArea = updateStage2Storm; break;
        case 14: setPlayerControlLock(0); break;
        case 15: updateStageArea = updateStage9SwapArea; startFade(0, ToBlack); break;
        case 16: startStage9Swap(&swapReady); break;
        case 17: createStage9BossEffect(); break;
        case 18: startFade(a[0], ToBlack); break;
        case 19: result = fadeComplete(); break;
        case 20: requestActorAction(s.player, 2); break;
        case 21: submitModelNode(&areaDrawNodes[0], 0); break;
        case 22: resetAreaDraws(); return;
        default: fail("Unexpected room callback", action);
        }
    }
}
}
void updateStage0Area(Vec4 *focus) { room(0, focus); }
void updateStage0Alternate(Vec4 *focus) { room(0, focus, 1); }
void updateStage1Area(Vec4 *focus) { room(1, focus); }
void updateStage2Area(Vec4 *focus) { room(2, focus); }
void updateStage2Storm(Vec4 *focus) { room(2, focus, 1); }
void updateStage3Area(Vec4 *focus) { room(3, focus); }
void updateStage4Area(Vec4 *focus) { room(4, focus); }
void updateStage5Area(Vec4 *focus) { room(5, focus); }
void updateStage6Area(Vec4 *focus) { room(6, focus); }
void updateStage7Area(Vec4 *focus) { room(7, focus); }
void updateStage8Area(Vec4 *focus) { room(8, focus); }
void updateStage9Area(Vec4 *focus) { room(9, focus); }
void updateStage16Area(Vec4 *focus) { room(16, focus); }
void updateStage17Area(Vec4 *focus) { room(17, focus); }
void updateStage18Area(Vec4 *focus) { room(18, focus); }
void updateStage26Area(Vec4 *focus) { room(26, focus); }
void updateStage29Area(Vec4 *focus) { room(29, focus); }
void updateStage30Area(Vec4 *focus) { room(30, focus); }
void updateStage9SwapArea(Vec4 *focus) { room(9, focus, 1); }
void drawSingleArea(Vec4 *focus) { room(10, focus); }
void drawStage12(Vec4 *focus) { room(12, focus); }
