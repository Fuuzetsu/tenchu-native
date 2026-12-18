#include "host.h"
#include "stage_animals.h"
#include "actor_events.h"
#include "enemy.h"
#include "model_draw.h"
#include "model_motion.h"
#include "screen.h"
#include "stage_collision.h"
#include "stage_resources.h"

static_assert(sizeof(StageAnimal) == 696);

namespace {
struct Scene {
    Vec4 positions[2];
    unsigned states[2], frame, split, ended;
};

struct Action {
    struct Clip {
        Vec4 rotation;
        int index, hold;
    } clips[2];
    Vec4 position, rotation, noise;
    float yaw;
    unsigned count;
};

void submit(StageAnimal *animal, unsigned mode) {
    auto &model = animal->lighting;
    Scene scene = {};
    Action action;
    if (mode == 1) {
        scene.frame = renderFrame;
        scene.ended = (model.motionFlags & ReachedLastFrame) != 0;
        scene.split = (gameFlags & SplitScreen) != 0;
        for (unsigned i = 0; i <= scene.split; ++i) {
            scene.positions[i] = playerActors[i]->position;
            scene.states[i] = actorState(playerActors[i]);
        }
    }
    auto *work = (CollisionWork *)spriteBuffer;
    struct {
        Scene scene;
        int *index;
    } input = {scene, &work->best[0].index};
    if (!request(HostAnimalFrame, (unsigned)animal, mode, (unsigned)&input, (unsigned)&action))
        return;
    for (unsigned i = 0; i < action.count; ++i) {
        auto &clip = action.clips[i];
        model.rotation = clip.rotation;
        initModelAnimation(&model, model.modelId, clip.index);
        if (clip.hold) model.motionFlags |= HoldFinalFrame;
        else model.motionFlags &= ~HoldFinalFrame;
        advanceModelAnimation(&model);
    }
    if (mode == 0) return;
    if (action.noise.w) {
        playActorSound(3130, animal);
        recordNoise(&action.noise, 1000000.0f);
    }
    model.rotation = action.rotation;
    if (mode == 1) advanceModelAnimation(&model);
    model.rotation.y = action.yaw;
    model.position = action.position;
    animal->position = model.origin;
    if (positionIsActive(&model.origin))
        drawActorModel(&model, 3);
}

void release(void *data) {
    auto *animal = (StageAnimal *)data;
    releaseActorModel(&animal->lighting);
    request(HostReleaseAnimal, (unsigned)animal);
    destroyTask(animal);
}

void update(void *data) {
    auto *animal = (StageAnimal *)data;
    if (enemyShutdown) {
        animal->update = release;
        animal->alternate = nullptr;
        return;
    }
    submit(animal, 1);
}
void draw(void *data) { submit((StageAnimal *)data, 2); }

void load(void *data) {
    auto *animal = (StageAnimal *)data;
    unsigned model = request(HostAnimalModel, (unsigned)animal);
    if (!model) {
        animal->lighting.rotation = {};
        return;
    }
    if (!loadActorModel(&animal->lighting, model, 0)) return;
    submit(animal, 0);
    animal->update = update;
    animal->alternate = draw;
    animal->group = 17;
}
}

void startStageAnimals(int stage) {
    request(HostStartAnimals, stage, stageLayout, (unsigned)load);
}
