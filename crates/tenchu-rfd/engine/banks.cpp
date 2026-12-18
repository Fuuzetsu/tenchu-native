// Music and voice archives share the original file queue with game tasks.
#include "host.h"
#include "audio.h"
#include "game_math.h"
#include "results.h"
#include "save.h"
#include "settings.h"

MediaArchive *musicFiles;
static MediaArchive *voiceFiles;
static GameAudio commands;
GameAudio *gameAudio = &commands;

namespace {
enum { Common, FirstPlayer, SecondPlayer, StageBank, SceneBank, CurrentPlayer };

int poll(unsigned bank) {
    char paths[2][64];
    auto step = request(HostPollBank, bank, (unsigned)paths);
    auto *archive = step & 4 ? musicFiles : voiceFiles;
    switch (step & 3) {
    case 1: return 1;
    case 2:
        if (archive->extractFile(paths[0], paths[1], 0)) request(HostBankLoaded, bank);
        break;
    case 3: {
        unsigned size;
        if (auto *data = archive->readEntry(paths[0], &size))
            return request(HostBankLoaded, bank, (unsigned)data, size);
        break;
    }
    }
    return 0;
}
}

void initAudio() {
    if (!musicFiles) {
        musicFiles = new MediaArchive;
        musicFiles->open("d:\\Media\\s.con");
        voiceFiles = new MediaArchive;
        voiceFiles->open("d:\\Media\\e.con");
        request(HostClearBanks);
        while (!musicFiles->extractFile("ten3fx.bin", "z:\\ten3fx.bin", 0)) {}
    }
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
