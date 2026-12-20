#pragma once
// Prop and mechanism callbacks still live in the shared stage task list.
#include "actor_assets.h"
#include "activity.h"
#include "audio.h"
#include "continue.h"
#include "stage_control.h"
#include "save.h"
#include "camera_control.h"
#include "ground_effects.h"
#include "replay_effects.h"
#include "body_list.h"
#include "draw_list.h"
#include "resource.h"
#include "stage_scenery.h"
#include "settings.h"
#include "game_state.h"
#include "stage_transition.h"

extern ApiMatrix boundsTransform;

struct SceneryFrame {
    unsigned device = (unsigned)graphicsDevice, files = (unsigned)legacyFiles;
    unsigned motion = 0, world = 0, bounds = (unsigned)&boundsTransform;
    TaskCallback update = nullptr, alternate = nullptr, drop = nullptr;
    unsigned layout = stageLayout, end = stageSignals & EndStage;
    unsigned active = (unsigned)stageActive, mission = missionFlags, mask = activeAreaMask;
    int event = stageEventIndex, area = currentArea;
    unsigned pal = gameFlags & Timing50Hz;
    Actor *player = playerActors[0];
    AreaActivity view;
    unsigned paused = gameFlags & GamePaused;
    Figure *figure = nullptr;
    ModelAttachment *cloth = activeCloth;
    Vec4 *effects = nullptr;
    CameraController *cameras[2] = {cameraControllers[0],cameraControllers[1]};
    unsigned *signals = &stageEffectFlags;
    unsigned state = stageSignals;
    int difficulty = gameSave.data.difficulty, sector = stage7CurrentArea;
    Actor *leader = ::mission ? ::mission->player : nullptr;
    unsigned mode = gameMode, region = regionalEffectMode, stage = currentStage;
};
