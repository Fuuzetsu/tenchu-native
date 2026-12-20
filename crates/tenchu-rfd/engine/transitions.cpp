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

#include "view.h"
extern int effectViewIndex;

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

Portal *stagePortal;

#include "charge.h"
short chargeReleased[2]{};
Task *createCharge(int player) { return (Task *)request(HostStartCharge, player); }
void releaseCharge(int player) { request(HostReleaseCharge, player); }

#include "gatotu.h"
Gatotu *gatotuSlots[2]{};
Gatotu *createGatotu(Actor *actor, int slot) {
    return (Gatotu *)request(HostStartGatotu, slot, (unsigned)actor);
}
void releaseGatotu(int slot) { request(HostReleaseGatotu, slot); }
void cancelGatotu(int slot) { request(HostCancelGatotu, slot); }

#include "muramasa.h"
Muramasa *createMuramasa(EquipmentAttachment *item) {
    return (Muramasa *)request(HostStartMuramasa, (unsigned)item);
}

#include "kim_to.h"
Task *createKimTo(ModelLighting *model) {
    return (Task *)request(HostStartKimTo, (unsigned)model);
}

#include "oni_effect.h"
OniAura *oniAuras[2]{};
void createOniEffects(ModelLighting *model, float *health) {
    request(HostStartOni, (unsigned)model, (unsigned)health);
}
OniAura *createOniAura(ModelLighting *model) {
    return (OniAura *)request(HostStartOniAura, (unsigned)model);
}
void setModelEffect(ModelLighting *model, short first, short second) {
    request(HostSetOniAura, (unsigned)model, first, second);
}

#include "stage9_boss.h"
#include "mission_event.h"
#include "clear_event.h"
void createStage9BossEffect() { request(HostStartStageNine); }

#include "poem.h"
Task *createPoem() { return (Task *)request(HostStartPoem); }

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
        void *language, *progress, *portal;
        unsigned region, buffer, hit, fade, view, activeViewAddress, render;
        TaskCallback skull[2], fuse[2], damage[2];
        short *released;
        Gatotu **gatotu;
        OniAura **auras;
        void *swaps, *clear;
    } bindings{{},&stageWind,&primaryCamera,&secondaryCamera,&captureWidth,&captureHeight,
        &gameLanguage,&progress.flags,&stagePortal,
        (unsigned)&regionalEffectMode,
        (unsigned)&spriteBuffer,__builtin_offsetof(CollisionWork,best[0].index),
        (unsigned)&modelFade,(unsigned)&effectViewIndex,(unsigned)&activeView,(unsigned)&renderFrame,
        {updateSkullAura,drawSkullAura},
        {updateFuse,drawFuse}, {updateSpecialDamage,drawSpecialDamage}, chargeReleased, gatotuSlots, oniAuras, &stageSwapCount, &clearEvent};
    request(HostBindCues, (unsigned)&bindings);
}
