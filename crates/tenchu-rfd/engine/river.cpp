#include "host.h"
#include "effects.h"
#include "game_state.h"
#include "lens_flare.h"
#include "mission_event.h"
#include "stage.h"
#include "stage26_river.h"
#include "water_pillar.h"

extern int effectViewIndex;
void drawDirectionalEffect(int id, float strength, Vec4 *position, int fromCamera) {
    EffectFrame frame;
    request(HostFlare, (unsigned)&frame, (unsigned)id | (fromCamera ? 0x80000000u : 0),
            __builtin_bit_cast(unsigned, strength), (unsigned)position);
    effectViewIndex = frame.split;
}
