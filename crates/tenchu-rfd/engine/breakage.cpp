// The body lists, task callbacks and draw queues are shared by stage objects.
#include "scenery_frame.h"
#include "actor_events.h"
#include "area_lights.h"
#include "area_loading.h"
#include "bamboo.h"
#include "enemy.h"
#include "fade.h"
#include "packet_api.h"

ShardSlot shardSlots[16];
int bambooCount;
Bamboo bamboo[10];
ModelLighting bambooModels[10][3];

void drawShardShadow(const Vec4 *, float, int);
void submitPropDust(const PropDust *, int);
void submitPropChips(PropChips *);
void updateCastleGate(void *);
void updateStage7Lift(void *);
void drawStage7Lift(void *);
void updateMovingGear(void *);
void drawMovingGear(void *);
void updateStage4Wall(void *);
void updateStage4Switch(void *);
void updateStage4Breakable(void *);

static_assert(sizeof(BreakableProp)==584 && __builtin_offsetof(BreakableProp, model)==176);
static_assert(sizeof(PropShard)==644 && __builtin_offsetof(PropShard, model)==236);
static_assert(sizeof(PropDust)==96 && sizeof(PropChips)==2376 && sizeof(PropShake)==72);
static_assert(sizeof(Bamboo)==520 && sizeof(BambooForm)==164);
static_assert(__builtin_offsetof(ModelLighting, lightScale)==160);
static_assert(__builtin_offsetof(ModelLighting, legacy)==384);
static_assert(__builtin_offsetof(CollisionGroup, origin)==64);

namespace {
enum ObjectKind {
    None,
#define ACTION(code) code,
#include "breakage.def"
#undef ACTION
};
struct Objects {
    SceneryFrame scene;
    unsigned stage = currentStage, frame = renderFrame;
    unsigned collision = (unsigned)collisionData;
    int count = collisionGroupCount;
    unsigned *groups = collisionGroups;
    ShardSlot *pieces = shardSlots;
    int *stalkCount = &bambooCount;
    Bamboo *stalks = bamboo;
    ModelLighting *models = &bambooModels[0][0];
    unsigned char *data = stageObjectData, *areas = loadedAreas;
    unsigned char *mask = &stage4Groups[0].mask;
    unsigned *volumes = &activeEnemyVolumes;
    TaskCallback init = initBreakable, live = updateBreakable;
    TaskCallback draw = drawBreakable, drop = releaseBreakable;
    TaskCallback shake = updatePropShake, dust = updatePropDust, puffs = drawPropDust;
    TaskCallback chips = updatePropChips, debris = drawPropChips;
    TaskCallback split = updateBambooPiece, fragment = updateShard;
    TaskCallback show = drawShard, remove = releaseShard;
    TaskCallback wall = updateStage4Wall, hit = updateStage4Switch;
    TaskCallback breach = updateStage4Breakable, empty = releaseStageMechanism;
    TaskCallback gate = updateCastleGate, lift = updateStage7Lift, showLift = drawStage7Lift;
    TaskCallback crusher = updateMovingGear, showCrusher = drawMovingGear;
    StageMechanism **previous = &elevator;
    StageMechanism *elevator = nullptr;
};

void step(ObjectKind kind, void *task=nullptr) {
    Objects w;
    MotionScene motion(nullptr,0);
    DrawWorld draw;
    Figure figure;
    unsigned out[3]{};
    w.scene.motion=(unsigned)&motion;
    w.scene.world=(unsigned)&draw;
    w.scene.figure=&figure;
    for (;;) {
        unsigned action=request(HostBreakable,(unsigned)&w,kind,(unsigned)task,(unsigned)out);
        auto *body=(CollisionBody *)out[1];
        auto *group=(CollisionGroup *)out[1];
        switch (action) {
        case 0: return;
        case 1: registerSecondaryBody(body); break;
        case 2: handleProp2(group,group->variant); break;
        case 3: registerDoor(group); break;
        case 4: handleProp5(group,group->variant); break;
        case 5: createTrapdoor(group); break;
        case 14: createRevolvingWall(group); break;
        case 6: handleProp9(group); break;
        case 7: createStage29Prop(group); break;
        case 8: playActorSound(out[2],body); break;
        case 9: unregisterSecondaryBody(body); break;
        case 10: startFade(out[1],(FadeMode)out[2]); break;
        case 11: {
            auto *piece=(PropShard *)task;
            drawShardShadow(&piece->position,piece->floor,piece->frames);
            return;
        }
        case 12: submitPropDust((PropDust *)out[1],out[2]); break;
        case 13: drawPropChips(task); break;
        default: fail("Invalid object command",action);
        }
    }
}
}
void createStageProps() { step(OBJECTS); }
void initBreakable(void *t) { step(INTACT,t); }
void updateBreakable(void *t) { step(DAMAGE,t); }
void drawBreakable(void *t) { step(DRAW_ITEM,t); }
void releaseBreakable(void *t) { step(DELETE_ITEM,t); }
void updatePropShake(void *t) { step(SHAKE,t); }
void initShardSlots() { step(ALLOCATE); }
void releaseShard(void *t) { step(DELETE_PIECE,t); }
void updateShard(void *t) { step(FRAGMENT,t); }
void drawShard(void *t) { step(SHOW_PIECE,t); }
void updateBambooPiece(void *t) { step(BAMBOO_PIECE,t); }
void updateBamboo() { step(PLANT); }
void updateStage4Wall(void *t) { step(CAVE_WALL,t); }
void updateStage4Switch(void *t) { step(CAVE_SWITCH,t); }
void updateStage4Breakable(void *t) { step(CAVE_BREAK,t); }
void updatePropDust(void *t) { step(DUST,t); }
void updatePropChips(void *t) { step(CHIPS,t); }
void drawPropDust(void *t) { step(RENDER_DUST,t); }
void drawPropChips(void *t) {
    if (!((PropChips *)t)->phase) return;
    packetCursor = resetPacketBlend(packetCursor);
    packetCursor = packetStatePair(packetCursor,1,0);
    packetCursor = setPacketBlend(packetCursor,PacketTranslucent);
    submitPropChips((PropChips *)t);
    packetCursor = packetStatePair(packetCursor,1,1);
    packetCursor = packetState(packetCursor,0);
}
