#pragma once
#include "host.h"
#include "attachment.h"
#include "controller.h"
#include "enemy.h"
#include "legacy_files.h"
#include "model_motion.h"
#include "model_pool.h"
#include "screen.h"

extern void *graphicsDevice;

struct Figure {
    ModelAttachment *cloth=activeCloth;
    void *device=graphicsDevice;
    ModelResource *slots=modelResources;
    const ModelFiles *files=modelFiles;
    unsigned split=gameFlags & SplitScreen;
};

struct WeaponBindings {
    TaskCallback local[3] = {updateModelAttachment, updatePairedAttachment, updateEmptyAttachment};
    TaskCallback remote[3] = {updateRemoteAttachment, updateRemotePair, updateRemoteEmpty};
    TaskCallback retire = retireAttachment;
    int *shutdown = &enemyShutdown;
    unsigned client = onlineSessionActive() && !isSessionHost();
};
