// Pass the six consecutive score fields and the three consecutive reward
// arrays to the remaining results screen at their original update points.
#include "host.h"
#include "inventory.h"
#include "results.h"
#include "enemy_data.h"
#include "stage_resources.h"
#include "save.h"

MissionStats missionStats[2];

int missionScore(int player) {
    return request(HostScore, (unsigned)&missionStats[player]);
}

short nativeGrade(int player, int *score, bool training) {
    int details[] = {missionNumber, enemyLayout, gameSave.data.difficulty, gameSave.data.flags, training};
    int rank = request(HostGrade, (unsigned)&missionStats[player], (unsigned)score,
                       (unsigned)&progress, (unsigned)details);
    gameSave.data.flags = details[3];
    return rank;
}

short nativeAward(int player, int rank, Reward *supplies) {
    int details[] = {missionStats[player].character, missionNumber, rank};
    short master = request(HostAward, (unsigned)&loadouts[player],
                           (unsigned)&inventoryStorage.players[player], (unsigned)supplies,
                           (unsigned)details);
    saveInventory(player);
    return master;
}
