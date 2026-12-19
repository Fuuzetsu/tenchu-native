#include "bamboo.h"
#include "controller.h"
#include "enemy_data.h"
#include "game_state.h"
#include "host.h"
#include "legacy_files.h"
#include "loadout.h"
#include "model_draw.h"
#include "model_pool.h"
#include "save.h"
#include "screen.h"
#include "screen_capture.h"
#include "settings.h"
#include "stage.h"
#include "stage_props.h"
#include "stage_resources.h"

extern void *graphicsDevice;

struct ModelSources {
    ModelAttachment *cloth=activeCloth;
    void *device=graphicsDevice;
    ModelResource *slots=modelResources;
    const ModelFiles *files=modelFiles;
    ModelLocation *base=modelLocations, *extra=extraModelLocations;
    LegacyModel *items=legacyItems, *equipment=legacyEquipment;
    const char **itemPaths=itemFiles, **equipmentPaths=equipmentFiles;
    Loadout *bags=loadouts;
    unsigned layout=stageLayout, flags=progress.flags[1], split=gameFlags & SplitScreen;
    unsigned language=gameLanguage, online=onlineSessionActive();
};


extern unsigned stageBlockCount;
extern void *stageBlocks[16], *stageObjectExtra, *stageEffectExtra;
extern void updateResourceRead(void *);
unsigned short commonResourcesReady;
unsigned char pauseMessage[256];
alignas(16) static unsigned char placements[4096];

struct SceneSources {
    ModelSources models;
    unsigned stage=currentStage, other=secondLayout, mission=missionNumber;
    unsigned ending[2]={progress.flags[0],progress.flags[2]};
    unsigned *flags=&gameFlags;
    unsigned short *ready=&commonResourcesReady;
    unsigned char *message=pauseMessage;
    TaskCallback fileRead=updateResourceRead;
    unsigned layout=enemyLayout;
    EnemyBank *enemies=&enemyBank;
    EnemyRead *reader=&enemyRead;
    unsigned char *fixed=placements;
    LegacyModel *props=stageProps;
    unsigned lists=(unsigned)legacyStageLists, paths=(unsigned)legacyFiles, normals=(unsigned)legacyNormalIds;
    ModelAttachment *cloth=stageCloth;
    int *count=&stageClothCount;
    ModelLighting *bamboo=&bambooModels[0][0];
    int *variants=&bambooFiles[0][0];
    LegacyModel *bells=stage30Scenery;
    unsigned blockCount=stageBlockCount;
    void **blocks=stageBlocks;
    unsigned char **objects=&stageObjectData;
    void **extra=&stageObjectExtra;
    unsigned char **effects=&stageEffectData;
    void **extraEffects=&stageEffectExtra;
};

static_assert(sizeof(StageLoad)==0x1104 && __builtin_offsetof(StageLoad, loaded)==0x36);
static_assert(sizeof(ModelSources)==64 && sizeof(SceneSources)==64+28*4);

int stageResourceIndex() {return request(HostSceneIndex,currentStage);}
StageLoad *startSceneLoad(unsigned short scene,signed char *ready) {
    return (StageLoad *)request(HostStartScene,scene,(unsigned)ready,(unsigned)runSceneLoad);
}
void runSceneLoad(void *task) {
    SceneSources scene;
    request(HostRunScene,(unsigned)&scene,(unsigned)task);
}
void releaseScene(int index) {
    setCaptureSize(1280.0f,480.0f);
    SceneSources scene;
    request(HostReleaseScene,(unsigned)&scene,index);
}
void startStage9Swap(signed char *ready){
    SceneSources scene;
    request(HostStartSceneSwap,(unsigned)&scene,(unsigned)ready,(unsigned)updateStage9Swap);
}
void updateStage9Swap(void *task) {
    SceneSources scene;
    request(HostSwapScene,(unsigned)&scene,(unsigned)task);
}
void startStage21Pair(int pair,signed char *ready){
    request(HostStartScenePair,pair,(unsigned)ready,(unsigned)updateStage21Pair);
}
void updateStage21Pair(void *task) {
    SceneSources scene;
    request(HostSwapScenePair,(unsigned)&scene,(unsigned)task);
}
int releaseStartupResources() { return 1; }
