// Music and voice archives share the original file queue with game tasks.
#include "host.h"
#include "audio.h"
#include "game_math.h"
#include "results.h"
#include "save.h"
#include "settings.h"

static GameAudio commands;
GameAudio *gameAudio = &commands;

namespace {
enum { Common, FirstPlayer, SecondPlayer, StageBank, SceneBank, CurrentPlayer };

int poll(unsigned bank) { return request(HostPollBank, bank); }
}

void initAudio() {
    request(HostOpenAudioFiles);
    request(HostSongVolume, volumeSetting(gameSave.data.musicVolume));
    request(HostEffectVolume, volumeSetting(gameSave.data.effectsVolume));
    request(HostCommonBank);
    while (!poll(Common)) {}
    Vec4 origin = {};
    void startPositionSound(unsigned short, const Vec4 *, bool);
    startPositionSound(79, &origin, true);
}

void GameAudio::clearBankCache() { request(HostClearBanks); }
void GameAudio::closeStageBank() { request(HostCloseBank, StageBank); }
void GameAudio::closeSceneBank() { request(HostCloseBank, SceneBank); }
void GameAudio::closePlayerBanks() {
    request(HostCloseBank, FirstPlayer);
    request(HostCloseBank, SecondPlayer);
}
void closeSceneSounds() { gameAudio->closeSceneBank(); }
void loadStageSounds(int stage) {
    int hero = missionStats[0].character;
    loadCharacterSounds(stage, hero > 2 ? 0 : hero);
}
void loadCharacterSounds(int stage, int character) { loadStageVariant(stage, character, 0); }
void loadStageVariant(int stage, int character, int variant) {
    request(HostStageBank, stage, character, variant, voiceLanguage);
}
void loadSceneSounds(int cut, int stage, int character) {
    request(HostSceneBank, cut, stage, character, voiceLanguage);
}
void loadPlayerSounds(int character, int player) {
    request(HostPlayerBank, character, player - 1, 0, voiceLanguage);
}
int playerSoundsReady() { return poll(CurrentPlayer); }
int stageSoundsReady() { return poll(StageBank); }
int sceneSoundsReady() { return poll(SceneBank); }
