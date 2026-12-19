#include "host.h"
#include "actor_events.h"
#include "actor_sound.h"
#include "camera_control.h"
#include "fade.h"
#include "mission_event.h"
#include "game_state.h"

namespace {
struct Players {
    float body[2][4] = {};
    unsigned present = 0;
    int stage = currentStage;

    Players() {
        for (int i = 0; i < 2; ++i) {
            if (auto *actor = playerActors[i]) {
                present |= 1 << i;
                memcpy(body[i], &actor->position, 3 * sizeof(float));
                body[i][3] = actor->lighting.rotation.y;
            }
        }
    }
};
}

unsigned sessionMilliseconds() { return request(HostAudioTime); }
void mixTick() { request(HostAudioTick, frameTimers[TotalFrames]); }
void updateAudio() {
    Players players;
    request(HostUpdateAudio, (unsigned)&players);
}
void GameAudio::setListener(int mode) { request(HostListenerMode, mode); }
void GameAudio::setDistanceOnly(bool enabled) { request(HostListenerDistance, enabled); }
void playActorSoundAt(unsigned short id, CollisionBody *body, const Vec4 *position) {
    recordEffect(id, (unsigned)body);
    Players players;
    request(HostActorEffect, id, (unsigned)position,
            body->category <= 4 && playerActors[0] != body, (unsigned)&players);
}
void playActorSound(unsigned short id, CollisionBody *body) {
    playActorSoundAt(id, body, &body->position);
}
void startPositionSound(unsigned short id, const Vec4 *point, bool loop) {
    Players players;
    request(HostPositionEffect, id, (unsigned)point, (unsigned)&players, loop);
}
void playPositionSound(unsigned short id, const Vec4 *point) { startPositionSound(id, point, false); }

int stopEffect(unsigned short id) { return request(HostStopEffect, id); }
int stopChannel(unsigned char channel) { return request(HostStopChannel, channel); }
int playEffect(unsigned short id, unsigned char source) {
    return playStereoEffect(id, MaxVolume, MaxVolume, source);
}
int playStereoEffect(unsigned short id, unsigned short left, unsigned short right, unsigned char source) {
    if (left || right) recordEffect(id, source);
    return request(HostStereoEffect, id, ~0u, left | (unsigned(right) << 16));
}
int playOnChannel(unsigned short id, unsigned char channel) {
    return playChannelEffect(id, channel, MaxVolume, MaxVolume);
}
int playChannelEffect(unsigned short id, unsigned char channel, unsigned short left, unsigned short right) {
    return request(HostStereoEffect, id, channel, left | (unsigned(right) << 16));
}
int loopChannelEffect(unsigned short id, unsigned char channel, unsigned short left, unsigned short right) {
    return request(HostStereoEffect, id, channel, left | (unsigned(right) << 16), 1);
}
int playFixedEffect(unsigned short id, unsigned short channel, unsigned short left, unsigned short right) {
    return playChannelEffect(id, channel, left, right);
}
void resetEffects() {
    Players players;
    request(HostResetEffects, 0, (unsigned)&players);
}
int checkEffectVolumes(unsigned short left, unsigned short right, unsigned short other) {
    Players players;
    return request(HostCheckVolumes, left + right + other, (unsigned)&players);
}

// Still used by the movie playback path.
int clampLevel(const int &low, const int &value, const int &high) {
    return value < low ? low : (value > high ? high : value);
}

namespace {
struct AmbientTask : Task {
    Vec4 point;
    unsigned kind;
    unsigned char done;
};
static_assert(__builtin_offsetof(AmbientTask, point) == 32);
struct AmbientFrame {
    Players players;
    int mode = getGameMode(), now = getTimer(SessionFrames);
    unsigned alert = stageActors.alertLevel, hit = stageActors.hitFlags;
    unsigned inArea = 0, done = 0, black = 0;
    float eye[3] = {}, target[3] = {}, point[3] = {};
};

void updateAmbient(void *data) {
    auto *task = static_cast<AmbientTask *>(data);
    AmbientFrame frame;
    if (task->kind == 1 && frame.mode == InMission) frame.inArea = areaIsActive(&task->point, nullptr);
    if (task->kind == 2) {
        frame.done = task->done;
        frame.black = fadeComplete();
        memcpy(frame.point, &task->point, sizeof(frame.point));
        if (cameraControllers[0] && cameraControllers[0]->camera) {
            auto *camera = cameraControllers[0]->camera;
            memcpy(frame.eye, &camera->eye, sizeof(frame.eye));
            memcpy(frame.target, &camera->target, sizeof(frame.target));
        }
    }
    switch (request(HostUpdateAmbient, (unsigned)task, (unsigned)&frame)) {
    case 1: destroyTask(task); break;
    case 2:
        startCameraEvent(0, 1, &task->done, &task->point, 1);
        setGameplaySuspension(1);
        break;
    case 3:
        startFade(60, ToBlack);
        stageActors.groupActive[1] = 0;
        break;
    case 4:
        setGameplaySuspension(0);
        endCameraEvent(0);
        startFade(60, FromBlack);
        task->kind = 0;
        break;
    }
}
}

void startAmbientSounds() {
    ambienceDepth = 0;
    request(HostStartAmbient, currentStage, playerActors[0]->category, getTimer(SessionFrames),
            (unsigned)updateAmbient);
}

void stopAmbientSounds() {
    request(HostStopAmbient);
    stopStageAmbience();
}
