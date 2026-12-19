// Door contacts and checkpoint notifications share the mission task list.
#include "scenery_frame.h"
#include "seals.h"
#include "effects.h"
#include "actor_events.h"
#include "fade.h"
#include "view.h"
#include "pause.h"

namespace {
void wall(void *);
void gate(void *);
void show(void *);
void stone(void *);

unsigned call(unsigned action,void *task=nullptr,unsigned arg=0) {
    MotionScene motion(nullptr,0);
    DrawWorld draw;
    Figure figure;
    EffectFrame effects;
    SceneryFrame s;
    s.motion = (unsigned)&motion;
    s.world = (unsigned)&draw;
    s.figure = &figure;
    s.drop = releaseStageMechanism;
    struct {
        unsigned short *flags = &stageEventFlags;
        EffectFrame *effects;
        TaskCallback callbacks[8] = {wall,gate,show,stone,updateSeals,drawSeals,updateFixedSphere,drawFixedSphere};
        Vec4 *target = primaryCamera ? &primaryCamera->target : nullptr;
        Vec4 sound;
    } frame;
    frame.effects=&effects;
    static_assert(sizeof(frame)==60);
    auto result=request(HostStageSeals,(unsigned)&s,(unsigned)&frame,(unsigned)task,action|(arg<<8));
    if (action<2) return result;
    if (result&1) playPositionSound(0xc73,&frame.sound);
    if (result&2) shakeCamera(-1,1,0,&((StageMechanism *)task)->model.position);
    if (result&4) requestCheckpoint();
    if (result&8) {
        auto *stone=(StageMechanism *)task;
        unregisterSecondaryBody(stone);
        playActorSound(35,stone);
        startFade(15,FromWhite);
    }
    return 0;
}
void wall(void *t) { call(2,t); }
void gate(void *t) { call(3,t); }
void show(void *t) { call(4,t); }
void stone(void *t) { call(5,t); }
}
int handleProp5(CollisionGroup *g,unsigned char variant) {
    unsigned result=call(0,g,variant);
    if(result>1) registerSecondaryBody((CollisionBody *)result);
    return result!=0;
}
Seals *startSeals(){return (Seals *)call(1);}
void updateSeals(void *t){call(6,t);}
void drawSeals(void *t){call(7,t);}

#include "trap_hands.h"
namespace {
unsigned hands(unsigned action, void *task = nullptr) {
    MotionScene motion(nullptr, 0);
    DrawWorld draw;
    Figure figure;
    SceneryFrame s;
    s.motion = (unsigned)&motion;
    s.world = (unsigned)&draw;
    s.figure = &figure;
    struct {
        TaskCallback callbacks[4] = {updateHandTrap, redrawHandTrap, waitForHandTrap, releaseHandTrap};
        struct Command { unsigned op; TrapHand *hand; unsigned sound; } commands[12];
    } frame;
    unsigned n = request(HostHands, (unsigned)&s, (unsigned)&frame, (unsigned)task, action);
    if (!action) return n;
    for (unsigned i = 0; i < n; i++) {
        auto c = frame.commands[i];
        switch (c.op) {
        case 1: registerActor(c.hand); break;
        case 2: unregisterActor(c.hand); break;
        case 3: playActorSound(c.sound, c.hand); break;
        }
    }
    return 0;
}
}
HandTrap *startHandTrap() { return (HandTrap *)hands(0); }
void updateHandTrap(void *task) { hands(1, task); }
void redrawHandTrap(void *task) { hands(2, task); }
void waitForHandTrap(void *task) { hands(3, task); }
void releaseHandTrap(void *task) { hands(4, task); }
