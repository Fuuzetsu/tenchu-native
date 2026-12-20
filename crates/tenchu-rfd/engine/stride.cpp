#include "weapon_wave.h"
#include "em10_actions.h"
#include "charm_shots.h"
#include "bs00_actions.h"
#include "bs16_actions.h"
#include "poison_effect.h"
#include "cut_actions.h"
#include "magic_spark.h"
#include "combo.h"
#include "charge.h"
#include "skill_actions.h"
#include "kumihimo.h"
#include "three_hit.h"
#include "enemy_combo.h"
#include "settings.h"
#include "replay_effects.h"
#include "bs01_actions.h"
#include "bs03_actions.h"
#include "actor_cues.h"
#include "em04_actions.h"
#include "guard_defeat.h"
#include "em06_actions.h"
#include "loadout.h"
#include "ectoplasm.h"
#include "siki_trail.h"
#include "em09_actions.h"
#include "em11_actions.h"
#include "em15_actions.h"
#include "em22_actions.h"
#include "em25_actions.h"
#include "em08_actions.h"
#include "em12_actions.h"
#include "gunshot.h"
#include "scene_actor.h"
#include "bs04_actions.h"
#include "ground_effects.h"
#include "kim_to.h"
#include "weapon_effects.h"
#include "bs02_actions.h"
#include "bs05_actions.h"
#include "bs10_actions.h"
#include "bs11_actions.h"
#include "bo_blood.h"
#include "gatotu.h"
#include "em23_actions.h"
#include "bs13_actions.h"
#include "attack_target.h"
#include "host.h"
#include "fire_breath.h"
#include "actor_contact.h"
#include "actor_commands.h"
#include "actor_profiles.h"
#include "actor_fall.h"
#include "actor_movement.h"
#include "camera_control.h"
#include "controller.h"
#include "results.h"
#include "input.h"
#include "character.h"
#include "enemy.h"
#include "item_use.h"
#include "model.h"
#include "model_motion.h"
#include "player_camera.h"
#include "player_motion.h"
#include "player_frame.h"
#include "stage_resources.h"
#include "save.h"
#include "actor_events.h"
#include "item_actions.h"
#include "sinm.h"
#include "revival.h"
#include "screen.h"
#include "wall_cling.h"
#include "stage_control.h"
#include "model_pool.h"
#include "item_manager.h"
#include "continue.h"
#include "stage_maps.h"
#include "stage_collision.h"
#include "projection.h"
#include "enemy_behavior.h"
#include "guard_stance.h"
#include "guard.h"
#include "civilian.h"
#include "stage_ripple.h"
#include "mission.h"
#include "hook_hit.h"
#include "hit_action.h"
#include "knockback.h"
#include "knockdown.h"
#include "grab_action.h"
#include "duel.h"
#include "bs21_actions.h"
#include "bs22_actions.h"
#include "attack_selection.h"
#include "item_loss.h"
#include "equipment.h"
#include "attachment.h"
#include "body_list.h"
#include "weapon_effects.h"
#include "item_actions.h"
#include "arrow_fire.h"
#include "timed_flash.h"
#include "vanish.h"
#include "defeat.h"
#include "blood_effects.h"
#include "stealth_gauge.h"
#include "session_packet.h"
#include "stage_items.h"
#include "replay_effects.h"

ActorFrameEvent stepForwardEvents[7], stepRightEvents[7], stepLeftEvents[8], stepBackEvents[7];
ActorFrameEvent idleShiftEvents[6], hookEvents[4];
ProjectileAction projectileActions[7];
ActorFrameEvent getUpDefault[1], getUpClip54[1], getUpClip37[2], getUpClip38[2];
ActorFrameEvent rikimaruRoll[4], rikimaruReverseRoll[4], rikimaruUkemi[3];
ActorFrameEvent ayameRoll[4], ayameReverseRoll[4], ayameUkemi[3];
ActorFrameEvent tesshuRoll[4], tesshuReverseRoll[3], tesshuUkemi[3];
static ActorFrameEvent dashRun[5], dashStop[9], rikimaruRun[5];
ActorFrameEvent sneakTurnEvents[5];
static ActorFrameEvent sneakForward[5], sneakBack[5], crouchFlipTrack[7];
ActorFrameEvent wallStepA[5], wallStepB[5], rikimaruHide[4], ayameHide[4], rikimaruReveal[2], ayameReveal[2];
ActorFrameEvent proneHitEvents[2], tumbleEvents[10], wallImpactEvents[4];
ActorFrameEvent defeat47Events[5], defeat48Events[5], defeat49Events[5], defeatType67Events[5];
ActorFrameEvent blowpipeEvents[3], fireArrowEvents[4];
ActorFrameEvent bambooGunEvents[3], throwingEvents[4], whistleEvents[5];
ActorFrameEvent charmEvents[3], ayamePrayerEvents[5], tesshuScrollEvents[3];
ActorFrameEvent rikimaruReturn[3], rikimaruSwap[3], rikimaruAlternate[3];
ActorFrameEvent ayameReturn[3], ayameSwap[3], ayameAlternate[3];
ActorFrameEvent tesshuReturn[3], tesshuAlternate[3];
static ActorFrameEvent liftBody[2], dragBody[5], dropBody[3];
static ActorFrameEvent ayameHeld[7], bs22Throw[10];
static ActorFrameEvent tesshuThrow[6], tesshuHeld[6];
static ActorFrameEvent rikimaruGrab[6], rikimaruCarry[5];
ActorFrameEvent thrownLandingEvents[3];
static ActorFrameEvent prayer[3], dash[10], bind[7], fall[12], ayameDash[10];
static ActorFrameEvent feign[11], ayameFeign[9], feignStrike[12], ayameFeignStrike[12];
ActorFrameEvent rikimaruControlEvents[11], ayameControlEvents[11];
ActorFrameEvent cordSounds[7], cordVictimEvents[11], cordReleaseEvents[1];
static ActorFrameEvent *scripts[] = {
    stepForwardEvents, stepRightEvents, stepLeftEvents, stepBackEvents,
    dashRun, dashStop, rikimaruRun, idleShiftEvents,
    sneakForward, sneakBack, sneakTurnEvents, crouchFlipTrack,
    wallStepA, wallStepB, rikimaruHide, ayameHide, rikimaruReveal, ayameReveal, hookEvents,
    getUpDefault, getUpClip54, getUpClip37, getUpClip38,
    rikimaruRoll, rikimaruReverseRoll, rikimaruUkemi,
    ayameRoll, ayameReverseRoll, ayameUkemi,
    tesshuRoll, tesshuReverseRoll, tesshuUkemi, proneHitEvents, tumbleEvents, wallImpactEvents,
    defeat47Events, defeat48Events, defeat49Events, defeatType67Events,
    blowpipeEvents, fireArrowEvents, bambooGunEvents, throwingEvents, whistleEvents,
    charmEvents, ayamePrayerEvents, tesshuScrollEvents,
    rikimaruReturn, rikimaruSwap, rikimaruAlternate,
    ayameReturn, ayameSwap, ayameAlternate, tesshuReturn, tesshuAlternate,
    liftBody, dragBody, dropBody, ayameHeld, bs22Throw, tesshuThrow, tesshuHeld,
    rikimaruGrab, rikimaruCarry, thrownLandingEvents,
    prayer, dash, bind, fall, ayameDash,
    feign, ayameFeign, feignStrike, ayameFeignStrike,
    rikimaruControlEvents, ayameControlEvents, cordSounds, cordVictimEvents, cordReleaseEvents
};
ActorFrameEvent rikimaruReverse[15], rikimaruFirst[11], rikimaruSecond[11];
ActorFrameEvent rikimaruThird[12], rikimaruAltFinish[16], rikimaruFinish[16];
ActorFrameEvent rikimaruAltLunge[14], rikimaruLunge[14], rikimaruOpening[17];
ActorFrameEvent weapon5First[11], weapon5Second[11], weapon5Third[11];
ActorFrameEvent alternateFirst[7], alternateSecond[7], ayameFirst[11];
ActorFrameEvent ayameSecond[11], ayameEarlyFinish[13], ayameThird[11];
ActorFrameEvent ayameLateFinish[14], ayameFourth[13], ayameOpening[8];
ActorFrameEvent ayameReverse[12], tesshuReverse[12], tesshuFirst[9];
ActorFrameEvent tesshuSecond[10];
ActorFrameEvent enemyAttack57Events[10], rikimaruRise[14], rikimaruHookRise[14];
ActorFrameEvent ayameHookRise[11], ayameRise[11], rikimaruSlide[14];
ActorFrameEvent weapon5Slide[14], weapon5Special[12], rikimaruSpecial[12];
ActorFrameEvent ayameSpecial[12], tesshuSpecial[9], rikimaruProne[10];
ActorFrameEvent ayameProne[12], tesshuProne[4], alternateSingleHit[7];
ActorFrameEvent alternateDoubleHit[11], upperStraightEvents[17];
static ActorFrameEvent em07FirstHit[6], em07SecondHit[6], em07ThirdHit[6];
ActorFrameEvent em02SpecialEvents[11], em04SpecialEvents[11], em23SpecialEvents[11];
static ActorFrameEvent em06AttackEvents[8];
static ActorFrameEvent em11StrikeEvents[7];
static ActorFrameEvent em15LungeEvents[6];
static ActorFrameEvent em15ChargeEvents[6];
static ActorFrameEvent em22StrikeEvents[5];
static ActorFrameEvent em22DoubleEvents[9];
static ActorFrameEvent em25StrikeEvents[5];
ActorFrameEvent tesshuQuickStrike[13], tesshuChargedStrike[14], tesshuFullStrike[14], enrageEvents[3];
static ActorFrameEvent selfHitDefault[11], selfHit24[11], selfHit17Or21[11], selfHitUnarmed[10];
static ActorFrameEvent itemDefeatEvents[4], blastDefeatEvents[4], blastDefeat43Events[3];
ActorFrameEvent bs21Attack58Events[8];
ActorFrameEvent bs22Windup[5], bs22Release[10];
ActorFrameEvent bs18WireEvents[4], bs18BlankSound[2];
ActorFrameEvent bs13GrabEvents[13], bs19GrabEvents[12];
ActorFrameEvent em15DropEvents[14];
ActorFrameEvent bs01DirectionalEvents[5], bs01RushEvents[6], bs02Impact[3];
static ActorFrameEvent pl20Finisher[16];
static ActorFrameEvent *comboTracks[]{
    rikimaruReverse, rikimaruFirst, rikimaruSecond, rikimaruThird,
    rikimaruAltFinish, rikimaruFinish, rikimaruAltLunge, rikimaruLunge,
    rikimaruOpening, weapon5First, weapon5Second, weapon5Third,
    alternateFirst, alternateSecond, ayameFirst, ayameSecond,
    ayameEarlyFinish, ayameThird, ayameLateFinish, ayameFourth,
    ayameOpening, ayameReverse, tesshuReverse, tesshuFirst,
    tesshuSecond,
    enemyAttack57Events, rikimaruRise, rikimaruHookRise, ayameHookRise,
    ayameRise, rikimaruSlide, weapon5Slide, weapon5Special,
    rikimaruSpecial, ayameSpecial, tesshuSpecial, rikimaruProne,
    ayameProne, tesshuProne, alternateSingleHit, alternateDoubleHit,
    upperStraightEvents, em07FirstHit, em07SecondHit, em07ThirdHit,
    em02SpecialEvents, em04SpecialEvents, em23SpecialEvents,
    bs01DirectionalEvents, bs01RushEvents, bs02Impact, em15DropEvents,
    bs13GrabEvents, bs19GrabEvents, bs18WireEvents, bs18BlankSound,
    bs22Windup, bs22Release, bs21Attack58Events,
    selfHitDefault, selfHit24, selfHit17Or21, selfHitUnarmed,
    itemDefeatEvents, blastDefeatEvents, blastDefeat43Events, em06AttackEvents,
    em11StrikeEvents, em15LungeEvents, em15ChargeEvents, em22StrikeEvents, em22DoubleEvents, em25StrikeEvents,
    tesshuQuickStrike, tesshuChargedStrike, tesshuFullStrike, enrageEvents, pl20Finisher
};
AttackWindow chainWindows[100];
static AttackWindow bossWindows[6];
ActorFrameEvent *bs00Events[18];
ActorFrameEvent *bs16Events[18];
ActorFrameEvent *bs17Events[18];
ActorFrameEvent *bs01Events[18];
ActorFrameEvent *bs02Events[18];
ActorFrameEvent *bs04Events[18];
ActorFrameEvent *bs05Events[18];
ActorFrameEvent *bs05AlternateEvents[18];
ActorFrameEvent *bs03Events[18];
ActorFrameEvent *bs06Type31Events[18];
ActorFrameEvent *bs18Type32Events[18];
ActorFrameEvent *bs08Type33Events[19];
ActorFrameEvent *bs08Type34Events[19];
ActorFrameEvent *bs10Type36Events[18];
ActorFrameEvent *bs11Type37Events[18];
ActorFrameEvent *pl20Type83Events[18];
ActorFrameEvent *pl01Type84Events[18];
ActorFrameEvent *pl02Type85Events[18];
ActorFrameEvent *bs13Type39Events[18];
ActorFrameEvent *bs19Type45Events[18];
ActorFrameEvent *bs21Type104Events[18];
ActorFrameEvent *bs22Type105Events[18];
ActorFrameEvent *em00Type46Events[18];
ActorFrameEvent *em00Type47Events[18];
ActorFrameEvent *em00Type48Events[18];
ActorFrameEvent *bs09Type35Events[18];
ActorFrameEvent *em02Type53Events[18];
ActorFrameEvent *em03Type54Events[18];
ActorFrameEvent *em04Type55Events[18];
ActorFrameEvent *em04Type56Events[18];
ActorFrameEvent *em05Type57Events[18];
ActorFrameEvent *em06Type60Events[18];
ActorFrameEvent *em08Type62Events[18];
ActorFrameEvent *em09Type63Events[18];
ActorFrameEvent *em10Type64Events[18];
ActorFrameEvent *npc07Type10Events[18];
ActorFrameEvent *em28Type71Events[18];
ActorFrameEvent *em18Type73Events[18];
ActorFrameEvent *em18Type74Events[18];
ActorFrameEvent *em18Type75Events[18];
ActorFrameEvent *em24Type81Events[18];
ActorFrameEvent *em29Type108Events[18];
ActorFrameEvent *em30Type111Events[18];
ActorFrameEvent *npc00Type3Events[8];
ActorFrameEvent *npc01Type4Events[8];
ActorFrameEvent *npc06Type9Events[8];
ActorFrameEvent *rikimaruFrameEvents[18];
ActorFrameEvent *ayameFrameEvents[18];
ActorFrameEvent *tesshuFrameEvents[18];
ActorFrameEvent bs03Attack58Events[10], bs03CaptureEvents[39];
ActorFrameEvent em15PairedEvents[52], bs05PairedEvents[6];

const void *actorProfileStorage();
void initializeStrideEvents() {
    request(HostComboTracks, (unsigned)comboTracks, (unsigned)chainWindows);
    alignas(4) static unsigned char records[0x8700];
    struct {
        unsigned char *buffer;
        unsigned capacity;
        ActorFrameEvent **tables[49], *direct[4];
        unsigned handlers[7];
        const void *profiles;
    } tracks{
        records, sizeof(records),
        {bs00Events, bs16Events, bs17Events, bs01Events,
         bs02Events, bs04Events, bs05Events, bs05AlternateEvents,
         bs03Events, bs06Type31Events, bs18Type32Events, bs08Type33Events,
         bs08Type34Events, bs10Type36Events, bs11Type37Events, pl20Type83Events,
         pl01Type84Events, pl02Type85Events, bs13Type39Events, bs19Type45Events,
         bs21Type104Events, bs22Type105Events, em00Type46Events, em00Type47Events,
         em00Type48Events, bs09Type35Events, em02Type53Events, em03Type54Events,
         em04Type55Events, em04Type56Events, em05Type57Events, em06Type60Events,
         em08Type62Events, em09Type63Events, em10Type64Events, npc07Type10Events,
         em28Type71Events, em18Type73Events, em18Type74Events, em18Type75Events,
         em24Type81Events, em29Type108Events, em30Type111Events, npc00Type3Events,
         npc01Type4Events, npc06Type9Events, rikimaruFrameEvents, ayameFrameEvents,
         tesshuFrameEvents},
        {bs03Attack58Events, bs03CaptureEvents, em15PairedEvents, bs05PairedEvents},
        {(unsigned)damageShotSubject, (unsigned)bs01CaptureHit, (unsigned)bs05CaptureHit,
         (unsigned)shootHeldActor, (unsigned)em04CaptureHit, (unsigned)em12GrabHit,
         (unsigned)damageScenePlayer}, actorProfileStorage()
    };
    request(HostStrideEvents, (unsigned)scripts, (unsigned)projectileActions, (unsigned)bossWindows, (unsigned)&tracks);
}

struct Reaction {
    CollisionBody *source;
    int clip, voice, joint, blend;
    unsigned next;
};

static int run(Actor *actor, Service service, unsigned argument = 0, unsigned mask = 0,
               unsigned blend = 0, Reaction reaction = {}) {
    unsigned id = actor->playerIndex;
    struct {
        ModelResource *resources;
        const ModelFiles *files;
        ActorAction idle, free, locked, advance, standby;
        unsigned pal, display;
        unsigned short *skills;
        PlayerCamera *binding;
        int camera;
        ActorFrameEvent *events[79], *pending;
        ApiMatrix *basis;
        float approach;
        unsigned aligned, args[3];
        ModelAttachment *cloth;
        unsigned *effects;
        unsigned stage, mission;
        int enemies, online;
        Reaction reaction;
        Vec4 point;
    } world{modelResources, modelFiles, idleActor, freeMovement, lockedMovement,
            advanceForwardOffset, standByAction, gameFlags & Timing50Hz, displayFlags,
            activeSkills, id < 2 ? playerCameras[id] : nullptr,
            id < 2 && cameraControllers[id] ? cameraState(id) : 0, {}, nullptr,
            &projection, 0, 0, {argument, mask, blend}, activeCloth, &stageEffectFlags,
            (unsigned)currentStage, missionFlags, enemyMode, onlineSessionActive(), reaction};
    memcpy(world.events, scripts, sizeof(scripts));
    static_assert(sizeof(world) == 456);
    unsigned resume = 0, success = 0;
    for (;;) {
        resume = request(service, (unsigned)actor, (unsigned)&world, resume, success);
        switch (resume) {
        case 0:
        case 1: return resume;
        case 141:
        case 2: playFrameEvents(actor, world.pending); break;
        case 3: success = tryRunningGrab(actor, 0); break;
        case 4: success = tryRunningGrab(actor, actor->queuedInput & 0x30000); break;
        case 5: success = tryJumpAttack(actor); break;
        case 6: success = tryWallCling(actor, 0, actor->lighting.rotation.y); break;
        case 7: success = useActorItem(actor); break;
        case 8: success = tryAirStealthAttack(actor) != nullptr; break;
        case 9: success = tryDragBody(actor, 0); break;
        case 10: world.aligned = checkStageAlignment(actor); break;
        case 11: success = tryWallCling(actor, 1, world.approach); break;
        case 12: success = tryGrabActor(actor); break;
        case 13: success = useEnemyItem(actor); break;
        case 14:
        case 26: {
            Vec4 foot;
            jointPosition(&foot, &actor->lighting, resume == 14 ? 24 : 29);
            createStageRipple(&foot);
            break;
        }
        case 27: playActorVoice(actor, world.args[0]); break;
        case 28: playActorSound(world.args[0], actor); break;
        case 89:
            if (world.args[0] == 2) createHadouPulse(actor, 30);
            else if (world.args[0] == 1) createEm23Hadou(actor);
            else createEm10Hadou(actor);
            if (world.args[0] != 1) playActorSound(0xf28, actor);
            break;
        case 90: playActorVoice(actor, 16); break;
        case 91: playActorVoice(actor, 8); break;
        case 94:
            playActorVoice(actor, 24);
            playActorSound(0xd5c, actor);
            createKWarp(&actor->lighting);
            break;
        case 146: createNakSpark(&actor->lighting); break;
        case 147: createWireEffect(&actor->stagePosition, &actor->contactNormal, &actor->lighting); break;
        case 148:
            createGunFire(&actor->grabPartner->lighting, &world.point);
            shakeCamera(-1, 1, 0, &actor->stagePosition);
            break;
        case 151:
            createCutEffect(actor, &actor->lighting, actor->phaseFrame, &world.point, 2);
            playActorSound(1, actor);
            break;
        case 152: createLargeGuardBlast(actor); break;
        case 153: createGuardBlast(actor); return 0;
        case 154:
            createCutEffect(actor->shotSubject, &actor->shotSubject->lighting, 10, &world.point, 0);
            playActorSound(3, actor);
            break;
        case 167: success = tryWallKick(actor); break;
        case 168: recordNoise(&actor->lighting.position, 4000000); break;
        case 169:
            createCutEffect(actor, &actor->lighting, 9, &world.point, 2);
            playActorSound(1, actor);
            break;
        case 165: createCharge(id); break;
        case 170: launchWeaponWave(actor, 4); break;
        case 166: releaseCharge(id); break;
        case 164:
            createCutEffect(actor->enemyTarget, &actor->enemyTarget->lighting, 10, &world.point, 0);
            break;
        case 162: fireEm11Shot(actor, 10); break;
        case 163: fireEm25Shot(actor, 4); break;
        case 159: fireEm08Shot(actor, 15); fireEm08Shot(actor, 19); break;
        case 160: playItemSound(actor, 7, 2, 18); break;
        case 161:
            createCutEffect(actor->shotSubject, &actor->shotSubject->lighting, 10, &world.point, 0);
            break;
        case 155: playActorVoice(actor, 4); break;
        case 156: playActorVoice(actor, 15); playActorSound(65, actor); break;
        case 157: applyTimedEffect(actor, world.args[0], 0, 1, actor->baitOwner); break;
        case 158:
            createCutEffect(actor->shotSubject, &actor->shotSubject->lighting, 4, &world.point, 0);
            break;
        case 150: drawScreenQuad(0xffffff, 0xff808080, 1, 1); break;
        case 149: fireBlank(actor); break;
        case 145: playActorVoice(actor->shotSubject, world.args[0]); break;
        case 143: playFrameEvents(actor->grabPartner, actor->grabPartner->type->eventLists[15]); break;
        case 144: {
            Actor *victim = actor->shotSubject;
            Vec4 direction{0, 0, 1, 1};
            createCutEffect(victim, &victim->lighting, 16, &direction, 2);
            subtractVector(&direction, &victim->position, &actor->position);
            createCutEffect(victim, &victim->lighting, 16, &direction, 2);
            break;
        }
        case 142: createArmSpark(&actor->lighting, &actor->shotSubject->lighting); break;
        case 138: shakeCamera(-1, world.args[0], 0, &actor->stagePosition); break;
        case 139: vibrate(Pulse::Grab, world.args[0], 1, 60, 5); break;
        case 140: vibrate(Pulse::Grab, world.args[0], 1, 110, 15); break;
        case 136: createBoBlood(&actor->lighting); playActorSound(1, actor); break;
        case 137: createBloodPulse(actor); break;
        case 132: createGatotu(actor, id); break;
        case 133: releaseGatotu(id); break;
        case 134: registerActor(&actor->attackBody); break;
        case 135: unregisterActor(&actor->attackBody); break;
        case 129: startArrowFire(&actor->lighting, 3, 1); break;
        case 130: actor->interactionItem = spawnItem(actor, world.args[0], 0); break;
        case 131: placeWorldItem(actor->interactionItem, &world.point); break;
        case 124: spawnMaterialEffect(actor, &actor->position); break;
        case 125: createColoredDust(&world.point, 0x303030); break;
        case 126:
            spawnMaterialEffect(actor, &actor->position);
            shakeCamera(-1, 2, 0, &actor->stagePosition);
            break;
        case 127: vibrate(Pulse::Slam, actor->playerIndex, 1, 100, 3); break;
        case 120: createHitSpark(&world.point); break;
        case 121: fireBs04Shot(actor, 15); fireBs04Shot(actor, 19); break;
        case 122: actor->enemyEffects[3] = createKimTo(&actor->lighting); break;
        case 118: actor->interactionItem = spawnItem(actor, 2, 6); break;
        case 119:
            playActorSound(25, actor);
            playActorSound(53, actor);
            releaseHeldItem(actor->interactionItem);
            break;
        case 110: createQuakePulse(actor); break;
        case 111:
        case 112:
        case 113: createCurvingRocks(actor, __builtin_bit_cast(float, world.args[0])); break;
        case 114:
            request(HostStartWave,(unsigned)&actor->position);
            shakeCamera(-1, 2, 0, &actor->position);
            break;
        case 115:
            actor->enemyEffects[3] = createPoison(&actor->lighting, world.args[0]);
            playActorSound(0xd83, actor);
            break;
        case 116: launchPoison(actor); break;
        case 106:
            playActorSound(0xd6a, actor);
            playActorSound(0xd5c, actor);
            createKWarp(&actor->lighting);
            break;
        case 107: castBs00Spell(actor, IceShot, __builtin_bit_cast(float, world.args[0])); break;
        case 108:
            castBs00Spell(actor, RockWave, actor->lighting.rotation.y);
            playActorSound(0xd67, actor);
            break;
        case 109:
            castBs00Spell(actor, ThunderStrike, actor->lighting.rotation.y);
            createMagicSpark(&actor->lighting);
            createThunderRing(actor);
            playActorSound(0xd69, actor);
            playActorSound(75, actor);
            break;
        case 96: actor->attack.readInput(actor); break;
        case 98: clipActorStep(actor, &actor->warp.destination, &world.point); break;
        case 99: correctActorCeiling(actor, &actor->lighting.position, 1); break;
        case 100:
        case 101: launchCharm(actor, CharmDive, &world.point, (Vec4 *)world.args[1]); break;
        case 102:
        case 103:
        case 104: shootCharm(actor, CharmSpread, __builtin_bit_cast(float, world.args[0])); break;
        case 105: shootCharm(actor, CharmDelayed, __builtin_bit_cast(float, world.args[0])); break;
        case 95:
            playActorSound(0xd33, actor);
            playActorSound(0xd5d, actor);
            break;
        case 93:
            playActorSound(0xd5c, actor);
            createKWarp(&actor->lighting);
            createCharmCounter(actor);
            break;
        case 92: {
            Vec4 direction{0, 0, 1, 0};
            createCutEffect(actor, &actor->lighting, 10, &direction, 1);
            playActorSound(1, actor);
            playActorVoice(actor, 12);
            break;
        }
        case 15: success = checkStageZone(); break;
        case 16: changeCameraMode(0, 0, 0, &actor->lighting.position, world.approach, 0, 1); break;
        case 17: refreshPlayerCamera(id); break;
        case 18: playItemAlert(actor, id); break;
        case 19: playActorVoice(actor->passage.guard, 20); break;
        case 20: success = inStageBox(); break;
        case 21: playActorSound(40, actor); break;
        case 22: startItemExplosion(actor, &actor->passage.explosion); break;
        case 23: playActorVoice(actor, 11); break;
        case 24: detachActor(actor); break;
        case 128:
        case 25: playActorVoice(actor, 12); break;
        case 29: drawAimMarker(1, 1, id); return 0;
        case 66:
            actor->itemMotion.arrow = allocateWeaponEffect(world.args[0] >> 16, (unsigned short)world.args[0],
                                                            &actor->lighting, actor);
            break;
        case 67: actor->attachment = replaceAttachment(18, 4, actor->attachment); break;
        case 68: unregisterActor((CollisionBody *)world.args[0]); break;
        case 69: createGunHit(&world.point); break;
        case 70: createKekkaiContact(actor); break;
        case 71:
            createSinm(&actor->stagePosition);
            playActorSound(51, actor);
            break;
        case 72: createVioletSinm(&actor->stagePosition); break;
        case 73:
            attachSinm(&actor->stagePosition, &actor->lighting, actor->strengthTime, &actor->strengthAura);
            break;
        case 74:
            attachGoldSinm(&actor->stagePosition, &actor->lighting, actor->goldTime, &actor->goldAura);
            break;
        case 75: playActorSound(51, actor); break;
        case 76: spawnChangeEffect(&actor->lighting.position, world.args[0]); break;
        case 77: startTimedFlash(4, 10); break;
        case 78: setActorAppearance(&actor->lighting, world.args[0]); break;
        case 80: actor->attachment = replaceAttachment(world.args[0], 5, actor->attachment); break;
        case 81: applyTimedEffect(actor, 17, 120, 2, nullptr); break;
        case 82: actor->updateAction(actor); return 0;
        case 87:
            shakeCamera(-1, 2, 0, &actor->stagePosition);
            playActorSound(8, actor);
            break;
        case 88: reattachActor(actor); break;
        case 86:
            vibrate(Pulse::Slam, actor->playerIndex, 1, 100, 30);
            shakeCamera(-1, 1, 0, &actor->lighting.position);
            playActorSound(8, actor);
            playActorVoice(actor, 10);
            break;
        case 84: shakeCamera(-1, 1, 0, &actor->stagePosition); break;
        case 85:
            shakeCamera(-1, 1, 0, &actor->lighting.position);
            vibrate(Pulse::Slam, actor->playerIndex, 1, 100, 30);
            break;
        case 83: createMagicGuard(&actor->lighting, &world.point, 80); break;
        case 79:
            createKaryuContact(actor);
            shakeCamera(-1, 1, 0, &actor->stagePosition);
            break;
        case 30:
            playActorVoice(actor, 8);
            playHitEffects(actor, actor->impact.source, 0);
            break;
        case 31: shakeCamera(-1, 1, 0, &actor->lighting.position); return 0;
        case 32: actor->impact.landing(actor); return 0;
        case 35: vibrateAttacker(actor->impact.source); break;
        case 37: tryLoseItems(actor); break;
        case 38: tryLoseItems(actor); return 0;
        case 39: applyTimedEffect(actor, 20, 0, 2, actor->lastAttacker); break;
        case 40: displayActorHealth(actor, actor->lastAttacker, 1, actorEffect(actor) ? 1 : 0); break;
        case 41: recordNoise(&actor->stagePosition, 6250000); break;
        case 42:
            if (world.reaction.voice >= 0) playActorVoice(actor, world.reaction.voice);
            playHitEffects(actor, world.reaction.source, world.reaction.joint);
            break;
        case 43: updateAttackerEffect(actor, world.reaction.source); break;
        case 47: startArrowFire(&actor->lighting, 3, 0); break;
        case 51: startTimedFlash(1, 1); return 0;
        case 52: shakeCamera(-1, 1, 0, &actor->lighting.position); break;
        case 53: createWireEffect(&world.point, &actor->contactNormal, &actor->lighting); return 0;
        case 55: playHitEffects(actor, actor->impact.source, 1); break;
        case 56:
            updateAttackerEffect(actor, actor->impact.source);
            vibrateAttacker(actor->impact.source);
            break;
        case 57: displayActorHealth(actor, actor->lastAttacker, 0, actorEffect(actor) ? 1 : 0); break;
        case 58:
            displayActorHealth(actor, nullptr, 0, actorEffect(actor) ? 1 : 0);
            dropAttachedBait(&actor->lighting);
            createDeathAura(&actor->lighting);
            break;
        case 59: stepDefeat(actor); return 0;
        case 60: lowerGauge(-1, 0); break;
        case 61: startDeathEffect(&world.point); break;
        case 62: registerActor((CollisionBody *)world.args[0]); break;
        case 63:
            createVanish(&actor->lighting);
            playActorSound(0xd89, actor);
            break;
        case 65:
            displayActorHealth(actor, nullptr, 0, actorEffect(actor) ? 1 : 0);
            createDeathAura(&actor->lighting);
            break;
        default: fail("Invalid player motion", resume);
        }
    }
}

static_assert(__builtin_offsetof(Actor, impact) == 1744);
static_assert(__builtin_offsetof(Actor, impact.landing) == 1800);
static_assert(__builtin_offsetof(Actor, impact.getUpAnimation) == 1824);
static_assert(__builtin_offsetof(Actor, flameHits) == 1414 && __builtin_offsetof(Actor, knockdownTime) == 1344);
void playHitAnimation(Actor *actor, CollisionBody *source, int clip, int voice, int joint, int blend) {
    run(actor, HostHitAnimation, 0, 0, 0, {source, clip, voice, joint, blend, 0});
}
void beginStandingHit(Actor *actor) { run(actor, HostStandingHit); }
void beginFallingHit(Actor *actor) { run(actor, HostFallingHit); }
void playSimpleFlinch(Actor *actor) { run(actor, HostFlinchClip, 1); }
void playFlinch(Actor *actor) { run(actor, HostFlinchClip); }
void flinchAction(Actor *actor) { run(actor, HostFlinch); }
static_assert(__builtin_offsetof(WorldItem, areaEffect.remaining) == 196);
unsigned enemyLayerMap();
unsigned fallMap();

void dragBodyAction(Actor *actor) {
    auto *work = (CollisionWork *)spriteBuffer;
    run(actor, HostDragBody, (unsigned)&work->best[0].index);
}
void draggedBodyAction(Actor *body) {
    run(body, HostDraggedBody, (unsigned)&modelViewTransform, enemyLayerMap(), fallMap());
}
void ayameGrabAction(Actor *actor) { run(actor, HostAyameGrab); }
void bs22Grab(Actor *actor) { run(actor, HostBs22Grab); }

static void held(Actor *actor, Service service, unsigned context = 0) {
    DamageScene damage;
    NativeHealthQueue health;
    run(actor, service, context, (unsigned)&damage, (unsigned)&health);
}
void stepThrownActor(Actor *actor) { request(HostStepThrown, (unsigned)actor); }
void pl20Grab(Actor *actor) { run(actor, HostDuelGrab); }
void pl20Held(Actor *actor) { held(actor, HostDuelHeld, (unsigned)stepThrownActor); }
void rikimaruGrabAction(Actor *actor) { run(actor, HostRikimaruGrab); }
void rikimaruHeldAction(Actor *actor) {
    struct {
        ActorAction flight;
        int final;
        unsigned codes;
        unsigned short gauge[2];
    } context{stepThrownActor, inStage9FinalPhase(actor), inputCodes,
              {missionStats[0].stealthGauge, missionStats[1].stealthGauge}};
    held(actor, HostRikimaruHeld, (unsigned)&context);
}
void tesshuGrabAction(Actor *actor) { run(actor, HostTesshuGrab); }
void tesshuHeldAction(Actor *actor) { held(actor, HostTesshuHeld); }
void standardEnemyGrab(Actor *actor) { run(actor, HostEnemyGrab); }
void standardEnemyHeld(Actor *actor) { held(actor, HostEnemyHeld); }
void ayameHeldAction(Actor *actor) { held(actor, HostAyameHeld); }
void bs22Held(Actor *actor) { held(actor, HostBs22Held); }
static void selectArmedHold(Actor *actor, ActorAction action) {
    request(HostSelectArmedHold, (unsigned)actor, (unsigned)action, (unsigned)standardEnemyHeld);
    actor->updateAction(actor);
}
void selectBs21Held(Actor *actor) { selectArmedHold(actor, bs21Held); }
void selectBs22Held(Actor *actor) { selectArmedHold(actor, bs22Held); }
void selectBs18Held(Actor *actor) { selectArmedHold(actor, bs18Held); }

void stepDefeat(Actor *actor) {
    NativeItemFactory factory;
    run(actor, HostStepDefeat, (unsigned)&factory, (unsigned)playerActors, gameFlags & SplitScreen);
}
void stealthDefeatAction(Actor *actor) {
    run(actor, HostStealthDefeat, (unsigned)&stageActors.activeEnemies);
}
void lethalHitAction(Actor *actor) {
    run(actor, HostLethalHit, (unsigned)playerStatus, (unsigned)&stageActors.activeEnemies, gameFlags & SplitScreen);
}
void parryAction(Actor *actor) { run(actor, HostParry); }
void deflectedAction(Actor *actor) { run(actor, HostDeflected); }
void guardBreakAction(Actor *actor) { run(actor, HostGuardBreak); }
void guardHitAction(Actor *actor) {
    NativeHealthQueue queue;
    run(actor, HostGuardHit, 0, (unsigned)&queue);
}
void wallImpactAction(Actor *actor) { run(actor, HostWallImpact); }
void beginWallImpact(Actor *actor) { run(actor, HostBeginWallImpact); }
void moveToWallImpact(Actor *actor) { run(actor, HostMoveWallImpact); }
void proneHitAction(Actor *actor) { run(actor, HostHitProne); }
void fireArrowHitAction(Actor *actor) { run(actor, HostHitFireArrow); }
void timedBarrierHitAction(Actor *actor) {
    run(actor, HostHitTimedBarrier, (unsigned)landFromHit, (unsigned)moveLaunchedActor);
}
void barrierHitAction(Actor *actor) {
    run(actor, HostHitBarrier, (unsigned)landFromHit, (unsigned)moveLaunchedActor);
}
void launchHitAction(Actor *actor) {
    run(actor, HostLaunchHit, (unsigned)landFromHit, (unsigned)moveLaunchedActor);
}
void spinningHitAction(Actor *actor) {
    run(actor, HostSpinningHit, (unsigned)landFromSpin, (unsigned)moveLaunchedActor);
}
void droppedHitAction(Actor *actor) {
    run(actor, HostDroppedHit, (unsigned)landFromHit, (unsigned)moveLaunchedActor);
}
void alignLandingMotion(Actor *actor, int clip) { run(actor, HostAlignLanding, clip); }
void moveLaunchedActor(Actor *actor) { request(HostMoveLaunched, (unsigned)actor, gameFlags & Timing50Hz); }
void landFromHit(Actor *actor) { run(actor, HostLandFromHit, (unsigned)thrownLandingEvents); }
void landFromSpin(Actor *actor) { run(actor, HostLandFromSpin, (unsigned)thrownLandingEvents); }
int canUseUkemi(Actor *actor) { return run(actor, HostCanUkemi); }
int canRollFromFall(Actor *actor) { return run(actor, HostCanUkemi, 1); }
int tryUkemi(Actor *actor) { return run(actor, HostTryUkemi); }
int tryUkemiRoll(Actor *actor) { return run(actor, HostTryUkemi, 1); }
void ukemiAction(Actor *actor) { run(actor, HostUkemi); }
void ukemiRollAction(Actor *actor) { run(actor, HostUkemi, 1); }
static const ActorAction reactions[] = {
    heavyKnockback, risingHit, landHeavyKnockback, landFrontHit, landRearHit, landRepeatHit, moveRepeatHit
};
void knockbackAction(Actor *actor) { run(actor, HostKnockback, (unsigned)reactions); }
void heavyKnockback(Actor *actor) { run(actor, HostHeavyHit, (unsigned)reactions); }
void risingHit(Actor *actor) { run(actor, HostRisingHit, (unsigned)reactions); }
void moveHeavyKnockback(Actor *actor) { request(HostMoveHeavy, (unsigned)actor, gameFlags & Timing50Hz); }
void moveRisingHit(Actor *actor) { request(HostMoveRising, (unsigned)actor, gameFlags & Timing50Hz); }
void moveFirstHit(Actor *actor) { request(HostMoveFirst, (unsigned)actor, gameFlags & Timing50Hz); }
void moveRepeatHit(Actor *actor) { request(HostMoveRepeat, (unsigned)actor, gameFlags & Timing50Hz); }
void landHeavyKnockback(Actor *actor) {
    run(actor, HostLandHeavy, (unsigned)moveHeavyKnockback, (unsigned)thrownLandingEvents);
}
void landFrontHit(Actor *actor) {
    run(actor, HostLandFront, (unsigned)moveFirstHit, (unsigned)thrownLandingEvents);
}
void landRearHit(Actor *actor) { run(actor, HostLandRear, (unsigned)moveFirstHit); }
void landRepeatHit(Actor *actor) { run(actor, HostLandRepeat); }
void playerKnockdown(Actor *actor) { run(actor, HostPlayerKnockdown); }
void enemyKnockdown(Actor *actor) { run(actor, HostEnemyKnockdown); }
static_assert(__builtin_offsetof(Actor, slideSpeed) == 892);
static_assert(__builtin_offsetof(Actor, attack.holdTime) == 1806);
static_assert(__builtin_offsetof(ActorType, eventLists) == 32);

static void castAction(Actor *actor, unsigned kind) {
    run(actor, HostHadouAction, kind, (unsigned)turnAttackNegative, (unsigned)turnAttackPositive);
}
static_assert(__builtin_offsetof(Actor, wrathTimer) == 1212);
static_assert(__builtin_offsetof(Actor, chargeTime) == 924);
extern const TaskCallback *wrathCallbacks();
static void wrathAction(Actor *actor, Service service) {
    DamageScene damage;
    damage.flags = 16;
    NativeHealthQueue queue;
    unsigned args[] = {(unsigned)wrathCallbacks(), gameFlags & SplitScreen, (unsigned)soundGroups[0]};
    run(actor, service, (unsigned)args, (unsigned)&damage, (unsigned)&queue);
}
void wrathPrayer(Actor *actor) { wrathAction(actor, HostWrathPrayer); }
void wrathCharge(Actor *actor) { wrathAction(actor, HostWrathCharge); }
void wrathVictim(Actor *actor) { wrathAction(actor, HostWrathVictim); }
void ayameWrath(Actor *actor) { wrathAction(actor, HostAyameWrath); }
void ayameWrathVictim(Actor *actor) { wrathAction(actor, HostAyameWrathVictim); }

void em10Hadou(Actor *actor) { castAction(actor, 0); }
void em23Hadou(Actor *actor) { castAction(actor, 1); }
void bs19Hadou(Actor *actor) { castAction(actor, 2); }
void em10Slide(Actor *actor) { castAction(actor, 3); }
void em10Rush(Actor *actor) { castAction(actor, 4); }

void fireBreathAction(Actor *actor) {
    if (run(actor, HostFireBreathAction, 0xc76, (unsigned)fireBreaths)) emitFirePulse(actor);
}
void turnTowardTarget(Actor *actor) {
    request(HostTurnToward, (unsigned)actor, gameFlags & Timing50Hz);
}
void hookedActorAction(Actor *actor) {
    run(actor, HostHookedActor, (unsigned)landHookedActor);
}
void landHookedActor(Actor *actor) {
    run(actor, HostLandHooked, (unsigned)moveHookedActor, (unsigned)thrownLandingEvents);
}
void setHookVelocity(Actor *actor) { request(HostHookVelocity, (unsigned)actor, gameFlags & Timing50Hz); }
void moveHookedActor(Actor *actor) { request(HostHookPull, (unsigned)actor, gameFlags & Timing50Hz); }
void beginKnockback(Actor *actor, ActorImpact *) {
    request(HostKnockbackStart, (unsigned)actor, (unsigned)idleActor, enemyMode);
}
void setKnockdownTime(Actor *actor, int frames) {
    request(HostKnockdownTime, (unsigned)actor, frames, gameFlags & Timing50Hz);
}
void countFlameHit(Actor *actor, CollisionBody *source) {
    request(HostHitFlame, (unsigned)actor, (unsigned)source);
}
void slowHitPair(Actor *actor, CollisionBody *source) {
    request(HostHitDelay, (unsigned)actor, (unsigned)source);
}
void startHitShot(Actor *actor, CollisionBody *source) {
    request(HostHitShot, (unsigned)actor, (unsigned)source);
}
void recoverEnemyAlert(Actor *actor) { request(HostRecoverAlert, (unsigned)actor, enemyMode); }

static_assert(__builtin_offsetof(Actor, itemMotion.aimTime) == 1796);
static_assert(__builtin_offsetof(Actor, itemMotion.releaseFrame) == 1832);
static_assert(sizeof(ActorAnimation) == 6 && sizeof(ProjectileAction) == 16);

bool missionLoaded();
static_assert(__builtin_offsetof(Actor, itemMotion.arrow) == 1820);
static_assert(__builtin_offsetof(Actor, bag.equipped) == 1856);
static_assert(__builtin_offsetof(WeaponEffect, flags) == 588);
static_assert(__builtin_offsetof(WeaponEffect, target) == 620);

void cancelWeaponEffect(void *data) {
    if (request(HostCancelWeapon, (unsigned)data)) unregisterActor((WeaponEffect *)data);
}
static void restoreWeapon(void *data, unsigned profile) {
    unsigned change = request(HostRestoreBow, (unsigned)data, stageSignals & EndStage, profile);
    if (change) {
        auto *actor = *(Actor **)((Task *)data + 1);
        actor->attachment = replaceAttachment(change - 1, 5, actor->attachment);
        request(HostRestoredBow, (unsigned)data, (unsigned)actor, profile);
    }
}
void restoreBowEquipment(void *data) { restoreWeapon(data, 0); }
void restoreBs10Bow(void *data) { restoreWeapon(data, (unsigned)bs10Type94Animations); }
void fireDart(Actor *actor);
void fireLowDart(Actor *actor);
void fireArrow(Actor *actor);
void fireLowArrow(Actor *actor);

static void throwItem(Actor *actor, int item, unsigned stance = 0, Service action = HostUseProjectile, unsigned context = 0) {
    unsigned id = actor->playerIndex;
    struct {
        NativeItemFactory factory;
        ActorAction negative, positive;
        ProjectileAction *shots;
        Actor *primary;
        CameraController *controller;
        ActorAction fire[2][2];
        TaskCallback restore;
        unsigned stance;
        TaskCallback spread, shot;
    } actions{{}, turnAimNegative, turnAimPositive, projectileActions,
              missionLoaded() ? mission->player : nullptr, id < 2 ? cameraControllers[id] : nullptr,
              {{fireDart, fireLowDart}, {fireArrow, fireLowArrow}}, restoreBowEquipment, stance, updateSpreadGroup, updateRangedShot};
    run(actor, action, context, item, (unsigned)&actions);
}

void switchEquipmentSet(Actor *actor) { run(actor, HostEquipMotion, 158); }
void swapEquipmentModel(Actor *actor) { run(actor, HostEquipMotion, 113); }
void changeEquipmentAction(Actor *actor) {
    struct {
        ActorAnimation *animations[3][2];
        ActionBlend *blends[3][2];
        ActorAnimation **others[2];
        ActionBlend **otherBlends[2];
        ActorAction motions[2], bows[2];
        NativeHealthQueue health;
    } loadout{{{rikimaruAnimations, rikimaruAlternateAnimations},
               {ayameAnimations, ayameAlternateAnimations},
               {tesshuAnimations, tesshuAlternateAnimations}},
              {{rikimaruBlends, rikimaruAlternateBlends},
               {ayameBlends, ayameAlternateBlends},
               {tesshuBlends, tesshuAlternateBlends}},
              {equipmentAnimations, alternateEquipmentAnimations},
              {equipmentBlends, alternateEquipmentBlends},
              {switchEquipmentSet, swapEquipmentModel}, {useBow, useLowBow}, {}};
    run(actor, HostChangeEquipment, 0, (unsigned)&loadout);
}

static_assert(__builtin_offsetof(Actor, strengthTime) == 904);
static_assert(__builtin_offsetof(Actor, goldTime) == 1242);
static void consumeItem(Actor *actor, int item) {
    NativeHealthQueue queue;
    throwItem(actor, item, 0, HostUseRecovery, (unsigned)&queue);
}
int isSecondStageEvent() { return stageEventIndex == 2; }
void useDisguise(Actor *actor) { throwItem(actor, 20, 0, HostUseScroll, (unsigned)stageEventIndex); }
void useCamouflageScroll(Actor *actor) { throwItem(actor, 17, 0, HostUseScroll); }
void useKaryuScroll(Actor *actor) { throwItem(actor, 15, 0, HostUseScroll); }
void useHealingPotion(Actor *actor) { consumeItem(actor, 3); }
void useAntidote(Actor *actor) { consumeItem(actor, 4); }
void useStrengthPotion(Actor *actor) { consumeItem(actor, 14); }
void useLongevityPotion(Actor *actor) { consumeItem(actor, 58); }
void useEgg(Actor *actor) { consumeItem(actor, 46); }
void useRiceBall(Actor *actor) { consumeItem(actor, 48); }
void useCaltrop(Actor *actor) { throwItem(actor, 8, 0, HostSelectHandItem); }
void useGrenade(Actor *actor) { throwItem(actor, 9, 0, HostSelectHandItem); }
void useMine(Actor *actor) { throwItem(actor, 10, 0, HostSelectHandItem); }
void useSmokeBomb(Actor *actor) { throwItem(actor, 11, 0, HostSelectHandItem); }
void usePoisonedRice(Actor *actor) { throwItem(actor, 12, 0, HostSelectHandItem); }
void useColoredRice(Actor *actor) { throwItem(actor, 13, 0, HostSelectHandItem); }
void useDogWhistle(Actor *actor) { throwItem(actor, 24, 0, HostSelectHandItem); }
void useTrap(Actor *actor) { throwItem(actor, 41, 0, HostSelectHandItem); }
void useFireworks(Actor *actor) { throwItem(actor, 42, 0, HostSelectHandItem); }
void useCharm(Actor *actor) { throwItem(actor, 43, 0, HostSelectHandItem); }
void usePowderBox(Actor *actor) { throwItem(actor, 50, 0, HostSelectHandItem); }
void useScroll51(Actor *actor) { throwItem(actor, 51, 0, HostSelectHandItem); }
void useFlashBomb(Actor *actor) { throwItem(actor, 59, 0, HostSelectHandItem); }
void useBambooGun(Actor *actor) { throwItem(actor, 26); }
void useSpreadShot(Actor *actor) { throwItem(actor, 23); }
void tossHandItem(Actor *actor) { throwItem(actor, 0, 0, HostTossHandItem); }
void throwHandItem(Actor *actor) { throwItem(actor, 0, 0, HostThrowHandItem); }
void useBlowpipe(Actor *actor) { throwItem(actor, 7); }
void useFireArrow(Actor *actor) { throwItem(actor, 18); }
void fireDart(Actor *actor) { throwItem(actor, 7, 1); }
void fireLowDart(Actor *actor) { throwItem(actor, 7, 2); }
void fireArrow(Actor *actor) { throwItem(actor, 18, 1); }
void fireLowArrow(Actor *actor) { throwItem(actor, 18, 2); }
void useBow(Actor *actor) { throwItem(actor, 33, 1); }
void useLowBow(Actor *actor) { throwItem(actor, 33, 2); }
void useIronSpike(Actor *actor) { throwItem(actor, 1); }
void useRetrievingHook(Actor *actor) { throwItem(actor, 2); }
void useShuriken(Actor *actor) { throwItem(actor, 5); }
void useNeedle(Actor *actor) { throwItem(actor, 6); }
void useMagazine(Actor *actor) { throwItem(actor, 25); }
void usePinwheel(Actor *actor) { throwItem(actor, 30); }
void retireHeldItem(Actor *actor) { request(HostRetireHeld, (unsigned)actor); }
void refundHeldItem(Actor *actor, int code) { restoreItem(code, &actor->bag); }
int hasActorAction(Actor *actor, int action) {
    return request(HostHasAction, (unsigned)actor, action, (unsigned)standByAction);
}
void resumeLowStance(Actor *actor) { request(HostResumeLow, (unsigned)actor); }
void resetAimView(Actor *actor) {
    unsigned id = actor->playerIndex;
    request(HostResetAim, (unsigned)actor, id < 2 ? (unsigned)playerCameras[id] : 0,
            id < 2 ? (unsigned)cameraControllers[id] : 0);
}

// The loading and equipment tasks choose a table by identity. Only the
// Rust matcher reads the sequences, directly from the user's executable.
float *alternateDirections[32], *standardDirections[32];
unsigned char *enemyPatterns[32];
void initDirections(DirectionHistory *history, float **patterns) {
    request(HostInitCommands, (unsigned)history, patterns == standardDirections ? 2 : 1);
}
void initActorInput(ActorInputHistory *history, unsigned char **) {
    request(HostInitCommands, (unsigned)history, 0);
}
float actorCameraHeading(Actor *actor) {
    return __builtin_bit_cast(float, request(HostCommandCamera, (unsigned)actor));
}
int readActorInput(Actor *actor, int) {
    return run(actor, HostDigitalCommand, heldButtons[0], recentButtons[0]);
}
int readDirectionInput(Actor *actor, int player) {
    return run(actor, HostDirectionCommand, __builtin_bit_cast(unsigned, stickHeading[player]), controlLocks);
}
int tryQueuedAttack58(Actor *actor) { return run(actor, HostQueuedCommand, 58); }
int tryQueuedAttack59(Actor *actor) { return run(actor, HostQueuedCommand, 59); }

static_assert(__builtin_offsetof(Actor, directions) == 1192);
static_assert(__builtin_offsetof(Actor, inputHistory) == 1664);
static_assert(sizeof(ActorInputHistory) == 80 && sizeof(DirectionHistory) == 256);

void resetActionState(Actor *actor) { run(actor, HostResetAction); }
static_assert(__builtin_offsetof(Actor, ripples) == 1744 && sizeof(IdleRipples) == 16);
static_assert(__builtin_offsetof(ActorType, voices) == 12);
void standByAction(Actor *actor) { run(actor, HostStandby); }
int tryDirectionalJump(Actor *actor) { return run(actor, HostDirectionalJump); }
int tryPatrolInput(Actor *actor) { return run(actor, HostPatrolInput); }
int tryAlertInput(Actor *actor) { return run(actor, HostAlertInput); }
int tryEnemyWalk(Actor *actor) { return run(actor, HostEnemyWalk); }
int tryNpc00Patrol(Actor *actor) { return tryEnemyWalk(actor); }
int tryNpc00Movement(Actor *actor) { return run(actor, HostNpcEscape); }
int tryNpc00Escape(Actor *actor) { return tryNpc00Movement(actor); }
int tryCivilianPatrol(Actor *actor) { return run(actor, HostCivilianPatrol); }
int tryCivilianEscape(Actor *actor) { return run(actor, HostCivilianEscape); }
int tryPatrolGesture(Actor *actor) { return run(actor, HostPatrolGesture); }
int tryAlertGesture(Actor *actor) { return run(actor, HostAlertGesture); }
int tryCivilianGesture(Actor *a) { return run(a, HostCivilianGesture); }
void walkNpc00(Actor *a) { run(a, HostCivilianWalk, 1); }
void runNpc00(Actor *a) { run(a, HostCivilianRun, 1); }
void walkCivilian(Actor *a) { run(a, HostCivilianWalk); }
void runCivilian(Actor *a) { run(a, HostCivilianRun); }
void turnNpc00Left(Actor *a) { run(a, HostCivilianTurn, 1, 1); }
void turnNpc00Right(Actor *a) { run(a, HostCivilianTurn, 1, 0); }
void turnCivilianLeft(Actor *a) { run(a, HostCivilianTurn, 0, 1); }
void turnCivilianRight(Actor *a) { run(a, HostCivilianTurn, 0, 0); }
void idleNpc00(Actor *a) { run(a, HostCivilianIdle, 1, 0); }
void alarmedNpc00(Actor *a) { run(a, HostCivilianIdle, 1, 1); }
void idleCivilian(Actor *a) { run(a, HostCivilianIdle, 0, 0); }
void alarmedCivilian(Actor *a) { run(a, HostCivilianIdle, 0, 1); }
int tryNpc00Alarm(Actor *actor) { return run(actor, HostCivilianAlarm); }
int tryCivilianRecovery(Actor *actor) { return run(actor, HostCivilianRecovery); }
void stopCivilian(Actor *actor) { run(actor, HostStopCivilian); }
void backAwayCivilian(Actor *actor) { run(actor, HostBackCivilian); }

void playerIdle(Actor *actor) { run(actor, HostPlayerIdle); }
void versusIdle(Actor *actor) { run(actor, HostVersusIdle); }
void movePlayerAction(Actor *actor) { run(actor, HostPlayerMove); }
void freeMovement(Actor *actor) { run(actor, HostPlayerFree); }
void lockedMovement(Actor *actor) { run(actor, HostPlayerLocked); }
void heldBlock(Actor *actor) { run(actor, HostPlayerBlock); }
void evadeAction(Actor *actor) { run(actor, HostPlayerEvade); }
void runIntoLeap(Actor *actor) { run(actor, HostPlayerDash); }
int tryModel43Input(Actor *actor, int locked) {
    return run(actor, locked ? HostFlightLock : HostFlightInput);
}

void crouchWalk(Actor *actor) { run(actor, HostCrouchWalk); }
void crouchIdle(Actor *actor) { run(actor, HostCrouchIdle); }
void enemyCrouchIdle(Actor *actor) { run(actor, HostCrouchGuard); }
void crouchForward(Actor *actor) { run(actor, HostCrouchForward); }
void crouchBack(Actor *actor) { run(actor, HostCrouchBack); }
void crouchLeft(Actor *actor) { run(actor, HostCrouchLeft); }
void crouchRight(Actor *actor) { run(actor, HostCrouchRight); }
void crouchFlip(Actor *actor) { run(actor, HostCrouchFlip); }
void directionalStepForward(Actor *actor) { run(actor, HostStepForward); }
void directionalStepBack(Actor *actor) { run(actor, HostStepBack); }
void directionalStepRight(Actor *actor) { run(actor, HostStepRight); }
void directionalStepLeft(Actor *actor) { run(actor, HostStepLeft); }
void directionalRun(Actor *actor) { run(actor, HostDirectionalRun); }
void turnBackward(Actor *actor) { run(actor, HostTurnBack); }
void turnCrouchingBack(Actor *actor) { run(actor, HostTurnLow); }
void walkBackward(Actor *actor) { run(actor, HostWalkBack); }
int tryStrideInput(Actor *actor) { return run(actor, HostDirectionalInput); }
void stepHeldDirection(Actor *actor, int clip, unsigned button, int blend) {
    run(actor, HostHeldStep, clip, button, blend);
}

int wantsAnimalCall(Actor *actor) { return run(actor, HostAnimalCall); }
void wallClingAction(Actor *actor) { run(actor, HostCoverAction); }

void crawlPassage(Actor *actor) {
    struct {
        TaskCallback crawl[2], stage[2];
        float *before, *after;
        int alert, level;
        unsigned split;
    } scene{{updatePassagePlayer, redrawPassagePlayer}, {updateStagePlayer, redrawStagePlayer},
            healthBeforeChange, healthAfterChange, stageActors.alertLevel, currentStage,
            gameFlags & SplitScreen};
    static_assert(sizeof(scene) == 36);
    run(actor, HostCrawl, (unsigned)&scene);
}

static_assert(__builtin_offsetof(ModelLighting, lastFrame) == 88);
static_assert(__builtin_offsetof(Actor, passage) == 1744 && sizeof(PassageMotion) == 56);
static_assert(__builtin_offsetof(Actor, blastDelay) == 1212);
static_assert(__builtin_offsetof(Actor, height) == 68);
static_assert(__builtin_offsetof(Actor, previousHealth) == 84);
static_assert(__builtin_offsetof(Actor, turnStep) == 864);
static_assert(__builtin_offsetof(Actor, viewHeading) == 1188);
static_assert(__builtin_offsetof(Actor, fadeTimer) == 908);
static_assert(__builtin_offsetof(Actor, usingCamouflage) == 1246);
static_assert(__builtin_offsetof(Actor, itemMotion.resumeState) == 1836);
static_assert(__builtin_offsetof(Actor, itemMotion.animation) == 1824);
static_assert(__builtin_offsetof(Actor, itemMotion.side) == 1814);

static int cover(Actor *actor, Service service, int check = 0) {
    auto *work = (CollisionWork *)spriteBuffer;
    struct {
        Vec4 center;
        int passage, stage;
        unsigned pal;
        int alert;
        int *index;
        float spacing;
    } world{{}, 0, currentStage, gameFlags & Timing50Hz, stageActors.alertLevel,
            &work->best[0].index, heightMapSpacing};
    static_assert(sizeof(world) == 40);
    world.passage = queryStageBox(&world.center);
    return request(service, (unsigned)actor, (unsigned)&world, check);
}
int checkStageAlignment(Actor *actor) { return cover(actor, HostAlignCover); }
int beginWallCling(Actor *actor, int check, float) { return cover(actor, HostEnterCover, check); }
int tryWallCling(Actor *actor, int check, float heading) {
    return beginWallCling(actor, check, heading);
}
static_assert(__builtin_offsetof(ActorType, radius) == 36);
static_assert(__builtin_offsetof(Actor, previousPosition) == 616);

static_assert(__builtin_offsetof(Actor, routeTarget) == 696);
static_assert(__builtin_offsetof(Actor, wall) == 1744 && sizeof(WallCling) == 60);
static_assert(__builtin_offsetof(Actor, wall.flipFrame) == 1748);
static_assert(__builtin_offsetof(Actor, wall.reverseViewFrame) == 1774);
static_assert(__builtin_offsetof(Actor, backward.turn) == 1752);
static_assert(__builtin_offsetof(Actor, stride) == 1744 && sizeof(PlayerStride) == 28);
static_assert(__builtin_offsetof(Actor, stride.aligned) == 1768);
static_assert(__builtin_offsetof(Actor, dodge.relative) == 1756);
static_assert(__builtin_offsetof(Actor, attack.readInput) == 1760);
static_assert(__builtin_offsetof(Actor, effectPhase) == 1375);
static_assert(__builtin_offsetof(Actor, grabGrace) == 1410);
static_assert(__builtin_offsetof(ActorType, walkSpeed) == 56);
static_assert(__builtin_offsetof(ActorType, strafeSpeed) == 76);
static_assert(__builtin_offsetof(PlayerCamera, flags) == 40);

static_assert(__builtin_offsetof(Actor, trapTime) == 1212);
void bs06Counter(Actor *actor) { run(actor, HostCharmCounterAction); }

static_assert(__builtin_offsetof(Actor, warp.point) == 1796);
static_assert(__builtin_offsetof(Actor, attack.nextWindow) == 1808 && __builtin_offsetof(Actor, attack.hitPlayer) == 1824);
void chooseBs06Chain(Actor *actor) { run(actor, HostSealChainChoice); }
void readBs06Guard(Actor *actor) { run(actor, HostSealGuardChoice); }
void bs06EnemyWarp(Actor *actor) { run(actor, HostSealWarp); }

static_assert(sizeof(AttackWindow) == 6 && __builtin_offsetof(Actor, attack.readInput) == 1760);
static_assert(__builtin_offsetof(Actor, warp.facing) == 1792);
static void sealAction(Actor *actor, Service service) {
    Vec4 direction;
    struct {
        ActorAction combo, alternate, delayed, read, guard, poll, next, negative, positive;
        ActorFrameEvent *landing, *fall;
        AttackWindow *windows;
        unsigned japanese;
    } hooks{bs06Combo, alternateCombo, bs06DelayedShot, readBs06Chain, readBs06GuardChain,
            pollChainButtons, readChainButtons, turnAttackNegative, turnAttackPositive,
            landingEvents, longFallEvents, bossWindows, releaseLanguage == Japanese};
    run(actor, service, 0, (unsigned)&direction, (unsigned)&hooks);
}
void selectBs06Combo(Actor *actor) { sealAction(actor, HostSealSelect); }
void bs06Combo(Actor *actor) { sealAction(actor, HostSealCombo); }
void readBs06Chain(Actor *actor) { sealAction(actor, HostSealNext); }
void readBs06GuardChain(Actor *actor) { sealAction(actor, HostSealGuardNext); }
void bs06Attack58(Actor *actor) { run(actor, HostSealSpread); }
void bs06DelayedShot(Actor *actor) { run(actor, HostSealDelay); }
void bs06Special(Actor *actor) { sealAction(actor, HostSealSpecial); }
void bs06AirAttack(Actor *actor) { sealAction(actor, HostSealAir); }
void bs06Warp(Actor *actor) { run(actor, HostSealMove); }

static_assert(__builtin_offsetof(Actor, attack.attackPhase) == 1826);
static_assert(__builtin_offsetof(Actor, attack.exitTurn) == 1816);
static void attackChain(Actor *actor, Service service) {
    run(actor, service, (unsigned)turnAttackNegative, (unsigned)turnAttackPositive);
}
void stepPlayerChain(Actor *actor) { attackChain(actor, HostPlayerChain); }
void stepEnemyChain(Actor *actor) { attackChain(actor, HostEnemyChain); }
void stepGuardChain(Actor *actor) { attackChain(actor, HostGuardChain); }
void stepAttackChain(Actor *actor) { attackChain(actor, HostAttackChain); }
void stepPlayerCombo(Actor *actor) { run(actor, HostPlayerCombo); }
void stepEnemyCombo(Actor *actor) { run(actor, HostEnemyCombo); }
void stepCombo(Actor *actor) { run(actor, HostAttackCombo); }

void bs00Warp(Actor *actor) { run(actor, HostMagicWarpAction); }
void bs00IceFan(Actor *actor) { run(actor, HostIceFanAction); }
void bs00Rocks(Actor *actor) { run(actor, HostRocksAction); }
void bs00Thunder(Actor *actor) { run(actor, HostThunderAction); }

void bs16Quake(Actor *actor) { run(actor, HostBs16Quake, 0, !!(gameFlags & SplitScreen)); }
void bs16GuardRush(Actor *actor) { run(actor, HostBs16Rush); }
void bs17Poison(Actor *actor) { run(actor, HostBs17Poison); }
void bs17Rush(Actor *actor) { run(actor, HostBs17Rush); }

static void bs16Third(Actor *actor) { run(actor, HostBs16Hit, (unsigned)&bossWindows[3], (unsigned)idleActor, 3); }
static void bs16Second(Actor *actor) { run(actor, HostBs16Hit, (unsigned)&bossWindows[3], (unsigned)bs16Third, 2); }
static void bs17Third(Actor *actor) { run(actor, HostBs17Hit, (unsigned)&bossWindows[5], (unsigned)idleActor, 3); }
static void bs17Second(Actor *actor) { run(actor, HostBs17Hit, (unsigned)&bossWindows[5], (unsigned)bs17Third, 2); }
static const ActorAction pairTurns[]{turnAttackNegative, turnAttackPositive};
void bs16Combo(Actor *actor) { run(actor, HostBs16Combo, (unsigned)&bossWindows[2], (unsigned)bs16Second, (unsigned)pairTurns); }
void bs17Combo(Actor *actor) { run(actor, HostBs17Combo, (unsigned)&bossWindows[4], (unsigned)bs17Second, (unsigned)pairTurns); }

static_assert(__builtin_offsetof(Actor, attack.impactTime) == 1820);
static_assert(__builtin_offsetof(Actor, impactTime) == 90);
void tesshuChargeAction(Actor *a) { run(a, HostTesshuCharge, (unsigned)(comboTracks+73),
    (unsigned)turnAttackNegative, (unsigned)turnAttackPositive); }
void tesshuAnimalCall(Actor *a) { run(a, HostTesshuCall); }
void enrageAction(Actor *a) { run(a, HostEnrage, (unsigned)(comboTracks+73)); }

static void heroAction(Actor *, Service);
void grappleFollowup(Actor *actor) {
    run(actor, HostFollowGrapple, 0, (unsigned)turnAimNegative, (unsigned)turnAimPositive);
}
void enemyAttack57(Actor *actor) { heroAction(actor, HostEnemyStrike57); }
void enemyAttack58(Actor *actor) { heroAction(actor, HostEnemyRise); }
void slidingStrike(Actor *actor) { heroAction(actor, HostSlidingStrike); }
void slidingStrikeWithWeapon5(Actor *actor) { heroAction(actor, HostWeaponSlide); }
void proneStrike(Actor *actor) { heroAction(actor, HostProneStrike); }
void playerAttack58(Actor *actor) { heroAction(actor, HostPlayerRise); }
void playerSpecial(Actor *actor) { heroAction(actor, HostPlayerSpecial); }
void alternateDoubleStrike(Actor *actor) { heroAction(actor, HostAlternateDouble); }
void alternateSingleStrike(Actor *actor) { heroAction(actor, HostAlternateSingle); }
void upperStraightCombo(Actor *actor) { heroAction(actor, HostUpperStraight); }
void tesshuSlidingStrike(Actor *actor) { heroAction(actor, HostTesshuSlide); }
void rikimaruCombo(Actor *actor) { heroAction(actor, HostRikimaruCombo); }
void alternateCombo(Actor *actor) { heroAction(actor, HostAlternateCombo); }
void rikimaruComboWithWeapon5(Actor *actor) { heroAction(actor, HostWeapon5Combo); }
void ayameCombo(Actor *actor) { heroAction(actor, HostAyameCombo); }
void tesshuCombo(Actor *actor) { heroAction(actor, HostTesshuCombo); }
void readRikimaruSecond(Actor *actor) { heroAction(actor, HostRikimaruSecond); }
void readRikimaruThird(Actor *actor) { heroAction(actor, HostRikimaruThird); }
void readRikimaruFinish(Actor *actor) { heroAction(actor, HostRikimaruFinish); }
void readAlternateSecond(Actor *actor) { heroAction(actor, HostAlternateSecond); }
void readWeapon5Second(Actor *actor) { heroAction(actor, HostWeapon5Second); }
void readWeapon5Third(Actor *actor) { heroAction(actor, HostWeapon5Third); }
void readAyameSecond(Actor *actor) { heroAction(actor, HostAyameSecond); }
void readAyameThird(Actor *actor) { heroAction(actor, HostAyameThird); }
void readAyameFourth(Actor *actor) { heroAction(actor, HostAyameFourth); }
void readAyameFinish(Actor *actor) { heroAction(actor, HostAyameFinish); }
void readTesshuSecond(Actor *actor) { heroAction(actor, HostTesshuSecond); }
void readTesshuFinish(Actor *actor) { heroAction(actor, HostTesshuFinish); }

static void heroAction(Actor *actor, Service service) {
    static const struct {
        ActorAction turns[2], poll, queued;
        ActorAction rikimaru[3], alternate, weapon[2], ayame[4], tesshu[2];
        AttackWindow *windows;
        ActorFrameEvent **scripts;
        unsigned short *layout;
        signed char *event;
        ActorAction grapple;
        ActorAnimation *fists;
        ActorAction combo, charge, upper;
    } hooks{
        {turnAttackNegative, turnAttackPositive}, pollChainAction, readQueuedChain,
        {readRikimaruSecond, readRikimaruThird, readRikimaruFinish}, readAlternateSecond,
        {readWeapon5Second, readWeapon5Third},
        {readAyameSecond, readAyameThird, readAyameFourth, readAyameFinish},
        {readTesshuSecond, readTesshuFinish}, chainWindows, comboTracks, &stageLayout, &stageEventIndex, grappleFollowup,
        tesshuAnimations, tesshuCombo, tesshuChargeAction, upperStraightCombo
    };
    run(actor, service, (unsigned)&hooks, releaseLanguage == Japanese, progress.flags[1]);
}

static void guardString(Actor *, Service, unsigned);
void bs08GuardCombo(Actor *a) { guardString(a, HostBs08GuardCombo, 0); }
void bs08GuardSecond(Actor *a) { guardString(a, HostBs08GuardCombo, 2); }
void bs08GuardThird(Actor *a) { guardString(a, HostBs08GuardCombo, 3); }
void basicGuardCombo(Actor *a) { guardString(a, HostBasicGuardCombo, 0); }
void guardSecond(Actor *a) { guardString(a, HostBasicGuardCombo, 2); }
void guardThird(Actor *a) { guardString(a, HostBasicGuardCombo, 3); }
void bs08Combo(Actor *a) { guardString(a, HostBs08Combo, 0); }
void bs08Second(Actor *a) { guardString(a, HostBs08Combo, 2); }
void bs08Third(Actor *a) { guardString(a, HostBs08Combo, 3); }
void bs21GuardCombo(Actor *a) { guardString(a, HostBs21GuardCombo, 0); }
void bs21GuardSecond(Actor *a) { guardString(a, HostBs21GuardCombo, 2); }
void bs21GuardThird(Actor *a) { guardString(a, HostBs21GuardCombo, 3); }
void bs21Combo(Actor *a) { guardString(a, HostBs21Combo, 0); }
void bs21Second(Actor *a) { guardString(a, HostBs21Combo, 2); }
void bs21Third(Actor *a) { guardString(a, HostBs21Combo, 3); }
void em02Type52Combo(Actor *a) { guardString(a, HostEm02Type52Combo, 0); }
void chooseEm02Type52Combo(Actor *a) { guardString(a, HostEm02Type52Combo, 1); }
void em02Type52Second(Actor *a) { guardString(a, HostEm02Type52Combo, 2); }
void em02Type52Third(Actor *a) { guardString(a, HostEm02Type52Combo, 3); }
void em02Type53Combo(Actor *a) { guardString(a, HostEm02Type53Combo, 0); }
void chooseEm02Type53Combo(Actor *a) { guardString(a, HostEm02Type53Combo, 1); }
void em02Type53Second(Actor *a) { guardString(a, HostEm02Type53Combo, 2); }
void em02Type53Third(Actor *a) { guardString(a, HostEm02Type53Combo, 3); }
void em04Type98Combo(Actor *a) { guardString(a, HostEm04Type98Combo, 0); }
void chooseEm04Type98Combo(Actor *a) { guardString(a, HostEm04Type98Combo, 1); }
void em04Type98Second(Actor *a) { guardString(a, HostEm04Type98Combo, 2); }
void em04Type98Third(Actor *a) { guardString(a, HostEm04Type98Combo, 3); }
void em04Type99Combo(Actor *a) { guardString(a, HostEm04Type99Combo, 0); }
void chooseEm04Type99Combo(Actor *a) { guardString(a, HostEm04Type99Combo, 1); }
void em04Type99Second(Actor *a) { guardString(a, HostEm04Type99Combo, 2); }
void em04Type99Third(Actor *a) { guardString(a, HostEm04Type99Combo, 3); }
void em07Combo(Actor *a) { guardString(a, HostEm07Combo, 0); }
void chooseEm07Combo(Actor *a) { guardString(a, HostEm07Combo, 1); }
void em07Second(Actor *a) { guardString(a, HostEm07Combo, 2); }
void em07Third(Actor *a) { guardString(a, HostEm07Combo, 3); }
void em29Combo(Actor *a) { guardString(a, HostEm29Combo, 0); }
void chooseEm29Combo(Actor *a) { guardString(a, HostEm29Combo, 1); }
void em29Second(Actor *a) { guardString(a, HostEm29Combo, 2); }
void em29Third(Actor *a) { guardString(a, HostEm29Combo, 3); }
void em30Combo(Actor *a) { guardString(a, HostEm30Combo, 0); }
void em30Second(Actor *a) { guardString(a, HostEm30Combo, 2); }
void em30Third(Actor *a) { guardString(a, HostEm30Combo, 3); }
void em03Combo(Actor *a) { guardString(a, HostEm03Combo, 0); }
void chooseEm03Combo(Actor *a) { guardString(a, HostEm03Combo, 1); }
void em03Second(Actor *a) { guardString(a, HostEm03Combo, 2); }
void em03Third(Actor *a) { guardString(a, HostEm03Combo, 3); }
void em28Combo(Actor *a) { guardString(a, HostEm28Combo, 0); }
void chooseEm28Combo(Actor *a) { guardString(a, HostEm28Combo, 1); }
void em28Second(Actor *a) { guardString(a, HostEm28Combo, 2); }
void em28Third(Actor *a) { guardString(a, HostEm28Combo, 3); }
void em28PlayerSecond(Actor *a) { guardString(a, HostEm28Combo, 5); }
void em28PlayerThird(Actor *a) { guardString(a, HostEm28Combo, 6); }
void em10Combo(Actor *a) { guardString(a, HostEm10Combo, 0); }
void chooseEm10Combo(Actor *a) { guardString(a, HostEm10Combo, 1); }
void em10SecondStrike(Actor *a) { guardString(a, HostEm10Combo, 2); }
void em10ThirdStrike(Actor *a) { guardString(a, HostEm10Combo, 3); }
void em10LungeEnd(Actor *a) { guardString(a, HostEm10Combo, 4); }
void em23GuardCombo(Actor *a) { guardString(a, HostEm23GuardCombo, 0); }
void em23GuardSecondStrike(Actor *a) { guardString(a, HostEm23GuardCombo, 2); }
void em23GuardThirdStrike(Actor *a) { guardString(a, HostEm23GuardCombo, 3); }
void em23GuardLungeEnd(Actor *a) { guardString(a, HostEm23GuardCombo, 4); }
void em23Combo(Actor *a) { guardString(a, HostEm23Combo, 0); }
void chooseEm23Combo(Actor *a) { guardString(a, HostEm23Combo, 1); }
void em23SecondStrike(Actor *a) { guardString(a, HostEm23Combo, 2); }
void em23ThirdStrike(Actor *a) { guardString(a, HostEm23Combo, 3); }
void em23LungeEnd(Actor *a) { guardString(a, HostEm23Combo, 4); }

static void guardString(Actor *actor, Service style, unsigned step) {
    static const ActorAction readers[][3]{
        {bs08GuardSecond, bs08GuardThird},
        {guardSecond, guardThird},
        {bs08Second, bs08Third},
        {bs21GuardSecond, bs21GuardThird},
        {bs21Second, bs21Third},
        {em02Type52Second, em02Type52Third},
        {em02Type53Second, em02Type53Third},
        {em04Type98Second, em04Type98Third},
        {em04Type99Second, em04Type99Third},
        {em07Second, em07Third},
        {em29Second, em29Third},
        {em30Second, em30Third},
        {em03Second, em03Third},
        {em28Second, em28Third},
        {em10SecondStrike, em10ThirdStrike, em10LungeEnd},
        {em23GuardSecondStrike, em23GuardThirdStrike, em23GuardLungeEnd},
        {em23SecondStrike, em23ThirdStrike, em23LungeEnd},
    };
    static_assert(sizeof(readers) / sizeof(*readers) == HostEm23Combo - HostBs08GuardCombo + 1);
    static const struct {
        ActorAction turns[2], pollButtons, readButtons, pollAction, readQueued, readPlayer, player28[2];
        AttackWindow *windows;
        ActorFrameEvent **tracks;
        const ActorAction (*inputs)[3];
    } hooks{
        {turnAttackNegative, turnAttackPositive}, pollChainButtons, readChainButtons,
        pollChainAction, readQueuedChain, readPlayerChainAction, {em28PlayerSecond, em28PlayerThird},
        chainWindows + 23, comboTracks + 42, readers
    };
    run(actor, style, step, (unsigned)&hooks, releaseLanguage == Japanese);
}

void chooseEm02Block(Actor *a) { run(a, HostEm02Block); }
void chooseEm10Block(Actor *a) { run(a, HostEm10Block); }
void chooseEm23Block(Actor *a) { run(a, HostEm23Block); }
void chooseEm11Block(Actor *a) { run(a, HostEm11Block); }
void chooseEm00Block(Actor *a) { run(a, HostEm00Block); }
void chooseEm05Block(Actor *a) { run(a, HostEm05Block); }
void chooseEm18Block(Actor *a) { run(a, HostEm18Block); }

void guardWallJump(Actor *a) { run(a, HostGuardWallJump, (unsigned)wallJumpEvents); }
void em02Special(Actor *a) { run(a, HostGuardSpecial, (unsigned)em02SpecialEvents); }
void em04Special(Actor *a) { run(a, HostGuardSpecial, (unsigned)em04SpecialEvents); }
void em23Special(Actor *a) {
    run(a, HostEm23Special, (unsigned)em23SpecialEvents,
        (unsigned)turnAttackNegative, (unsigned)turnAttackPositive);
}
void em23Attack58(Actor *a) { run(a, HostGuardRisingRush); }
void em23Attack59(Actor *a) { run(a, HostGuardSlide); }


void readDuelFollowup(Actor *actor) { run(actor, HostDuelFollowup); }
void readBs01Followup(Actor *actor) { run(actor, HostDuelFollowup); }
void chooseThreeHitChain(Actor *actor) { run(actor, HostChooseThreeHits); }
void choosePl20Chain(Actor *actor) { run(actor, HostChoosePl20); }
void choosePl01Chain(Actor *actor) { run(actor, HostChoosePl01); }
void chooseBs01Chain(Actor *actor) { run(actor, HostChooseBs01); }
void readBs01Guard(Actor *actor) { run(actor, HostBs01Guard); }
void clearBs11Input(Actor *actor) { run(actor, HostBs11Neutral); }
void readBs08Swings(Actor *actor) { run(actor, HostSwing117); }
void readBs10Swings(Actor *actor) { run(actor, HostSwing117); }
void readEm08Swings(Actor *actor) { run(actor, HostSwing118); }
static void duelCombo(Actor *actor, Service service) {
    unsigned context[]{(unsigned)turnAttackNegative, (unsigned)turnAttackPositive,
                       (unsigned)(chainWindows + 89), (unsigned)pl20Finisher};
    run(actor, service, (unsigned)context);
}
void pl20DuelCombo(Actor *actor) { duelCombo(actor, HostPl20Combo); }
void pl01DuelCombo(Actor *actor) { duelCombo(actor, HostPl01Combo); }
void pl02DuelCombo(Actor *actor) { duelCombo(actor, HostPl02Combo); }

static void bossChain(Actor *, Service);
void chooseBs02Chain(Actor *a) { bossChain(a, HostChooseBs02Chain); }
void readBs02Guard(Actor *a) { bossChain(a, HostReadBs02Guard); }
void bs01Second(Actor *a) { bossChain(a, HostBs01Second); }
void bs01Third(Actor *a) { bossChain(a, HostBs01Third); }
void bs01Fourth(Actor *a) { bossChain(a, HostBs01Fourth); }
void bs01Fifth(Actor *a) { bossChain(a, HostBs01Fifth); }
void bs01Sixth(Actor *a) { bossChain(a, HostBs01Sixth); }
void bs02GuardFinish(Actor *a) { bossChain(a, HostBs02GuardFinish); }
void bs02GuardSlide(Actor *a) { bossChain(a, HostBs02GuardSlide); }
void bs02GuardThird(Actor *a) { bossChain(a, HostBs02GuardThird); }
void bs02GuardSecond(Actor *a) { bossChain(a, HostBs02GuardSecond); }
void bs02Third(Actor *a) { bossChain(a, HostBs02Third); }
void bs02FinishChain(Actor *a) { bossChain(a, HostBs02FinishChain); }
void bs02SlideChain(Actor *a) { bossChain(a, HostBs02SlideChain); }
void bs02AfterForward(Actor *a) { bossChain(a, HostBs02AfterForward); }
void bs02RepeatForward(Actor *a) { bossChain(a, HostBs02RepeatForward); }
void bs02AfterOpening(Actor *a) { bossChain(a, HostBs02AfterOpening); }
void bs02SlideFinish(Actor *a) { bossChain(a, HostBs02SlideFinish); }
void bs02RepeatSlide(Actor *a) { bossChain(a, HostBs02RepeatSlide); }
void readBs05GuardChain(Actor *a) { bossChain(a, HostReadBs05GuardChain); }
void readBs05Chain(Actor *a) { bossChain(a, HostReadBs05Chain); }
void bs01Combo(Actor *a) { bossChain(a, HostBs01Combo); }
void bs02Combo(Actor *a) { bossChain(a, HostBs02Combo); }
void bs02GuardCombo(Actor *a) { bossChain(a, HostBs02GuardCombo); }
void bs02Attack58(Actor *a) { bossChain(a, HostBs02Attack58); }
void bs05Combo(Actor *a) { bossChain(a, HostBs05Combo); }
void bs05GuardCombo(Actor *a) { bossChain(a, HostBs05GuardCombo); }
void bs01DirectionalAttack(Actor *a) { bossChain(a, HostBs01DirectionalAttack); }
void bs01Rush(Actor *a) { bossChain(a, HostBs01Rush); }
void bs05Strike(Actor *a) { bossChain(a, HostBs05Strike); }
void bs05Rush(Actor *a) { bossChain(a, HostBs05Rush); }
void bs05AlternateAttack(Actor *a) { bossChain(a, HostBs05AlternateAttack); }
void bs02Special(Actor *a) { bossChain(a, HostBs02Special); }

static void bossChain(Actor *a, Service service) {
    static const struct {
        ActorAction turns[2], pollAction, readers[19];
        AttackWindow *windows;
        ActorFrameEvent **bs02, *bs01[2];
    } hooks{
        {turnAttackNegative, turnAttackPositive}, pollChainAction,
        {bs01Second, bs01Third, bs01Fourth, bs01Fifth,
         bs01Sixth, bs02GuardFinish, bs02GuardSlide, bs02GuardThird,
         bs02GuardSecond, bs02Third, bs02FinishChain, bs02SlideChain,
         bs02AfterForward, bs02RepeatForward, bs02AfterOpening, bs02SlideFinish,
         bs02RepeatSlide, readBs05GuardChain, readBs05Chain},
        chainWindows + 70,
        bs02Events, {bs01DirectionalEvents, bs01RushEvents}
    };
    run(a, service, 0, (unsigned)&hooks, releaseLanguage == Japanese);
}

static void heavyAttack(Actor *, Service);
void readBs03Guard(Actor *a) { heavyAttack(a, HostReadBs03Guard); }
void playFourAttackEvents(Actor *a) { heavyAttack(a, HostPlayFourAttackEvents); }
void bs03Special(Actor *a) { heavyAttack(a, HostBs03Special); }
void bs03Strike(Actor *a) { heavyAttack(a, HostBs03Strike); }
void bs03Attack57(Actor *a) { heavyAttack(a, HostBs03Attack57); }
void bs03Attack58(Actor *a) { heavyAttack(a, HostBs03Attack58); }
void bs03Attack59(Actor *a) { heavyAttack(a, HostBs03Attack59); }
void bs04Strike(Actor *a) { heavyAttack(a, HostBs04Strike); }
void selectBs04Attack(Actor *a) { heavyAttack(a, HostSelectBs04Attack); }
void bs04Volley(Actor *a) { heavyAttack(a, HostBs04Volley); }
void bs04Charge(Actor *a) { heavyAttack(a, HostBs04Charge); }
void bs04Whirl(Actor *a) { heavyAttack(a, HostBs04Whirl); }

static void heavyAttack(Actor *a, Service service) {
    static AttackWindow single{};
    const struct {
        ActorAction turns[2], volley, strike;
        ActorFrameEvent *attack58;
        AttackWindow *window;
        int final;
        unsigned codes;
        unsigned short gauge[2];
        WeaponMaster *wind;
    } hooks{
        {turnAttackNegative, turnAttackPositive}, bs04Volley, bs04Strike,
        bs03Attack58Events, &single, inStage9FinalPhase(a), inputCodes,
        {missionStats[0].stealthGauge, missionStats[1].stealthGauge}, weaponMaster
    };
    run(a, service, 0, (unsigned)&hooks, releaseLanguage == Japanese);
}

void bs03Grab(Actor *a) { held(a, HostBs03Grab); }
void bs04Grab(Actor *a) { held(a, HostBs04Grab); }
void bs03Capture(Actor *a) { held(a, HostBs03Capture, (unsigned)bs03CaptureEvents); }
void bs05Capture(Actor *a) { held(a, HostBs05Capture); }
void bs03Held(Actor *a) { held(a, HostBs03Held); }
void bs04Held(Actor *a) { held(a, HostBs04Held); }
void bs03CaptureVictim(Actor *a) { held(a, HostBs03CaptureVictim); }
void bs05CaptureVictim(Actor *a) { held(a, HostBs05CaptureVictim); }
void bs05CaptureHit(Actor *a, unsigned *value) { held(a, HostBs05CaptureHit, *value); }

void bs00Grab(Actor *a) { held(a, HostBs00Grab); }
void bs16Grab(Actor *a) { held(a, HostBs16Grab); }
void bs17Grab(Actor *a) { held(a, HostBs17Grab); }
void bs17Capture(Actor *a) { held(a, HostBs17Capture); }
void em15Grab(Actor *a) { held(a, HostEm15Grab); }
void bs00Held(Actor *a) { held(a, HostBs00Held); }
void bs16Held(Actor *a) { held(a, HostBs16Held); }
void bs17Held(Actor *a) { held(a, HostBs17Held); }
void bs17CaptureVictim(Actor *a) { held(a, HostBs17CaptureVictim); }
void em15Held(Actor *a) { held(a, HostEm15Held, (unsigned)em15DropEvents); }
void damageScenePlayer(Actor *a, unsigned *value) { held(a, HostDamageScenePlayer, *value); }
void damageShotSubject(Actor *a, unsigned *value) { held(a, HostDamageShotSubject, *value); }

void bs08Grab(Actor *a) { run(a, HostBs08Grab); }
void bs08DirectionalAttack(Actor *a) { run(a, HostBs08DirectionalAttack); }
void bs08Attack59(Actor *a) { run(a, HostBs08Attack59); }
void bs08Special(Actor *a) { run(a, HostBs08Special); }
void bs08ItemStance(Actor *a) {
    struct {
        PlayerCamera *view;
        unsigned *locks;
        ActorType *alternate;
        int split, layout, music;
    } scene{playerCameras[0], &controlLocks, actorTypes[34],
            int(gameFlags & SplitScreen), stageLayout, gameSave.data.musicVolume};
    run(a, HostBs08ItemStance, 0, (unsigned)&scene);
}

static_assert(__builtin_offsetof(Actor, attackBody) == 952 && __builtin_offsetof(Actor, behaviorTimer) == 1280);
static void strikeAction(Actor *a, Service service, unsigned context = 0) {
    struct {
        int final;
        unsigned codes;
        unsigned short gauge[2];
    } hooks{inStage9FinalPhase(a), inputCodes, {missionStats[0].stealthGauge, missionStats[1].stealthGauge}};
    run(a, service, 0, (unsigned)&hooks, context);
}
void weaponWaveAction(Actor *a) { run(a, HostBs05Wave); }
void launchWeaponWave(Actor *a, int) {
    auto *pulse = (AttackPulse *)request(HostStartWeaponWave, (unsigned)a, (unsigned)updateWeaponWave,
                                        gameFlags & Timing50Hz);
    if (pulse) registerActor(pulse);
}
void updateWeaponWave(void *data) {
    unsigned action = request(HostStepWeaponWave, (unsigned)data, stageSignals & EndStage);
    if (action) unregisterActor((AttackPulse *)data);
    if (action == 2) destroyTask((Task *)data);
}

void bs10Gatotu(Actor *a) { strikeAction(a, HostBs10Gatotu); }
void bs10Attack59(Actor *a) { run(a, HostBs10Attack59, (unsigned)bs03Events[7]); }
void bs10Bow(Actor *a) { run(a, HostBs10Bow, 0, (unsigned)restoreBs10Bow); }

void bs11Throw(Actor *a) { held(a, HostBs11Throw); }
void bs11Thrown(Actor *a) { held(a, HostBs11Thrown); }
void bs11Grab(Actor *a) { held(a, HostBs11Grab); }
void bs11Held(Actor *a) { held(a, HostBs11Held); }
void bs11Combo(Actor *a) { run(a, HostBs11Combo); }
void bs11DirectionalAttack(Actor *a) { run(a, HostBs11DirectionalAttack); }
void bs11Attack58(Actor *a) { run(a, HostBs11Attack58); }
void bs11BloodAttack(Actor *a) { run(a, HostBs11BloodAttack); }
void createBloodPulse(Actor *a) {
    auto *pulse = (AttackPulse *)request(HostStartBloodPulse, (unsigned)a, (unsigned)updateBloodPulse,
                                        displayFlags, (unsigned)modelResources);
    if (pulse) registerActor(pulse);
}
void updateBloodPulse(void *data) {
    unsigned action = request(HostStepBloodPulse, (unsigned)data, stageSignals & EndStage, gameFlags & Timing50Hz);
    if (action) unregisterActor((AttackPulse *)data);
    if (action == 2) destroyTask((Task *)data);
}

void readBs19Guard(Actor *a) { run(a, HostReadBs19Guard); }
void bs13Special(Actor *a) { run(a, HostBs13Special); }
void bs13Combo(Actor *a) { run(a, HostBs13Combo); }
void bs19Slide(Actor *a) { run(a, HostBs19Slide); }
void bs19Attack58(Actor *a) { run(a, HostBs19Attack58, 0, (unsigned)turnAttackNegative, (unsigned)turnAttackPositive); }
void bs19Attack59(Actor *a) { run(a, HostBs19Attack59); }
void bs19Combo(Actor *a) {
    unsigned hooks[]{(unsigned)pollChainButtons, (unsigned)&chainWindows[78]};
    run(a, HostBs19Combo, (unsigned)hooks, (unsigned)turnAttackNegative, (unsigned)turnAttackPositive);
}

void bs13Grab(Actor *a) { held(a, HostBs13Grab, (unsigned)bs13GrabEvents); }
void bs19Grab(Actor *a) { held(a, HostBs19Grab, (unsigned)bs19GrabEvents); }
void bs13Held(Actor *a) { held(a, HostBs13Held); }
void bs19Held(Actor *a) { held(a, HostBs19Held); }
void bs19ArmCapture(Actor *a) { held(a, HostBs19ArmCapture); }
void bs19ArmVictim(Actor *a) { held(a, HostBs19ArmVictim); }

static void bs02Action(Actor *actor, Service service) {
    DamageScene damage;
    NativeHealthQueue health;
    unsigned context[]{(unsigned)&damage, (unsigned)landFrontHit, (unsigned)bs02Impact,
                       vibrationEnabled(0), vibrationEnabled(1),
                       (unsigned)&((CollisionWork *)spriteBuffer)->best[0].index};
    run(actor, service, 0, (unsigned)context, (unsigned)&health);
}
void bs02Grab(Actor *a) { bs02Action(a, HostBs02Grab); }
void bs02Held(Actor *a) { bs02Action(a, HostBs02Held); }
void bs02Throw(Actor *a) { bs02Action(a, HostBs02Throw); }
void bs02Thrown(Actor *a) { bs02Action(a, HostBs02Thrown); }
void bs02HeavyAttack(Actor *a) { bs02Action(a, HostBs02HeavyAttack); }
void bs02Capture(Actor *a) { bs02Action(a, HostBs02Capture); }
void bs02CaptureVictim(Actor *a) { bs02Action(a, HostBs02CaptureVictim); }

void bs01Grab(Actor *a) { held(a, HostBs01Grab); }
void bs01Throw(Actor *a) { held(a, HostBs01Throw); }
void bs01Capture(Actor *a) { held(a, HostBs01Capture); }
void bs01Held(Actor *a) { held(a, HostBs01Held); }
void bs01Thrown(Actor *a) { held(a, HostBs01Thrown); }
void bs01CaptureVictim(Actor *a) { held(a, HostBs01CaptureVictim); }
void bs01CaptureHit(Actor *a) { held(a, HostBs01CaptureHit); }

static void bs18Chain(Actor *actor, Service service, ActorAction input, AttackWindow *window) {
    unsigned chain[]{(unsigned)input, (unsigned)window};
    run(actor, service, (unsigned)chain, (unsigned)turnAttackNegative, (unsigned)turnAttackPositive);
}
void bs18Combo(Actor *a) { bs18Chain(a, HostBs18Combo, pollChainButtons, &chainWindows[79]); }
void bs18Attack59(Actor *a) { bs18Chain(a, HostBs18Attack59, readChainButtons, &chainWindows[80]); }
void readBs18Guard(Actor *a) { run(a, HostReadBs18Guard); }
void bs18Special(Actor *a) { run(a, HostBs18Special, (unsigned)bs18BlankSound); }
void bs18Volley(Actor *a) { run(a, HostBs18Volley, (unsigned)bs18BlankSound); }
void bs18Attack58(Actor *a) { run(a, HostBs18Attack58, (unsigned)bs18BlankSound); }
void bs18SingleShot(Actor *a) { run(a, HostBs18SingleShot, (unsigned)bs18BlankSound); }
void bs18WireThrow(Actor *a) { run(a, HostBs18WireThrow); }
void bs18WireVictim(Actor *a) { run(a, HostBs18WireVictim, (unsigned)bs18WireEvents); }
void bs18Grab(Actor *a) { run(a, HostBs18Grab); }
void bs18Held(Actor *a) { held(a, HostBs18Held); }

static void bs22Chain(Actor *, Service, unsigned);
void bs22GuardSecond(Actor *a) { bs22Chain(a, HostBs22GuardInput, 0); }
void bs22GuardAfterBack(Actor *a) { bs22Chain(a, HostBs22GuardInput, 1); }
void bs22GuardAfterRepeat(Actor *a) { bs22Chain(a, HostBs22GuardInput, 2); }
void bs22GuardRepeatInput(Actor *a) { bs22Chain(a, HostBs22GuardInput, 3); }
void bs22GuardFinish(Actor *a) { bs22Chain(a, HostBs22GuardInput, 4); }
void bs22GuardThird(Actor *a) { bs22Chain(a, HostBs22GuardInput, 5); }
void bs22GuardFourth(Actor *a) { bs22Chain(a, HostBs22GuardInput, 6); }
void bs22GuardFifth(Actor *a) { bs22Chain(a, HostBs22GuardInput, 7); }
void bs22Second(Actor *a) { bs22Chain(a, HostBs22Input, 0); }
void bs22AfterBack(Actor *a) { bs22Chain(a, HostBs22Input, 1); }
void bs22AfterRepeat(Actor *a) { bs22Chain(a, HostBs22Input, 2); }
void bs22RepeatInput(Actor *a) { bs22Chain(a, HostBs22Input, 3); }
void bs22Finish(Actor *a) { bs22Chain(a, HostBs22Input, 4); }
void bs22Third(Actor *a) { bs22Chain(a, HostBs22Input, 5); }
void bs22Fourth(Actor *a) { bs22Chain(a, HostBs22Input, 6); }
void bs22Fifth(Actor *a) { bs22Chain(a, HostBs22Input, 7); }

static void bs22Chain(Actor *actor, Service service, unsigned step) {
    static const struct {
        ActorAction turns[2], poll, inputs[2][8];
        AttackWindow *windows;
        ActorFrameEvent **tracks;
    } hooks{
        {turnAttackNegative, turnAttackPositive}, pollChainAction,
        {{bs22GuardSecond, bs22GuardAfterBack, bs22GuardAfterRepeat, bs22GuardRepeatInput,
          bs22GuardFinish, bs22GuardThird, bs22GuardFourth, bs22GuardFifth},
         {bs22Second, bs22AfterBack, bs22AfterRepeat, bs22RepeatInput,
          bs22Finish, bs22Third, bs22Fourth, bs22Fifth}},
        chainWindows + 81, bs22Type105Events + 8
    };
    run(actor, service, step, (unsigned)&hooks, releaseLanguage == Japanese);
}
void bs22GuardCombo(Actor *a) { bs22Chain(a, HostBs22GuardCombo, 0); }
void bs22Combo(Actor *a) { bs22Chain(a, HostBs22Combo, 0); }
void bs22Attack59(Actor *a) { run(a, HostBs22Attack59); }
void bs22Attack58(Actor *a) { run(a, HostBs22Attack58, (unsigned)bs22Windup, (unsigned)bs22Release); }

void bs21Charge(Actor *a) { run(a, HostBs21Charge); }
void bs21Attack58(Actor *a) { run(a, HostBs21Attack58, (unsigned)bs21Attack58Events); }
void bs21Attack59(Actor *a) { run(a, HostBs21Attack59); }
void bs21Grab(Actor *a) { run(a, HostBs21Grab); }
void bs21Held(Actor *a) { run(a, HostBs21Held); }
void bs21Capture(Actor *a) { run(a, HostBs21Capture); }
void bs21CaptureVictim(Actor *a) { held(a, HostBs21CaptureVictim); }
void chooseBs21Chain(Actor *a) { run(a, HostChooseBs21Chain); }
void chooseBs22Chain(Actor *a) { run(a, HostChooseBs22Chain); }

void em04CaptureHit(Actor *actor, unsigned *value) { held(actor, HostEm04CaptureHit, *value); }
void em04Capture(Actor *actor) { run(actor, HostEm04Capture); }
void em04CaptureVictim(Actor *actor) { run(actor, HostEm04CaptureVictim); }
void em05Slide(Actor *actor) { run(actor, HostEm05Slide); }
void em05Grab(Actor *actor) { held(actor, HostEm05Grab); }
void em05Held(Actor *actor) { run(actor, HostEm05Held); }
void em04Rush(Actor *actor) { run(actor, HostEm04Rush); }

static void guardDefeat(Actor *actor, Service service) {
    NativeItemFactory factory;
    unsigned context[]{(unsigned)&factory, (unsigned)(comboTracks + 59)};
    held(actor, service, (unsigned)context);
}
void em04BlastRush(Actor *actor) { guardDefeat(actor, HostEm04BlastRush); }
void guardSelfHit(Actor *actor) { guardDefeat(actor, HostGuardSelfHit); }
void guardItemDefeat(Actor *actor) { guardDefeat(actor, HostGuardItemDefeat); }
void guardBlastDefeat(Actor *actor) { guardDefeat(actor, HostGuardBlastDefeat); }

void em06Back(Actor *a) { run(a, HostEm06Back); }
void em06Attack(Actor *a) { run(a, HostEm06Attack, (unsigned)em06AttackEvents); }
void em06AlertStance(Actor *a) { run(a, HostEm06AlertStance); }
void em06PatrolStance(Actor *a) { run(a, HostEm06PatrolStance); }
void em06TurnLeft(Actor *a) { run(a, HostEm06TurnLeft); }
void em06TurnRight(Actor *a) { run(a, HostEm06TurnRight); }
void em06Walk(Actor *a) { run(a, HostEm06Walk); }
void em06Run(Actor *a) { run(a, HostEm06Run); }
void em12AlertStance(Actor *a) { run(a, HostEm12AlertStance); }
void em12PatrolStance(Actor *a) { run(a, HostEm12PatrolStance); }
void em12TurnLeft(Actor *a) { run(a, HostEm12TurnLeft); }
void em12TurnRight(Actor *a) { run(a, HostEm12TurnRight); }
void em12Walk(Actor *a) { run(a, HostEm12Walk); }
void em12Run(Actor *a) { run(a, HostEm12Run); }

static_assert(__builtin_offsetof(Actor, impact.holdCycles) == 1782);
static_assert(__builtin_offsetof(Actor, impact.escapePresses) == 1804);
void em12Leap(Actor *a) { strikeAction(a, HostEm12Leap); }
void em12Type68Leap(Actor *a) { strikeAction(a, HostEm12Leap); }
static_assert(__builtin_offsetof(Actor, ceilingDropHeight)==1800 && __builtin_offsetof(Actor, warningPhase)==1806);
static_assert(__builtin_offsetof(Actor, stickAxes)==840 && __builtin_offsetof(Actor, ceilingCost)==1212);
static_assert(sizeof(ClashWatch)==36 && __builtin_offsetof(Actor, clash.opponent)==1744);
void watchClash(void *data) { request(HostWatchClash, (unsigned)data, stageSignals & EndStage); }
static_assert(__builtin_offsetof(Actor, cord) == 1392 && sizeof(Kumihimo) == 88);
void trappedAction(Actor *a) { run(a, HostTrapped); }
void rikimaruMindControl(Actor *a) { run(a, HostMindControl); }
void ayameMindControl(Actor *a) { run(a, HostMindControl, 1); }
void cordAttack(Actor *a) { run(a, HostCordAttack, (unsigned)updateAngledCord); }
void caughtByCord(Actor *a) {
    DamageScene damage;
    NativeHealthQueue queue;
    run(a, HostCordVictim, (unsigned)updateVerticalCord, (unsigned)&damage, (unsigned)&queue);
}

void bladeClashAction(Actor *actor) {
    run(actor, HostBladeClash, (unsigned)leadBladeClash, (unsigned)followBladeClash, (unsigned)watchClash);
}
void leadBladeClash(Actor *actor) { run(actor, HostLeadClash, 0, 0, (unsigned)watchClash); }
void followBladeClash(Actor *actor) { run(actor, HostFollowClash); }

void ceilingCling(Actor *actor) {
    unsigned context[] = {vibrationEnabled(actor->playerIndex), (unsigned)gameSave.data.difficulty, (unsigned)advanceFall};
    run(actor, HostCeilingCling, (unsigned)landingEvents, (unsigned)longFallEvents, (unsigned)context);
}
void feignDeath(Actor *actor) {
    DamageScene damage;
    run(actor, HostFeignDeath, (unsigned)&damage, (unsigned)healthBeforeChange, (unsigned)healthAfterChange);
}
void eatBaitAction(Actor *actor) { run(actor, HostActorEatBait, (unsigned)itemDefinitions); }
static_assert(__builtin_offsetof(Actor, baitTiming)==1744);
static_assert(__builtin_offsetof(Actor, effectDelay)==902);
int checkActorEffect(Actor *actor) {
    return request(HostCheckActorEffect, (unsigned)actor, missionFlags, gameFlags);
}
static void damageEffect(Actor *actor, Service service) {
    DamageScene damage;
    damage.flags = 48;
    NativeHealthQueue health;
    unsigned context[] = {(unsigned)&damage, (unsigned)&health, (unsigned)playerStatus};
    run(actor, service, (unsigned)landFromHit, (unsigned)moveLaunchedActor, (unsigned)context);
}
void timedDamageAction(Actor *actor) { damageEffect(actor, HostTimedDamage); }
void sourcedDamageAction(Actor *actor) { damageEffect(actor, HostSourcedDamage); }
void em12EatBait(Actor *a) { run(a, HostEm12EatBait, (unsigned)itemDefinitions); }
void em12Grab(Actor *a) { run(a, HostEm12Grab); }
void em12Held(Actor *a) { run(a, HostEm12Held); }
void em12Type68Grab(Actor *a) { held(a, HostEm12Type68Grab); }
void em12Type68Held(Actor *a) { run(a, HostEm12Type68Held); }
void em12GrabHit(Actor *a) { held(a, HostEm12GrabHit, 5); }

static_assert(__builtin_offsetof(Actor, jump.firePhase) == 1808);
void em08Flight(Actor *a) { run(a, HostEm08Flight, (unsigned)landingEvents); }
void em08Idle(Actor *a) { run(a, HostEm08Idle); }
void em08Grab(Actor *a) { held(a, HostEm08Grab); }
void em08Held(Actor *a) { run(a, HostEm08Held); }

void em08Whirl(Actor *a) { strikeAction(a, HostEm08Whirl); }
void em08Volley(Actor *a) { run(a, HostEm08Volley); }
void em08Throw(Actor *a) {
    NativeItemFactory factory;
    run(a, HostEm08Throw, 0, (unsigned)&factory);
}
void em08Pickup(Actor *a) { run(a, HostEm08Pickup, 0, (unsigned)extraItems, (unsigned)missionStats); }
void em08Slide(Actor *a) { run(a, HostEm08Slide); }
void em08Third(Actor *a) { run(a, HostEm08Hit, (unsigned)&chainWindows[88], (unsigned)idleActor, 3); }
void em08Second(Actor *a) { run(a, HostEm08Hit, (unsigned)&chainWindows[87], (unsigned)em08Third, 2); }

static void em08Attack(Actor *a, Service service) {
    unsigned hooks[]{(unsigned)&chainWindows[86], (unsigned)em08Second, (unsigned)em08Combo,
                     (unsigned)em08Volley, releaseLanguage == Japanese};
    run(a, service, (unsigned)hooks, (unsigned)turnAttackNegative, (unsigned)turnAttackPositive);
}
void em08Combo(Actor *a) { em08Attack(a, HostEm08Combo); }
void selectEm08Attack(Actor *a) { em08Attack(a, HostSelectEm08Attack); }

static_assert(__builtin_offsetof(Actor, attack.burstSize) == 1814);
static_assert(__builtin_offsetof(Actor, attackVariant) == 766);
void em11Melee(Actor *a) { run(a, HostEm11Melee); }
void em11Volley(Actor *a) { run(a, HostEm11Volley); }
void em11SingleShot(Actor *a) { run(a, HostEm11SingleShot); }
void em11Strike(Actor *a) { run(a, HostEm11Strike, 0, (unsigned)em11StrikeEvents); }
void em15Lunge(Actor *a) { run(a, HostEm15Lunge, 0, (unsigned)em15LungeEvents); }
void em15BackLunge(Actor *a) { run(a, HostEm15BackLunge, 0, (unsigned)em15LungeEvents); }
void em15LeftLunge(Actor *a) { run(a, HostEm15LeftLunge, 0, (unsigned)em15LungeEvents); }
void em15RightLunge(Actor *a) { run(a, HostEm15RightLunge, 0, (unsigned)em15LungeEvents); }
void em15Charge(Actor *a) { run(a, HostEm15Charge, 0, (unsigned)em15ChargeEvents); }
void em22DoubleStrike(Actor *a) { run(a, HostEm22DoubleStrike, 0, (unsigned)em22DoubleEvents); }
void em22Strike(Actor *a) { run(a, HostEm22Strike, 0, (unsigned)em22StrikeEvents); }
void em25SingleShot(Actor *a) { run(a, HostEm25SingleShot); }
void em25Burst(Actor *a) { run(a, HostEm25Burst); }
void em25Strike(Actor *a) { run(a, HostEm25Strike, 0, (unsigned)em25StrikeEvents); }

static_assert(__builtin_offsetof(Actor, holdTicks) == 1330);
static unsigned stickPress(Actor *a) { return a->playerIndex < 2 ? stickPressed[a->playerIndex] : 0; }
void em09Capture(Actor *a) {
    DamageScene damage;
    unsigned context[]{(unsigned)&damage, (unsigned)&stageActors.pairedAttackDelay};
    strikeAction(a, HostEm09Capture, (unsigned)context);
}
void em09Captured(Actor *a) { run(a, HostEm09Captured, (unsigned)&stageActors.pairedAttackDelay, stickPress(a)); }
void em22Grab(Actor *a) { run(a, HostEm22Grab); }
void em22Held(Actor *a) {
    DamageScene damage;
    unsigned context[]{(unsigned)&damage, (unsigned)moveLaunchedActor};
    run(a, HostEm22Held, (unsigned)thrownLandingEvents, stickPress(a), (unsigned)context);
}

static_assert(__builtin_offsetof(SikiTrail, point) == 72);
void em09Cast(Actor *a) { run(a, HostEm09Cast, (unsigned)updateEm09Cloud); }
void em09Trail(Actor *a) { run(a, HostEm09Trail, (unsigned)updateSikiTrail, (unsigned)drawSikiTrail); }
void updateEm09Cloud(void *data) {
    auto *cloud = (AttackPulse *)data;
    TaskCallback effects[]{updateEctoplasm, drawEctoplasm};
    auto action = request(HostStepEm09Cloud, (unsigned)cloud, stageSignals & EndStage,
                          gameFlags & Timing50Hz, (unsigned)effects);
    if (action) unregisterActor(cloud);
    if (action == 2) destroyTask(cloud);
}

void guardForwardStrike(Actor *a) { run(a, HostGuardForwardStrike); }
void guardTurnLeft(Actor *a) { run(a, HostGuardTurnLeft); }
void guardTurnRight(Actor *a) { run(a, HostGuardTurnRight); }
void guardBow(Actor *a) { run(a, HostGuardBow, (unsigned)weaponMaster, (unsigned)updateLooseEffect); }
void guardWalk(Actor *a) { run(a, HostGuardWalk); }
void guardRun(Actor *a) { run(a, HostGuardRun); }

static_assert(__builtin_offsetof(Actor, playerDistance) == 1304);
static_assert(__builtin_offsetof(StageActors, noisePosition) == 0x240);
static_assert(__builtin_offsetof(StageActors, noiseIndex) == 0x2d8);
static_assert(__builtin_offsetof(StageActors, noiseTime) == 0x2a0);
void guardIdleStance(Actor *a) { run(a, HostGuardIdleStance, (unsigned)&stageActors); }
void guardAlertStance(Actor *a) { run(a, HostGuardAlertStance, (unsigned)&stageActors); }
