// Shared item records for the stage, title and HUD code during the Rust port.
#include "host.h"
#include "doors.h"
#include "item_use.h"
#include "enemy_behavior.h"
#include "inventory.h"
#include "mission.h"
#include "results.h"
#include "save.h"
#include "item_actions.h"
#include "actor_events.h"
#include "player_camera.h"
#include "replay_effects.h"
#include "stage_collision.h"
#include "stage_maps.h"
#include "screen.h"

Loadout loadouts[2];
ItemList extraItems[2];
InventoryStorage inventoryStorage;
Stock itemDefaults[66];
ItemLimit itemLimits[60];
ItemMenuEntry itemMenu[3][32];
ItemIcon itemIcons[60];

static_assert(sizeof(Loadout)==56 && sizeof(Inventory)==268 && sizeof(ItemList)==30);

ItemDefinition itemDefinitions[60];

void initializeItems() {
    static TaskCallback actions[166];
    static const struct { unsigned address; TaskCallback callback; } bindings[] = {
        {0x279bf0, stopHook},
        {0x27acf0, launchHook},
        {0x27b0f0, throwIronSpike},
        {0x27c140, armMine},
        {0x27c420, placeExplosive},
        {0x27c560, launchFireworks},
        {0x27ccb0, placePowderBox},
        {0x27ce00, armPowderBox},
        {0x27d250, placeTrap},
        {0x27d3b0, openTrap},
        {0x27d840, placeColoredRice},
        {0x27d970, landColoredRice},
        {0x27da70, breakEgg},
        {0x27dd90, tossPotion},
        {0x27dfb0, landPotion},
        {0x27e9f0, landShuriken},
        {0x27ec40, throwShuriken},
        {0x27f320, deflectShuriken},
        {0x27f590, landNeedle},
        {0x27f710, deflectNeedle},
        {0x27f840, throwNeedle},
        {0x27feb0, hitDart},
        {0x280010, fireBlowpipe},
        {0x280790, landMagazine},
        {0x280910, bounceMagazine},
        {0x280a00, tossMagazine},
        {0x281090, fireBambooGun},
        {0x281c90, bouncePinwheel},
        {0x281d60, landPinwheel},
        {0x281f20, launchPinwheel},
        {0x282480, throwSmokeBomb},
        {0x282a60, bounceSmokeBomb},
        {0x282b60, landSmokeBomb},
        {0x282f40, throwFlashBomb},
        {0x283520, landFlashBomb},
        {0x283ce0, landGrenade},
        {0x284350, throwGrenade},
        {0x284d20, landBait},
        {0x284fd0, bounceBait},
        {0x2850f0, throwBait},
        {0x2855e0, landDogWhistle},
        {0x285970, tossDogWhistle},
        {0x285d00, landCaltrop},
        {0x286040, bounceCaltrop},
        {0x286210, scatterCaltrop},
        {0x2868e0, throwWorldItem},
        {0x286db0, landKey},
        {0x286f10, settleWorldItem},
        {0x287690, bounceGrenade},
        {0x287d00, bounceWorldItem},
        {0x287fc0, holdWorldItem},
        {0x28b840, throwSpreadShot},
        {0x28be60, hitSpreadShot},
        {0x28c850, useRevivalItem},
        {0x28cc80, bounceRevivalItem},
        {0x28ce20, landRevivalItem},
    };
    request(HostItemDefinitions, (unsigned)itemDefinitions, (unsigned)actions,
            (unsigned)bindings, sizeof(bindings) / sizeof(bindings[0]));
    request(HostItemTables, (unsigned)itemDefaults, (unsigned)itemLimits,
            (unsigned)itemMenu, (unsigned)itemIcons);
}

bool missionLoaded();

signed char currentArea;
DoorManager *keyDoors;

static_assert(__builtin_offsetof(DoorManager, count) == 34);
static_assert(__builtin_offsetof(DoorManager, definitions) == 44);
static_assert(__builtin_offsetof(DoorManager, doors) == 48 && sizeof(Door) == 844);
static_assert(__builtin_offsetof(DoorDefinition, area) == 36 && sizeof(DoorDefinition) == 56);
static_assert(__builtin_offsetof(Actor, enemyItemCode) == 934);
static_assert(__builtin_offsetof(Actor, actionItemCode) == 1360);
static_assert(__builtin_offsetof(Actor, itemMotion.code) == 1834);

void resetDoorLocks() { request(HostResetDoorLocks, (unsigned)keyDoors); }

static int useItem(Actor *actor, unsigned enemy, unsigned tick = 0) {
    struct {
        Actor *player;
        DoorManager *doors;
        int uses, area, hero;
    } context = {mission->player, keyDoors, itemManager->usesThisFrame, currentArea, missionStats[0].character};
    switch (request(HostDispatchItem, (unsigned)actor, (unsigned)&context, enemy, tick)) {
    case 90: actor->updateAction(actor); break;
    case 84: changeEquipmentAction(actor); break;
    case 44: playItemAlert(actor, actor->playerIndex); return 0;
    default: return 0;
    }
    ++itemManager->usesThisFrame;
    return 1;
}
int useActorItem(Actor *actor) { return useItem(actor, false); }
int useWatchmanShuriken(Actor *actor, unsigned tick) { return useItem(actor, 2, tick); }
int useEnemyItem(Actor *actor) { return useItem(actor, true); }

int consumeItem(int code, Loadout *bag) {
    return request(HostConsumeItem, (unsigned)bag, code);
}

void resetInventory(int player) {
    request(HostResetInventory, (unsigned)&loadouts[player],
            (unsigned)&inventoryStorage.players[player]);
}
void setupLoadout(int player, int reset) {
    auto &bag = loadouts[player];
    request(HostSetupLoadout, (unsigned)&bag, (unsigned)&extraItems[player], reset, currentStage);
}
void giveStartingItems(int player) {
    request(HostStartingItems, (unsigned)&loadouts[player], currentStage);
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

void playItemFlash(CollisionBody *body, Vec4 *position) {
    playItemSound(body, 18, 3, 10);
    createItemLight(position);
}

static_assert(__builtin_offsetof(WorldItem, speed) == 632);
static_assert(__builtin_offsetof(WorldItem, actionTime) == 706);
static_assert(__builtin_offsetof(WorldItem, lighting.lightScale.w) == 364);

static void charm(Service op, void *data) {
    auto *item = (WorldItem *)data;
    auto *work = (CollisionWork *)spriteBuffer;
    struct {
        TaskCallback empty, contact, bounce, land;
        unsigned char *counter;
        int *index;
        float spacing;
        unsigned pal;
    } hooks{emptyTask, updateRevivalContact, bounceRevivalItem, landRevivalItem,
            &itemManager->contactIndex, &work->best[0].index, heightMapSpacing, gameFlags & Timing50Hz};
    for (;;) {
        switch (request(op, (unsigned)item, (unsigned)&hooks)) {
        case 0: return;
        case 1: drawItemModel(item); return;
        case 2:
            registerWorldItem(item);
            playActorSound(9, item);
            op = HostCharmEffect;
            break;
        case 3:
            spawnChangeEffect(&item->lighting.position, item->actionTime);
            op = HostCharmStarted;
            break;
        case 4: unregisterWorldItem(item); return;
        case 5: unregisterWorldItem(item); op = HostCharmRetire; break;
        default: fail("Invalid revival charm event", op);
        }
    }
}

void updateRevivalContact(void *data) { charm(HostCharmContact, data); }
void useRevivalItem(void *data) { charm(HostUseCharm, data); }
void bounceRevivalItem(void *data) { charm(HostBounceCharm, data); }
void landRevivalItem(void *data) { charm(HostLandCharm, data); }
