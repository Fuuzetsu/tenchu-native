#include "host.h"
#include "activity.h"
#include "arrow_fire.h"
#include "fire_effect.h"
#include "item_light.h"
#include "body_list.h"
#include "controller.h"
#include "effects.h"
#include "fixed_flames.h"
#include "flame_effects.h"
#include "game_state.h"
#include "mission_event.h"
#include "screen.h"
#include "screen_capture.h"
#include "stage.h"
#include "stage_props.h"
#include "view.h"
#include "wind.h"

void nativePlaceFlames(unsigned stage) { request(HostPlaceFlames, stage, stageLayout); }
void nativeEquipmentFlames() { request(HostEquipmentFlames); }

void startFlameContacts() { request(HostStartFlameContacts); }

void setupFlames(unsigned short group, short count, signed char type, signed char hit, short flags) {
    short setup[] = {(short)group, count, type, hit, flags};
    request(HostSetupFlames, (unsigned)setup);
}

void nativeVisibleFlames(unsigned stage, int selector) {
    struct {
        unsigned stage, areas, layout, mission;
        int event, selector;
    } query = {stage, activeAreaMask, stageLayout, missionFlags, stageEventIndex, selector};
    request(HostVisibleFlames, (unsigned)&query);
}

#define STAGE(ID) \
    void placeStage##ID##Flames() { nativePlaceFlames(ID); } \
    void updateStage##ID##Flames() { nativeVisibleFlames(ID, 0); }
STAGE(3)
STAGE(5)
STAGE(6)
STAGE(7)
STAGE(8)
STAGE(9)
STAGE(29)
STAGE(30)
#undef STAGE

EffectFrame::EffectFrame()
    : wind(stageWind ? &stageWind->velocity : nullptr),
      split((gameFlags & SplitScreen) != 0), online(onlineSessionActive()),
      width(captureWidth), height(captureHeight),
      view{&firstViewMatrix, &secondViewMatrix}, projection{&firstProjection, &secondProjection},
      words(effectWords), offsets(effectOffsets), length(effectWordCount), countByView(effectCount),
      cameras{(unsigned)primaryCamera, (unsigned)secondaryCamera} {}

static_assert(sizeof(FireEffect) == 56 && sizeof(FireSprites) == 264 && sizeof(FireSmoke) == 276);
static_assert(sizeof(FireFlash) == 56 && sizeof(FireTrail) == 816);

static_assert(sizeof(ArrowFire) == 68 && sizeof(ArrowFireCloud) == 468);

ArrowFire *startArrowFire(ModelLighting *model, float seconds, short side) {
    const unsigned flags = (unsigned short)side | (gameFlags & Timing50Hz ? 0x10000 : 0);
    return (ArrowFire *)request(HostStartArrowFire, (unsigned)model, __builtin_bit_cast(unsigned, seconds),
                                flags);
}
void drawScreenQuad(int depth, unsigned color, int blend, int) {
    EffectFrame frame;
    request(HostScreenQuad, (unsigned)&frame, depth, color, blend);
}

void createStage6Fire() { request(HostStartCampfire); }

void createItemLight(Vec4 *position) { request(HostItemLight, (unsigned)position); }
