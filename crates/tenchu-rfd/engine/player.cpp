// Archive reads and the mixer still live on the callback side. The playlist
// chooses which request to issue, keeps the cache and advances track fades.
#include "host.h"
#include "audio.h"
#include "audio_api.h"
#include "game_state.h"
#include "save.h"

GameAudio *gameAudio;
static constexpr int NoStream = (int)0x80004005;

static void closeStream(GameAudio *audio) {
    if (audio->stream) audio->stream->release();
    audio->stream = nullptr;
}

static int load(unsigned short track, bool loop) {
    enum { Wait, Ready, Extract, Open, Close };
    char path[64];
    switch (request(HostLoadSong, track, loop, gameAudio->stream != nullptr, (unsigned)path)) {
    case Ready: return 1;
    case Close: closeStream(gameAudio); break;
    case Extract:
        if (gameAudio->musicFiles->extractFile(path + 7, path, 0)) request(HostSongExtracted);
        break;
    case Open:
        closeStream(gameAudio);
        gameAudio->mixer->openStream(path, &gameAudio->stream);
        if (!gameAudio->stream) fail("RFD music stream could not be opened");
        return 1;
    }
    return 0;
}

int initMusic() { return request(HostInitSongs); }
int loadMusic(unsigned short track) { return load(track, false); }
int loadLoopingMusic(unsigned short track) { return load(track, true); }
int musicState() { return request(HostSongState); }
int closeMusic() {
    request(HostCloseSong, gameAudio->stream != nullptr);
    closeStream(gameAudio);
    return 1;
}

int GameAudio::playTrack() {
    if (!stream) return NoStream;
    int level;
    stream->play(request(HostPlaySong, (unsigned)&level));
    mixer->setMusicLevel(level);
    return 0;
}
int GameAudio::pauseTrack() {
    if (!stream) return NoStream;
    request(HostPauseSong);
    return stream->pause();
}
int GameAudio::resumeTrack() {
    if (!stream) return NoStream;
    request(HostResumeSong);
    return stream->resume();
}
int GameAudio::stopTrack() {
    if (!stream) return NoStream;
    request(HostStopSong);
    return stream->stop();
}
int GameAudio::fadeTrack(int step) { return request(HostFadeSong, stream != nullptr, step); }
void GameAudio::setLoop(bool value) { request(HostSongRepeat, value); }

int playMusic(unsigned short) {
    gameAudio->stopTrack();
    gameAudio->playTrack();
    return 1;
}
int pauseMusic() { gameAudio->pauseTrack(); return 1; }
int resumeMusic() { gameAudio->resumeTrack(); return 1; }
int fadeMusic(unsigned short rate) {
    request(HostFadeMusic, gameAudio->stream != nullptr, rate);
    if (gameMode == 10) gameAudio->fadeEffects(rate);
    return 1;
}
void GameAudio::updateTrack() {
    if (!stream) return;
    int level;
    unsigned actions = request(HostUpdateSong, stream->finished() || stream->stopped(), (unsigned)&level);
    if (actions & 1) mixer->setMusicLevel(level);
    if (actions & 2) stream->stop();
}

int channelAttenuation(unsigned short volume) { return request(HostChannelLevel, volume); }
int effectsAttenuation(unsigned short volume) { return request(HostEffectLevel, volume); }
unsigned short volumeSetting(signed char percent) { return request(HostVolumeSetting, percent); }

bool GameAudio::setEffectsVolume(unsigned short volume) {
    effectsLevel = effectsAttenuation(volume);
    return mixer->setEffectsLevel(effectsLevel) >= 0;
}
bool GameAudio::setMusicVolume(unsigned short volume) {
    return mixer->setMusicLevel(request(HostSongVolume, volume)) >= 0;
}
int setMusicVolume(unsigned short left, unsigned short) { return gameAudio->setMusicVolume(left); }
void setEffectsVolume(unsigned short left, unsigned short) { gameAudio->setEffectsVolume(left); }
void limitMusicVolume(unsigned short left, unsigned short) {
    unsigned short limit = volumeSetting(gameSave.data.musicVolume);
    gameAudio->setMusicVolume(left > limit ? limit : left);
}
