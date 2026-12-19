// The stage scripts and playback tasks share these pointers with the HUD.
#include "host.h"
#include "audio.h"
#include "controller.h"
#include "enemy.h"
#include "enemy_playback.h"
#include "input.h"
#include "model.h"
#include "save.h"
#include "screen.h"
#include "skill_demo.h"
#include "view.h"

int playerAlert[2], viewPlaybackFrame;
float nearestEnemyDistance[2];
PlayerAlertFrame alertFrames[PlaybackFrames];

unsigned changeCallbacks();
static_assert(sizeof(PlayerAlertFrame) == 5);
static_assert(__builtin_offsetof(StageActors, dogTimer) == 0x2d0);

void updateEnemyMaster(void *task) {
    if (demoFlags & 1) return;
    struct {
        unsigned actors = (unsigned)&stageActors, stage = (unsigned)currentStage;
        unsigned players[2] = {(unsigned)playerActors[0], (unsigned)playerActors[1]};
        unsigned split = gameFlags & SplitScreen, pal = gameFlags & Timing50Hz;
        unsigned mission = missionFlags, source = (unsigned)&defeatSource, pending = (unsigned)&pendingDefeatSource;
        int difficulty = gameSave.data.difficulty;
        unsigned locks = (unsigned)&controlLocks, codes = (unsigned)&inputCodes, mode = (unsigned)&enemyMode;
        unsigned bank[2] = {(unsigned)modelResources, (unsigned)modelFiles};
        unsigned eye = (unsigned)&primaryCamera->eye, cloud = changeCallbacks();
        unsigned distance = (unsigned)nearestEnemyDistance, alert = (unsigned)playerAlert;
        unsigned playback = 0, record = 0, shutdown = (unsigned)enemyShutdown;
        unsigned index = 0, sound = 0, response = 0, delay = 0;
    } scene;
    while (auto *actor = (Actor *)request(HostEnemyMaster, (unsigned)task, (unsigned)&scene))
        reviveEnemy(actor);
    if (scene.sound) playEffect(scene.sound, 0);
    if (scene.response) playDefeatResponse((Actor *)scene.response, scene.delay);
    if (onlineSessionActive()) {
        if (isSessionHost()) scene.record = (unsigned)&alertFrames[recordingFrame];
        else scene.playback = (unsigned)&alertFrames[viewPlaybackFrame];
    }
    request(HostEnemyAlerts, (unsigned)task, (unsigned)&scene);
}
