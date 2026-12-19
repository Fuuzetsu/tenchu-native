// Shared task callbacks and the remaining actor list, sound and effect services.
#include "scenery_frame.h"
#include "stage_traps.h"
#include "actor_events.h"
#include "effects.h"
#include "attachment.h"
#include "item_actions.h"
#include "weapon_effects.h"
#include "projection.h"
#include "view.h"

namespace {
static_assert(sizeof(TrapMaster) == 8984 && __builtin_offsetof(TrapMaster, traps) == 6272);
static_assert(sizeof(TrapBody) == 224 && __builtin_offsetof(TrapBody, flags) == 184);
static_assert(sizeof(TrapCannon) == 192 && __builtin_offsetof(TrapCannon, item) == 188);
static_assert(sizeof(GasTrap) == 168 && sizeof(MagmaTrap) == 184);
static_assert(__builtin_offsetof(ModelLighting, highlighted) == 56);
static Vec4 layout[69];

struct Command {
    unsigned op, subject, value;
};
unsigned run(unsigned kind, void *task) {
    MotionScene motion(nullptr,0);
    DrawWorld draw;
    Figure figure;
    SceneryFrame scene;
    scene.motion = (unsigned)&motion;
    scene.world = (unsigned)&draw;
    scene.figure = &figure;
    struct { EffectFrame frame; unsigned paused; } effects{EffectFrame(), gameFlags & GamePaused};
    Command commands[48];
    Vec4 lights[4];
    struct {
        TaskCallback callbacks[10] = {emptyTask, loadStageTraps, updateStageTraps, redrawStageTraps,
            releaseStageTraps, drawTrapShadows, updateGasTrap, updateMagmaTrap, fireTrapCannon, fireItemCannon};
        Vec4 *table = layout;
        LegacyModel *mesh = &legacyEquipment[17];
        unsigned projection, view, effects, lights, commands;
    } frame;
    frame.projection = (unsigned)&projection;
    frame.view = (unsigned)&primaryView.viewProjection;
    frame.effects = (unsigned)&effects;
    frame.lights = (unsigned)lights;
    frame.commands = (unsigned)commands;
    static_assert(sizeof(frame) == 68);
    unsigned resume = 0;
    for (;;) {
        unsigned reply = request(HostStageTraps,(unsigned)&scene,(unsigned)&frame,(unsigned)task,kind | (resume<<8));
        if (kind==0) return reply;
        for (unsigned i=0; i<(reply&255); ++i) {
            auto [op,a,b] = commands[i];
            auto *body = (CollisionBody *)a;
            switch (op) {
            case 1: registerActor(body); break;
            case 2: unregisterActor(body); break;
            case 3: playActorSound(b,body); break;
            case 4: createSmokeBall(nullptr,(Vec4 *)a); break;
            case 5: playItemSound(body,18,3,10); break;
            case 6: createItemLight((Vec4 *)a); break;
            case 7: shakeCamera(-1,0,0,(Vec4 *)a); break;
            case 8: startItemExplosion(body,(Vec4 *)b); break;
            case 9: {
                auto *arrow = allocateWeaponEffect(b,0,nullptr,(Actor *)a);
                arrow->flags |= 2;
                arrow->target = ((TrapCannon *)a)->target;
                break;
            }
            case 10: ((TrapCannon *)a)->item = spawnItemByCode((Actor *)a,b,10); break;
            default: fail("Invalid trap effect",op);
            }
        }
        resume = reply>>8;
        if (!resume) return 0;
    }
}
}
TrapMaster *startStageTraps() { return (TrapMaster *)run(0,nullptr); }
void loadStageTraps(void *t) { run(1,t); }
void updateStageTraps(void *t) { run(2,t); }
void redrawStageTraps(void *t) { run(3,t); }
void releaseStageTraps(void *t) { run(4,t); }
void drawTrapShadows(void *t) { run(5,t); }
void updateGasTrap(void *t) { run(6,t); }
void updateMagmaTrap(void *t) { run(7,t); }
void fireTrapCannon(void *t) { run(8,t); }
void fireItemCannon(void *t) { run(9,t); }
