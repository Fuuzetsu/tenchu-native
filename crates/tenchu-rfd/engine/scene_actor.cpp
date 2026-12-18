#include "host.h"
#include "camera_control.h"
#include "model.h"
#include "resource.h"
#include "scene_actor.h"

namespace {
void perform(Actor *actor) {
    request(HostSceneAnimation, (unsigned)actor, (unsigned)drawSceneActor,
            (unsigned)modelResources, (unsigned)modelFiles);
}

void load(void *data, ActorAction action) {
    auto *actor = (Actor *)data;
    unsigned resume = 0;
    for (;;) {
        resume = request(HostLoadSceneActor, (unsigned)data, (unsigned)updateSceneActor,
                         (unsigned)action, resume);
        switch (resume) {
        case 0: return;
        case 1:
            if (!loadActorModel(&actor->lighting, actor->type->appearance, 0)) return;
            break;
        case 2:
            initModelAnimation(&actor->lighting, actor->animations->bank, actor->animations->offset);
            break;
        default: fail("Invalid scene model request", resume);
        }
    }
}

void release(void *data, bool joint) {
    auto *actor = (Actor *)data;
    unsigned resume = 0;
    for (;;) {
        resume = request(HostReleaseSceneActor, (unsigned)data, joint, resume);
        switch (resume) {
        case 0: return;
        case 1: freeAttachment(actor->attachment); break;
        case 2: releaseActorModel(&actor->lighting); break;
        default: fail("Invalid scene release request", resume);
        }
    }
}
}
void releaseJoint(void *data) { release(data, true); }

void loadScenePlayer(void *data) { load(data, perform); }
void loadJointActor(void *data) { load(data, nullptr); }
void releaseScenePlayer(void *data) { release(data, false); }

void removeJointActor(Actor *actor) {
    request(HostRemoveSceneActor, (unsigned)actor, (unsigned)releaseJoint);
}

void drawSceneActor(void *data) {
    drawActorModel(&((Actor *)data)->lighting, 2);
}
void updateSceneActor(void *data) {
    auto *actor = (Actor *)data;
    actor->updateAction(actor);
    updateActorAnimation(actor);
    drawSceneActor(data);
    updatePlayerCamera(0, &actor->lighting.position, actor->lighting.rotation.y, 0);
}

static_assert(__builtin_offsetof(ActorType, actionBlends) == 16);
static_assert(__builtin_offsetof(Actor, actionBlends) == 1176);
static_assert(__builtin_offsetof(ModelLighting, renderFlags) == 212);
