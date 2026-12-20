#include "host.h"
#include "effects.h"
#include "change_effect.h"
#include "cut_actions.h"
#include "cut_sprites.h"
#include "mission_event.h"
#include "stage_collision.h"
#include "timed_flash.h"
#include "screen.h"

static_assert(sizeof(ChangeCloud) == 1344 && sizeof(TimedFlash) == 48);

Task *spawnChangeEffect(const Vec4 *position, int) {
    return (Task *)request(HostChangeCloud,(unsigned)position);
}
TimedFlash *startTimedFlash(short hold, short fade) {
    request(HostTimedFlash,hold,fade);
    return nullptr;
}

static_assert(sizeof(MothFlash) == 388 && sizeof(DarkAura) == 1432 && sizeof(HeadFlame) == 1348);
static_assert(sizeof(Curse) == 1448 && sizeof(CutDust) == 2632);

#include "cut_circle.h"
#include "cut_orb.h"
#include "cut_lights.h"
#include "enemy_aura.h"
#include "model_draw.h"
#include "model_render.h"
#include "special_damage.h"
#include "tracked_effects.h"
#include "enchantment.h"
#include "sphere_glow.h"

extern int effectViewIndex;
extern const TaskCallback stageRings[], stageSprays[], bleedCallbacks[];

#include "blood_effects.h"
#include "enemy.h"
#include "ground_effects.h"
#include "life_effects.h"
#include "cut_debris.h"
#include "cut_explosion.h"
#include "replay_effects.h"
#include "save.h"
#include "screen_capture.h"
#include "settings.h"
#include "stage_ripple.h"
#include "view.h"
#include "waterfall.h"
#include "wind.h"

namespace {
Vec4 cuePoints[2];
}

Portal *stagePortal;
Portal *createPortal(const Vec4 *position,float heading) {
    return (Portal *)request(HostStartPortal,(unsigned)position,__builtin_bit_cast(unsigned,heading));
}

void bindCues() {
    static_assert(sizeof(Portal)==4484 && sizeof(PortalBeam)==80 && sizeof(PortalColorTask)==48 && sizeof(PortalRelease)==36);
    static_assert(sizeof(GroundCircle)==128 && sizeof(CutOrb)==1588 && sizeof(MirrorEffect)==1956);
    static_assert(sizeof(Wind)==80 && sizeof(JointLight)==64 && sizeof(HealingLights)==208);
    static_assert(__builtin_offsetof(Actor, attachment)==876 && __builtin_offsetof(Actor, health)==72);
    static_assert(sizeof(CutExplosion)==3080 && sizeof(Shimmer)==868);
    static_assert(sizeof(RingDust)==1780 && sizeof(Rubble)==808);
    static_assert(sizeof(CutEffects)==40 && sizeof(LifeEffect)==3176);
    static_assert(__builtin_offsetof(Portal, visible)==216);
    struct {
        EffectFrame frame;
        void *wind, *first, *second, *width, *height;
        void *language, *progress, *portal, *points;
        unsigned region, rings, sprays, buffer, hit, fade, view, render;
        TaskCallback blood[2], skull[2], fuse[2], damage[2];
    } bindings{{},&stageWind,&primaryCamera,&secondaryCamera,&captureWidth,&captureHeight,
        &gameLanguage,&progress.flags,&stagePortal,cuePoints,
        (unsigned)&regionalEffectMode,(unsigned)stageRings,(unsigned)stageSprays,
        (unsigned)&spriteBuffer,__builtin_offsetof(CollisionWork,best[0].index),
        (unsigned)&modelFade,(unsigned)&effectViewIndex,(unsigned)&renderFrame,
        {bleedCallbacks[0],bleedCallbacks[1]}, {updateSkullAura,drawSkullAura},
        {updateFuse,drawFuse}, {updateSpecialDamage,drawSpecialDamage}};
    request(HostBindCues, (unsigned)&bindings);
}

Task *startGroundCircle() { return (Task *)request(HostStartCircle); }
