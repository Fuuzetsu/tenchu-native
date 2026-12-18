// Shared item records for the stage, title and HUD code during the Rust port.
#include "host.h"
#include "inventory.h"
#include "mission.h"
#include "results.h"
#include "save.h"

Loadout loadouts[2];
ItemList extraItems[2];
InventoryStorage inventoryStorage;
Stock itemDefaults[66];
ItemLimit itemLimits[60];
ItemMenuEntry itemMenu[3][32];
ItemIcon itemIcons[60];

static_assert(sizeof(Loadout)==56 && sizeof(Inventory)==268 && sizeof(ItemList)==30);

void initializeItems() {
    request(HostItemTables, (unsigned)itemDefaults, (unsigned)itemLimits,
            (unsigned)itemMenu, (unsigned)itemIcons);
}

bool missionLoaded();
static bool primary(Loadout *bag) {
    return missionLoaded() && mission->player && bag == &mission->player->bag;
}

int useSelectedItem(int state, Loadout *bag) {
    int item = request(HostUsableItem, (unsigned)bag, state);
    if (item < 0) return -1;
    return request(HostUseItem, (unsigned)bag, bag->stageAction(item), primary(bag));
}
int consumeItem(int code, Loadout *bag) {
    return request(HostConsumeItem, (unsigned)bag, code);
}
void discardItem(int code, Loadout *bag) {
    request(HostDiscardItem, (unsigned)bag, code);
}
int addItem(int code, Loadout *bag, int count) {
    return request(HostAddItem, (unsigned)bag, code, count);
}
int takeItem(int code, Loadout *bag) {
    return request(HostTakeItem, (unsigned)bag, code);
}
int carriedCount(int code, Loadout *bag) {
    return request(HostCarriedCount, (unsigned)bag, code);
}
int canCarryItem(int code, Loadout *bag) {
    return request(HostCanCarryItem, (unsigned)bag, code);
}
void restoreItem(int code, Loadout *bag) {
    request(HostRestoreItem, (unsigned)bag, code, primary(bag));
}
int playerHasItem(int player, int code) {
    return request(HostHasItem, (unsigned)&loadouts[player], code);
}
int removePlayerItem(int player, int code) {
    return request(HostRemoveItem, (unsigned)&loadouts[player], code);
}
void setExtraItem(int player, int item) {
    request(HostExtraItem, (unsigned)&extraItems[player], item);
}

void resetInventory(int player) {
    request(HostResetInventory, (unsigned)&loadouts[player],
            (unsigned)&inventoryStorage.players[player]);
}
void resetLoadout(int player) {
    request(HostResetLoadout, (unsigned)&loadouts[player], (unsigned)&extraItems[player]);
}
void setupLoadout(int player, int reset) {
    auto &bag = loadouts[player];
    switch (currentStage) {
    case 2: bag.stageAction = stage2ItemAction; break;
    case 3: bag.stageAction = stage3ItemAction; break;
    case 4: bag.stageAction = stage4ItemAction; break;
    default: bag.stageAction = defaultItemAction;
    }
    request(HostSetupLoadout, (unsigned)&bag, (unsigned)&extraItems[player], reset);
}
void giveStartingItems(int player) {
    request(HostStartingItems, (unsigned)&loadouts[player], currentStage);
}
void addStock(int player, int code, int count) {
    request(HostAddStock, (unsigned)&inventoryStorage.players[player], code, count);
}
void clearCarriedItems(int player) {
    request(HostClearItems, (unsigned)&loadouts[player]);
}
void storeLoadout(int player) {
    request(HostStoreItems, (unsigned)&loadouts[player], (unsigned)&inventoryStorage.players[player], 0);
}
void storeEquipment(int player) {
    request(HostStoreItems, (unsigned)&loadouts[player], (unsigned)&inventoryStorage.players[player], 1);
}
void saveInventory(int player) {
    request(HostSaveInventory, (unsigned)&inventoryStorage.players[player],
            (unsigned)&progress.inventory[missionStats[player].character]);
}
void grantAllItems() {
    request(HostGrantItems, (unsigned)&progress);
}
