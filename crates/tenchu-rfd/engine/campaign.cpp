#include "host.h"
#include "character.h"
#include "controller.h"
#include "results.h"
#include "stage.h"
#include "save.h"

unsigned short activeSkills[2];
extern unsigned short onlineSkills[2];

int missionStage(int character, int mission) {
    return (int)request(HostMissionStage, character, mission);
}
int missionSlot(int character, int stage) {
    return request(HostMissionSlot, character, stage);
}
int unlockSkills(int player) {
    if (!playerActors[player]) return 0;
    activeSkills[player] = request(HostUnlockSkills, playerActors[player]->type->character);
    return 1;
}
unsigned short savedSkills(short character) {
    return request(HostLoadSkills, character, currentStage, (unsigned)&progress);
}
void loadSkills(short player) {
    int character = missionStats[player].character;
    activeSkills[player] = 0;
    if (character == Tesshu) {
        unlockSkills(player);
    } else if (character <= Ayame && onlineSessionActive() &&
               currentStage != 16 && currentStage != 17 && currentStage != 28) {
        activeSkills[player] = onlineSkills[character];
    } else {
        activeSkills[player] = savedSkills(character);
    }
}
void saveSkills(int player, int character) {
    request(HostSaveSkills, character, currentStage, (unsigned)&progress, activeSkills[player]);
}
unsigned short currentSkill(short player) {
    return request(HostStageSkill, missionStats[player].character, currentStage);
}
