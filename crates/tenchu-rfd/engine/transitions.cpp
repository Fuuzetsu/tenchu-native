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

namespace {
void step(void *task, bool advance) {
    EffectFrame frame;
    unsigned flags = advance | (stageSignals & EndStage ? 2u : 0) | (gameFlags & Timing50Hz ? 4u : 0);
    if (request(HostStepTransition, (unsigned)task, (unsigned)&frame, flags))
        destroyTask((Task *)task);
}
void tick(void *task) { step(task, true); }
void draw(void *task) { step(task, false); }
const TaskCallback callbacks[] = {tick, draw};
}

unsigned changeCallbacks() { return (unsigned)callbacks; }
Task *spawnChangeEffect(const Vec4 *position, int) {
    return (Task *)request(HostChangeCloud, (unsigned)callbacks, (unsigned)position);
}
Task *createCutFlash(const Vec4 *position, int duration) {
    return (Task *)request(HostCutFlash, (unsigned)callbacks, (unsigned)position, duration);
}
TimedFlash *startTimedFlash(short hold, short fade) {
    EffectFrame frame;
    return (TimedFlash *)request(HostTimedFlash, (unsigned)callbacks, hold, fade, (unsigned)&frame);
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
enum class Cue : unsigned {
    None,
#define ACTION(name) name,
#include "cues.def"
#undef ACTION
};
}

void bindCues() {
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
        void *language, *progress, *portal, *fall, *points;
        unsigned region, rings, sprays, buffer, hit, fade, view, render;
        TaskCallback blood[2], skull[2], glow[2], enchant[2], burst[2], fuse[2], damage[2];
    } bindings{{},&stageWind,&primaryCamera,&secondaryCamera,&captureWidth,&captureHeight,
        &gameLanguage,&progress.flags,&stagePortal,&stage26Waterfall,cuePoints,
        (unsigned)&regionalEffectMode,(unsigned)stageRings,(unsigned)stageSprays,
        (unsigned)&spriteBuffer,__builtin_offsetof(CollisionWork,best[0].index),
        (unsigned)&modelFade,(unsigned)&effectViewIndex,(unsigned)&renderFrame,
        {bleedCallbacks[0],bleedCallbacks[1]}, {updateSkullAura,drawSkullAura},
        {updateSphereGlow,drawSphereGlow}, {updateEnchantment,drawEnchantment},
        {updateEnchantBurst,drawEnchantBurst}, {updateFuse,drawFuse}, {updateSpecialDamage,drawSpecialDamage}};
    request(HostBindCues, (unsigned)&bindings);
}

Task *startGroundCircle() { return (Task *)request(HostStartCircle); }

unsigned cutCommand(unsigned action, unsigned value) {
    auto &point = cuePoints[0];
    auto &extra = cuePoints[1];
    switch (Cue(action)) {
    case Cue::CHANGE: spawnChangeEffect(&point, 120); break;
    case Cue::DEATH: createDeathEffect(&point); break;
    case Cue::BLOOD: createHyaBlood(&point); break;
    case Cue::DROPS: createHyaDrops(&point); break;
    case Cue::MARK: addBloodMark(&point, &extra, 0, 3); break;
    case Cue::BEAM: createPortalTrail(&point, &extra, value); break;
    case Cue::PORTAL_COLOR: if (stagePortal) changePortalColor(value); break;
    case Cue::SPRAY: createFineSpray(&point); break;
    case Cue::RELEASE: if (stagePortal) releasePortalEffect(); break;
    case Cue::THUNDER: createIzuThunder(&point); break;
    case Cue::WIND: createCutWind(&point, value); break;
    case Cue::APPEAR: createAppearGroup(value); break;
    case Cue::FLASH: createCutFlash(&point, value); break;
    case Cue::DUST: createColoredDust(&point, value); break;
    case Cue::SPHERE: startCutSphere(); break;
    case Cue::PULSE: createPulse(); break;
    case Cue::FIRE: createFireBurst(&point); break;
    case Cue::ENERGY: createCutEnergy(value); break;
    case Cue::END_ENCHANT: endEnchant(&point); break;
    case Cue::SHOT: createCutShot(); break;
    case Cue::WAVE: createCutWave(&point); break;
    case Cue::EYE: createEyeFlare(&point); break;
    case Cue::LENS_00_A: createEnding00aLensFlare(); break;
    case Cue::LENS_00_B: createEnding00bLensFlare(); break;
    case Cue::SPARK: createCutSpark(&point); break;
    case Cue::COCOON: createWindCocoon(); break;
    case Cue::DISCHARGE: createDischarge(); break;
    case Cue::LENS_01_A: createEnding01aLensFlare(); break;
    case Cue::LENS_01_B: createEnding01bLensFlare(); break;
    case Cue::WATERFALL: createStage26Waterfall(); break;
    case Cue::MIST: createWaterfallSpray(); break;
    case Cue::ATTACH: attachWaterfallSpray(&playerActors[0]->lighting); break;
    case Cue::OPEN_PORTAL: createPortal(&point, 0); break;
    case Cue::RIVER: createStage26RiverFlash(); break;
    case Cue::START_SPRAY: startStage26Spray(&playerActors[0]->lighting, value); break;
    case Cue::START_FALL: startStage26Fall(&playerActors[0]->lighting, value); break;
    case Cue::FALL_WATER: createStage26FallWater(); break;
    case Cue::PILLAR: createWaterPillar(&point); break;
    default: fail("Invalid scene cue", action);
    }
    return 0;
}
