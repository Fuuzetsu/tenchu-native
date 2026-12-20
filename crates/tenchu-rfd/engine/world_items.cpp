// Callbacks still referenced by mission, weapon and effect tasks.
#include "host.h"
#include "item_actions.h"
#include "karyu.h"
#include "actor_events.h"
#include "model_motion.h"
#include "item_hook.h"
#include "replay_effects.h"
#include "camera_control.h"
#include "player_camera.h"
#include "explosion.h"
#include "fade.h"
#include "enemy.h"
#include "wind.h"
#include "equipment.h"
#include "model_pool.h"
#include "model.h"
#include "screen.h"
#include "settings.h"
#include "results.h"
#include "activity.h"
#include "model_draw.h"
#include "view.h"
#include "effects.h"
#include "projection.h"
#include "stage_collision.h"
#include "stage_maps.h"
#include "stage_items.h"
#include "inventory.h"
#include "enemy_data.h"
#include "stage_resources.h"
#include "controller.h"
#include "item_loss.h"
#include "stealth.h"

static_assert(sizeof(WorldItem) == 744 && sizeof(ItemManager) == 53136);
static_assert(__builtin_offsetof(ItemManager, slots) == 64);
static_assert(__builtin_offsetof(ItemManager, ring) == 53056);
static_assert(__builtin_offsetof(ItemManager, soundDelay) == 53120);
static_assert(__builtin_offsetof(WorldItem, compound) == 716);
static_assert(__builtin_offsetof(CompoundBody, parts) == 192);

ItemManager *startItemManager() {
    itemManager = (ItemManager *)request(HostCreateItemManager, (unsigned)updateItemManager,
        (unsigned)drawItemManager, (unsigned)&itemDefinitions[5].legacyOffset, releaseLanguage);
    if (itemManager) startItemShadows();
    return itemManager;
}
void updateItemManager(void *data) {
    auto *item = (Task *)request(HostBeginItems, (unsigned)data, stageActors.alertLevel);
    for (; item; item = item->prev) item->update(item);
    if (request(HostFinishItems, (unsigned)data, stageSignals & EndStage)) itemManager = nullptr;
}
void drawItemManager(void *data) {
    for (auto *item = ((ItemManager *)data)->last; item; item = item->prev)
        if (item->alternate) item->alternate(item);
}
Task *allocateWorldItem(TaskCallback update, TaskCallback draw, unsigned short flags) {
    return (Task *)request(HostAllocateItem, (unsigned)itemManager, (unsigned)update, (unsigned)draw, flags);
}
void releaseWorldItem(Task *item) {
    request(HostReleaseItem, (unsigned)itemManager, (unsigned)item);
}
short trackWorldItem(WorldItem *item) {
    return request(HostTrackItem, (unsigned)itemManager, (unsigned)item);
}
void untrackWorldItem(WorldItem *item, short index) {
    request(HostUntrackItem, (unsigned)itemManager, (unsigned)item, index);
}
void setItemEffect(short duration, void *source) {
    request(HostSetItemEffect, (unsigned)itemManager, duration, (unsigned)source);
}
short itemEffectActive() { return request(HostItemEffect, (unsigned)itemManager); }
int itemAlertSoundActive() { return request(HostItemAlertActive, (unsigned)itemManager); }

static int emit(CollisionBody *source, unsigned short sound, unsigned channel, short delay) {
    playActorSound(sound, source);
    request(HostFinishItemSound, (unsigned)itemManager, channel, delay, gameFlags & Timing50Hz);
    return 1;
}
int playItemSound(CollisionBody *source, unsigned short sound, short channel, short delay) {
    if (!request(HostItemSound, (unsigned)itemManager, channel)) return 0;
    return emit(source, sound, channel, delay);
}
int playItemAlert(CollisionBody *source, short alternate) {
    auto cue = request(HostItemAlert, (unsigned)itemManager, alternate);
    if (!cue) return 0;
    return emit(source, cue, alternate ? 0x8005 : 0x8004, cue >> 16);
}

static_assert(__builtin_offsetof(WorldItem, placements) == 192);
static_assert(__builtin_offsetof(WorldItem, scattered) == 192);
static_assert(__builtin_offsetof(WorldItem, contents) == 714);
static_assert(sizeof(StageBundle) == 16 && sizeof(StagePickup) == 16);


WorldItem *startStageItems() {
    return (WorldItem *)request(HostStartStageItems, (unsigned)itemManager, (unsigned)loadStageItems,
        onlineSessionActive() && !isSessionHost());
}

static unsigned placement(Service op, const void *data, unsigned arg = 0) {
    unsigned stage[] = {(unsigned)itemManager, (unsigned)currentStage, (unsigned)stageLayout,
        (unsigned)enemyLayout, (unsigned)(stageSignals & EndStage), (unsigned)(gameFlags & SplitScreen),
        (unsigned)&inventoryStorage.players[0], (unsigned)loadouts,
        (unsigned)setupStagePickup, (unsigned)emptyTask};
    return request(op, (unsigned)stage, (unsigned)data, arg);
}

void loadStageItems(void *item) { placement(HostLoadStageItems, item); }
WorldItem *spawnStagePickup(const Vec4 *pos, int category) {
    return (WorldItem *)placement(HostSpawnPickup, pos, category);
}
void dropLoadout(void *item) { placement(HostDropLoadout, item); }
WorldItem *scatterLoadout(int player) {
    return (WorldItem *)placement(HostScatterLoadout, (const void *)dropLoadout, (unsigned)&loadouts[player]);
}

static_assert(__builtin_offsetof(WorldItem, grapple.points) == 740);
static_assert(__builtin_offsetof(WorldItem, lighting.lightScale) == 352);

NativeItemFactory::NativeItemFactory()
    : values{(unsigned)itemManager, (unsigned)itemDefinitions, (unsigned)emptyTask,
        (unsigned)setupWorldItem, (unsigned)setupRevivalItem, (unsigned)setupPinwheelBlade,
        (unsigned)updateDroppedItem, (unsigned)updateWorldItem, (unsigned)drawWorldItem, (unsigned)drawWorldKey,
        (unsigned)updateCaltropGroup, (unsigned)updateEquipment} {}

static_assert(__builtin_offsetof(ActorAttachment, parentModel) == 580);
static_assert(__builtin_offsetof(WorldItem, equipment) == 680);
static_assert(__builtin_offsetof(Karyu, radius) == 176 && __builtin_offsetof(Karyu, life) == 220);
static_assert(__builtin_offsetof(WorldItem, areaEffect.remaining) == 196);
static_assert(__builtin_offsetof(WorldItem, shot.direction) == 208);

WorldItem *createKaryuContact(Actor *actor) {
    auto *effect = createKaryu(&actor->position);
    auto *item = (WorldItem *)request(HostCreateKaryuContact, (unsigned)itemManager,
        (unsigned)actor, (unsigned)effect, (unsigned)updateKaryuContact);
    if (item) playActorSound(0xc74, item);
    return item;
}
WorldItem *createKekkaiContact(Actor *actor) {
    unsigned actions[] = {(unsigned)updateKekkaiContact, (unsigned)emptyTask, 0};
    auto *item = (WorldItem *)request(HostCreateKekkaiContact, (unsigned)itemManager,
        (unsigned)actor, (unsigned)actions, gameFlags & Timing50Hz);
    if (item) playActorSound(0xc74, item);
    createKekkai(&actor->position, actions[2]);
    return item;
}
static void contact(Service op, WorldItem *item) {
    unsigned result = request(op, (unsigned)item, (unsigned)itemManager,
        stageSignals & EndStage, (unsigned)cameraControllers);
    if (result & 1) registerActor(item);
    if (result & 2) unregisterActor(item);
    if (result & 4) releaseWorldItem(item);
    if (result & 8) {
        createGunFire(&item->owner->lighting, &item->shot.direction);
        playActorSound(0xc35, item);
        recordNoise(&item->position, 6250000.0f);
    }
    if (result & 16) {
        auto *work = (CollisionWork *)spriteBuffer;
        if (request(HostMoveRangedShot, (unsigned)item, (unsigned)&work->best[0].index,
                    __builtin_bit_cast(unsigned, heightMapSpacing), gameFlags & Timing50Hz)) {
            createGunHit(&item->position);
            playActorSound(0xc36, item);
        }
    }
}
void updateKaryuContact(void *data) { contact(HostUpdateKaryuContact, (WorldItem *)data); }
void updateKekkaiContact(void *data) { contact(HostUpdateKekkaiContact, (WorldItem *)data); }
void updateRangedShot(void *data) { contact(HostUpdateRangedShot, (WorldItem *)data); }

void updateEquipment(void *item) {
    if (request(HostUpdateEquipment, (unsigned)itemManager, (unsigned)item, stageSignals & EndStage))
        unregisterActor((WorldItem *)item);
}

static unsigned spawn(Service op, void *data, int code = 0, int mode = 0) {
    NativeItemFactory factory;
    return request(op, (unsigned)&factory, (unsigned)data, code, mode);
}

static_assert(sizeof(LostItems) == 60 && __builtin_offsetof(LostItems, codes) == 44);
static_assert(__builtin_offsetof(Actor, collectedFunds) == 1400 && __builtin_offsetof(Actor, drops) == 1744);
int tryLoseItems(Actor *actor) {
    return request(HostLoseItems, (unsigned)actor, (unsigned)dropLostItems, (unsigned)destroyOnStageEnd);
}
void dropLostItems(void *data) { spawn(HostDropLost, data, stageSignals & EndStage); }
int dropDefeatedInventory(Actor *actor) { return spawn(HostDropInventory, actor); }
int skipEquipmentDrop(Actor *actor, int) { return actor == nullptr; }

static_assert(sizeof(CaltropGroup) == 240 && __builtin_offsetof(CaltropGroup, owner) == 208);
static_assert(__builtin_offsetof(WorldItem, part) == 724 && __builtin_offsetof(WorldItem, scatterAngle) == 712);
CaltropGroup *createCaltropGroup(Actor *owner, ModelLighting *model, int mode) {
    return (CaltropGroup *)spawn(HostCreateCaltrops, owner, (unsigned)model, mode);
}
void updateCaltropGroup(void *data) {
    auto *group = (CaltropGroup *)data;
    switch (spawn(HostUpdateCaltrops, group, stageSignals & EndStage)) {
    case 1: registerActor(group); break;
    case 2:
        unregisterActor(group);
        releaseWorldItem((Task *)group);
        break;
    }
}

static_assert(__builtin_offsetof(SpreadGroup, shots) == 192 && __builtin_offsetof(SpreadGroup, count) == 228);
unsigned short actionItem(Actor *actor) {
    return request(HostActionItem, (unsigned)actor);
}
SpreadGroup *createSpreadGroup(Actor *owner, int code) {
    return (SpreadGroup *)request(HostCreateSpread, (unsigned)itemManager, (unsigned)owner,
        code, (unsigned)updateSpreadGroup);
}
void updateSpreadGroup(void *data) {
    spawn(HostUpdateSpread, data, stageSignals & EndStage, gameFlags & Timing50Hz);
}

WorldItem *spawnItemByCode(Actor *owner, int code, int mode) {
    return (WorldItem *)spawn(HostSpawnWorld, owner, code, mode);
}
WorldItem *spawnItem(Actor *owner, int id, int mode) {
    return spawnItemByCode(owner, id + ItemCodeBase, mode);
}
WorldItem *spawnItemVariant(Actor *owner, int id, int mode, short variant) {
    auto *item = spawnItem(owner, id, mode);
    if (item) item->variant = variant;
    return item;
}
WorldItem *createPinwheelBlade(WorldItem *item) {
    return (WorldItem *)spawn(HostSpawnBlade, item);
}

static void setupItemModel(WorldItem *item, int mesh, int phase) {
    if (item->phase == phase) {
        initSharedModel(&item->lighting, 0, 0, &legacyItems[mesh], 0);
        ++item->phase;
        item->lighting.unknown166 = 30;
    }
    if (item->phase == phase + 1) initBaseMotion(&item->lighting, 0);
}

static void setupHandItem(WorldItem *item, bool revival) {
    setupItemModel(item, revival ? 66 : item->category - ItemCodeBase, 0);
    if (item->phase == 1) spawn(HostFinishWorld, item, revival);
}
void setupWorldItem(void *data) { setupHandItem((WorldItem *)data, false); }
void setupRevivalItem(void *data) { setupHandItem((WorldItem *)data, true); }
void releaseHeldItem(void *data) { spawn(HostReleaseHeld, data); }

void setupStagePickup(void *data) {
    auto *item = (WorldItem *)data;
    TaskCallback actions[] = {updatePlacedItem, armMine, placeTrap, landKey,
        emptyTask, updateWorldItem, drawWorldItem, drawWorldKey};
    setupItemModel(item, item->category - ItemCodeBase, 1);
    switch (request(HostSetupPickup, (unsigned)item, (unsigned)itemManager, (unsigned)actions)) {
    case 1: registerActor(item); break;
    case 2: createPinwheelBlade(item); break;
    }
}

static_assert(__builtin_offsetof(WorldItem, shadow) == 648);
static_assert(__builtin_offsetof(WorldItem, part) == 724);
static_assert(__builtin_offsetof(WorldItem, ringIndex) == 714);
static_assert(__builtin_offsetof(WorldItem, joint) == 182);
static_assert(__builtin_offsetof(WorldItem, areaLayer) == 188);

void initWorldItem(WorldItem *item, const Vec4 *position, int category, unsigned flags) {
    request(HostInitWorldItem, (unsigned)item, (unsigned)position, category, flags);
    item->postAction = emptyTask;
}
void activateWorldItem(WorldItem *item) { request(HostActivateWorldItem, (unsigned)item); }
void setItemAction(WorldItem *item, TaskCallback action) {
    request(HostWorldAction, (unsigned)item, (unsigned)action);
}
void registerWorldItem(WorldItem *item) {
    if (request(HostWorldRegistration, (unsigned)item, 1)) registerActor(item);
}
void unregisterWorldItem(WorldItem *item) {
    if (request(HostWorldRegistration, (unsigned)item, 0)) unregisterActor(item);
}
void makeItemNoticeable(WorldItem *item) {
    if (request(HostWorldNotice, (unsigned)item, 1)) registerNoticeableItem(item);
}
void stopItemNotice(WorldItem *item) {
    if (request(HostWorldNotice, (unsigned)item, 0)) unregisterNoticeableItem(item);
}
void retireWorldItem(WorldItem *item) { request(HostRetireWorldItem, (unsigned)item); }

void shutdownWorldItem(void *data) {
    auto *item = (WorldItem *)data;
    auto steps = request(HostShutdownWorldItem, (unsigned)item, (unsigned)itemManager);
    if (steps & 1) unregisterActor(item);
    if (steps & 2) unregisterNoticeableItem(item);
    if (steps & 4) releaseLegacyModel(&item->lighting);
    if (steps & 8) request(HostReleaseItem, (unsigned)itemManager, (unsigned)item, 1);
}

unsigned enemyLayerMap();
unsigned fallMap();
void updateWorldItem(void *data) {
    auto *item = (WorldItem *)data;
    if (request(HostBeginWorldItem, (unsigned)item, stageSignals & EndStage, (unsigned)shutdownWorldItem)) {
        shutdownWorldItem(data);
        return;
    }
    item->action(item);
    item->postAction(item);
    request(HostFinishWorldItem, (unsigned)item, enemyLayerMap(), fallMap());
}

static_assert(__builtin_offsetof(Actor, contactType) == 138 && __builtin_offsetof(Actor, source) == 144);
static_assert(__builtin_offsetof(WorldItem, contents) == 714 && __builtin_offsetof(WorldItem, variant) == 716);
static_assert(__builtin_offsetof(WorldItem, quantity) == 716);
int canPickUpItem(Actor *actor, WorldItem *item) {
    return request(HostCanPickup, (unsigned)actor, (unsigned)item, gameFlags & SplitScreen);
}
int checkItemContact(Actor *actor) {
    TaskCallback actions[] = {waitToReplaceItem, waitToTossBait, tossBaitAside};
    return request(HostItemContact, (unsigned)actor, (unsigned)playerActors, gameFlags & SplitScreen,
                   (unsigned)actions);
}
void collectWorldItem(Actor *actor, WorldItem *item) {
    request(HostCollectWorldItem, (unsigned)actor, (unsigned)item, (unsigned)extraItems, (unsigned)missionStats);
}

void flashItemKey(WorldItem *item) {
    request(HostFlashKey, (unsigned)item, 0, 0, gameFlags & Timing50Hz ? 4 : 0);
}
static unsigned itemView(Service service, WorldItem *item) {
    AreaActivity query;
    Vec4 *eyes[] = {&primaryCamera->eye, secondaryCamera ? &secondaryCamera->eye : nullptr};
    unsigned mode = (gameFlags & SplitScreen ? 1 : 0) | ((missionFlags & 1) << 1)
                  | (gameFlags & Timing50Hz ? 4 : 0);
    return request(service, (unsigned)item, (unsigned)eyes, (unsigned)&query, mode);
}
int worldItemVisible(WorldItem *item) { return itemView(HostItemVisible, item); }
static void drawItem(Service service, WorldItem *item) {
    unsigned passes = itemView(service, item);
    if (passes & 1) {
        advanceModelAnimation(&item->lighting);
        updateModelBounds(&item->lighting);
        drawModel(&item->lighting, 0x1002);
    }
    if (passes & 2) reuseItemShadow(item);
}
void drawItemModel(WorldItem *item) { drawItem(HostItemVisible, item); }
void drawWorldItem(void *task) { drawItem(HostDrawWorldItem, (WorldItem *)task); }
void drawWorldKey(void *task) { drawItem(HostDrawWorldKey, (WorldItem *)task); }

static_assert(__builtin_offsetof(ModelLighting, cameraDistanceSquared) == 100);
static_assert(sizeof(ItemShadowQueue) == 132 && sizeof(ItemShadow) == 32);
ItemShadowQueue *itemShadows;
ItemShadowQueue *startItemShadows() {
    itemShadows = (ItemShadowQueue *)request(HostStartItemShadows, (unsigned)drawItemShadows);
    return itemShadows;
}
int projectItemShadow(WorldItem *item) {
    return request(HostProjectShadow, (unsigned)item, (unsigned)itemShadows);
}
int reuseItemShadow(WorldItem *item) {
    return request(HostReuseShadow, (unsigned)item, (unsigned)itemShadows);
}
void drawItemShadows(void *data) {
    EffectFrame frame;
    if (request(HostDrawItemShadows, (unsigned)data, (unsigned)&frame, stageSignals & EndStage))
        itemShadows = nullptr;
}

static_assert(__builtin_offsetof(ItemManager, floorChecked) == 55);
static_assert(__builtin_offsetof(WorldItem, floorTimer) == 184);
static unsigned support(Service service, WorldItem *item) {
    auto *work = (CollisionWork *)spriteBuffer;
    unsigned data[] = {__builtin_bit_cast(unsigned, heightMapSpacing), (unsigned)throwWorldItem,
                       gameFlags & Timing50Hz};
    return request(service, (unsigned)item, (unsigned)itemManager, (unsigned)&work->best[0].index, (unsigned)data);
}
int checkItemSupport(WorldItem *item) { return support(HostItemSupport, item); }
static void settle(Service service, WorldItem *item) {
    if (support(service, item)) registerActor(item);
    drawItemModel(item);
    reuseItemShadow(item);
    staggerItemContact(item, 2, 0);
}
void settleWorldItem(void *data) { settle(HostSettleItem, (WorldItem *)data); }
void landKey(void *data) { settle(HostLandKey, (WorldItem *)data); }
void updatePlacedItem(void *data) { settle(HostPlacedItem, (WorldItem *)data); }
void spinDroppedItem(void *data) { request(HostSpinItem, (unsigned)data); }
void waitToReplaceItem(void *data) {
    request(HostWaitReplaceItem, (unsigned)data, (unsigned)updatePlacedItem);
    drawItemModel((WorldItem *)data);
}
void waitToTossBait(void *data) {
    request(HostWaitTossBait, (unsigned)data, (unsigned)tossBaitAside);
    drawItemModel((WorldItem *)data);
}

static_assert(__builtin_offsetof(WorldItem, parentItem) == 680);
int tryHookPickup(WorldItem *hook) {
    TaskCallback actions[] = {returnHook, followRetrievingHook};
    return request(HostHookPickup, (unsigned)hook, (unsigned)itemManager, gameFlags & SplitScreen,
                   (unsigned)actions);
}
void followRetrievingHook(void *data) {
    auto *item = (WorldItem *)data;
    unsigned steps = request(HostFollowHook, (unsigned)item, (unsigned)updateDroppedItem);
    if (steps & 1) unregisterActor(item);
    if (steps & 2) {
        playActorSound(21, item->owner);
        collectWorldItem(item->owner, item);
        retireWorldItem(item);
    } else drawItemModel(item);
}

static_assert(__builtin_offsetof(Actor, enemyDelay) == 1212);
static_assert(__builtin_offsetof(Actor, interactionItem) == 804);
static_assert(sizeof(ItemDefinition) == 8);
static void pickupAction(Service service, Actor *actor) {
    unsigned scene[] = {(unsigned)modelResources, (unsigned)modelFiles, (unsigned)standingPickup,
        (unsigned)lowPickup, (unsigned)itemManager, (unsigned)extraItems, (unsigned)missionStats,
        (unsigned)itemDefinitions};
    auto effect = request(service, (unsigned)actor, (unsigned)scene);
    if (!effect) return;
    if (effect == 1) playActorSound(21, actor);
    else applyTimedEffect(actor, effect, 0, 1, actor->baitOwner);
    request(service, (unsigned)actor, (unsigned)scene, effect);
}
void selectPickup(Actor *actor) { pickupAction(HostSelectPickup, actor); }
void standingPickup(Actor *actor) { pickupAction(HostStandingPickup, actor); }
void lowPickup(Actor *actor) { pickupAction(HostLowPickup, actor); }
void playerEatBait(Actor *actor) { pickupAction(HostEatBait, actor); }

WorldItem *nextActiveMarker(WorldItem *previous) {
    return (WorldItem *)request(HostItemMarker, (unsigned)itemManager, (unsigned)previous);
}
void dropAttachedBait(ModelLighting *model) {
    request(HostDropBait, (unsigned)itemManager, (unsigned)model, (unsigned)updateDroppedItem);
}
void removeAttachedItems(ModelLighting *model) {
    request(HostRemoveAttached, (unsigned)itemManager, (unsigned)model);
}
void removeItemsByModel(unsigned char id) {
    request(HostRemoveModelItems, (unsigned)itemManager, id);
}
void removeItemsByCode(int code) {
    request(HostRemoveItemCode, (unsigned)itemManager, code);
}
void detachWorldItem(WorldItem *item, int joint) {
    request(HostDetachItem, (unsigned)item, joint);
}
void dropWorldItem(WorldItem *item) {
    request(HostDropItem, (unsigned)item, (unsigned)updateDroppedItem);
}
void placeWorldItem(WorldItem *item, const Vec4 *position) {
    if (request(HostPlaceItem, (unsigned)item, (unsigned)position, (unsigned)updatePlacedItem))
        registerActor(item);
}
void giveWorldItem(WorldItem *item, Actor *owner, ModelLighting *) {
    request(HostGiveItem, (unsigned)item, (unsigned)owner, (unsigned)itemDefinitions);
}
int itemOwnerMovedOn(WorldItem *item) {
    return request(HostOwnerMoved, (unsigned)item);
}
void holdWorldItem(void *data) {
    auto *item = (WorldItem *)data;
    auto effect = request(HostHoldItem, (unsigned)item, (unsigned)updateDroppedItem);
    if (effect & 4) {
        playItemSound(item, 7, 2, 18);
        effect = request(HostHoldItem, (unsigned)item, (unsigned)updateDroppedItem, 1);
    }
    if (effect & 2) createFuse(&item->lighting, &item->position);
    if (effect & 1) drawItemModel(item);
}

static_assert(__builtin_offsetof(WorldItem, hitBody) == 712);
static unsigned fuse(Service service, WorldItem *item) {
    unsigned frame[] = {(unsigned)playerActors, gameFlags & SplitScreen, gameFlags & Timing50Hz,
        (unsigned)&itemManager->contactIndex, (unsigned)emptyTask, (unsigned)updateGrenadeTimer,
        (unsigned)explodeGrenade};
    return request(service, (unsigned)item, (unsigned)frame);
}
float itemRebound(float speed) {
    return __builtin_bit_cast(float, request(HostItemRebound, __builtin_bit_cast(unsigned, speed)));
}
CollisionBody *itemContactSource(WorldItem *item) {
    return (CollisionBody *)fuse(HostItemSource, item);
}
int deflectItem(WorldItem *item) { return fuse(HostDeflectItem, item); }
void startGrenadeTimer(WorldItem *item) {
    if (fuse(HostStartGrenade, item)) registerActor(item);
}
void updateGrenadeTimer(void *data) {
    auto *item = (WorldItem *)data;
    if (fuse(HostGrenadeTimer, item)) playItemSound(item, 7, 2, 18);
}
void updateSmokeBomb(void *data) {
    auto *item = (WorldItem *)data;
    auto effects = fuse(HostSmokeBomb, item);
    if (effects & 1) registerActor(item);
    if (effects & 2) {
        playActorSound(9, item);
        createSmokeBall(&item->lighting, &item->lighting.position);
    }
    if (effects & 4) playItemSound(item, 10, 1, 11);
}

static_assert(__builtin_offsetof(WorldItem, heading) == 708);
static_assert(__builtin_offsetof(WorldItem, bounceSpeed) == 696);
static void blast(CollisionBody *source, Vec4 *position) {
    createGust(position, 15.0f, 100.0f, 13.0f);
    shakeCamera(-1, 2, 0, position);
    playItemSound(source, 28, 0, 10);
}
void startItemExplosion(CollisionBody *source, Vec4 *position) {
    blast(source, position);
    startExplosion(position);
    recordNoise(position, 6250000.0f);
}

static_assert(__builtin_offsetof(Actor, behaviorTimer) == 1280);
static void flashEnemies(WorldItem *item, unsigned index) {
    if (fadeComplete()) startFade(gameFlags & Timing50Hz ? 50 : 60, FromWhite);
    unsigned cursor = 0;
    while ((cursor = request(HostFlashCandidate, (unsigned)&stageActors, cursor, (unsigned)waitForMission))) {
        auto *actor = stageActors.actors[cursor - 1];
        if (!updateEnemyArea(actor) || !request(HostFlashVisible, (unsigned)actor, (unsigned)item, index)) continue;
        applyHitReaction(actor, item, 0x8f0020);
        request(HostFlashAlert, (unsigned)actor);
        exitEnemyAction(actor);
    }
}

static_assert(__builtin_offsetof(Actor, enemyTarget) == 1268);
static_assert(__builtin_offsetof(WorldItem, alternateRingIndex) == 716);
static_assert(sizeof(MotionTrail) == 336 && __builtin_offsetof(MotionTrail, frame) == 320);

static_assert(__builtin_offsetof(WorldItem, reel.lateral) == 728);
static void hookTrail(Service service, void *item) {
    EffectFrame frame;
    request(service, (unsigned)item, (unsigned)&frame, gameFlags & Timing50Hz);
}
void redrawReturningHook(void *item) {
    drawItemModel((WorldItem *)item);
    hookTrail(HostHookWave, item);
}
void redrawOutgoingHook(void *item) {
    drawItemModel((WorldItem *)item);
    hookTrail(HostHookOut, item);
}

static_assert(__builtin_offsetof(WorldItem, parentItem) == 680);
static_assert(__builtin_offsetof(WorldItem, spinTime) == 692);

static unsigned bladeStep(WorldItem *item, Service service) {
    TaskCallback links[] = {updatePinwheelBlade, drawPinwheelBlade, drawHeldBlade,
                            drawFreeBlade, drawAttachedBlade, shutdownWorldItem};
    return request(service, (unsigned)item, (unsigned)links, stageSignals & EndStage, displayFlags);
}
void setupPinwheelBlade(void *data) {
    auto *item = (WorldItem *)data;
    setupItemModel(item, 60, 0);
    bladeStep(item, HostInitPinwheelBlade);
}
void drawPinwheelBlade(void *data) {
    ((WorldItem *)data)->action(data);
}
void updatePinwheelBlade(void *data) {
    if (bladeStep((WorldItem *)data, HostStepPinwheelBlade)) shutdownWorldItem(data);
    else drawPinwheelBlade(data);
}
static void drawBlade(void *data, Service service) {
    auto *item = (WorldItem *)data;
    unsigned mode = bladeStep(item, service);
    if (!mode) return;
    if (mode == 1) advanceModelAnimation(&item->lighting);
    updateModelBounds(&item->lighting);
    if (mode == 3) setJointMatrices(&item->lighting);
    drawModel(&item->lighting, 0x1002);
}
void drawHeldBlade(void *data) { drawBlade(data, HostHeldPinwheelBlade); }
void drawFreeBlade(void *data) { drawBlade(data, HostFreePinwheelBlade); }
void drawAttachedBlade(void *data) { drawBlade(data, HostStuckPinwheelBlade); }

enum FlightEffect : unsigned {
#define FLIGHT(name, flag) name = flag,
#include "flight.def"
#undef FLIGHT
};

static unsigned flight(Service service, WorldItem *item, const Vec4 *step = nullptr) {
    auto *work = (CollisionWork *)spriteBuffer;
    unsigned frame[] = {(unsigned)itemManager, (unsigned)playerActors, gameFlags & SplitScreen,
        gameFlags & Timing50Hz, (unsigned)&work->best[0].index, __builtin_bit_cast(unsigned, heightMapSpacing),
        (unsigned)itemDefinitions, (unsigned)emptyTask, (unsigned)spinDroppedItem, (unsigned)throwBait,
        (unsigned)landBait, (unsigned)bounceBait, (unsigned)bounceDroppedItem, (unsigned)returnHook,
        (unsigned)settleWorldItem, (unsigned)bounceGrenade, (unsigned)checkPinwheelTrigger,
        (unsigned)updateSmokeBomb, (unsigned)updateGrenadeTimer, (unsigned)updateDroppedItem,
        (unsigned)throwWorldItem, (unsigned)extraItems, (unsigned)missionStats, (unsigned)throwGrenade,
        (unsigned)landGrenade, (unsigned)bounceWorldItem, (unsigned)bounceSmokeBomb, (unsigned)landSmokeBomb,
        (unsigned)landFlashBomb, (unsigned)landPotion, (unsigned)redrawSpinningItem, (unsigned)redrawDart,
        (unsigned)hitDart, (unsigned)playerCameras, (unsigned)releaseLanguage,
        (unsigned)hitSpreadShot, (unsigned)redrawSpreadShot, (unsigned)redrawOutgoingHook,
        (unsigned)redrawReturningHook, (unsigned)followRetrievingHook, (unsigned)drawWorldItem,
        (unsigned)landShuriken, (unsigned)deflectShuriken, (unsigned)landNeedle, (unsigned)deflectNeedle,
        (unsigned)landMagazine, (unsigned)bounceMagazine, (unsigned)updateDogWhistle,
        displayFlags, (unsigned)landPinwheel, (unsigned)bouncePinwheel};
    auto effects = request(service, (unsigned)item, (unsigned)frame, 0, (unsigned)step);
    if (effects & FlightEffect::CALTROP_SOUND) {
        playActorSound(36, item);
        effects = request(service, (unsigned)item, (unsigned)frame, 1);
    }
    if (effects & FlightEffect::NEW_MESH) {
        if (effects & FlightEffect::RELEASE_MESH) releaseLegacyModel(&item->lighting);
        initSharedModel(&item->lighting, 0, 0, &legacyItems[service == HostOpenTrap ? 62 : 63], 0);
        effects = request(service, (unsigned)item, (unsigned)frame, 1);
    }
    if (effects & FlightEffect::SHOT_FLASH) {
        playItemFlash(item, &item->lighting.position);
        if (effects & FlightEffect::SHOT_NOISE) recordNoise(&item->lighting.position, 1000000.0f);
        effects = request(service, (unsigned)item, (unsigned)frame, 1);
    }
    if (effects & FlightEffect::FLASH) {
        flashEnemies(item, (unsigned)&work->best[0].index);
        effects = request(service, (unsigned)item, (unsigned)frame, 1);
    }
    if (service == HostOpenTrap && (effects & FlightEffect::REGISTER)) {
        registerActor(item);
        effects = request(service, (unsigned)item, (unsigned)frame, 1);
    }
    if (effects & FlightEffect::UNREGISTER) unregisterActor(item);
    if (effects & FlightEffect::TRAP_SOUND) playActorSound(56, item);
    if (effects & FlightEffect::BEFORE_PLACEMENT) {
        playActorSound(23, item);
        effects = request(service, (unsigned)item, (unsigned)frame, 1);
    }
    if (effects & FlightEffect::AFTER_PLACEMENT) playActorSound(23, item);
    if (effects & FlightEffect::LIGHT_BOX) createFuse(&item->lighting, &item->position);
    if (effects & FlightEffect::FUSE_SOUND) playItemSound(item, 7, 2, 18);
    if (effects & FlightEffect::FIRE_BURST) {
        createFireBurst(&item->position);
        blast(item, &item->position);
    }
    if (effects & FlightEffect::REGISTER) registerActor(item);
    if (effects & FlightEffect::GUN_FIRE) {
        createGunFire(&item->owner->lighting, &item->surfaceNormal);
        effects = request(service, (unsigned)item, (unsigned)frame, 1);
    }
    if (effects & (FlightEffect::EXPLOSION | FlightEffect::PINWHEEL_BLAST)) {
        startItemExplosion(item, effects & FlightEffect::PINWHEEL_BLAST ? &item->position : &item->lighting.position);
        effects = request(service, (unsigned)item, (unsigned)frame, 1);
    }
    if (effects & FlightEffect::NOTICE) registerNoticeableItem(item);
    if (effects & FlightEffect::LIGHT) createFuse(&item->lighting, &item->lighting.position);
    if (effects & FlightEffect::DRAW) drawItemModel(item);
    if (effects & FlightEffect::STEP_REEL) {
        effects = request(service, (unsigned)item, (unsigned)frame, 1);
        if (effects & FlightEffect::REEL_OUT) hookTrail(HostHookOut, item);
        if (effects & FlightEffect::REEL_IN) hookTrail(HostHookIn, item);
    }
    if (effects & FlightEffect::DRAW_SPIN) drawSpinningItem(item);
    if (effects & FlightEffect::DRAW_SPREAD) {
        drawSpreadShot(item);
        staggerItemContact(item, 0, 2);
    }
    if (effects & FlightEffect::DRAW_DART) drawDart(item);
    if (effects & FlightEffect::DRAW_NEEDLE) drawNeedle(item);
    if (effects & FlightEffect::PROJECT) projectItemShadow(item);
    if (effects & FlightEffect::REUSE) reuseItemShadow(item);
    if (effects & FlightEffect::EMBEDDED) {
        if (worldItemVisible(item)) {
            bladeStep(item, HostPosePinwheel);
            updateModelBounds(&item->lighting);
            setJointMatrices(&item->lighting);
            drawModel(&item->lighting, 0x1002);
        }
        jointPosition(&item->position, item->lighting.parent, item->lighting.parentJoint);
    }
    if (effects & FlightEffect::STAGGER) staggerItemContact(item, 2, 0);
    return effects;
}
void throwShuriken(void *data) { flight(HostThrowShuriken, (WorldItem *)data); }
void throwNeedle(void *data) { flight(HostThrowNeedle, (WorldItem *)data); }
void tossMagazine(void *data) { flight(HostTossMagazine, (WorldItem *)data); }
void fireBlowpipe(void *data) { flight(HostFireBlowpipe, (WorldItem *)data); }
void fireBambooGun(void *data) { flight(HostFireBambooGun, (WorldItem *)data); }
void launchHook(void *data) { flight(HostLaunchHook, (WorldItem *)data); }
void throwIronSpike(void *data) { flight(HostThrowSpike, (WorldItem *)data); }
void returnHook(void *data) { flight(HostReturnHook, (WorldItem *)data); }
void stopHook(void *data) { flight(HostStopHook, (WorldItem *)data); }
void throwSpreadShot(void *data) { flight(HostThrowSpread, (WorldItem *)data); }
void hitSpreadShot(void *data) { flight(HostHitSpread, (WorldItem *)data); }
void initMotionTrail(MotionTrail *trail, const Vec4 *from, const Vec4 *to, const Vec4 *a, const Vec4 *b) {
    const Vec4 *points[] = {from, to, a, b};
    request(HostInitMotionTrail, (unsigned)trail, (unsigned)points);
}
void drawMotionTrail(MotionTrail *trail, const Matrix4 *transform) {
    struct { EffectFrame frame; unsigned paused; } context{EffectFrame(), gameFlags & GamePaused};
    request(HostDrawMotionTrail, (unsigned)trail, (unsigned)transform, (unsigned)&context, (unsigned)&projection);
}
enum class ShotModel { Blade, Dart, Needle, Spread };
static void drawShot(void *data, ShotModel kind) {
    auto *item = (WorldItem *)data;
    bool dart = kind == ShotModel::Dart;
    if (!dart && !worldItemVisible(item)) return;
    if (dart || kind == ShotModel::Blade) request(HostOrientShot, (unsigned)item, dart);
    else advanceModelAnimation(&item->lighting);
    updateModelBounds(&item->lighting);
    if (drawModel(&item->lighting, dart ? 0x1000 : 0x1002) != -1 && (item->flags & ItemInRing)) {
        int slot = kind == ShotModel::Spread ? item->ringIndex : item->alternateRingIndex;
        drawMotionTrail(&itemManager->trails[slot], &item->lighting.transform);
    }
}
void drawSpinningItem(void *data) { drawShot(data, ShotModel::Blade); }
void redrawSpinningItem(void *data) { drawSpinningItem(data); }
void drawNeedle(void *data) { drawShot(data, ShotModel::Needle); }
void drawSpreadShot(void *data) { drawShot(data, ShotModel::Spread); }
void redrawSpreadShot(void *data) { drawSpreadShot(data); }
void drawDart(void *data) { drawShot(data, ShotModel::Dart); }
void redrawDart(void *data) { drawDart(data); }
void flashProjectile(WorldItem *item) { flight(HostFlashProjectile, item); }
int checkMagazineContact(WorldItem *item) {
    return (flight(HostMagazineContact, item) & FlightEffect::MAGAZINE_CONTACT) != 0;
}
void moveShuriken(WorldItem *item, const Vec4 *step) { flight(HostMoveShuriken, item, step); }
void moveNeedle(WorldItem *item, const Vec4 *step) { flight(HostMoveNeedle, item, step); }
void moveMagazine(WorldItem *item, const Vec4 *step) { flight(HostMoveMagazine, item, step); }
void hitDart(void *data) { flight(HostHitDart, (WorldItem *)data); }
void deflectShuriken(void *data) { flight(HostDeflectShuriken, (WorldItem *)data); }
void deflectNeedle(void *data) { flight(HostDeflectNeedle, (WorldItem *)data); }
void bounceMagazine(void *data) { flight(HostBounceMagazine, (WorldItem *)data); }
void landShuriken(void *data) { flight(HostLandShuriken, (WorldItem *)data); }
void landNeedle(void *data) { flight(HostLandNeedle, (WorldItem *)data); }
void landMagazine(void *data) { flight(HostLandMagazine, (WorldItem *)data); }
void throwWorldItem(void *data) { flight(HostThrowItem, (WorldItem *)data); }
void bounceWorldItem(void *data) { flight(HostBounceItem, (WorldItem *)data); }
void bounceGrenade(void *data) { flight(HostBounceGrenade, (WorldItem *)data); }
void tossBaitAside(void *data) { flight(HostTossBait, (WorldItem *)data); }
void bounceDroppedItem(void *data) { flight(HostDropBounce, (WorldItem *)data); }
void updateDroppedItem(void *data) { flight(HostDropFlight, (WorldItem *)data); }
void resolveItemMovement(WorldItem *item) { flight(HostResolveItem, item); }
void throwBait(void *data) { flight(HostThrowBait, (WorldItem *)data); }
void bounceBait(void *data) { flight(HostBounceBait, (WorldItem *)data); }
void landBait(void *data) { flight(HostLandBait, (WorldItem *)data); }
void moveBait(WorldItem *item) { flight(HostMoveBait, item); }

void placeExplosive(void *data) { flight(HostPlaceExplosive, (WorldItem *)data); }
void placePowderBox(void *data) { flight(HostPlacePowder, (WorldItem *)data); }
void placeTrap(void *data) { flight(HostPlaceTrap, (WorldItem *)data); }
void placeColoredRice(void *data) { flight(HostPlaceRice, (WorldItem *)data); }
void landColoredRice(void *data) { flight(HostLandRice, (WorldItem *)data); }

void armMine(void *data) { flight(HostArmMine, (WorldItem *)data); }
void armPowderBox(void *data) { flight(HostArmPowder, (WorldItem *)data); }
void explodeGrenade(void *data) { flight(HostBlastGrenade, (WorldItem *)data); }
void launchPinwheel(void *data) { flight(HostLaunchPinwheel, (WorldItem *)data); }
void bouncePinwheel(void *data) { flight(HostBouncePinwheel, (WorldItem *)data); }
void landPinwheel(void *data) { flight(HostLandPinwheel, (WorldItem *)data); }
void explodePinwheel(void *data) { flight(HostBlastPinwheel, (WorldItem *)data); }
void checkPinwheelTrigger(void *data) {
    AreaActivity query;
    request(HostTriggerPinwheel, (unsigned)data, (unsigned)&query, (unsigned)explodePinwheel, (unsigned)emptyTask);
}
void throwSmokeBomb(void *data) { flight(HostThrowSmoke, (WorldItem *)data); }
void bounceSmokeBomb(void *data) { flight(HostBounceSmoke, (WorldItem *)data); }
void landSmokeBomb(void *data) { flight(HostLandSmoke, (WorldItem *)data); }
void throwFlashBomb(void *data) { flight(HostThrowFlash, (WorldItem *)data); }
void landFlashBomb(void *data) { flight(HostLandFlash, (WorldItem *)data); }
void throwGrenade(void *data) { flight(HostThrowGrenade, (WorldItem *)data); }
void landGrenade(void *data) { flight(HostLandGrenade, (WorldItem *)data); }
void scatterCaltrop(void *data) { flight(HostScatterCaltrop, (WorldItem *)data); }
void bounceCaltrop(void *data) { flight(HostBounceCaltrop, (WorldItem *)data); }
void landCaltrop(void *data) { flight(HostLandCaltrop, (WorldItem *)data); }
void tossDogWhistle(void *data) { flight(HostTossWhistle, (WorldItem *)data); }
void landDogWhistle(void *data) { flight(HostLandWhistle, (WorldItem *)data); }
void openTrap(void *data) { flight(HostOpenTrap, (WorldItem *)data); }
void breakEgg(void *data) { flight(HostBreakEgg, (WorldItem *)data); }
void tossPotion(void *data) { flight(HostTossPotion, (WorldItem *)data); }
void landPotion(void *data) { flight(HostLandPotion, (WorldItem *)data); }

void startExplosion(Vec4 *position) { request(HostStartExplosion, (unsigned)position); }
void createExplosion(Vec4 *position) { request(HostStartExplosion, (unsigned)position, 1); }

Task *createGEffect(int count, Vec4 *position, Vec4 *start, Vec4 *end) {
    return (Task *)request(HostStartStrikeSparks, count, (unsigned)position, (unsigned)start, (unsigned)end);
}

void launchFireworks(void *data) {
    auto *item = (WorldItem *)data;
    auto step = [&](int resume) { return request(HostLaunchRocket, (unsigned)item,
        (unsigned)itemManager, gameFlags & Timing50Hz, resume); };
    unsigned event = step(0);
    if (event == 1) {
        registerWorldItem(item);
        playActorSound(76, item);
    } else if (event == 2) {
        unregisterWorldItem(item);
        playActorSound(77, item);
    } else if (event == 3) {
        unregisterWorldItem(item);
        step(1);
        registerWorldItem(item);
        shakeCamera(-1, 2, 0, &item->velocity);
        playItemSound(item, 28, 0, 10);
        startExplosion(&item->velocity);
        recordNoise(&item->velocity, 6250000.0f);
        step(2);
    } else if (event == 4) return;
    drawItemModel(item);
}
