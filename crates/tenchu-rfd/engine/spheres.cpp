#include "host.h"
#include "activity.h"
#include "enchantment.h"
#include "cut_actions.h"
#include "mission_event.h"
#include "game_state.h"
#include "effects.h"
#include "sphere_glow.h"
#include "screen.h"

static_assert(sizeof(FixedSphere) == 128 && sizeof(SphereGlow) == 132);
static_assert(__builtin_offsetof(SphereGlow, alpha) == 124);

FixedSphere *createFixedSphere(const Vec4 *position, float radius, int rgba, short variant) {
    return (FixedSphere *)request(HostCreateSphere, (unsigned)position, __builtin_bit_cast(unsigned,radius), rgba, variant);
}

static_assert(sizeof(Enchantment) == 3680 && sizeof(EnchantBurst) == 1304);
Task *createEnchant(Vec4 *source) { return (Task *)request(HostCreateEnchant,(unsigned)source,0); }
Task *endEnchant(Vec4 *source) { return (Task *)request(HostCreateEnchant,(unsigned)source,1); }
void changeEnchant(Enchantment *effect, short) { request(HostChangeEnchant,(unsigned)effect); }
