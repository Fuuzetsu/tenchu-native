#include "host.h"
#include "audio.h"
#include "game_state.h"
#include "save.h"
#include "screen.h"

extern MediaArchive *musicFiles;

static int load(unsigned short id, bool loop) {
    char path[64];
    auto state = request(HostLoadSong, id, loop, (unsigned)path);
    if (state == 2 && musicFiles->extractFile(path + 7, path, 0)) request(HostSongExtracted);
    return state == 1;
}

int initMusic() { request(HostInitSongs); return 0; }
int loadMusic(unsigned short id) { return load(id, false); }
int loadLoopingMusic(unsigned short id) { return load(id, true); }
int closeMusic() { return request(HostCloseSong); }
int musicState() { return request(HostSongState); }
int playMusic(unsigned short) { return request(HostPlaySong); }
int pauseMusic() { return request(HostPauseSong); }
int resumeMusic() { return request(HostResumeSong); }
int fadeMusic(unsigned short rate) { return request(HostFadeMusic, rate, gameMode, gameFlags & Timing50Hz); }
int channelAttenuation(unsigned short volume) { return request(HostChannelLevel, volume); }
unsigned short volumeSetting(signed char percent) { return request(HostVolumeSetting, percent); }
int setMusicVolume(unsigned short left, unsigned short) { return request(HostSongVolume, left); }
void setEffectsVolume(unsigned short left, unsigned short) { request(HostEffectVolume, left); }
void limitMusicVolume(unsigned short left, unsigned short) {
    request(HostLimitSongVolume, left, gameSave.data.musicVolume);
}
