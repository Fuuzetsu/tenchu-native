#include "host.h"
#include "actor_events.h"
#include "actor_sound.h"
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
void GameAudio::moveListener(const ApiVector3 &point) { request(HostListenerPosition, (unsigned)&point); }
void GameAudio::turnListener(const ApiVector3 &front, const ApiVector3 &up) {
    request(HostListenerOrientation, (unsigned)&front, (unsigned)&up);
}

float playLocatedSound(int sound, SoundLocations *locations, int *, int *) {
    Players players;
    unsigned bits = request(HostLocatedEffect, sound, (unsigned)&locations->listener,
                            (unsigned)&locations->source, (unsigned)&players);
    return __builtin_bit_cast(float, bits);
}
void playActorSound(unsigned short id, CollisionBody *body) {
    recordEffect(id, (unsigned)body);
    Players players;
    request(HostActorEffect, id, (unsigned)&body->position,
            body->category <= 4 && playerActors[0] != body, (unsigned)&players);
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
