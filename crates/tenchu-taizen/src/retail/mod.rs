//! Scalar port of the matching ULJS-00018 task routines.
//! Names and record layouts follow the source for side-by-side inspection.
#![allow(
    non_snake_case,
    non_upper_case_globals,
    unused,
    unreachable_code,
    clippy::all,
    clippy::pedantic
)]
use crate::Game;
mod actor;
pub(crate) mod data;
mod editor;
mod effects;
pub(crate) mod field;
mod include;
mod math;
mod menu;
mod mission;
mod render;
mod system;

impl Game {
    fn dispatch(&self, callback: i32, args: &[i32]) -> i32 {
        match callback {
            0x1284 => self.tickGameClock(args[0] as i32) as i32,
            0x17248 => {
                self.updateSentinel(args[0] as i32);
                0
            }
            0x172e4 => {
                self.updateScreenManager(args[0] as i32);
                0
            }
            0x176d0 => {
                self.startDebugScreen(args[0] as i32);
                0
            }
            0x17734 => {
                self.updateDebugScreen(args[0] as i32);
                0
            }
            0x177a0 => {
                self.startTitle(args[0] as i32);
                0
            }
            0x17808 => {
                self.updateTitle(args[0] as i32);
                0
            }
            0x18a70 => {
                self.updateTextureLoad(args[0] as i32);
                0
            }
            0x18c78 => {
                self.updateTextureGroup(args[0] as i32);
                0
            }
            0x250f8 => {
                self.updateEchoes(args[0] as i32);
                0
            }
            0x25480 => {
                self.readSoundBank(args[0] as i32);
                0
            }
            0x263a0 => {
                self.startVoiceLoop(args[0] as i32);
                0
            }
            0x26624 => {
                self.updateVoiceLoop(args[0] as i32);
                0
            }
            0x26a84 => self.cleanupVoiceLoop(args[0] as i32) as i32,
            0x3c2e4 => self.extraInRange(args[0] as i32) as i32,
            0x3c324 => self.extraOnLayer(args[0] as i32) as i32,
            0x3d38c => self.chunkInRange(args[0] as i32) as i32,
            0x3d3cc => self.chunkOnLayer(args[0] as i32) as i32,
            0x3d6a8 => self.detailInRange(args[0] as i32) as i32,
            0x3d6e8 => self.detailOnLayer(args[0] as i32) as i32,
            0x3e448 => self.objectInRange(args[0] as i32) as i32,
            0x3e488 => self.objectOnLayer(args[0] as i32) as i32,
            0x3eab8 => {
                self.loadMapStep(args[0] as i32);
                0
            }
            0x4474c => {
                self.startInitialSetup(args[0] as i32);
                0
            }
            0x447d0 => {
                self.updateInitialSetup(args[0] as i32);
                0
            }
            0x4d918 => {
                self.loadSceneEditor(args[0] as i32);
                0
            }
            0x4db84 => {
                self.updateSceneEditor(args[0] as i32);
                0
            }
            0x56df0 => {
                self.updateCutscene(args[0] as i32);
                0
            }
            0x5cbd0 => {
                self.updateNarration(args[0] as i32);
                0
            }
            0x5de30 => {
                self.updateEffectManager(args[0] as i32);
                0
            }
            0x5e1a8 => {
                self.resetEffectMatrix(args[0] as i32);
                0
            }
            0x5e204 => {
                self.updateEffectGroup(args[0] as i32);
                0
            }
            0x5e2fc => {
                self.drawEffectGroup(args[0] as i32);
                0
            }
            0x6876c => self.cleanupEffectTask(args[0] as i32) as i32,
            0x69644 => {
                self.updateBurning(args[0] as i32);
                0
            }
            0x6993c => {
                self.drawBurning(args[0] as i32);
                0
            }
            0x6aa98 => {
                self.startConstruction(args[0] as i32);
                0
            }
            0x6ab14 => {
                self.updateConstruction(args[0] as i32);
                0
            }
            0x6b770 => {
                self.startConstructionSetup(args[0] as i32);
                0
            }
            0x6b8f8 => {
                self.updateConstructionSetup(args[0] as i32);
                0
            }
            0x6fbd4 => {
                self.readConstructionMap(args[0] as i32);
                0
            }
            0x6fda8 => {
                self.startMapEditor(args[0] as i32);
                0
            }
            0x6fe10 => {
                self.loadMapEditor(args[0] as i32);
                0
            }
            0x703dc => {
                self.updateMapEditor(args[0] as i32);
                0
            }
            0x83134 => self.pauseTitle() as i32,
            0x831f0 => self.pauseNetStop() as i32,
            0x8328c => self.pauseRestart() as i32,
            0x8332c => self.pauseItemSelect() as i32,
            0x833c4 => self.pauseRestartCustom() as i32,
            0x83444 => self.pauseConstruction() as i32,
            0x834c4 => {
                self.updatePause(args[0] as i32);
                0
            }
            0x83bc4 => {
                self.drawPause(args[0] as i32);
                0
            }
            0x86850 => {
                self.readCharacterModel(args[0] as i32);
                0
            }
            0x86ec4 => self.cancelModelLoad(args[0] as i32) as i32,
            0x87450 => {
                self.startModelViewer(args[0] as i32);
                0
            }
            0x874b4 => {
                self.updateModelViewer(args[0] as i32);
                0
            }
            0x8ae40 => {
                self.sampleJointTranslation();
                0
            }
            0x8b100 => {
                self.initJointTranslation();
                0
            }
            0x8b3d8 => {
                self.sampleFixedJoint();
                0
            }
            0x8b40c => {
                self.initFixedJoint();
                0
            }
            0x8b458 => {
                self.sampleSecondJoint();
                0
            }
            0x8ba40 => {
                self.sampleRootJoint();
                0
            }
            0x8c028 => {
                self.sampleJointRotation();
                0
            }
            0x8c350 => {
                self.sampleJoint10();
                0
            }
            0x8c6cc => {
                self.sampleJoint11();
                0
            }
            0x8ca48 => {
                self.skipExtraJoint();
                0
            }
            0x8ca50 => {
                self.blendJointTranslation();
                0
            }
            0x8cbd8 => {
                self.blendFixedJoint();
                0
            }
            0x8cc0c => {
                self.blendSecondJoint();
                0
            }
            0x8cf50 => {
                self.blendRootJoint();
                0
            }
            0x8d294 => {
                self.blendJointRotation();
                0
            }
            0x8d444 => {
                self.blendJoint10();
                0
            }
            0x8d5fc => {
                self.blendJoint11();
                0
            }
            0x8d7b4 => {
                self.skipBlendExtra();
                0
            }
            0x90c58 => {
                self.startMissionGame(args[0] as i32);
                0
            }
            0x91074 => {
                self.updateMissionGame(args[0] as i32);
                0
            }
            0x91c1c => {
                self.updateChallengeGame(args[0] as i32);
                0
            }
            0x92570 => {
                self.updateCustomGame(args[0] as i32);
                0
            }
            0x92eb0 => {
                self.updateNetworkGame(args[0] as i32);
                0
            }
            0x93b10 => self.cleanupMissionGame(args[0] as i32) as i32,
            0x954d4 => {
                self.stopHudFrame(args[0] as i32);
                0
            }
            0x95518 => self.cleanupHudFrame(args[0] as i32) as i32,
            0x95588 => {
                self.updateHudFrame(args[0] as i32);
                0
            }
            0x95748 => {
                self.stopSensor(args[0] as i32);
                0
            }
            0x957c0 => self.cleanupSensor(args[0] as i32) as i32,
            0x95a38 => {
                self.updateSensor(args[0] as i32);
                0
            }
            0x95f08 => {
                self.drawSensor(args[0] as i32);
                0
            }
            0x964e8 => self.cleanupSensorFire(args[0] as i32) as i32,
            0x9651c => {
                self.stopSensorFire(args[0] as i32);
                0
            }
            0x96590 => {
                self.updateSensorFire(args[0] as i32);
                0
            }
            0x96c44 => {
                self.drawSensorFire(args[0] as i32);
                0
            }
            0x9717c => self.cleanupPlayerLife(args[0] as i32) as i32,
            0x971b4 => {
                self.stopPlayerLife(args[0] as i32);
                0
            }
            0x97228 => {
                self.updatePlayerLife(args[0] as i32);
                0
            }
            0x976c0 => {
                self.drawPlayerLife(args[0] as i32);
                0
            }
            0x97bb0 => {
                self.stopEnemyLife(args[0] as i32);
                0
            }
            0x97c24 => self.cleanupEnemyLife(args[0] as i32) as i32,
            0x97cc4 => {
                self.updateEnemyLife(args[0] as i32);
                0
            }
            0x98290 => {
                self.drawEnemyLife(args[0] as i32);
                0
            }
            0x989a4 => {
                self.stopLockGauge(args[0] as i32);
                0
            }
            0x98a1c => self.cleanupLockGauge(args[0] as i32) as i32,
            0x98ac0 => {
                self.updateLockGauge(args[0] as i32);
                0
            }
            0x98c1c => {
                self.drawLockGauge(args[0] as i32);
                0
            }
            0x9d83c => {
                self.fallingAttack(args[0] as i32);
                0
            }
            0x9dd4c => {
                self.wallJump(args[0] as i32);
                0
            }
            0x9e968 => {
                self.playerJump19(args[0] as i32);
                0
            }
            0x9ea24 => {
                self.playerJump20(args[0] as i32);
                0
            }
            0x9eae4 => {
                self.playerJump22(args[0] as i32);
                0
            }
            0x9eb4c => {
                self.fallFromEdge(args[0] as i32);
                0
            }
            0x9f32c => {
                self.playerMove(args[0] as i32);
                0
            }
            0x9f68c => {
                self.playerStrafe(args[0] as i32);
                0
            }
            0x9f998 => {
                self.playerIdle(args[0] as i32);
                0
            }
            0x9fe74 => {
                self.fallAction27(args[0] as i32);
                0
            }
            0x9ff38 => {
                self.crouchIdle(args[0] as i32);
                0
            }
            0xa0214 => {
                self.crouchMove(args[0] as i32);
                0
            }
            0xa0d18 => {
                self.jumpForward(args[0] as i32);
                0
            }
            0xa0d5c => {
                self.jumpBack(args[0] as i32);
                0
            }
            0xa0da8 => {
                self.jumpLeft(args[0] as i32);
                0
            }
            0xa0df4 => {
                self.jumpRight(args[0] as i32);
                0
            }
            0xa0e40 => {
                self.playerJump21(args[0] as i32);
                0
            }
            0xa0f00 => {
                self.playerJump23(args[0] as i32);
                0
            }
            0xa0f64 => {
                self.playerJump95(args[0] as i32);
                0
            }
            0xa0fc8 => {
                self.playerJump96(args[0] as i32);
                0
            }
            0xa102c => {
                self.playerJump58(args[0] as i32);
                0
            }
            0xa1af8 => {
                self.commonAttack55(args[0] as i32);
                0
            }
            0xa1ba0 => {
                self.commonAttack53(args[0] as i32);
                0
            }
            0xa1e44 => {
                self.commandAttack52(args[0] as i32);
                0
            }
            0xa1f8c => {
                self.commonAttack52(args[0] as i32);
                0
            }
            0xa1fe8 => {
                self.commonAttack54(args[0] as i32);
                0
            }
            0xa2300 => {
                self.crouchJump(args[0] as i32);
                0
            }
            0xa2458 => {
                self.playerEvade(args[0] as i32);
                0
            }
            0xa2a00 => {
                self.guardStance(args[0] as i32);
                0
            }
            0xa2b88 => {
                self.ledgeClimb(args[0] as i32);
                0
            }
            0xa379c => {
                self.wallHug(args[0] as i32);
                0
            }
            0xa4f04 => self.cleanupStealthTask(args[0] as i32) as i32,
            0xa4f40 => {
                self.watchStealthKill(args[0] as i32);
                0
            }
            0xa6640 => {
                self.updateInterruptedKill(args[0] as i32);
                0
            }
            0xa6cdc => {
                self.pickupMotion(args[0] as i32);
                0
            }
            0xa6e2c => {
                self.stancePickup(args[0] as i32);
                0
            }
            0xa6f14 => {
                self.pickupItem(args[0] as i32);
                0
            }
            0xa70a8 => {
                self.waitAction10(args[0] as i32);
                0
            }
            0xa70b0 => {
                self.treadWater(args[0] as i32);
                0
            }
            0xa7570 => {
                self.exitWater(args[0] as i32);
                0
            }
            0xa7618 => {
                self.swimForward(args[0] as i32);
                0
            }
            0xa7960 => {
                self.swimLocked(args[0] as i32);
                0
            }
            0xa7c7c => {
                self.startSwimming(args[0] as i32);
                0
            }
            0xa7cd8 => {
                self.carryBody(args[0] as i32);
                0
            }
            0xa8084 => {
                self.carriedBody(args[0] as i32);
                0
            }
            0xa845c => {
                self.hangingAction(args[0] as i32);
                0
            }
            0xa8bac => {
                self.playAction60(args[0] as i32);
                0
            }
            0xbe678 => self.cleanupQuickHit(args[0] as i32) as i32,
            0xbe6c4 => {
                self.updateQuickHit(args[0] as i32);
                0
            }
            0xbe9c8 => self.cleanupKanasi(args[0] as i32) as i32,
            0xbea14 => {
                self.updateKanasi(args[0] as i32);
                0
            }
            0xbee88 => self.cleanupFlyingHit(args[0] as i32) as i32,
            0xbef44 => {
                self.endFlyingHit(args[0] as i32);
                0
            }
            0xbeff8 => {
                self.updateFlyingHit(args[0] as i32);
                0
            }
            0xbf328 => self.cleanupWaHit(args[0] as i32) as i32,
            0xbf3e0 => {
                self.endWaHit(args[0] as i32);
                0
            }
            0xbf490 => {
                self.updateWaHit(args[0] as i32);
                0
            }
            0xbf73c => self.cleanupZanEn(args[0] as i32) as i32,
            0xbf760 => {
                self.updateZanEn(args[0] as i32);
                0
            }
            0xc13c4 => {
                self.controlPlayer(args[0] as i32);
                0
            }
            0xc1fe8 => {
                self.drawPausedPlayer(args[0] as i32);
                0
            }
            0xc2178 => {
                self.waitForPlayerControl(args[0] as i32);
                0
            }
            0xc21d8 => {
                self.updateRevival(args[0] as i32);
                0
            }
            0xc2308 => {
                self.drawRevival(args[0] as i32);
                0
            }
            0xc23a4 => {
                self.initializePlayer(args[0] as i32);
                0
            }
            0xc298c => self.cleanupPlayer(args[0] as i32) as i32,
            0xc2adc => {
                self.removePlayer(args[0] as i32);
                0
            }
            0xc31b8 => {
                self.updatePlayerCamera(args[0] as i32);
                0
            }
            0xc383c => {
                self.pausePlayerCamera(args[0] as i32);
                0
            }
            0xc3b34 => {
                self.updateEnemy(args[0] as i32);
                0
            }
            0xc41cc => {
                self.drawPausedEnemy(args[0] as i32);
                0
            }
            0xc4238 => {
                self.waitForMissionMarker(args[0] as i32);
                0
            }
            0xc4320 => {
                self.setupEnemy(args[0] as i32);
                0
            }
            0xc5220 => {
                self.removeEnemy(args[0] as i32);
                0
            }
            0xc62e4 => {
                self.normalHit(args[0] as i32);
                0
            }
            0xc65b4 => {
                self.hitAction40(args[0] as i32);
                0
            }
            0xc6938 => {
                self.knockBack(args[0] as i32);
                0
            }
            0xc7068 => {
                self.advanceKnockdown(args[0] as i32);
                0
            }
            0xc7320 => {
                self.tumbleHit(args[0] as i32);
                0
            }
            0xc7970 => {
                self.advanceTumblingHit(args[0] as i32);
                0
            }
            0xc7c80 => {
                self.repeatingLaunchHit(args[0] as i32);
                0
            }
            0xc8284 => {
                self.advanceFrontLaunch(args[0] as i32);
                0
            }
            0xc87a8 => {
                self.advanceRepeatLaunch(args[0] as i32);
                0
            }
            0xc8bb0 => {
                self.advanceRearLaunch(args[0] as i32);
                0
            }
            0xc8ffc => {
                self.slidingHit(args[0] as i32);
                0
            }
            0xc95ac => {
                self.advanceSlidingFall(args[0] as i32);
                0
            }
            0xc98b4 => {
                self.pullHit(args[0] as i32);
                0
            }
            0xc9dd8 => {
                self.advancePullHit(args[0] as i32);
                0
            }
            0xca188 => {
                self.wallSlamHit(args[0] as i32);
                0
            }
            0xcad34 => {
                self.staggerHit(args[0] as i32);
                0
            }
            0xcb1a4 => {
                self.stunHit(args[0] as i32);
                0
            }
            0xcb5a4 => {
                self.contactHit34(args[0] as i32);
                0
            }
            0xcbb14 => {
                self.contactHit42(args[0] as i32);
                0
            }
            0xcc1ac => {
                self.contactHit108(args[0] as i32);
                0
            }
            0xcc89c => {
                self.contactHit35(args[0] as i32);
                0
            }
            0xccfa4 => {
                self.ailmentHit43(args[0] as i32);
                0
            }
            0xcd550 => {
                self.ailmentHit38(args[0] as i32);
                0
            }
            0xce9cc => {
                self.hitWhileDown(args[0] as i32);
                0
            }
            0xcec9c => {
                self.fallenAction(args[0] as i32);
                0
            }
            0xd0d88 => {
                self.escapeFromGrab(args[0] as i32);
                0
            }
            0xd0ef0 => {
                self.recoverFailedGrab(args[0] as i32);
                0
            }
            0xd0fc0 => {
                self.recoilFromHit(args[0] as i32);
                0
            }
            0xd1294 => {
                self.recoverFromHit(args[0] as i32);
                0
            }
            0xd1364 => {
                self.staggerBack(args[0] as i32);
                0
            }
            0xd14b0 => {
                self.recoverAction49(args[0] as i32);
                0
            }
            0xd1598 => {
                self.fatalHit(args[0] as i32);
                0
            }
            0xd1a84 => {
                self.enterDefeatedState(args[0] as i32);
                0
            }
            0xd22c4 => {
                self.drownActor(args[0] as i32);
                0
            }
            0xd264c => {
                self.waterHit(args[0] as i32);
                0
            }
            0xd2a88 => {
                self.launchHit(args[0] as i32);
                0
            }
            0xd2e44 => {
                self.controlClash(args[0] as i32);
                0
            }
            0xd33fc => {
                self.respondToClash(args[0] as i32);
                0
            }
            0xd3798 => {
                self.weaponClash(args[0] as i32);
                0
            }
            0xd4bc4 => {
                self.updateEnemyManager(args[0] as i32);
                0
            }
            0xd5808 => self.cleanupEnemyManager(args[0] as i32) as i32,
            0xd58b8 => {
                self.endEnemyManager(args[0] as i32);
                0
            }
            0xda3e0 => self.cleanupPartChange(args[0] as i32) as i32,
            0xda404 => {
                self.updatePartChange(args[0] as i32);
                0
            }
            0xdc494 => self.cylinderSphere(args[0] as i32, args[1] as i32) as i32,
            0xdc4c0 => self.boxSphere(args[0] as i32, args[1] as i32) as i32,
            0xdc4ec => self.boxCylinder(args[0] as i32, args[1] as i32) as i32,
            0xdc518 => self.capsuleSphere(args[0] as i32, args[1] as i32) as i32,
            0xdc544 => self.capsuleCylinder(args[0] as i32, args[1] as i32) as i32,
            0xdc570 => self.capsuleBox(args[0] as i32, args[1] as i32) as i32,
            0xdc59c => self.sphereSphere(args[0] as i32, args[1] as i32) as i32,
            0xdc630 => self.sphereCylinder(args[0] as i32, args[1] as i32) as i32,
            0xdc784 => self.sphereBox(args[0] as i32, args[1] as i32) as i32,
            0xdc87c => self.sphereCapsule(args[0] as i32, args[1] as i32) as i32,
            0xdc964 => self.cylinderCylinder(args[0] as i32, args[1] as i32) as i32,
            0xdcac0 => self.cylinderBox(args[0] as i32, args[1] as i32) as i32,
            0xdcc54 => self.cylinderCapsule(args[0] as i32, args[1] as i32) as i32,
            0xdcf40 => self.boxBox(args[0] as i32, args[1] as i32) as i32,
            0xdd004 => self.boxCapsule(args[0] as i32, args[1] as i32) as i32,
            0xdd2d0 => self.capsuleCapsule(args[0] as i32, args[1] as i32) as i32,
            0xdf58c => {
                self.updateHitManager(args[0] as i32);
                0
            }
            0xdf5e0 => self.cleanupHitManager(args[0] as i32) as i32,
            0xe39a8 => {
                self.actor00ReverseEnd(args[0] as i32);
                0
            }
            0xe39c8 => {
                self.actor00FollowTurn(args[0] as i32);
                0
            }
            0xe3a28 => {
                self.actor00StraightEnd(args[0] as i32);
                0
            }
            0xe3a48 => {
                self.actor00Chain4(args[0] as i32);
                0
            }
            0xe3ad0 => {
                self.actor00ChooseThird(args[0] as i32);
                0
            }
            0xe3ba8 => {
                self.actor00Chain2(args[0] as i32);
                0
            }
            0xe3c34 => {
                self.actor00Combo(args[0] as i32);
                0
            }
            0xe3ce0 => {
                self.commonChainSecond(args[0] as i32);
                0
            }
            0xe3d30 => {
                self.commonCombo(args[0] as i32);
                0
            }
            0xe3d94 => {
                self.actor00Attack51(args[0] as i32);
                0
            }
            0xe3ec0 => {
                self.actor00Attack54(args[0] as i32);
                0
            }
            0xe3f80 => {
                self.actor00KillFront(args[0] as i32);
                0
            }
            0xe3fb0 => {
                self.actor00KillBack(args[0] as i32);
                0
            }
            0xe3fe0 => {
                self.actor00KillSideA(args[0] as i32);
                0
            }
            0xe4010 => {
                self.actor00KillSideB(args[0] as i32);
                0
            }
            0xe4040 => {
                self.actor00KillSlope(args[0] as i32);
                0
            }
            0xe4070 => {
                self.actor00KillDrop(args[0] as i32);
                0
            }
            0xe40a0 => {
                self.actor00DieFront(args[0] as i32);
                0
            }
            0xe40d0 => {
                self.actor00DieBack(args[0] as i32);
                0
            }
            0xe40fc => {
                self.actor00DieSideA(args[0] as i32);
                0
            }
            0xe4130 => {
                self.actor00DieSideB(args[0] as i32);
                0
            }
            0xe4164 => {
                self.actor00DieSlope(args[0] as i32);
                0
            }
            0xe4188 => {
                self.actor00DieDrop(args[0] as i32);
                0
            }
            0xe41b0 => {
                self.grabWithVolley(args[0] as i32);
                0
            }
            0xe4384 => {
                self.reactToVolleyGrab(args[0] as i32);
                0
            }
            0xe4630 => {
                self.actor00Grab66(args[0] as i32);
                0
            }
            0xe4b8c => {
                self.actor00Grabbed67(args[0] as i32);
                0
            }
            0xe50c8 => {
                self.actor00Attack61(args[0] as i32);
                0
            }
            0xe531c => {
                self.actor00Grab68(args[0] as i32);
                0
            }
            0xe572c => {
                self.actor00Grabbed69(args[0] as i32);
                0
            }
            0xe5bdc => {
                self.cordAttack(args[0] as i32);
                0
            }
            0xe5d54 => {
                self.caughtByCord(args[0] as i32);
                0
            }
            0xe6154 => {
                self.actor00Stance59(args[0] as i32);
                0
            }
            0xe6280 => self.cleanupKonoHit(args[0] as i32) as i32,
            0xe62cc => {
                self.updateKonoHit(args[0] as i32);
                0
            }
            0xe6370 => {
                self.concealWithKonoHit(args[0] as i32);
                0
            }
            0xe6858 => self.cleanupItemBar(args[0] as i32) as i32,
            0xe68a8 => {
                self.finishItemBar(args[0] as i32);
                0
            }
            0xe6900 => {
                self.initItemBar(args[0] as i32);
                0
            }
            0xe6944 => {
                self.updateItemBar(args[0] as i32);
                0
            }
            0xe71c4 => {
                self.drawPausedItemBar(args[0] as i32);
                0
            }
            0xe7944 => self.cleanupItemCursor(args[0] as i32) as i32,
            0xe7998 => {
                self.finishItemCursor(args[0] as i32);
                0
            }
            0xe7a08 => {
                self.initItemCursor(args[0] as i32);
                0
            }
            0xe7a4c => {
                self.updateItemCursor(args[0] as i32);
                0
            }
            0xe80dc => {
                self.drawPausedItemCursor(args[0] as i32);
                0
            }
            0xea610 => self.cleanupFootprints(args[0] as i32) as i32,
            0xea63c => {
                self.updateFootprints(args[0] as i32);
                0
            }
            0xeac78 => {
                self.updateItems(args[0] as i32);
                0
            }
            0xeac98 => self.cleanupItems(args[0] as i32) as i32,
            0xeacc4 => {
                self.runAlternateItems(args[0] as i32);
                0
            }
            0xeb910 => {
                self.updateItem(args[0] as i32);
                0
            }
            0xeb9c4 => {
                self.drawItemAlternate(args[0] as i32);
                0
            }
            0xeba04 => {
                self.setupItem(args[0] as i32);
                0
            }
            0xec004 => {
                self.cleanupItem(args[0] as i32);
                0
            }
            0xec284 => {
                self.updateItemController(args[0] as i32);
                0
            }
            0xedc3c => self.cleanupItemLoop(args[0] as i32) as i32,
            0xedca4 => {
                self.updateItemLoop(args[0] as i32);
                0
            }
            0xedea4 => self.cleanupKnuckle(args[0] as i32) as i32,
            0xedf1c => {
                self.removeKnuckle(args[0] as i32);
                0
            }
            0xedf8c => {
                self.updateKnuckle(args[0] as i32);
                0
            }
            0xee01c => {
                self.setupKnuckle(args[0] as i32);
                0
            }
            0xee18c => {
                self.noItemUpdate(args[0] as i32);
                0
            }
            0xee220 => {
                self.holdItem(args[0] as i32);
                0
            }
            0xef6ec => {
                self.drawSlackHookLine(args[0] as i32);
                0
            }
            0xefa90 => {
                self.drawAttachedLine(args[0] as i32);
                0
            }
            0xefe10 => {
                self.drawStraightHookLine(args[0] as i32);
                0
            }
            0xf0114 => {
                self.updateAttachedHook(args[0] as i32);
                0
            }
            0xf01e0 => {
                self.tightenHook(args[0] as i32);
                0
            }
            0xf03ec => {
                self.flyHook(args[0] as i32);
                0
            }
            0xf0748 => {
                self.monitorHookOwner(args[0] as i32);
                0
            }
            0xf079c => {
                self.drawItemLineAlternate(args[0] as i32);
                0
            }
            0xf07c0 => {
                self.skipItemLineAlternate(args[0] as i32);
                0
            }
            0xf0df0 => {
                self.drawReturningHook(args[0] as i32);
                0
            }
            0xf0e2c => {
                self.returnLineShot(args[0] as i32);
                0
            }
            0xf110c => {
                self.finishShot10042(args[0] as i32);
                0
            }
            0xf1500 => {
                self.drawLineShot(args[0] as i32);
                0
            }
            0xf153c => {
                self.throwItem10042(args[0] as i32);
                0
            }
            0xf1ab4 => {
                self.throwItem10056(args[0] as i32);
                0
            }
            0xf21c4 => {
                self.drawCordAlternate(args[0] as i32);
                0
            }
            0xf21e4 => {
                self.updateVerticalCord(args[0] as i32);
                0
            }
            0xf2324 => {
                self.updateAnchoredCord(args[0] as i32);
                0
            }
            0xf2540 => self.removeCord(args[0] as i32) as i32,
            0xf3028 => {
                self.ricochetThrownItem(args[0] as i32);
                0
            }
            0xf3100 => {
                self.throwStandardItem(args[0] as i32);
                0
            }
            0xf32fc => {
                self.landStandardItem(args[0] as i32);
                0
            }
            0xf3808 => {
                self.finishStandardItem(args[0] as i32);
                0
            }
            0xf3a0c => {
                self.launchDroppedItem(args[0] as i32);
                0
            }
            0xf3f6c => {
                self.ricochetDroppedItem(args[0] as i32);
                0
            }
            0xf402c => {
                self.settleItem(args[0] as i32);
                0
            }
            0xf4284 => {
                self.updateStageItem(args[0] as i32);
                0
            }
            0xf43f0 => {
                self.tossAside(args[0] as i32);
                0
            }
            0xf45f8 => {
                self.holdStageItem(args[0] as i32);
                0
            }
            0xf472c => {
                self.holdDropItem(args[0] as i32);
                0
            }
            0xf4918 => {
                self.detonateItem10005(args[0] as i32);
                0
            }
            0xf4ae0 => {
                self.updateItem10005(args[0] as i32);
                0
            }
            0xf4d7c => {
                self.throwItem10005(args[0] as i32);
                0
            }
            0xf5334 => {
                self.landItem10005(args[0] as i32);
                0
            }
            0xf5530 => {
                self.deflectItem10005(args[0] as i32);
                0
            }
            0xf5600 => {
                self.finishCommonItem(args[0] as i32);
                0
            }
            0xf5810 => {
                self.finishMissionItem(args[0] as i32);
                0
            }
            0xf5a78 => {
                self.updateItem10019(args[0] as i32);
                0
            }
            0xf5c18 => {
                self.throwItem10019(args[0] as i32);
                0
            }
            0xf6014 => {
                self.ricochetItem10019(args[0] as i32);
                0
            }
            0xf60c8 => {
                self.landItem10019(args[0] as i32);
                0
            }
            0xf6438 => {
                self.throwItem10016(args[0] as i32);
                0
            }
            0xf6828 => {
                self.landItem10016(args[0] as i32);
                0
            }
            0xf6b34 => {
                self.playItem10017Loop(args[0] as i32);
                0
            }
            0xf6b60 => {
                self.throwItem10017(args[0] as i32);
                0
            }
            0xf6f5c => {
                self.landItem10017(args[0] as i32);
                0
            }
            0xf7228 => {
                self.throwItem10039(args[0] as i32);
                0
            }
            0xf764c => {
                self.ricochetItem10039(args[0] as i32);
                0
            }
            0xf7720 => {
                self.landItem10039(args[0] as i32);
                0
            }
            0xf7ba4 => {
                self.spinItem(args[0] as i32);
                0
            }
            0xf7e00 => {
                self.throwItem10009(args[0] as i32);
                0
            }
            0xf8420 => {
                self.ricochetItem10009(args[0] as i32);
                0
            }
            0xf8688 => {
                self.landItem10009(args[0] as i32);
                0
            }
            0xf8ae8 => {
                self.finishItem10009(args[0] as i32);
                0
            }
            0xf8cf8 => {
                self.landMissionItem(args[0] as i32);
                0
            }
            0xf9004 => {
                self.monitorItem10059(args[0] as i32);
                0
            }
            0xf9074 => {
                self.throwItem10059(args[0] as i32);
                0
            }
            0xf92e8 => {
                self.landItem10059(args[0] as i32);
                0
            }
            0xf9888 => {
                self.holdItem10008(args[0] as i32);
                0
            }
            0xf9b48 => {
                self.landItem10008(args[0] as i32);
                0
            }
            0xf9c64 => {
                self.holdItem10015(args[0] as i32);
                0
            }
            0xf9f34 => {
                self.landItem10015(args[0] as i32);
                0
            }
            0xfa3bc => {
                self.holdItem10018(args[0] as i32);
                0
            }
            0xfa674 => {
                self.landItem10018(args[0] as i32);
                0
            }
            0xfa9c8 => {
                self.holdItem10053(args[0] as i32);
                0
            }
            0xfac80 => {
                self.landItem10053(args[0] as i32);
                0
            }
            0xfb574 => {
                self.holdItem10038(args[0] as i32);
                0
            }
            0xfb82c => {
                self.landItem10038(args[0] as i32);
                0
            }
            0xfc840 => {
                self.finishItem10038(args[0] as i32);
                0
            }
            0xfc9c4 => {
                self.ricochetItem10064(args[0] as i32);
                0
            }
            0xfcbc4 => {
                self.throwItem10012(args[0] as i32);
                0
            }
            0xfcff4 => {
                self.ricochetItem10012(args[0] as i32);
                0
            }
            0xfd0d8 => {
                self.landItem10012(args[0] as i32);
                0
            }
            0xfd87c => {
                self.fallStageItem(args[0] as i32);
                0
            }
            0xfe22c => {
                self.throwItem10003(args[0] as i32);
                0
            }
            0xfe6c4 => {
                self.ricochetItem10003(args[0] as i32);
                0
            }
            0xfe834 => {
                self.landItem10003(args[0] as i32);
                0
            }
            0xfe9c4 => {
                self.redirectItem10003(args[0] as i32);
                0
            }
            0xfec6c => {
                self.deflectItem10003(args[0] as i32);
                0
            }
            0xfeda0 => {
                self.finishItem10003(args[0] as i32);
                0
            }
            0xff170 => {
                self.drawItem10003Alternate(args[0] as i32);
                0
            }
            0xff588 => {
                self.throwItem10006(args[0] as i32);
                0
            }
            0xffaa4 => {
                self.finishShot10006(args[0] as i32);
                0
            }
            0xffb20 => {
                self.redirectFlyingItem(args[0] as i32);
                0
            }
            0xffee8 => {
                self.deflectFlyingItem(args[0] as i32);
                0
            }
            0x1000e4 => {
                self.finishFlyingItem(args[0] as i32);
                0
            }
            0x100390 => {
                self.drawFlyingAlternate(args[0] as i32);
                0
            }
            0x1005e0 => {
                self.throwItem10010(args[0] as i32);
                0
            }
            0x1008c0 => {
                self.ricochetItem10010(args[0] as i32);
                0
            }
            0x10097c => {
                self.landItem10010(args[0] as i32);
                0
            }
            0x100f80 => {
                self.throwItem10055(args[0] as i32);
                0
            }
            0x101468 => {
                self.ricochetItem10055(args[0] as i32);
                0
            }
            0x1015b0 => {
                self.redirectItem10055(args[0] as i32);
                0
            }
            0x101978 => {
                self.finishItem10055(args[0] as i32);
                0
            }
            0x101be0 => {
                self.throwItem10095(args[0] as i32);
                0
            }
            0x10207c => {
                self.finishShot10095(args[0] as i32);
                0
            }
            0x1020f0 => {
                self.redirectItem10095(args[0] as i32);
                0
            }
            0x102420 => {
                self.deflectItem10095(args[0] as i32);
                0
            }
            0x102610 => {
                self.endWeaponShot(args[0] as i32);
                0
            }
            0x102668 => {
                self.blast10031(args[0] as i32);
                0
            }
            0x102880 => {
                self.monitorItem10031(args[0] as i32);
                0
            }
            0x102f40 => {
                self.throwItem10031(args[0] as i32);
                0
            }
            0x103220 => {
                self.ricochetItem10031(args[0] as i32);
                0
            }
            0x1032dc => {
                self.landItem10031(args[0] as i32);
                0
            }
            0x103498 => {
                self.deflectItem10031(args[0] as i32);
                0
            }
            0x103830 => {
                self.throwItem10030(args[0] as i32);
                0
            }
            0x103910 => {
                self.holdItem10030(args[0] as i32);
                0
            }
            0x103a88 => {
                self.throwItem10050(args[0] as i32);
                0
            }
            0x104044 => {
                self.drawShotAlternate(args[0] as i32);
                0
            }
            0x104064 => {
                self.ricochetItem10050(args[0] as i32);
                0
            }
            0x104180 => {
                self.redirectItem10050(args[0] as i32);
                0
            }
            0x1044bc => {
                self.updateVolley(args[0] as i32);
                0
            }
            0x104908 => {
                self.throwItem10004(args[0] as i32);
                0
            }
            0x104db4 => {
                self.ricochetItem10004(args[0] as i32);
                0
            }
            0x104e5c => {
                self.landItem10004(args[0] as i32);
                0
            }
            0x105034 => {
                self.endChildShot(args[0] as i32);
                0
            }
            0x10508c => {
                self.updateCluster(args[0] as i32);
                0
            }
            0x1058a8 => {
                self.holdItem10037(args[0] as i32);
                0
            }
            0x105af4 => {
                self.updateItem10037(args[0] as i32);
                0
            }
            0x105bbc => {
                self.ricochetItem10037(args[0] as i32);
                0
            }
            0x105c58 => {
                self.landItem10037(args[0] as i32);
                0
            }
            0x105d1c => {
                self.throwItem10097(args[0] as i32);
                0
            }
            0x105f80 => {
                self.finishWeaponShot(args[0] as i32);
                0
            }
            0x106128 => {
                self.redirectItem10097(args[0] as i32);
                0
            }
            0x1062f0 => {
                self.throwItem10090(args[0] as i32);
                0
            }
            0x106728 => {
                self.blast10090(args[0] as i32);
                0
            }
            0x106858 => {
                self.finishShot10090(args[0] as i32);
                0
            }
            0x10689c => {
                self.redirectItem10090(args[0] as i32);
                0
            }
            0x106ab8 => {
                self.throwItem10094(args[0] as i32);
                0
            }
            0x106e90 => {
                self.redirectItem10094(args[0] as i32);
                0
            }
            0x107130 => {
                self.throwItem10093(args[0] as i32);
                0
            }
            0x1075c0 => {
                self.redirectItem10093(args[0] as i32);
                0
            }
            0x1077b8 => {
                self.throwItem10092(args[0] as i32);
                0
            }
            0x107bcc => {
                self.finishShot10092(args[0] as i32);
                0
            }
            0x107c0c => {
                self.redirectItem10092(args[0] as i32);
                0
            }
            0x1080d0 => {
                self.redirectItem10061(args[0] as i32);
                0
            }
            0x1083b0 => {
                self.deflectItem10061(args[0] as i32);
                0
            }
            0x1086f0 => {
                self.throwItem10085(args[0] as i32);
                0
            }
            0x108d84 => {
                self.dropItem10085(args[0] as i32);
                0
            }
            0x1090ac => {
                self.ricochetItem10085(args[0] as i32);
                0
            }
            0x109254 => {
                self.landItem10085(args[0] as i32);
                0
            }
            0x1095c0 => {
                self.throwItem10061(args[0] as i32);
                0
            }
            0x109cd0 => {
                self.dropItem10061(args[0] as i32);
                0
            }
            0x10a0f0 => {
                self.ricochetItem10061(args[0] as i32);
                0
            }
            0x10a25c => {
                self.throwItem10096(args[0] as i32);
                0
            }
            0x10a6fc => {
                self.blast10089(args[0] as i32);
                0
            }
            0x10a84c => {
                self.drawGrabObject(args[0] as i32);
                0
            }
            0x10a9f0 => {
                self.tickAttachedCharge(args[0] as i32);
                0
            }
            0x10ac48 => {
                self.throwItem10089(args[0] as i32);
                0
            }
            0x10b0dc => {
                self.finishShot10089(args[0] as i32);
                0
            }
            0x10b120 => {
                self.spinAttachedItem(args[0] as i32);
                0
            }
            0x10b3e0 => {
                self.throwItem10088(args[0] as i32);
                0
            }
            0x10b8f4 => {
                self.finishShot10088(args[0] as i32);
                0
            }
            0x10b970 => {
                self.attachProp(args[0] as i32);
                0
            }
            0x10b9e0 => {
                self.drawProp(args[0] as i32);
                0
            }
            0x10ba00 => {
                self.throwItem10098(args[0] as i32);
                0
            }
            0x10be98 => {
                self.redirectItem10098(args[0] as i32);
                0
            }
            0x10c2b8 => {
                self.updateDroppedWeapon(args[0] as i32);
                0
            }
            0x10c528 => {
                self.throwItem10091(args[0] as i32);
                0
            }
            0x10c9c8 => {
                self.throwItem10112(args[0] as i32);
                0
            }
            0x10ce04 => {
                self.pullToHook(args[0] as i32);
                0
            }
            0x10d7ec => {
                self.useGrapplingHook(args[0] as i32);
                0
            }
            0x10e170 => {
                self.useItem10056(args[0] as i32);
                0
            }
            0x10ef30 => {
                self.useItem10001(args[0] as i32);
                0
            }
            0x10ef58 => {
                self.useItem10064(args[0] as i32);
                0
            }
            0x10ef80 => {
                self.useItem10063(args[0] as i32);
                0
            }
            0x10efa8 => {
                self.useItem10002(args[0] as i32);
                0
            }
            0x10efcc => {
                self.useItem10052(args[0] as i32);
                0
            }
            0x10eff0 => {
                self.useItem10020(args[0] as i32);
                0
            }
            0x10f014 => {
                self.useItem10005(args[0] as i32);
                0
            }
            0x10f080 => {
                self.useItem10009(args[0] as i32);
                0
            }
            0x10f0ec => {
                self.useItem10012(args[0] as i32);
                0
            }
            0x10f158 => {
                self.useItem10019(args[0] as i32);
                0
            }
            0x10f1c4 => {
                self.useItem10059(args[0] as i32);
                0
            }
            0x10f230 => {
                self.useItem10039(args[0] as i32);
                0
            }
            0x10f29c => {
                self.useItem10017(args[0] as i32);
                0
            }
            0x10f308 => {
                self.useItem10016(args[0] as i32);
                0
            }
            0x10f8a8 => {
                self.useItem10018(args[0] as i32);
                0
            }
            0x10f9fc => {
                self.useItem10015(args[0] as i32);
                0
            }
            0x10fb50 => {
                self.useItem10008(args[0] as i32);
                0
            }
            0x10fca4 => {
                self.useItem10053(args[0] as i32);
                0
            }
            0x10fdf8 => {
                self.useItem10038(args[0] as i32);
                0
            }
            0x10ffb0 => {
                self.aimItem10061FromStance(args[0] as i32);
                0
            }
            0x1103b8 => {
                self.aimItem10061(args[0] as i32);
                0
            }
            0x110964 => {
                self.useItem10061(args[0] as i32);
                0
            }
            0x1109c8 => {
                self.aimItem10006FromStance(args[0] as i32);
                0
            }
            0x110dd0 => {
                self.aimItem10006(args[0] as i32);
                0
            }
            0x111370 => {
                self.useItem10006(args[0] as i32);
                0
            }
            0x1113d4 => {
                self.aimItem10010(args[0] as i32);
                0
            }
            0x11192c => {
                self.useItem10010(args[0] as i32);
                0
            }
            0x111958 => self.cleanupWeaponChange(args[0] as i32) as i32,
            0x11197c => {
                self.updateWeaponChange(args[0] as i32);
                0
            }
            0x111aa8 => {
                self.useItem10085(args[0] as i32);
                0
            }
            0x112084 => {
                self.useItem10003(args[0] as i32);
                0
            }
            0x1120fc => {
                self.useItem10031(args[0] as i32);
                0
            }
            0x112174 => {
                self.useItem10091(args[0] as i32);
                0
            }
            0x112c00 => {
                self.useItem10050(args[0] as i32);
                0
            }
            0x113060 => {
                self.useItem10004(args[0] as i32);
                0
            }
            0x1132a8 => {
                self.useItem10057(args[0] as i32);
                0
            }
            0x11371c => {
                self.useItem10054(args[0] as i32);
                0
            }
            0x113cac => {
                self.useItem10032(args[0] as i32);
                0
            }
            0x114014 => {
                self.useItem10040(args[0] as i32);
                0
            }
            0x11414c => {
                self.useItem10033(args[0] as i32);
                0
            }
            0x1146c4 => {
                self.revivePlayer(args[0] as i32);
                0
            }
            0x114ae8 => {
                self.useItem10042(args[0] as i32);
                0
            }
            0x114fe4 => {
                self.restoreDefaultWeapon(args[0] as i32);
                0
            }
            0x115148 => {
                self.useAlternateWeapon(args[0] as i32);
                0
            }
            0x1152b0 => {
                self.dispatchItemAction(args[0] as i32);
                0
            }
            0x115bd0 => {
                self.useWallItem(args[0] as i32);
                0
            }
            0x1189a8 => self.cleanupWeapon(args[0] as i32) as i32,
            0x119298 => {
                self.endWeapon(args[0] as i32);
                0
            }
            0x119390 => {
                self.updateUnmodeledWeapon(args[0] as i32);
                0
            }
            0x119710 => {
                self.updateWeaponModel(args[0] as i32);
                0
            }
            0x119b30 => {
                self.drawAlternateWeapon(args[0] as i32);
                0
            }
            0x11a35c => self.actor53ComboInput(args[0] as i32) as i32,
            0x11a3cc => {
                self.actor53Chain3(args[0] as i32);
                0
            }
            0x11a41c => {
                self.actor53Chain2(args[0] as i32);
                0
            }
            0x11a470 => {
                self.actor53Attack51(args[0] as i32);
                0
            }
            0x11a5ec => {
                self.updateDebugConfig(args[0] as i32);
                0
            }
            0x11a700 => self.cleanupDebugConfig(args[0] as i32) as i32,
            0x11bce8 => self.guardCombat(args[0] as i32) as i32,
            0x121e28 => self.guardStandDown(args[0] as i32) as i32,
            0x121ee0 => self.guardAttacked(args[0] as i32) as i32,
            0x122048 => self.guardInvestigateActor(args[0] as i32) as i32,
            0x122228 => self.guardReaction10(args[0] as i32) as i32,
            0x122340 => self.guardInvestigatePlayers(args[0] as i32) as i32,
            0x1224d8 => self.guardInvestigatePosition(args[0] as i32) as i32,
            0x1226e4 => self.guardLastSighting(args[0] as i32) as i32,
            0x122bf8 => self.guardSearchTarget(args[0] as i32) as i32,
            0x122ed0 => self.guardSearchPosition(args[0] as i32) as i32,
            0x12320c => self.guardIdle(args[0] as i32) as i32,
            0x123748 => self.resetEnemyReaction(args[0] as i32) as i32,
            0x12382c => self.followTarget(args[0] as i32) as i32,
            0x12477c => {
                self.readItemPack(args[0] as i32);
                0
            }
            0x124a54 => self.cancelItemLoad(args[0] as i32) as i32,
            0x1269a0 => {
                self.initPlayCamera(args[0] as i32);
                0
            }
            0x126ba0 => {
                self.updatePlayCamera(args[0] as i32);
                0
            }
            0x12a404 => self.releasePlayCamera(args[0] as i32) as i32,
            0x12af74 => {
                self.updateQuake(args[0] as i32);
                0
            }
            0x12b13c => self.endQuake(args[0] as i32) as i32,
            0x12b660 => {
                self.playCameraClip(args[0] as i32);
                0
            }
            0x12c8cc => {
                self.waitCameraClip(args[0] as i32);
                0
            }
            0x12c914 => {
                self.finishCameraClip(args[0] as i32);
                0
            }
            0x12c978 => self.releaseCameraClip(args[0] as i32) as i32,
            0x12cac0 => {
                self.patrolIdle(args[0] as i32);
                0
            }
            0x12e81c => {
                self.walkPatrol(args[0] as i32);
                0
            }
            0x12ea78 => {
                self.turnPatrol(args[0] as i32);
                0
            }
            0x12ec20 => {
                self.combatIdle(args[0] as i32);
                0
            }
            0x12f524 => {
                self.strafeEnemy(args[0] as i32);
                0
            }
            0x12f960 => {
                self.advanceEnemy(args[0] as i32);
                0
            }
            0x12fc54 => {
                self.turnEnemy(args[0] as i32);
                0
            }
            0x1301d8 => {
                self.actor48Attack54(args[0] as i32);
                0
            }
            0x130208 => {
                self.actor106Attack56(args[0] as i32);
                0
            }
            0x130238 => {
                self.actor97Attack54(args[0] as i32);
                0
            }
            0x130268 => {
                self.actor97Attack55(args[0] as i32);
                0
            }
            0x130298 => {
                self.actor102Attack57(args[0] as i32);
                0
            }
            0x1302c8 => {
                self.actor105Attack55(args[0] as i32);
                0
            }
            0x1302f8 => {
                self.actor102Attack58(args[0] as i32);
                0
            }
            0x13034c => {
                self.actor49Attack55(args[0] as i32);
                0
            }
            0x1303a0 => {
                self.actor50Attack55(args[0] as i32);
                0
            }
            0x1303d0 => {
                self.actor51Attack55(args[0] as i32);
                0
            }
            0x130400 => {
                self.enemyEvadeForward(args[0] as i32);
                0
            }
            0x130604 => {
                self.enemyEvadeLeft(args[0] as i32);
                0
            }
            0x1307c0 => {
                self.enemyEvadeRight(args[0] as i32);
                0
            }
            0x13097c => {
                self.enemyEvadeBack(args[0] as i32);
                0
            }
            0x130b50 => {
                self.enemyJump19(args[0] as i32);
                0
            }
            0x130bb0 => {
                self.enemyJump20(args[0] as i32);
                0
            }
            0x130c14 => {
                self.enemyJump21(args[0] as i32);
                0
            }
            0x130c78 => {
                self.enemyJump23(args[0] as i32);
                0
            }
            0x130cdc => {
                self.enemyJump22(args[0] as i32);
                0
            }
            0x130d44 => {
                self.actor67Attack55(args[0] as i32);
                0
            }
            0x130dd0 => {
                self.actor72Attack53(args[0] as i32);
                0
            }
            0x130e2c => {
                self.takeBait(args[0] as i32);
                0
            }
            0x1310a4 => {
                self.actor08Grab66(args[0] as i32);
                0
            }
            0x1312f8 => {
                self.waitGrabMotion(args[0] as i32);
                0
            }
            0x131378 => {
                self.recoverFromGrab(args[0] as i32);
                0
            }
            0x131a54 => {
                self.actor15Grabbed67(args[0] as i32);
                0
            }
            0x132404 => {
                self.actor08Action89(args[0] as i32);
                0
            }
            0x132630 => self.cleanupSkyDome(args[0] as i32) as i32,
            0x132ba4 => {
                self.updateSkyDome(args[0] as i32);
                0
            }
            0x132c8c => {
                self.drawSkyDome(args[0] as i32);
                0
            }
            0x132f14 => self.cleanupShadow(args[0] as i32) as i32,
            0x132f78 => {
                self.updateShadows(args[0] as i32);
                0
            }
            0x132fa0 => {
                self.drawShadows(args[0] as i32);
                0
            }
            0x136ae8 => self.cleanupWind(args[0] as i32) as i32,
            0x136b4c => {
                self.updateWind(args[0] as i32);
                0
            }
            0x1393e8 => {
                self.actor85Attack51(args[0] as i32);
                0
            }
            0x1397ac => {
                self.actor85Grab66(args[0] as i32);
                0
            }
            0x139b4c => {
                self.actor85Grabbed67(args[0] as i32);
                0
            }
            0x13eb30 => {
                self.onMatchingEvent(
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                );
                0
            }
            0x140ab4 => {
                self.updateInputSend(args[0] as i32);
                0
            }
            0x140f94 => {
                self.updateCommandSend(args[0] as i32);
                0
            }
            0x1414e8 => {
                self.updateInputReceive(args[0] as i32);
                0
            }
            0x141754 => {
                self.updateCommandReceive(args[0] as i32);
                0
            }
            0x1419a4 => {
                self.updateCommandListener(args[0] as i32);
                0
            }
            0x141dc8 => {
                self.updateInputListener(args[0] as i32);
                0
            }
            0x14225c => {
                self.updateCommandAccept(args[0] as i32);
                0
            }
            0x142484 => {
                self.updateCommandConnect(args[0] as i32);
                0
            }
            0x142668 => {
                self.updateInputOpen(args[0] as i32);
                0
            }
            0x142754 => {
                self.cancelTransfer(args[0] as i32, args[1] as i32, args[2] as u16);
                0
            }
            0x1427cc => {
                self.cancelInputListener(args[0] as i32, args[1] as i32, args[2] as u16);
                0
            }
            0x142844 => {
                self.cancelCommandOpen(args[0] as i32, args[1] as i32, args[2] as u16);
                0
            }
            0x14299c => {
                self.cancelInputOpen(args[0] as i32, args[1] as i32, args[2] as u16);
                0
            }
            0x1445a0 => {
                self.handlePeerReply(args[0] as i32, args[1] as i32);
                0
            }
            0x145580 => {
                self.actor01ReverseEnd(args[0] as i32);
                0
            }
            0x1455d0 => {
                self.actor01FollowTurn(args[0] as i32);
                0
            }
            0x145618 => {
                self.actor01Chain5(args[0] as i32);
                0
            }
            0x1456ac => {
                self.actor01Chain4(args[0] as i32);
                0
            }
            0x14577c => {
                self.actor01Chain3(args[0] as i32);
                0
            }
            0x145850 => {
                self.actor01Chain2(args[0] as i32);
                0
            }
            0x1458dc => {
                self.actor01Combo(args[0] as i32);
                0
            }
            0x145988 => {
                self.actor01Attack51(args[0] as i32);
                0
            }
            0x145a88 => {
                self.actor01KillFront(args[0] as i32);
                0
            }
            0x145ab8 => {
                self.actor01KillBack(args[0] as i32);
                0
            }
            0x145ae8 => {
                self.actor01KillSideA(args[0] as i32);
                0
            }
            0x145b18 => {
                self.actor01KillSideB(args[0] as i32);
                0
            }
            0x145b70 => {
                self.actor01KillSlope(args[0] as i32);
                0
            }
            0x145ba0 => {
                self.actor01KillDrop(args[0] as i32);
                0
            }
            0x145bd0 => {
                self.actor01DoubleKill(args[0] as i32);
                0
            }
            0x145c5c => {
                self.actor01DoubleDropKill(args[0] as i32);
                0
            }
            0x145ce8 => {
                self.actor01DieFront(args[0] as i32);
                0
            }
            0x145d18 => {
                self.actor01DieBack(args[0] as i32);
                0
            }
            0x145d50 => {
                self.actor01DieSideA(args[0] as i32);
                0
            }
            0x145d88 => {
                self.actor01DieSideB(args[0] as i32);
                0
            }
            0x145dbc => {
                self.actor01DieSlope(args[0] as i32);
                0
            }
            0x145de0 => {
                self.actor01DieDrop(args[0] as i32);
                0
            }
            0x145e0c => {
                self.actor01Fall88(args[0] as i32);
                0
            }
            0x145ee0 => {
                self.actor01Fall90(args[0] as i32);
                0
            }
            0x146010 => {
                self.actor01Grab66(args[0] as i32);
                0
            }
            0x146348 => {
                self.actor01Grabbed67(args[0] as i32);
                0
            }
            0x1466dc => {
                self.actor01Slide(args[0] as i32);
                0
            }
            0x146af0 => {
                self.actor01Stance59(args[0] as i32);
                0
            }
            0x146e34 => {
                self.actor01ChainStrike(args[0] as i32);
                0
            }
            0x147408 => {
                self.actor01Struck(args[0] as i32);
                0
            }
            0x147890 => {
                self.actor96Special54(args[0] as i32);
                0
            }
            0x1479c4 => self.resumeCombat(args[0] as i32) as i32,
            0x147b28 => self.alertInvestigatePlayers(args[0] as i32) as i32,
            0x147b48 => self.engageOnSight(args[0] as i32) as i32,
            0x147be0 => self.alertInvestigatePosition(args[0] as i32) as i32,
            0x147c00 => self.alertInvestigateActor(args[0] as i32) as i32,
            0x147c20 => self.alertReaction10(args[0] as i32) as i32,
            0x147c40 => {
                self.actor02Turn1(args[0] as i32);
                0
            }
            0x147c90 => {
                self.actor02Turn4(args[0] as i32);
                0
            }
            0x147ce0 => {
                self.actor02Turn3(args[0] as i32);
                0
            }
            0x147d30 => {
                self.actor02Turn2(args[0] as i32);
                0
            }
            0x147d80 => {
                self.actor02Chain4(args[0] as i32);
                0
            }
            0x147e08 => {
                self.actor02Chain3(args[0] as i32);
                0
            }
            0x147edc => {
                self.actor02Chain2(args[0] as i32);
                0
            }
            0x147fb0 => {
                self.actor02Combo(args[0] as i32);
                0
            }
            0x14805c => {
                self.actor02Attack51(args[0] as i32);
                0
            }
            0x14815c => {
                self.actor02KillFront(args[0] as i32);
                0
            }
            0x14818c => {
                self.actor02KillBack(args[0] as i32);
                0
            }
            0x1481bc => {
                self.actor02KillSideA(args[0] as i32);
                0
            }
            0x1481ec => {
                self.actor02KillSideB(args[0] as i32);
                0
            }
            0x14821c => {
                self.actor02KillSlope(args[0] as i32);
                0
            }
            0x14824c => {
                self.actor02KillDrop(args[0] as i32);
                0
            }
            0x14827c => {
                self.actor02DieFront(args[0] as i32);
                0
            }
            0x1482ac => {
                self.actor02DieBack(args[0] as i32);
                0
            }
            0x1482e4 => {
                self.actor02DieSideA(args[0] as i32);
                0
            }
            0x14831c => {
                self.actor02DieSideB(args[0] as i32);
                0
            }
            0x148354 => {
                self.actor02DieSlope(args[0] as i32);
                0
            }
            0x148378 => {
                self.actor02DieDrop(args[0] as i32);
                0
            }
            0x1483a4 => {
                self.actor02Grab66(args[0] as i32);
                0
            }
            0x1487f4 => {
                self.actor02Grabbed67(args[0] as i32);
                0
            }
            0x148dfc => {
                self.actor05ReverseChain4(args[0] as i32);
                0
            }
            0x148e60 => {
                self.actor05ReverseChain3(args[0] as i32);
                0
            }
            0x148ec8 => {
                self.actor05ReverseFinish(args[0] as i32);
                0
            }
            0x148f2c => {
                self.actor05Reverse(args[0] as i32);
                0
            }
            0x148fdc => {
                self.actor05StraightChain4(args[0] as i32);
                0
            }
            0x149040 => {
                self.actor05StraightChain3(args[0] as i32);
                0
            }
            0x1490a8 => {
                self.actor05StraightFinish(args[0] as i32);
                0
            }
            0x14910c => {
                self.actor05Straight(args[0] as i32);
                0
            }
            0x1491bc => {
                self.actor05Combo(args[0] as i32);
                0
            }
            0x149268 => {
                self.actor05Attack51(args[0] as i32);
                0
            }
            0x149368 => {
                self.actor05KillFront(args[0] as i32);
                0
            }
            0x149398 => {
                self.actor05KillBack(args[0] as i32);
                0
            }
            0x1493c8 => {
                self.actor05KillSideA(args[0] as i32);
                0
            }
            0x1493f8 => {
                self.actor05KillSideB(args[0] as i32);
                0
            }
            0x149428 => {
                self.actor05KillSlope(args[0] as i32);
                0
            }
            0x149458 => {
                self.actor05KillDrop(args[0] as i32);
                0
            }
            0x149488 => {
                self.actor05DoubleKill(args[0] as i32);
                0
            }
            0x149514 => {
                self.actor05DoubleDropKill(args[0] as i32);
                0
            }
            0x1495a0 => {
                self.actor05DieFront(args[0] as i32);
                0
            }
            0x1495d0 => {
                self.actor05DieBack(args[0] as i32);
                0
            }
            0x149604 => {
                self.actor05DieSideA(args[0] as i32);
                0
            }
            0x149638 => {
                self.actor05DieSideB(args[0] as i32);
                0
            }
            0x14966c => {
                self.actor05DieSlope(args[0] as i32);
                0
            }
            0x149690 => {
                self.actor05DieDrop(args[0] as i32);
                0
            }
            0x1496b8 => {
                self.actor05Fall88(args[0] as i32);
                0
            }
            0x14978c => {
                self.actor05Fall90(args[0] as i32);
                0
            }
            0x1498bc => {
                self.actor05Grab68(args[0] as i32);
                0
            }
            0x149bb8 => {
                self.actor05Grabbed69(args[0] as i32);
                0
            }
            0x14a0a8 => {
                self.actor05Attack61(args[0] as i32);
                0
            }
            0x14a2a8 => {
                self.actor05Grab70(args[0] as i32);
                0
            }
            0x14a6b4 => {
                self.actor05Grabbed71(args[0] as i32);
                0
            }
            0x14a8a4 => {
                self.actor05Grab66(args[0] as i32);
                0
            }
            0x14ab3c => {
                self.actor05Grabbed67(args[0] as i32);
                0
            }
            0x14aea8 => {
                self.actor05Slide(args[0] as i32);
                0
            }
            0x14b2cc => {
                self.actor05Stance59(args[0] as i32);
                0
            }
            0x14b4c0 => {
                self.actor05Special52(args[0] as i32);
                0
            }
            0x14b674 => {
                self.actor05Attack52(args[0] as i32);
                0
            }
            0x14b6dc => {
                self.actor05AltChain3(args[0] as i32);
                0
            }
            0x14b72c => {
                self.actor05AltChain2(args[0] as i32);
                0
            }
            0x14b780 => {
                self.actor05AltCombo(args[0] as i32);
                0
            }
            0x14b814 => {
                self.actor05Attack53(args[0] as i32);
                0
            }
            0x14ba4c => {
                self.actor05ChainStrike(args[0] as i32);
                0
            }
            0x14bffc => {
                self.actor05Struck(args[0] as i32);
                0
            }
            0x14c490 => {
                self.actor03ReverseEnd(args[0] as i32);
                0
            }
            0x14c4e0 => {
                self.actor03Chain3(args[0] as i32);
                0
            }
            0x14c554 => {
                self.actor03Chain2(args[0] as i32);
                0
            }
            0x14c5c0 => {
                self.actor03Combo(args[0] as i32);
                0
            }
            0x14c66c => {
                self.actor03Attack51(args[0] as i32);
                0
            }
            0x14c76c => {
                self.actor03Attack56(args[0] as i32);
                0
            }
            0x14cd38 => {
                self.actor03KillFront(args[0] as i32);
                0
            }
            0x14cd68 => {
                self.actor03KillBack(args[0] as i32);
                0
            }
            0x14cd98 => {
                self.actor03KillSideA(args[0] as i32);
                0
            }
            0x14cdc8 => {
                self.actor03KillSideB(args[0] as i32);
                0
            }
            0x14cdf8 => {
                self.actor03KillSlope(args[0] as i32);
                0
            }
            0x14ce28 => {
                self.actor03KillDrop(args[0] as i32);
                0
            }
            0x14ce58 => {
                self.actor03DoubleKill(args[0] as i32);
                0
            }
            0x14cee4 => {
                self.actor03DoubleDropKill(args[0] as i32);
                0
            }
            0x14cf70 => {
                self.actor03DieFront(args[0] as i32);
                0
            }
            0x14cfa0 => {
                self.actor03DieBack(args[0] as i32);
                0
            }
            0x14cfd8 => {
                self.actor03DieSideA(args[0] as i32);
                0
            }
            0x14d010 => {
                self.actor03DieSideB(args[0] as i32);
                0
            }
            0x14d048 => {
                self.actor03DieSlope(args[0] as i32);
                0
            }
            0x14d06c => {
                self.actor03DieDrop(args[0] as i32);
                0
            }
            0x14d094 => {
                self.actor03Fall88(args[0] as i32);
                0
            }
            0x14d168 => {
                self.actor03Fall90(args[0] as i32);
                0
            }
            0x14d298 => {
                self.actor03Grab66(args[0] as i32);
                0
            }
            0x14d5bc => {
                self.actor03Grabbed67(args[0] as i32);
                0
            }
            0x14d878 => {
                self.actor03Stance59(args[0] as i32);
                0
            }
            0x14daac => {
                self.startNetworkMenu(args[0] as i32);
                0
            }
            0x14db14 => {
                self.returnToNetworkMenu(args[0] as i32);
                0
            }
            0x14dbac => {
                self.resumeNetworkMenu(args[0] as i32);
                0
            }
            0x14dd44 => {
                self.releaseNetworkPanel(args[0] as i32);
                0
            }
            0x14ea70 => {
                self.drawLobbyPanel(args[0] as i32);
                0
            }
            0x14eb14 => {
                self.drawLobbyTextPanel(args[0] as i32);
                0
            }
            0x14ed94 => {
                self.drawStagePanel(args[0] as i32);
                0
            }
            0x14f1f4 => {
                self.drawLobbyList(args[0] as i32);
                0
            }
            0x14fe94 => {
                self.drawSessionInfo(args[0] as i32);
                0
            }
            0x150410 => {
                self.drawLobbyLoadout(args[0] as i32);
                0
            }
            0x1509f4 => {
                self.updateNetworkMenu(args[0] as i32);
                0
            }
            0x150c60 => {
                self.loadNetworkMenu(args[0] as i32);
                0
            }
            0x150dec => {
                self.browseLobby(args[0] as i32);
                0
            }
            0x151c40 => {
                self.selectNetworkStage(args[0] as i32);
                0
            }
            0x152638 => {
                self.connectLobby(args[0] as i32);
                0
            }
            0x152a38 => {
                self.updateHostMenu(args[0] as i32);
                0
            }
            0x1540f8 => {
                self.updateGuestMenu(args[0] as i32);
                0
            }
            0x1550a4 => {
                self.selectNetworkCharacter(args[0] as i32);
                0
            }
            0x1553a0 => {
                self.selectNetworkItems(args[0] as i32);
                0
            }
            0x1555b4 => {
                self.exitNetworkMenu(args[0] as i32);
                0
            }
            0x155998 => {
                self.updateNetworkLogout(args[0] as i32);
                0
            }
            0x155b14 => {
                self.enterNetworkGame(args[0] as i32);
                0
            }
            0x155d1c => {
                self.showDisconnect(args[0] as i32);
                0
            }
            0x156050 => {
                self.updateMissionController(args[0] as i32);
                0
            }
            0x157b70 => self.cleanupMissionController(args[0] as i32) as i32,
            0x157bdc => self.actor69ComboInput(args[0] as i32) as i32,
            0x157e1c => {
                self.actor69ChooseThird(args[0] as i32);
                0
            }
            0x157e8c => {
                self.actor69Chain2(args[0] as i32);
                0
            }
            0x157ee0 => {
                self.actor69Attack51(args[0] as i32);
                0
            }
            0x1587f0 => self.civilianCombat(args[0] as i32) as i32,
            0x158920 => self.civilianStandDown(args[0] as i32) as i32,
            0x1589fc => self.civilianAttacked(args[0] as i32) as i32,
            0x158ad8 => self.civilianInvestigateActor(args[0] as i32) as i32,
            0x158cfc => self.civilianReaction10(args[0] as i32) as i32,
            0x158df8 => self.civilianInvestigatePlayers(args[0] as i32) as i32,
            0x158fb4 => self.civilianInvestigatePosition(args[0] as i32) as i32,
            0x1591a4 => self.civilianIdle(args[0] as i32) as i32,
            0x15e770 => {
                self.startMissionMenu(args[0] as i32);
                0
            }
            0x15ea14 => {
                self.updateMissionMenu(args[0] as i32);
                0
            }
            0x161e08 => {
                self.updateMissionLoad(args[0] as i32);
                0
            }
            0x161f7c => {
                self.startItemSelection(args[0] as i32);
                0
            }
            0x162548 => {
                self.updateItemSelection(args[0] as i32);
                0
            }
            0x164d4c => {
                self.updateMissionFlag(args[0] as i32);
                0
            }
            0x164e44 => self.cleanupMissionFlag(args[0] as i32) as i32,
            0x164ef0 => self.actor102ComboInput(args[0] as i32) as i32,
            0x165868 => {
                self.actor102AltFinish(args[0] as i32);
                0
            }
            0x1658c8 => {
                self.actor102RepeatAlt(args[0] as i32);
                0
            }
            0x16591c => {
                self.actor102Finish(args[0] as i32);
                0
            }
            0x16596c => {
                self.actor102Chain7(args[0] as i32);
                0
            }
            0x165a24 => {
                self.actor102Chain6(args[0] as i32);
                0
            }
            0x165ae4 => {
                self.actor102Chain5(args[0] as i32);
                0
            }
            0x165b58 => {
                self.actor102EarlyFinish(args[0] as i32);
                0
            }
            0x165bb8 => {
                self.actor102Chain4(args[0] as i32);
                0
            }
            0x165c68 => {
                self.actor102Chain3(args[0] as i32);
                0
            }
            0x165d4c => {
                self.actor102Chain2(args[0] as i32);
                0
            }
            0x165da0 => {
                self.actor102Attack51(args[0] as i32);
                0
            }
            0x165e04 => {
                self.actor105EvadeForward(args[0] as i32);
                0
            }
            0x165e28 => {
                self.actor102EvadeBack(args[0] as i32);
                0
            }
            0x165e4c => {
                self.actor102EvadeLeft(args[0] as i32);
                0
            }
            0x165e70 => {
                self.actor102EvadeRight(args[0] as i32);
                0
            }
            0x166204 => {
                self.actor102Grabbed67(args[0] as i32);
                0
            }
            0x166228 => {
                self.actor102Grab70(args[0] as i32);
                0
            }
            0x166254 => {
                self.actor102Grabbed71(args[0] as i32);
                0
            }
            0x166278 => {
                self.actor102Attack56(args[0] as i32);
                0
            }
            0x166390 => {
                self.actor102Grab66(args[0] as i32);
                0
            }
            0x1663bc => {
                self.actor102Grab68(args[0] as i32);
                0
            }
            0x166590 => {
                self.actor102Grabbed69(args[0] as i32);
                0
            }
            0x1667d4 => {
                self.actor102Attack61(args[0] as i32);
                0
            }
            0x166990 => {
                self.actor102Special63(args[0] as i32);
                0
            }
            0x166ae4 => {
                self.actor102Attack52(args[0] as i32);
                0
            }
            0x166b40 => {
                self.actor102Attack53(args[0] as i32);
                0
            }
            0x166b9c => {
                self.actor102Attack55(args[0] as i32);
                0
            }
            0x166bf8 => {
                self.actor102Attack54(args[0] as i32);
                0
            }
            0x166c54 => {
                self.actor102Idle(args[0] as i32);
                0
            }
            0x166c74 => self.actor67ComboInput(args[0] as i32) as i32,
            0x166c9c => {
                self.actor67Chain3(args[0] as i32);
                0
            }
            0x166cec => {
                self.actor67Chain2(args[0] as i32);
                0
            }
            0x166d40 => {
                self.actor67Attack51(args[0] as i32);
                0
            }
            0x166da4 => {
                self.actor67Attack54(args[0] as i32);
                0
            }
            0x166ebc => {
                self.startOptions(args[0] as i32);
                0
            }
            0x166f34 => {
                self.updateOptions(args[0] as i32);
                0
            }
            0x16bbbc => {
                self.startOpening(args[0] as i32);
                0
            }
            0x16bc1c => {
                self.updateOpening(args[0] as i32);
                0
            }
            0x16c378 => {
                self.mission00(args[0] as i32, args[1] as i32);
                0
            }
            0x16c4bc => {
                self.mission01(args[0] as i32, args[1] as i32);
                0
            }
            0x16c600 => {
                self.mission02(args[0] as i32, args[1] as i32);
                0
            }
            0x16c738 => {
                self.mission03(args[0] as i32, args[1] as i32);
                0
            }
            0x16c7d0 => {
                self.mission04(args[0] as i32, args[1] as i32);
                0
            }
            0x16c860 => {
                self.mission05(args[0] as i32, args[1] as i32);
                0
            }
            0x16c9a8 => {
                self.mission06(args[0] as i32, args[1] as i32);
                0
            }
            0x16caec => {
                self.mission07(args[0] as i32, args[1] as i32);
                0
            }
            0x16cc30 => {
                self.mission08(args[0] as i32, args[1] as i32);
                0
            }
            0x16cd74 => {
                self.mission09(args[0] as i32, args[1] as i32);
                0
            }
            0x16ce68 => {
                self.mission10(args[0] as i32, args[1] as i32);
                0
            }
            0x16d02c => {
                self.mission11(args[0] as i32, args[1] as i32);
                0
            }
            0x16d170 => {
                self.mission12(args[0] as i32, args[1] as i32);
                0
            }
            0x16d200 => {
                self.mission13(args[0] as i32, args[1] as i32);
                0
            }
            0x16d2d8 => {
                self.mission14(args[0] as i32, args[1] as i32);
                0
            }
            0x16d41c => {
                self.mission15(args[0] as i32, args[1] as i32);
                0
            }
            0x16d560 => {
                self.mission16(args[0] as i32, args[1] as i32);
                0
            }
            0x16d654 => {
                self.mission17(args[0] as i32, args[1] as i32);
                0
            }
            0x16d7f0 => {
                self.mission18(args[0] as i32, args[1] as i32);
                0
            }
            0x16d988 => {
                self.mission19(args[0] as i32, args[1] as i32);
                0
            }
            0x16da2c => {
                self.mission20(args[0] as i32, args[1] as i32);
                0
            }
            0x16dac4 => {
                self.mission21(args[0] as i32, args[1] as i32);
                0
            }
            0x16dbfc => {
                self.mission22(args[0] as i32, args[1] as i32);
                0
            }
            0x16dd34 => {
                self.mission23(args[0] as i32, args[1] as i32);
                0
            }
            0x16df18 => {
                self.mission24(args[0] as i32, args[1] as i32);
                0
            }
            0x16dfb0 => {
                self.mission25(args[0] as i32, args[1] as i32);
                0
            }
            0x16e0dc => {
                self.mission26(args[0] as i32, args[1] as i32);
                0
            }
            0x16e174 => {
                self.mission27(args[0] as i32, args[1] as i32);
                0
            }
            0x16e218 => {
                self.mission28(args[0] as i32, args[1] as i32);
                0
            }
            0x16e360 => {
                self.mission29(args[0] as i32, args[1] as i32);
                0
            }
            0x16e3f8 => {
                self.mission30(args[0] as i32, args[1] as i32);
                0
            }
            0x16e53c => {
                self.mission31(args[0] as i32, args[1] as i32);
                0
            }
            0x16e684 => {
                self.mission32(args[0] as i32, args[1] as i32);
                0
            }
            0x16e7b8 => {
                self.mission33(args[0] as i32, args[1] as i32);
                0
            }
            0x16e974 => {
                self.mission34(args[0] as i32, args[1] as i32);
                0
            }
            0x16eaa8 => {
                self.mission35(args[0] as i32, args[1] as i32);
                0
            }
            0x16eb8c => {
                self.mission36(args[0] as i32, args[1] as i32);
                0
            }
            0x16ed2c => {
                self.mission37(args[0] as i32, args[1] as i32);
                0
            }
            0x16eefc => {
                self.mission38(args[0] as i32, args[1] as i32);
                0
            }
            0x16f040 => {
                self.mission39(args[0] as i32, args[1] as i32);
                0
            }
            0x16f0d8 => {
                self.mission40(args[0] as i32, args[1] as i32);
                0
            }
            0x16f1cc => {
                self.mission41(args[0] as i32, args[1] as i32);
                0
            }
            0x16f264 => {
                self.mission42(args[0] as i32, args[1] as i32);
                0
            }
            0x16f2fc => {
                self.mission43(args[0] as i32, args[1] as i32);
                0
            }
            0x16f3a0 => {
                self.mission44(args[0] as i32, args[1] as i32);
                0
            }
            0x16f494 => {
                self.mission45(args[0] as i32, args[1] as i32);
                0
            }
            0x16f52c => {
                self.mission46(args[0] as i32, args[1] as i32);
                0
            }
            0x16f5c4 => {
                self.mission47(args[0] as i32, args[1] as i32);
                0
            }
            0x16f668 => {
                self.mission48(args[0] as i32, args[1] as i32);
                0
            }
            0x16f7ac => {
                self.mission49(args[0] as i32, args[1] as i32);
                0
            }
            0x16fdcc => {
                self.updateWindow(args[0] as i32);
                0
            }
            0x170124 => {
                self.drawWindow(args[0] as i32);
                0
            }
            0x170154 => {
                self.startResults(args[0] as i32);
                0
            }
            0x17022c => {
                self.updateResults(args[0] as i32);
                0
            }
            0x177010 => self.cleanupResults(args[0] as i32) as i32,
            0x177034 => {
                self.updateNetworkResults(args[0] as i32);
                0
            }
            0x178748 => self.cleanupNetworkResults(args[0] as i32) as i32,
            0x178820 => {
                self.challenge00(args[0] as i32, args[1] as i32);
                0
            }
            0x178914 => {
                self.challenge01(args[0] as i32, args[1] as i32);
                0
            }
            0x1789ac => {
                self.challenge02(args[0] as i32, args[1] as i32);
                0
            }
            0x178a44 => {
                self.challenge03(args[0] as i32, args[1] as i32);
                0
            }
            0x178b9c => {
                self.challenge04(args[0] as i32, args[1] as i32);
                0
            }
            0x178ce0 => {
                self.challenge05(args[0] as i32, args[1] as i32);
                0
            }
            0x178de0 => {
                self.challenge06(args[0] as i32, args[1] as i32);
                0
            }
            0x178e84 => {
                self.challenge07(args[0] as i32, args[1] as i32);
                0
            }
            0x178fb0 => {
                self.challenge08(args[0] as i32, args[1] as i32);
                0
            }
            0x1790e4 => {
                self.challenge09(args[0] as i32, args[1] as i32);
                0
            }
            0x17922c => {
                self.challenge10(args[0] as i32, args[1] as i32);
                0
            }
            0x1793f0 => {
                self.challenge11(args[0] as i32, args[1] as i32);
                0
            }
            0x1795a0 => {
                self.challenge12(args[0] as i32, args[1] as i32);
                0
            }
            0x1796e4 => {
                self.challenge13(args[0] as i32, args[1] as i32);
                0
            }
            0x17989c => {
                self.challenge14(args[0] as i32, args[1] as i32);
                0
            }
            0x179a80 => {
                self.challenge15(args[0] as i32, args[1] as i32);
                0
            }
            0x179b58 => {
                self.challenge16(args[0] as i32, args[1] as i32);
                0
            }
            0x179cfc => {
                self.challenge17(args[0] as i32, args[1] as i32);
                0
            }
            0x179e44 => {
                self.challenge18(args[0] as i32, args[1] as i32);
                0
            }
            0x179f7c => {
                self.challenge19(args[0] as i32, args[1] as i32);
                0
            }
            0x17a1b8 => {
                self.updateGameOver(args[0] as i32);
                0
            }
            0x17b220 => self.cleanupGameOver(args[0] as i32) as i32,
            0x17b4e0 => self.cleanupWater(args[0] as i32) as i32,
            0x17b544 => {
                self.updateWater(args[0] as i32);
                0
            }
            0x17b63c => {
                self.drawWater(args[0] as i32);
                0
            }
            0x17dc40 => {
                self.slopeNorth200(
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                    args[5] as i32,
                );
                0
            }
            0x17f81c => {
                self.slopeSouth200(
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                    args[5] as i32,
                );
                0
            }
            0x1813f8 => {
                self.slopeWest200(
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                    args[5] as i32,
                );
                0
            }
            0x182fd4 => {
                self.slopeEast200(
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                    args[5] as i32,
                );
                0
            }
            0x184bb0 => {
                self.slopeNorth100(
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                    args[5] as i32,
                );
                0
            }
            0x18678c => {
                self.slopeSouth100(
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                    args[5] as i32,
                );
                0
            }
            0x188368 => {
                self.slopeWest100(
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                    args[5] as i32,
                );
                0
            }
            0x189f44 => {
                self.slopeEast100(
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                    args[5] as i32,
                );
                0
            }
            0x18bb20 => {
                self.buildSolidBlock(
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                    args[5] as i32,
                );
                0
            }
            0x18da10 => {
                self.buildPlatform(
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                    args[5] as i32,
                );
                0
            }
            0x18e4c0 => {
                self.buildEmptyBlock(
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                    args[5] as i32,
                );
                0
            }
            0x18e5d4 => {
                self.buildRecessedBlock(
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                    args[5] as i32,
                );
                0
            }
            0x190468 => {
                self.buildSplitSlabs(
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                    args[5] as i32,
                );
                0
            }
            0x193fec => {
                self.buildStackedSlabs(
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                    args[5] as i32,
                );
                0
            }
            0x197758 => {
                self.buildIndexedOpenBlock(
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                    args[5] as i32,
                );
                0
            }
            0x1990e4 => {
                self.buildCappedBlock(
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                    args[5] as i32,
                );
                0
            }
            0x19c470 => {
                self.buildOpenBlock(
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                    args[5] as i32,
                );
                0
            }
            0x19dbe4 => {
                self.buildIndexedCap(
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                    args[5] as i32,
                );
                0
            }
            0x1a2328 => {
                self.buildTaggedBlock(
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                    args[5] as i32,
                );
                0
            }
            0x1a3e80 => {
                self.alternateSlopeNorth200(
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                    args[5] as i32,
                );
                0
            }
            0x1a5a5c => {
                self.alternateSlopeSouth200(
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                    args[5] as i32,
                );
                0
            }
            0x1a7638 => {
                self.alternateSlopeWest200(
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                    args[5] as i32,
                );
                0
            }
            0x1a9214 => {
                self.alternateSlopeEast200(
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                    args[5] as i32,
                );
                0
            }
            0x1aadf0 => {
                self.peakC200(
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                    args[5] as i32,
                );
                0
            }
            0x1aca78 => {
                self.peakB200(
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                    args[5] as i32,
                );
                0
            }
            0x1ae6f4 => {
                self.peakD200(
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                    args[5] as i32,
                );
                0
            }
            0x1b0370 => {
                self.peakA200(
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                    args[5] as i32,
                );
                0
            }
            0x1b1ff8 => {
                self.peakC100(
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                    args[5] as i32,
                );
                0
            }
            0x1b3c80 => {
                self.peakB100(
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                    args[5] as i32,
                );
                0
            }
            0x1b58fc => {
                self.peakD100(
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                    args[5] as i32,
                );
                0
            }
            0x1b7578 => {
                self.peakA100(
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                    args[5] as i32,
                );
                0
            }
            0x1b9200 => {
                self.dipB200(
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                    args[5] as i32,
                );
                0
            }
            0x1bad48 => {
                self.dipC200(
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                    args[5] as i32,
                );
                0
            }
            0x1bc890 => {
                self.dipA200(
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                    args[5] as i32,
                );
                0
            }
            0x1be3cc => {
                self.dipD200(
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                    args[5] as i32,
                );
                0
            }
            0x1bff20 => {
                self.dipB100(
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                    args[5] as i32,
                );
                0
            }
            0x1c1a68 => {
                self.dipC100(
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                    args[5] as i32,
                );
                0
            }
            0x1c35b0 => {
                self.dipA100(
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                    args[5] as i32,
                );
                0
            }
            0x1c50ec => {
                self.dipD100(
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                    args[5] as i32,
                );
                0
            }
            0x1c704c => {
                self.buildPanelF0(
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                    args[5] as i32,
                );
                0
            }
            0x1c764c => {
                self.buildPanelE4(
                    args[0] as i32,
                    args[1] as i32,
                    args[2] as i32,
                    args[3] as i32,
                    args[4] as i32,
                    args[5] as i32,
                );
                0
            }
            0x1c7c4c => {
                self.buildMapMeshes(args[0] as i32);
                0
            }
            0x1c8ddc => self.cleanupMeshBuild(args[0] as i32) as i32,
            0x1c9270 => {
                self.actor06ReverseEnd(args[0] as i32);
                0
            }
            0x1c9290 => {
                self.actor06StraightEnd(args[0] as i32);
                0
            }
            0x1c92b0 => {
                self.actor06Chain3(args[0] as i32);
                0
            }
            0x1c9318 => {
                self.actor06Chain2(args[0] as i32);
                0
            }
            0x1c9380 => {
                self.actor06Combo(args[0] as i32);
                0
            }
            0x1c942c => {
                self.actor06Attack51(args[0] as i32);
                0
            }
            0x1c989c => {
                self.actor06Grabbed67(args[0] as i32);
                0
            }
            0x1c98c0 => {
                self.actor06Grab70(args[0] as i32);
                0
            }
            0x1c98ec => {
                self.actor06Grabbed71(args[0] as i32);
                0
            }
            0x1c9910 => {
                self.actor06Special57(args[0] as i32);
                0
            }
            0x1c9a28 => {
                self.actor06Grab66(args[0] as i32);
                0
            }
            0x1c9a54 => {
                self.actor06Grab68(args[0] as i32);
                0
            }
            0x1c9c28 => {
                self.actor06Grabbed69(args[0] as i32);
                0
            }
            0x1c9e6c => {
                self.actor06Attack61(args[0] as i32);
                0
            }
            0x1ca048 => {
                self.actor06Special63(args[0] as i32);
                0
            }
            0x1ca1a4 => {
                self.actor06Attack111(args[0] as i32);
                0
            }
            0x1ca200 => {
                self.actor06KillFront(args[0] as i32);
                0
            }
            0x1ca230 => {
                self.actor06KillBack(args[0] as i32);
                0
            }
            0x1ca260 => {
                self.actor06KillSideA(args[0] as i32);
                0
            }
            0x1ca290 => {
                self.actor06KillSideB(args[0] as i32);
                0
            }
            0x1ca2c0 => {
                self.actor06KillSlope(args[0] as i32);
                0
            }
            0x1ca2f0 => {
                self.actor06KillDrop(args[0] as i32);
                0
            }
            0x1ca320 => {
                self.actor06DieFront(args[0] as i32);
                0
            }
            0x1ca340 => {
                self.actor06DieBack(args[0] as i32);
                0
            }
            0x1ca374 => {
                self.actor06DieSideA(args[0] as i32);
                0
            }
            0x1ca394 => {
                self.actor06DieSideB(args[0] as i32);
                0
            }
            0x1ca3b4 => {
                self.actor06DieSlope(args[0] as i32);
                0
            }
            0x1ca3d8 => {
                self.actor06DieDrop(args[0] as i32);
                0
            }
            0x1ca624 => self.cleanupDoors(args[0] as i32) as i32,
            0x1ca738 => {
                self.updateDoors(args[0] as i32);
                0
            }
            0x1cc890 => {
                self.actor103Attack55(args[0] as i32);
                0
            }
            0x1cc8ec => {
                self.actor103Grab68(args[0] as i32);
                0
            }
            0x1ccb8c => {
                self.actor103Grabbed69(args[0] as i32);
                0
            }
            0x1ccbd0 => {
                self.actor103Grabbed67(args[0] as i32);
                0
            }
            0x1ccc08 => {
                self.actor103Attack53(args[0] as i32);
                0
            }
            0x1ccc64 => {
                self.actor103Attack54(args[0] as i32);
                0
            }
            0x1ccd48 => {
                self.actor07Finisher(args[0] as i32);
                0
            }
            0x1ccd68 => {
                self.actor07Chain3(args[0] as i32);
                0
            }
            0x1ccdd0 => {
                self.actor07Chain2(args[0] as i32);
                0
            }
            0x1cce38 => {
                self.actor07Combo(args[0] as i32);
                0
            }
            0x1ccedc => {
                self.actor07Attack51(args[0] as i32);
                0
            }
            0x1ccfd4 => {
                self.actor07Attack61(args[0] as i32);
                0
            }
            0x1cd030 => {
                self.actor07Grab68(args[0] as i32);
                0
            }
            0x1cd2d0 => {
                self.actor07Grabbed69(args[0] as i32);
                0
            }
            0x1cd314 => {
                self.actor07Grab66(args[0] as i32);
                0
            }
            0x1cd340 => {
                self.actor07Grabbed67(args[0] as i32);
                0
            }
            0x1cd378 => {
                self.actor07Attack63(args[0] as i32);
                0
            }
            0x1cd45c => {
                self.actor07KillFront(args[0] as i32);
                0
            }
            0x1cd48c => {
                self.actor07KillBack(args[0] as i32);
                0
            }
            0x1cd4bc => {
                self.actor07KillSideA(args[0] as i32);
                0
            }
            0x1cd4ec => {
                self.actor07KillSideB(args[0] as i32);
                0
            }
            0x1cd51c => {
                self.actor07KillSlope(args[0] as i32);
                0
            }
            0x1cd54c => {
                self.actor07KillDrop(args[0] as i32);
                0
            }
            0x1cd57c => {
                self.actor07DieFront(args[0] as i32);
                0
            }
            0x1cd59c => {
                self.actor07DieBack(args[0] as i32);
                0
            }
            0x1cd5d4 => {
                self.actor07DieSideA(args[0] as i32);
                0
            }
            0x1cd5f4 => {
                self.actor07DieSideB(args[0] as i32);
                0
            }
            0x1cd614 => {
                self.actor07DieSlope(args[0] as i32);
                0
            }
            0x1cd638 => {
                self.actor07DieDrop(args[0] as i32);
                0
            }
            0x1cd664 => {
                self.actor97Attack53(args[0] as i32);
                0
            }
            0x1cd8d0 => {
                self.actor97Attack64(args[0] as i32);
                0
            }
            0x1cd914 => {
                self.actor97Attack65(args[0] as i32);
                0
            }
            0x1cd938 => {
                self.actor104Attack53(args[0] as i32);
                0
            }
            0x1cdb58 => {
                self.actor104Attack55(args[0] as i32);
                0
            }
            0x1cdd44 => {
                self.actor104Attack54(args[0] as i32);
                0
            }
            0x1cdf30 => {
                self.actor104Attack56(args[0] as i32);
                0
            }
            0x1ce058 => {
                self.actor104Attack64(args[0] as i32);
                0
            }
            0x1ce0b4 => {
                self.actor104Attack65(args[0] as i32);
                0
            }
            0x1ce24c => {
                self.actor104Attack51(args[0] as i32);
                0
            }
            0x1ce324 => {
                self.actor104Grabbed67(args[0] as i32);
                0
            }
            0x1ce35c => {
                self.actor08Attack61(args[0] as i32);
                0
            }
            0x1ce57c => {
                self.actor08ReverseAttack(args[0] as i32);
                0
            }
            0x1ce768 => {
                self.actor08Attack58(args[0] as i32);
                0
            }
            0x1ce954 => {
                self.actor08Attack53(args[0] as i32);
                0
            }
            0x1ce9bc => {
                self.actor08Attack56(args[0] as i32);
                0
            }
            0x1ceae4 => {
                self.actor08Chain2(args[0] as i32);
                0
            }
            0x1ceb5c => {
                self.actor08Combo(args[0] as i32);
                0
            }
            0x1cec00 => {
                self.actor08Attack51(args[0] as i32);
                0
            }
            0x1cecf8 => {
                self.actor08Grabbed67(args[0] as i32);
                0
            }
            0x1ced18 => {
                self.actor08KillFront(args[0] as i32);
                0
            }
            0x1ced48 => {
                self.actor08KillBack(args[0] as i32);
                0
            }
            0x1ced78 => {
                self.actor08KillSideA(args[0] as i32);
                0
            }
            0x1ceda8 => {
                self.actor08KillSideB(args[0] as i32);
                0
            }
            0x1cedd8 => {
                self.actor08KillSlope(args[0] as i32);
                0
            }
            0x1cee08 => {
                self.actor08KillDrop(args[0] as i32);
                0
            }
            0x1cee38 => {
                self.actor08DieFront(args[0] as i32);
                0
            }
            0x1cee58 => {
                self.actor08DieBack(args[0] as i32);
                0
            }
            0x1cee90 => {
                self.actor08DieSideA(args[0] as i32);
                0
            }
            0x1ceeb0 => {
                self.actor08DieSideB(args[0] as i32);
                0
            }
            0x1ceed0 => {
                self.actor08DieSlope(args[0] as i32);
                0
            }
            0x1ceef4 => {
                self.actor08DieDrop(args[0] as i32);
                0
            }
            0x1cf008 => {
                self.wallHug30(args[0] as i32);
                0
            }
            0x1d04d0 => {
                self.wallJump30(args[0] as i32);
                0
            }
            0x1d07d0 => {
                self.actor30Attack61(args[0] as i32);
                0
            }
            0x1d08e0 => {
                self.actor30Special112(args[0] as i32);
                0
            }
            0x1d0a08 => {
                self.actor30Attack53(args[0] as i32);
                0
            }
            0x1d0ae8 => {
                self.actor30Attack51(args[0] as i32);
                0
            }
            0x1d0ee8 => {
                self.actor30Grab66(args[0] as i32);
                0
            }
            0x1d0f0c => {
                self.actor30Grab68(args[0] as i32);
                0
            }
            0x1d12ac => {
                self.actor30Grabbed67(args[0] as i32);
                0
            }
            0x1d12d0 => {
                self.actor30Grabbed69(args[0] as i32);
                0
            }
            0x1d12f4 => {
                self.actor30KillFront(args[0] as i32);
                0
            }
            0x1d1324 => {
                self.actor30KillBack(args[0] as i32);
                0
            }
            0x1d1354 => {
                self.actor30KillSideA(args[0] as i32);
                0
            }
            0x1d1384 => {
                self.actor30KillSideB(args[0] as i32);
                0
            }
            0x1d13b4 => {
                self.actor30KillSlope(args[0] as i32);
                0
            }
            0x1d13e4 => {
                self.actor30KillDrop(args[0] as i32);
                0
            }
            0x1d1414 => {
                self.actor30DieFront(args[0] as i32);
                0
            }
            0x1d1434 => {
                self.actor30DieBack(args[0] as i32);
                0
            }
            0x1d1468 => {
                self.actor30DieSideA(args[0] as i32);
                0
            }
            0x1d1488 => {
                self.actor30DieSideB(args[0] as i32);
                0
            }
            0x1d14a8 => {
                self.actor30DieSlope(args[0] as i32);
                0
            }
            0x1d14cc => {
                self.actor30DieDrop(args[0] as i32);
                0
            }
            0x1d14f8 => self.actor105ComboInput(args[0] as i32) as i32,
            0x1d1ec0 => {
                self.actor105AltFinish(args[0] as i32);
                0
            }
            0x1d1f3c => {
                self.actor105AltThird(args[0] as i32);
                0
            }
            0x1d201c => {
                self.actor105AltSecond(args[0] as i32);
                0
            }
            0x1d2070 => {
                self.actor105AltFirst(args[0] as i32);
                0
            }
            0x1d20c4 => {
                self.actor105Chain5(args[0] as i32);
                0
            }
            0x1d21a8 => {
                self.actor105EarlyFinish(args[0] as i32);
                0
            }
            0x1d2220 => {
                self.actor105Chain6(args[0] as i32);
                0
            }
            0x1d22e0 => {
                self.actor105Chain4(args[0] as i32);
                0
            }
            0x1d23c4 => {
                self.actor105Chain3(args[0] as i32);
                0
            }
            0x1d2450 => {
                self.actor105Chain2(args[0] as i32);
                0
            }
            0x1d24a4 => {
                self.actor105Attack51(args[0] as i32);
                0
            }
            0x1d2508 => {
                self.actor105Attack53(args[0] as i32);
                0
            }
            0x1d2670 => {
                self.actor105Grab66(args[0] as i32);
                0
            }
            0x1d269c => {
                self.actor105Grabbed67(args[0] as i32);
                0
            }
            0x1d26e0 => {
                self.actor105Grab68(args[0] as i32);
                0
            }
            0x1d270c => {
                self.actor105Grabbed69(args[0] as i32);
                0
            }
            0x1d2738 => {
                self.actor105Grab70(args[0] as i32);
                0
            }
            0x1d2a30 => {
                self.actor105Grabbed71(args[0] as i32);
                0
            }
            0x1d2c48 => {
                self.actor105Special54(args[0] as i32);
                0
            }
            0x1d2db4 => {
                self.actor105Special57(args[0] as i32);
                0
            }
            0x1d2e94 => {
                self.actor09EndReversal(args[0] as i32);
                0
            }
            0x1d2ee4 => {
                self.actor09EndStraight(args[0] as i32);
                0
            }
            0x1d2f34 => {
                self.actor09EndEarlyTurn(args[0] as i32);
                0
            }
            0x1d2f84 => {
                self.actor09TurnThird(args[0] as i32);
                0
            }
            0x1d2fd8 => {
                self.actor09ChooseFourth(args[0] as i32);
                0
            }
            0x1d3084 => {
                self.actor09StraightThird(args[0] as i32);
                0
            }
            0x1d30d8 => {
                self.actor09ChooseSecond(args[0] as i32);
                0
            }
            0x1d3184 => {
                self.actor09Combo(args[0] as i32);
                0
            }
            0x1d31e8 => {
                self.actor09Attack51(args[0] as i32);
                0
            }
            0x1d32a0 => {
                self.actor09Attack61(args[0] as i32);
                0
            }
            0x1d3408 => {
                self.actor09Grab66(args[0] as i32);
                0
            }
            0x1d3434 => {
                self.actor09Grabbed67(args[0] as i32);
                0
            }
            0x1d3460 => {
                self.actor09Special112(args[0] as i32);
                0
            }
            0x1d3540 => {
                self.actor09Grab68(args[0] as i32);
                0
            }
            0x1d356c => {
                self.actor09Grabbed69(args[0] as i32);
                0
            }
            0x1d35a4 => {
                self.actor09Special53(args[0] as i32);
                0
            }
            0x1d3710 => {
                self.actor09Attack53(args[0] as i32);
                0
            }
            0x1d3778 => {
                self.actor09Grab70(args[0] as i32);
                0
            }
            0x1d3a70 => {
                self.actor09Grabbed71(args[0] as i32);
                0
            }
            0x1d3c88 => {
                self.actor09KillFront(args[0] as i32);
                0
            }
            0x1d3cb8 => {
                self.actor09KillBack(args[0] as i32);
                0
            }
            0x1d3ce8 => {
                self.actor09KillSideA(args[0] as i32);
                0
            }
            0x1d3d18 => {
                self.actor09KillSideB(args[0] as i32);
                0
            }
            0x1d3d48 => {
                self.actor09KillSlope(args[0] as i32);
                0
            }
            0x1d3d78 => {
                self.actor09KillDrop(args[0] as i32);
                0
            }
            0x1d3da8 => {
                self.actor09DieFront(args[0] as i32);
                0
            }
            0x1d3dc8 => {
                self.actor09DieBack(args[0] as i32);
                0
            }
            0x1d3e00 => {
                self.actor09DieSideA(args[0] as i32);
                0
            }
            0x1d3e20 => {
                self.actor09DieSideB(args[0] as i32);
                0
            }
            0x1d3e40 => {
                self.actor09DieSlope(args[0] as i32);
                0
            }
            0x1d3e64 => {
                self.actor09DieDrop(args[0] as i32);
                0
            }
            0x1d3e8c => {
                self.actor04End(args[0] as i32);
                0
            }
            0x1d3e94 => {
                self.actor04Chain6(args[0] as i32);
                0
            }
            0x1d3efc => {
                self.actor04Chain5(args[0] as i32);
                0
            }
            0x1d3f64 => {
                self.actor04Chain4(args[0] as i32);
                0
            }
            0x1d3fcc => {
                self.actor04Chain3(args[0] as i32);
                0
            }
            0x1d4034 => {
                self.actor04Chain2(args[0] as i32);
                0
            }
            0x1d409c => {
                self.actor04Combo(args[0] as i32);
                0
            }
            0x1d4100 => {
                self.actor04Attack51(args[0] as i32);
                0
            }
            0x1d41b8 => {
                self.actor04Attack61(args[0] as i32);
                0
            }
            0x1d436c => {
                self.actor04Grab68(args[0] as i32);
                0
            }
            0x1d4638 => {
                self.actor04Grabbed69(args[0] as i32);
                0
            }
            0x1d4958 => {
                self.actor04Grab66(args[0] as i32);
                0
            }
            0x1d4984 => {
                self.actor04Grabbed67(args[0] as i32);
                0
            }
            0x1d49c8 => {
                self.actor04Special53(args[0] as i32);
                0
            }
            0x1d4ba4 => {
                self.actor04Attack53(args[0] as i32);
                0
            }
            0x1d4c0c => {
                self.actor04Grab70(args[0] as i32);
                0
            }
            0x1d4dc4 => {
                self.actor04Grabbed71(args[0] as i32);
                0
            }
            0x1d511c => {
                self.actor04KillFront(args[0] as i32);
                0
            }
            0x1d514c => {
                self.actor04KillBack(args[0] as i32);
                0
            }
            0x1d517c => {
                self.actor04KillSideA(args[0] as i32);
                0
            }
            0x1d51ac => {
                self.actor04KillSideB(args[0] as i32);
                0
            }
            0x1d51dc => {
                self.actor04KillSlope(args[0] as i32);
                0
            }
            0x1d520c => {
                self.actor04KillDrop(args[0] as i32);
                0
            }
            0x1d523c => {
                self.actor04DieFront(args[0] as i32);
                0
            }
            0x1d5268 => {
                self.actor04DieBack(args[0] as i32);
                0
            }
            0x1d529c => {
                self.actor04DieSideA(args[0] as i32);
                0
            }
            0x1d52d0 => {
                self.actor04DieSideB(args[0] as i32);
                0
            }
            0x1d5304 => {
                self.actor04DieSlope(args[0] as i32);
                0
            }
            0x1d5328 => {
                self.actor04DieDrop(args[0] as i32);
                0
            }
            0x1d5350 => {
                self.actor12AutoTurnEnd(args[0] as i32);
                0
            }
            0x1d5358 => {
                self.actor12AutoEnd(args[0] as i32);
                0
            }
            0x1d5360 => {
                self.actor12AutoFinish(args[0] as i32);
                0
            }
            0x1d53c8 => {
                self.actor12AutoTurn(args[0] as i32);
                0
            }
            0x1d5478 => {
                self.actor12StraightEnd(args[0] as i32);
                0
            }
            0x1d5480 => {
                self.actor12StraightFinish(args[0] as i32);
                0
            }
            0x1d54e8 => {
                self.actor12Straight(args[0] as i32);
                0
            }
            0x1d5598 => {
                self.actor12RepeatEnd(args[0] as i32);
                0
            }
            0x1d55a0 => {
                self.actor12RepeatFinish(args[0] as i32);
                0
            }
            0x1d5608 => {
                self.actor12RepeatTwice(args[0] as i32);
                0
            }
            0x1d56b8 => {
                self.actor12Repeat(args[0] as i32);
                0
            }
            0x1d5768 => {
                self.actor12ReverseEnd(args[0] as i32);
                0
            }
            0x1d5770 => {
                self.actor12ReverseFinish(args[0] as i32);
                0
            }
            0x1d57d8 => {
                self.actor12ReverseFourth(args[0] as i32);
                0
            }
            0x1d5840 => {
                self.actor12ReverseThird(args[0] as i32);
                0
            }
            0x1d58a8 => {
                self.actor12Reverse(args[0] as i32);
                0
            }
            0x1d5958 => {
                self.actor12Combo(args[0] as i32);
                0
            }
            0x1d5a04 => {
                self.actor12Attack51(args[0] as i32);
                0
            }
            0x1d5b04 => {
                self.actor12Special53(args[0] as i32);
                0
            }
            0x1d5c8c => {
                self.actor12Attack53(args[0] as i32);
                0
            }
            0x1d5cf4 => {
                self.actor12Grab66(args[0] as i32);
                0
            }
            0x1d5d20 => {
                self.actor12Grabbed67(args[0] as i32);
                0
            }
            0x1d5d64 => {
                self.actor12KillFront(args[0] as i32);
                0
            }
            0x1d5d94 => {
                self.actor12KillBack(args[0] as i32);
                0
            }
            0x1d5dc4 => {
                self.actor12KillSideA(args[0] as i32);
                0
            }
            0x1d5df4 => {
                self.actor12KillSideB(args[0] as i32);
                0
            }
            0x1d5e24 => {
                self.actor12KillSlope(args[0] as i32);
                0
            }
            0x1d5e54 => {
                self.actor12KillDrop(args[0] as i32);
                0
            }
            0x1d5e84 => {
                self.actor12DieFront(args[0] as i32);
                0
            }
            0x1d5ea4 => {
                self.actor12DieBack(args[0] as i32);
                0
            }
            0x1d5ed8 => {
                self.actor12DieSideA(args[0] as i32);
                0
            }
            0x1d5ef8 => {
                self.actor12DieSideB(args[0] as i32);
                0
            }
            0x1d5f18 => {
                self.actor12DieSlope(args[0] as i32);
                0
            }
            0x1d5f3c => {
                self.actor12DieDrop(args[0] as i32);
                0
            }
            0x1d5f68 => {
                self.actor10End(args[0] as i32);
                0
            }
            0x1d5f70 => {
                self.actor10Chain2(args[0] as i32);
                0
            }
            0x1d5fc4 => {
                self.actor10Combo(args[0] as i32);
                0
            }
            0x1d6068 => {
                self.actor10Attack51(args[0] as i32);
                0
            }
            0x1d6160 => {
                self.actor10Grab66(args[0] as i32);
                0
            }
            0x1d618c => {
                self.actor10Grabbed67(args[0] as i32);
                0
            }
            0x1d61b8 => {
                self.actor10Attack61(args[0] as i32);
                0
            }
            0x1d6330 => {
                self.actor10Grab68(args[0] as i32);
                0
            }
            0x1d635c => {
                self.actor10Grabbed69(args[0] as i32);
                0
            }
            0x1d63a0 => {
                self.actor10ReverseAttack(args[0] as i32);
                0
            }
            0x1d65f8 => {
                self.actor10Attack53(args[0] as i32);
                0
            }
            0x1d6660 => {
                self.actor10KillFront(args[0] as i32);
                0
            }
            0x1d6690 => {
                self.actor10KillBack(args[0] as i32);
                0
            }
            0x1d66c0 => {
                self.actor10KillSideA(args[0] as i32);
                0
            }
            0x1d66f0 => {
                self.actor10KillSideB(args[0] as i32);
                0
            }
            0x1d6720 => {
                self.actor10KillSlope(args[0] as i32);
                0
            }
            0x1d6750 => {
                self.actor10KillDrop(args[0] as i32);
                0
            }
            0x1d6780 => {
                self.actor10DieFront(args[0] as i32);
                0
            }
            0x1d67a0 => {
                self.actor10DieBack(args[0] as i32);
                0
            }
            0x1d67d8 => {
                self.actor10DieSideA(args[0] as i32);
                0
            }
            0x1d67f8 => {
                self.actor10DieSideB(args[0] as i32);
                0
            }
            0x1d6818 => {
                self.actor10DieSlope(args[0] as i32);
                0
            }
            0x1d683c => {
                self.actor10DieDrop(args[0] as i32);
                0
            }
            0x1d6868 => {
                self.actor11End(args[0] as i32);
                0
            }
            0x1d6870 => {
                self.actor11Combo(args[0] as i32);
                0
            }
            0x1d68d4 => {
                self.actor11Attack51(args[0] as i32);
                0
            }
            0x1d698c => {
                self.actor11KillFront(args[0] as i32);
                0
            }
            0x1d69bc => {
                self.actor11KillBack(args[0] as i32);
                0
            }
            0x1d69ec => {
                self.actor11KillSideA(args[0] as i32);
                0
            }
            0x1d6a1c => {
                self.actor11KillSideB(args[0] as i32);
                0
            }
            0x1d6a4c => {
                self.actor11KillSlope(args[0] as i32);
                0
            }
            0x1d6a7c => {
                self.actor11KillDrop(args[0] as i32);
                0
            }
            0x1d6aac => {
                self.actor11DieFront(args[0] as i32);
                0
            }
            0x1d6acc => {
                self.actor11DieBack(args[0] as i32);
                0
            }
            0x1d6b04 => {
                self.actor11DieSideA(args[0] as i32);
                0
            }
            0x1d6b24 => {
                self.actor11DieSideB(args[0] as i32);
                0
            }
            0x1d6b44 => {
                self.actor11DieSlope(args[0] as i32);
                0
            }
            0x1d6b68 => {
                self.actor11DieDrop(args[0] as i32);
                0
            }
            0x1d6b94 => {
                self.actor11Special53(args[0] as i32);
                0
            }
            0x1d6e84 => {
                self.actor11Attack53(args[0] as i32);
                0
            }
            0x1d6eec => {
                self.actor11Attack61(args[0] as i32);
                0
            }
            0x1d6fcc => {
                self.actor11Grab68(args[0] as i32);
                0
            }
            0x1d71fc => {
                self.actor11Grabbed69(args[0] as i32);
                0
            }
            0x1d755c => {
                self.actor11Grab66(args[0] as i32);
                0
            }
            0x1d7860 => {
                self.actor11Grabbed67(args[0] as i32);
                0
            }
            0x1d7a10 => {
                self.actor13End(args[0] as i32);
                0
            }
            0x1d7a18 => {
                self.actor13Combo(args[0] as i32);
                0
            }
            0x1d7a7c => {
                self.actor13Attack51(args[0] as i32);
                0
            }
            0x1d7b34 => {
                self.actor13Grab66(args[0] as i32);
                0
            }
            0x1d7b60 => {
                self.actor13Grabbed67(args[0] as i32);
                0
            }
            0x1d7ef0 => {
                self.actor13Special53(args[0] as i32);
                0
            }
            0x1d8068 => {
                self.actor13Attack53(args[0] as i32);
                0
            }
            0x1d80d0 => {
                self.actor13Grab68(args[0] as i32);
                0
            }
            0x1d8160 => {
                self.actor13Grabbed69(args[0] as i32);
                0
            }
            0x1d84a8 => {
                self.actor13Attack61(args[0] as i32);
                0
            }
            0x1d8704 => {
                self.actor13Special52(args[0] as i32);
                0
            }
            0x1d8844 => {
                self.actor13Attack52(args[0] as i32);
                0
            }
            0x1d88ac => {
                self.actor13KillFront(args[0] as i32);
                0
            }
            0x1d88dc => {
                self.actor13KillBack(args[0] as i32);
                0
            }
            0x1d890c => {
                self.actor13KillSideA(args[0] as i32);
                0
            }
            0x1d893c => {
                self.actor13KillSideB(args[0] as i32);
                0
            }
            0x1d896c => {
                self.actor13KillSlope(args[0] as i32);
                0
            }
            0x1d899c => {
                self.actor13KillDrop(args[0] as i32);
                0
            }
            0x1d89cc => {
                self.actor13DieFront(args[0] as i32);
                0
            }
            0x1d89ec => {
                self.actor13DieBack(args[0] as i32);
                0
            }
            0x1d8a20 => {
                self.actor13DieSideA(args[0] as i32);
                0
            }
            0x1d8a40 => {
                self.actor13DieSideB(args[0] as i32);
                0
            }
            0x1d8a60 => {
                self.actor13DieSlope(args[0] as i32);
                0
            }
            0x1d8a84 => {
                self.actor13DieDrop(args[0] as i32);
                0
            }
            0x1d8ab0 => {
                self.actor14End(args[0] as i32);
                0
            }
            0x1d8ab8 => {
                self.actor14Chain3(args[0] as i32);
                0
            }
            0x1d8b20 => {
                self.actor14Chain2(args[0] as i32);
                0
            }
            0x1d8b88 => {
                self.actor14Combo(args[0] as i32);
                0
            }
            0x1d8bec => {
                self.actor14Attack51(args[0] as i32);
                0
            }
            0x1d8ca4 => {
                self.actor14Attack61(args[0] as i32);
                0
            }
            0x1d8dd8 => {
                self.actor14Grab68(args[0] as i32);
                0
            }
            0x1d90d0 => {
                self.actor14Grabbed69(args[0] as i32);
                0
            }
            0x1d9114 => {
                self.actor14Grab66(args[0] as i32);
                0
            }
            0x1d9140 => {
                self.actor14Grabbed67(args[0] as i32);
                0
            }
            0x1d916c => {
                self.actor14KillFront(args[0] as i32);
                0
            }
            0x1d919c => {
                self.actor14KillBack(args[0] as i32);
                0
            }
            0x1d91cc => {
                self.actor14KillSideA(args[0] as i32);
                0
            }
            0x1d91fc => {
                self.actor14KillSideB(args[0] as i32);
                0
            }
            0x1d922c => {
                self.actor14KillSlope(args[0] as i32);
                0
            }
            0x1d925c => {
                self.actor14KillDrop(args[0] as i32);
                0
            }
            0x1d928c => {
                self.actor14DieFront(args[0] as i32);
                0
            }
            0x1d92ac => {
                self.actor14DieBack(args[0] as i32);
                0
            }
            0x1d92e4 => {
                self.actor14DieSideA(args[0] as i32);
                0
            }
            0x1d9304 => {
                self.actor14DieSideB(args[0] as i32);
                0
            }
            0x1d9324 => {
                self.actor14DieSlope(args[0] as i32);
                0
            }
            0x1d9348 => {
                self.actor14DieDrop(args[0] as i32);
                0
            }
            0x1d9374 => {
                self.actor42WaitForTarget(args[0] as i32);
                0
            }
            0x1d9510 => {
                self.actor42WaitForCalm(args[0] as i32);
                0
            }
            0x1d95b0 => {
                self.actor45SingleShot(args[0] as i32);
                0
            }
            0x1d9738 => {
                self.actor45Burst(args[0] as i32);
                0
            }
            0x1d9a84 => {
                self.updateSpikeTrap(args[0] as i32);
                0
            }
            0x1d9ed0 => self.cleanupSpikeTrap(args[0] as i32) as i32,
            0x1d9ef4 => {
                self.idleFallingSpike(args[0] as i32);
                0
            }
            0x1d9efc => {
                self.updateFallingSpike(args[0] as i32);
                0
            }
            0x1da3e8 => {
                self.updatePitTrap(args[0] as i32);
                0
            }
            0x1da578 => self.cleanupPitTrap(args[0] as i32) as i32,
            0x1da614 => {
                self.updateSmokeTrap(args[0] as i32);
                0
            }
            0x1da8b8 => self.cleanupSmokeTrap(args[0] as i32) as i32,
            0x1daadc => self.cleanupMiniMap(args[0] as i32) as i32,
            0x1dab40 => {
                self.updateMiniMap(args[0] as i32);
                0
            }
            0x1dd7b8 => self.actor62ComboInput(args[0] as i32) as i32,
            0x1dd7e0 => {
                self.actor62Chain2(args[0] as i32);
                0
            }
            0x1dd830 => {
                self.actor62Attack51(args[0] as i32);
                0
            }
            0x1dd894 => {
                self.actor62Attack55(args[0] as i32);
                0
            }
            0x1dd8f0 => {
                self.actor62Attack57(args[0] as i32);
                0
            }
            0x1dd94c => {
                self.actor62Attack56(args[0] as i32);
                0
            }
            0x1dd9a8 => {
                self.actor63Attack55(args[0] as i32);
                0
            }
            0x1dda04 => {
                self.actor63SingleShot(args[0] as i32);
                0
            }
            0x1ddbbc => {
                self.actor63Burst(args[0] as i32);
                0
            }
            0x1dde6c => self.actor68ComboInput(args[0] as i32) as i32,
            0x1dde94 => {
                self.actor68Chain3(args[0] as i32);
                0
            }
            0x1ddee4 => {
                self.actor68Chain2(args[0] as i32);
                0
            }
            0x1ddf38 => {
                self.actor68Attack51(args[0] as i32);
                0
            }
            0x1ddf9c => {
                self.actor68Attack54(args[0] as i32);
                0
            }
            0x1de030 => {
                self.actor68Grab70(args[0] as i32);
                0
            }
            0x1de1fc => {
                self.actor68BackReaction(args[0] as i32);
                0
            }
            0x1de514 => self.actor71SpecialInput(args[0] as i32) as i32,
            0x1de57c => {
                self.actor71Throw(args[0] as i32);
                0
            }
            0x1de6d8 => {
                self.actor70Chain3(args[0] as i32);
                0
            }
            0x1de728 => {
                self.actor70Chain2(args[0] as i32);
                0
            }
            0x1de77c => {
                self.actor70Attack51(args[0] as i32);
                0
            }
            0x1de7e0 => {
                self.actor17Grab70(args[0] as i32);
                0
            }
            0x1de9ac => {
                self.actor17BackReaction(args[0] as i32);
                0
            }
            0x1decc4 => self.actor70SpecialInput(args[0] as i32) as i32,
            0x1ded2c => {
                self.actor70Special65(args[0] as i32);
                0
            }
            0x1deeac => {
                self.actor70Grab68(args[0] as i32);
                0
            }
            0x1def68 => {
                self.actor70Grabbed69(args[0] as i32);
                0
            }
            0x1defa0 => self.actor72ComboInput(args[0] as i32) as i32,
            0x1df248 => {
                self.actor72Finisher(args[0] as i32);
                0
            }
            0x1df290 => {
                self.actor72ChooseThird(args[0] as i32);
                0
            }
            0x1df304 => {
                self.actor72Chain2(args[0] as i32);
                0
            }
            0x1df358 => {
                self.actor72Attack51(args[0] as i32);
                0
            }
            0x1df3bc => self.actor72SpecialInput(args[0] as i32) as i32,
            0x1df428 => {
                self.actor72Throw(args[0] as i32);
                0
            }
            0x1df680 => {
                self.struggle(args[0] as i32);
                0
            }
            0x1df9d4 => {
                self.actor69BackReaction(args[0] as i32);
                0
            }
            0x1df9fc => self.actor74ComboInput(args[0] as i32) as i32,
            0x1dfa6c => {
                self.actor74Chain3(args[0] as i32);
                0
            }
            0x1dfabc => {
                self.actor74Chain2(args[0] as i32);
                0
            }
            0x1dfb10 => {
                self.actor74Attack51(args[0] as i32);
                0
            }
            0x1dfb74 => {
                self.actor48BackReaction(args[0] as i32);
                0
            }
            0x1dfb9c => self.actor75ComboInput(args[0] as i32) as i32,
            0x1dfe2c => {
                self.actor75ChooseThird(args[0] as i32);
                0
            }
            0x1dfe9c => {
                self.actor75Chain2(args[0] as i32);
                0
            }
            0x1dfef0 => {
                self.actor75Attack51(args[0] as i32);
                0
            }
            0x1dff54 => {
                self.actor75AutoSecond(args[0] as i32);
                0
            }
            0x1dff84 => {
                self.actor75Attack53(args[0] as i32);
                0
            }
            0x1dffe8 => {
                self.actor75BackReaction(args[0] as i32);
                0
            }
            0x1e0010 => {
                self.actor75Grabbed67(args[0] as i32);
                0
            }
            0x1e0054 => {
                self.actor75Grab68(args[0] as i32);
                0
            }
            0x1e0080 => {
                self.actor75Grabbed69(args[0] as i32);
                0
            }
            0x1e00c4 => self.actor73ComboInput(args[0] as i32) as i32,
            0x1e00ec => {
                self.actor73Chain3(args[0] as i32);
                0
            }
            0x1e013c => {
                self.actor73Chain2(args[0] as i32);
                0
            }
            0x1e0190 => {
                self.actor73Attack51(args[0] as i32);
                0
            }
            0x1e01f4 => {
                self.actor73BackReaction(args[0] as i32);
                0
            }
            0x1e021c => self.actor76ComboInput(args[0] as i32) as i32,
            0x1e0244 => {
                self.actor76Chain4(args[0] as i32);
                0
            }
            0x1e0294 => {
                self.actor76Chain3(args[0] as i32);
                0
            }
            0x1e02e8 => {
                self.actor76Chain2(args[0] as i32);
                0
            }
            0x1e033c => {
                self.actor76Attack51(args[0] as i32);
                0
            }
            0x1e03a0 => {
                self.actor76Grabbed67(args[0] as i32);
                0
            }
            0x1e03d8 => {
                self.actor76BackReaction(args[0] as i32);
                0
            }
            0x1e06a8 => self.actor77ComboInput(args[0] as i32) as i32,
            0x1e0710 => {
                self.actor77Chain4(args[0] as i32);
                0
            }
            0x1e0760 => {
                self.actor77ChooseThird(args[0] as i32);
                0
            }
            0x1e07c4 => {
                self.actor77Chain2(args[0] as i32);
                0
            }
            0x1e0818 => {
                self.actor77Attack51(args[0] as i32);
                0
            }
            0x1e087c => {
                self.actor77AltChain2(args[0] as i32);
                0
            }
            0x1e08cc => {
                self.actor77Attack52(args[0] as i32);
                0
            }
            0x1e0930 => {
                self.actor77Special55(args[0] as i32);
                0
            }
            0x1e0a90 => {
                self.actor77Rush(args[0] as i32);
                0
            }
            0x1e0d00 => {
                self.actor77Grabbed67(args[0] as i32);
                0
            }
            0x1e0fd4 => {
                self.actor78Grabbed67(args[0] as i32);
                0
            }
            0x1e12cc => {
                self.actor79Attack52(args[0] as i32);
                0
            }
            0x1e12f0 => {
                self.actor79Attack51(args[0] as i32);
                0
            }
            0x1e1314 => {
                self.actor79Grabbed67(args[0] as i32);
                0
            }
            0x1e1698 => {
                self.actor81Attack52(args[0] as i32);
                0
            }
            0x1e16bc => {
                self.actor81Attack51(args[0] as i32);
                0
            }
            0x1e16e0 => {
                self.actor81Grabbed67(args[0] as i32);
                0
            }
            0x1e170c => self.actor80ComboInput(args[0] as i32) as i32,
            0x1e177c => {
                self.actor80Chain3(args[0] as i32);
                0
            }
            0x1e17cc => {
                self.actor80Chain2(args[0] as i32);
                0
            }
            0x1e1820 => {
                self.actor80Attack51(args[0] as i32);
                0
            }
            0x1e1884 => {
                self.actor80BackReaction(args[0] as i32);
                0
            }
            0x1e18ac => self.actor83ComboInput(args[0] as i32) as i32,
            0x1e18d4 => {
                self.actor83Chain2(args[0] as i32);
                0
            }
            0x1e1924 => {
                self.actor83Attack51(args[0] as i32);
                0
            }
            0x1e1988 => {
                self.actor83Attack55(args[0] as i32);
                0
            }
            0x1e19e4 => {
                self.actor83Attack57(args[0] as i32);
                0
            }
            0x1e1a40 => {
                self.actor83Attack56(args[0] as i32);
                0
            }
            0x1e1a9c => self.actor82ComboInput(args[0] as i32) as i32,
            0x1e1b0c => {
                self.actor82Chain3(args[0] as i32);
                0
            }
            0x1e1b5c => {
                self.actor82Chain2(args[0] as i32);
                0
            }
            0x1e1bb0 => {
                self.actor82Attack51(args[0] as i32);
                0
            }
            0x1e1c14 => self.noComboInput(args[0] as i32) as i32,
            0x1e1c20 => {
                self.actor84Leap(args[0] as i32);
                0
            }
            0x1e1fc4 => {
                self.actor84Grab66(args[0] as i32);
                0
            }
            0x1e223c => {
                self.actor84Grabbed67(args[0] as i32);
                0
            }
            0x1e2614 => {
                self.actor29Turn1(args[0] as i32);
                0
            }
            0x1e2664 => {
                self.actor29Turn4(args[0] as i32);
                0
            }
            0x1e26b4 => {
                self.actor29Turn3(args[0] as i32);
                0
            }
            0x1e2704 => {
                self.actor29Turn2(args[0] as i32);
                0
            }
            0x1e2754 => {
                self.actor29Chain4(args[0] as i32);
                0
            }
            0x1e27dc => {
                self.actor29Chain3(args[0] as i32);
                0
            }
            0x1e28b0 => {
                self.actor29Chain2(args[0] as i32);
                0
            }
            0x1e2984 => {
                self.actor29Combo(args[0] as i32);
                0
            }
            0x1e2a30 => {
                self.actor29Attack51(args[0] as i32);
                0
            }
            0x1e2b30 => {
                self.actor29KillFront(args[0] as i32);
                0
            }
            0x1e2b60 => {
                self.actor29KillBack(args[0] as i32);
                0
            }
            0x1e2b90 => {
                self.actor29KillSideA(args[0] as i32);
                0
            }
            0x1e2bc0 => {
                self.actor29KillSideB(args[0] as i32);
                0
            }
            0x1e2bf0 => {
                self.actor29KillSlope(args[0] as i32);
                0
            }
            0x1e2c20 => {
                self.actor29KillDrop(args[0] as i32);
                0
            }
            0x1e2c50 => {
                self.actor29DieFront(args[0] as i32);
                0
            }
            0x1e2c80 => {
                self.actor29DieBack(args[0] as i32);
                0
            }
            0x1e2cb4 => {
                self.actor29DieSideA(args[0] as i32);
                0
            }
            0x1e2ce0 => {
                self.actor29DieSideB(args[0] as i32);
                0
            }
            0x1e2d14 => {
                self.actor29DieSlope(args[0] as i32);
                0
            }
            0x1e2d40 => {
                self.actor29DieDrop(args[0] as i32);
                0
            }
            0x1e2d6c => {
                self.actor29Grab66(args[0] as i32);
                0
            }
            0x1e3190 => {
                self.actor29Grabbed67(args[0] as i32);
                0
            }
            0x1e379c => {
                self.actor48Chain3(args[0] as i32);
                0
            }
            0x1e37ec => {
                self.actor48Chain2(args[0] as i32);
                0
            }
            0x1e3840 => {
                self.actor48Attack51(args[0] as i32);
                0
            }
            0x1e5e1c => {
                self.actor15Finisher(args[0] as i32);
                0
            }
            0x1e5e3c => {
                self.actor15Chain3(args[0] as i32);
                0
            }
            0x1e5e90 => {
                self.actor15Chain2(args[0] as i32);
                0
            }
            0x1e5ee4 => {
                self.actor15Combo(args[0] as i32);
                0
            }
            0x1e5f48 => {
                self.actor15Attack51(args[0] as i32);
                0
            }
            0x1e6000 => {
                self.actor15Attack52(args[0] as i32);
                0
            }
            0x1e60b8 => {
                self.actor15KillFront(args[0] as i32);
                0
            }
            0x1e60e8 => {
                self.actor15KillBack(args[0] as i32);
                0
            }
            0x1e6118 => {
                self.actor15KillSideA(args[0] as i32);
                0
            }
            0x1e6148 => {
                self.actor15KillSideB(args[0] as i32);
                0
            }
            0x1e6178 => {
                self.actor15KillSlope(args[0] as i32);
                0
            }
            0x1e61a8 => {
                self.actor15KillDrop(args[0] as i32);
                0
            }
            0x1e61d8 => {
                self.actor15DieFront(args[0] as i32);
                0
            }
            0x1e61f8 => {
                self.actor15DieBack(args[0] as i32);
                0
            }
            0x1e6230 => {
                self.actor15DieSideA(args[0] as i32);
                0
            }
            0x1e6250 => {
                self.actor15DieSideB(args[0] as i32);
                0
            }
            0x1e6270 => {
                self.actor15DieSlope(args[0] as i32);
                0
            }
            0x1e6294 => {
                self.actor15DieDrop(args[0] as i32);
                0
            }
            0x1e62c0 => {
                self.actor16Finisher(args[0] as i32);
                0
            }
            0x1e62e0 => {
                self.actor16Chain3(args[0] as i32);
                0
            }
            0x1e6334 => {
                self.actor16Chain2(args[0] as i32);
                0
            }
            0x1e6388 => {
                self.actor16Combo(args[0] as i32);
                0
            }
            0x1e63ec => {
                self.actor16Attack51(args[0] as i32);
                0
            }
            0x1e64a4 => {
                self.actor16Attack52(args[0] as i32);
                0
            }
            0x1e655c => {
                self.actor16KillFront(args[0] as i32);
                0
            }
            0x1e658c => {
                self.actor16KillBack(args[0] as i32);
                0
            }
            0x1e65bc => {
                self.actor16KillSideA(args[0] as i32);
                0
            }
            0x1e65ec => {
                self.actor16KillSideB(args[0] as i32);
                0
            }
            0x1e661c => {
                self.actor16KillSlope(args[0] as i32);
                0
            }
            0x1e664c => {
                self.actor16KillDrop(args[0] as i32);
                0
            }
            0x1e667c => {
                self.actor16DieFront(args[0] as i32);
                0
            }
            0x1e669c => {
                self.actor16DieBack(args[0] as i32);
                0
            }
            0x1e66d4 => {
                self.actor16DieSideA(args[0] as i32);
                0
            }
            0x1e66f4 => {
                self.actor16DieSideB(args[0] as i32);
                0
            }
            0x1e6714 => {
                self.actor16DieSlope(args[0] as i32);
                0
            }
            0x1e6738 => {
                self.actor16DieDrop(args[0] as i32);
                0
            }
            0x1e6764 => {
                self.actor17Finisher(args[0] as i32);
                0
            }
            0x1e6784 => {
                self.actor17Chain3(args[0] as i32);
                0
            }
            0x1e67d8 => {
                self.actor17Chain2(args[0] as i32);
                0
            }
            0x1e682c => {
                self.actor17Combo(args[0] as i32);
                0
            }
            0x1e6890 => {
                self.actor17Attack51(args[0] as i32);
                0
            }
            0x1e6948 => {
                self.actor17Attack53(args[0] as i32);
                0
            }
            0x1e6a00 => {
                self.actor17KillFront(args[0] as i32);
                0
            }
            0x1e6a30 => {
                self.actor17KillBack(args[0] as i32);
                0
            }
            0x1e6a60 => {
                self.actor17KillSideA(args[0] as i32);
                0
            }
            0x1e6a90 => {
                self.actor17KillSideB(args[0] as i32);
                0
            }
            0x1e6ac0 => {
                self.actor17KillSlope(args[0] as i32);
                0
            }
            0x1e6af0 => {
                self.actor17KillDrop(args[0] as i32);
                0
            }
            0x1e6b20 => {
                self.actor17DieFront(args[0] as i32);
                0
            }
            0x1e6b40 => {
                self.actor17DieBack(args[0] as i32);
                0
            }
            0x1e6b78 => {
                self.actor17DieSideA(args[0] as i32);
                0
            }
            0x1e6b98 => {
                self.actor17DieSideB(args[0] as i32);
                0
            }
            0x1e6bb8 => {
                self.actor17DieSlope(args[0] as i32);
                0
            }
            0x1e6bdc => {
                self.actor17DieDrop(args[0] as i32);
                0
            }
            0x1e6c08 => {
                self.actor18Finisher(args[0] as i32);
                0
            }
            0x1e6c50 => {
                self.actor18ChooseThird(args[0] as i32);
                0
            }
            0x1e6cc8 => {
                self.actor18Chain2(args[0] as i32);
                0
            }
            0x1e6d1c => {
                self.actor18Combo(args[0] as i32);
                0
            }
            0x1e6d80 => {
                self.actor18Attack51(args[0] as i32);
                0
            }
            0x1e6e38 => {
                self.actor18Attack53(args[0] as i32);
                0
            }
            0x1e6ef0 => {
                self.actor18KillFront(args[0] as i32);
                0
            }
            0x1e6f20 => {
                self.actor18KillBack(args[0] as i32);
                0
            }
            0x1e6f50 => {
                self.actor18KillSideA(args[0] as i32);
                0
            }
            0x1e6f80 => {
                self.actor18KillSideB(args[0] as i32);
                0
            }
            0x1e6fb0 => {
                self.actor18KillSlope(args[0] as i32);
                0
            }
            0x1e6fe0 => {
                self.actor18KillDrop(args[0] as i32);
                0
            }
            0x1e7010 => {
                self.actor18DieFront(args[0] as i32);
                0
            }
            0x1e7030 => {
                self.actor18DieBack(args[0] as i32);
                0
            }
            0x1e7068 => {
                self.actor18DieSideA(args[0] as i32);
                0
            }
            0x1e7088 => {
                self.actor18DieSideB(args[0] as i32);
                0
            }
            0x1e70a8 => {
                self.actor18DieSlope(args[0] as i32);
                0
            }
            0x1e70cc => {
                self.actor18DieDrop(args[0] as i32);
                0
            }
            0x1e70f8 => {
                self.actor19Chain3(args[0] as i32);
                0
            }
            0x1e7148 => {
                self.actor19Chain2(args[0] as i32);
                0
            }
            0x1e719c => {
                self.actor19Combo(args[0] as i32);
                0
            }
            0x1e7200 => {
                self.actor19Attack51(args[0] as i32);
                0
            }
            0x1e72b8 => {
                self.actor19Attack53(args[0] as i32);
                0
            }
            0x1e7370 => {
                self.actor19KillFront(args[0] as i32);
                0
            }
            0x1e73a0 => {
                self.actor19KillBack(args[0] as i32);
                0
            }
            0x1e73d0 => {
                self.actor19KillSideA(args[0] as i32);
                0
            }
            0x1e7400 => {
                self.actor19KillSideB(args[0] as i32);
                0
            }
            0x1e7430 => {
                self.actor19KillSlope(args[0] as i32);
                0
            }
            0x1e7460 => {
                self.actor19KillDrop(args[0] as i32);
                0
            }
            0x1e7490 => {
                self.actor19DieFront(args[0] as i32);
                0
            }
            0x1e74b0 => {
                self.actor19DieBack(args[0] as i32);
                0
            }
            0x1e74e8 => {
                self.actor19DieSideA(args[0] as i32);
                0
            }
            0x1e7508 => {
                self.actor19DieSideB(args[0] as i32);
                0
            }
            0x1e7528 => {
                self.actor19DieSlope(args[0] as i32);
                0
            }
            0x1e754c => {
                self.actor19DieDrop(args[0] as i32);
                0
            }
            0x1e7578 => {
                self.actor19Attack61(args[0] as i32);
                0
            }
            0x1e7750 => {
                self.actor19Grab68(args[0] as i32);
                0
            }
            0x1e7818 => {
                self.actor19Grabbed69(args[0] as i32);
                0
            }
            0x1e7850 => {
                self.actor20Finisher(args[0] as i32);
                0
            }
            0x1e7898 => {
                self.actor20ChooseThird(args[0] as i32);
                0
            }
            0x1e790c => {
                self.actor20Chain2(args[0] as i32);
                0
            }
            0x1e7960 => {
                self.actor20Combo(args[0] as i32);
                0
            }
            0x1e79c4 => {
                self.actor20Attack51(args[0] as i32);
                0
            }
            0x1e7a7c => {
                self.actor20Attack53(args[0] as i32);
                0
            }
            0x1e7b34 => {
                self.actor20Throw(args[0] as i32);
                0
            }
            0x1e7dd0 => {
                self.actor20Struggle(args[0] as i32);
                0
            }
            0x1e8124 => {
                self.actor20KillFront(args[0] as i32);
                0
            }
            0x1e8154 => {
                self.actor20KillBack(args[0] as i32);
                0
            }
            0x1e8184 => {
                self.actor20KillSideA(args[0] as i32);
                0
            }
            0x1e81b4 => {
                self.actor20KillSideB(args[0] as i32);
                0
            }
            0x1e81e4 => {
                self.actor20KillSlope(args[0] as i32);
                0
            }
            0x1e8214 => {
                self.actor20KillDrop(args[0] as i32);
                0
            }
            0x1e8244 => {
                self.actor20DieFront(args[0] as i32);
                0
            }
            0x1e8264 => {
                self.actor20DieBack(args[0] as i32);
                0
            }
            0x1e829c => {
                self.actor20DieSideA(args[0] as i32);
                0
            }
            0x1e82bc => {
                self.actor20DieSideB(args[0] as i32);
                0
            }
            0x1e82dc => {
                self.actor20DieSlope(args[0] as i32);
                0
            }
            0x1e8300 => {
                self.actor20DieDrop(args[0] as i32);
                0
            }
            0x1e832c => {
                self.actor21Chain3(args[0] as i32);
                0
            }
            0x1e837c => {
                self.actor21Chain2(args[0] as i32);
                0
            }
            0x1e83d0 => {
                self.actor21Combo(args[0] as i32);
                0
            }
            0x1e8478 => {
                self.actor21Attack51(args[0] as i32);
                0
            }
            0x1e8574 => {
                self.actor21Attack53(args[0] as i32);
                0
            }
            0x1e8670 => {
                self.actor21KillFront(args[0] as i32);
                0
            }
            0x1e86a0 => {
                self.actor21KillBack(args[0] as i32);
                0
            }
            0x1e86d0 => {
                self.actor21KillSideA(args[0] as i32);
                0
            }
            0x1e8700 => {
                self.actor21KillSideB(args[0] as i32);
                0
            }
            0x1e8730 => {
                self.actor21KillSlope(args[0] as i32);
                0
            }
            0x1e8760 => {
                self.actor21KillDrop(args[0] as i32);
                0
            }
            0x1e8790 => {
                self.actor21DieFront(args[0] as i32);
                0
            }
            0x1e87b0 => {
                self.actor21DieBack(args[0] as i32);
                0
            }
            0x1e87e4 => {
                self.actor21DieSideA(args[0] as i32);
                0
            }
            0x1e8804 => {
                self.actor21DieSideB(args[0] as i32);
                0
            }
            0x1e8824 => {
                self.actor21DieSlope(args[0] as i32);
                0
            }
            0x1e8848 => {
                self.actor21DieDrop(args[0] as i32);
                0
            }
            0x1e8874 => {
                self.actor22Chain3(args[0] as i32);
                0
            }
            0x1e88c4 => {
                self.actor22Chain2(args[0] as i32);
                0
            }
            0x1e8918 => {
                self.actor22Combo(args[0] as i32);
                0
            }
            0x1e897c => {
                self.actor22Attack51(args[0] as i32);
                0
            }
            0x1e8a34 => {
                self.actor22Attack52(args[0] as i32);
                0
            }
            0x1e8aec => {
                self.actor22KillFront(args[0] as i32);
                0
            }
            0x1e8b1c => {
                self.actor22KillBack(args[0] as i32);
                0
            }
            0x1e8b4c => {
                self.actor22KillSideA(args[0] as i32);
                0
            }
            0x1e8b7c => {
                self.actor22KillSideB(args[0] as i32);
                0
            }
            0x1e8bac => {
                self.actor22KillSlope(args[0] as i32);
                0
            }
            0x1e8bdc => {
                self.actor22KillDrop(args[0] as i32);
                0
            }
            0x1e8c0c => {
                self.actor22DieFront(args[0] as i32);
                0
            }
            0x1e8c2c => {
                self.actor22DieBack(args[0] as i32);
                0
            }
            0x1e8c64 => {
                self.actor22DieSideA(args[0] as i32);
                0
            }
            0x1e8c84 => {
                self.actor22DieSideB(args[0] as i32);
                0
            }
            0x1e8ca4 => {
                self.actor22DieSlope(args[0] as i32);
                0
            }
            0x1e8cc8 => {
                self.actor22DieDrop(args[0] as i32);
                0
            }
            0x1e8cf4 => {
                self.actor23ChooseThird(args[0] as i32);
                0
            }
            0x1e8d64 => {
                self.actor23Chain2(args[0] as i32);
                0
            }
            0x1e8db8 => {
                self.actor23Combo(args[0] as i32);
                0
            }
            0x1e8e1c => {
                self.actor23Attack51(args[0] as i32);
                0
            }
            0x1e8ed4 => {
                self.actor23Attack53(args[0] as i32);
                0
            }
            0x1e8f8c => {
                self.actor23Grabbed67(args[0] as i32);
                0
            }
            0x1e8fd0 => {
                self.actor23Grab68(args[0] as i32);
                0
            }
            0x1e8ffc => {
                self.actor23Grabbed69(args[0] as i32);
                0
            }
            0x1e9040 => {
                self.actor23KillFront(args[0] as i32);
                0
            }
            0x1e9070 => {
                self.actor23KillBack(args[0] as i32);
                0
            }
            0x1e90a0 => {
                self.actor23KillSideA(args[0] as i32);
                0
            }
            0x1e90d0 => {
                self.actor23KillSideB(args[0] as i32);
                0
            }
            0x1e9100 => {
                self.actor23KillSlope(args[0] as i32);
                0
            }
            0x1e9130 => {
                self.actor23KillDrop(args[0] as i32);
                0
            }
            0x1e9160 => {
                self.actor23DieFront(args[0] as i32);
                0
            }
            0x1e9180 => {
                self.actor23DieBack(args[0] as i32);
                0
            }
            0x1e91b4 => {
                self.actor23DieSideA(args[0] as i32);
                0
            }
            0x1e91d4 => {
                self.actor23DieSideB(args[0] as i32);
                0
            }
            0x1e91f4 => {
                self.actor23DieSlope(args[0] as i32);
                0
            }
            0x1e9218 => {
                self.actor23DieDrop(args[0] as i32);
                0
            }
            0x1e9244 => {
                self.actor24Chain4(args[0] as i32);
                0
            }
            0x1e9294 => {
                self.actor24Chain3(args[0] as i32);
                0
            }
            0x1e92e8 => {
                self.actor24Chain2(args[0] as i32);
                0
            }
            0x1e933c => {
                self.actor24Combo(args[0] as i32);
                0
            }
            0x1e93a0 => {
                self.actor24Attack51(args[0] as i32);
                0
            }
            0x1e9458 => {
                self.actor24Attack53(args[0] as i32);
                0
            }
            0x1e9510 => {
                self.actor24Grabbed67(args[0] as i32);
                0
            }
            0x1e9548 => {
                self.actor24KillFront(args[0] as i32);
                0
            }
            0x1e9578 => {
                self.actor24KillBack(args[0] as i32);
                0
            }
            0x1e95a8 => {
                self.actor24KillSideA(args[0] as i32);
                0
            }
            0x1e95d8 => {
                self.actor24KillSideB(args[0] as i32);
                0
            }
            0x1e9608 => {
                self.actor24KillSlope(args[0] as i32);
                0
            }
            0x1e9638 => {
                self.actor24KillDrop(args[0] as i32);
                0
            }
            0x1e9668 => {
                self.actor24DieFront(args[0] as i32);
                0
            }
            0x1e9688 => {
                self.actor24DieBack(args[0] as i32);
                0
            }
            0x1e96bc => {
                self.actor24DieSideA(args[0] as i32);
                0
            }
            0x1e96dc => {
                self.actor24DieSideB(args[0] as i32);
                0
            }
            0x1e96fc => {
                self.actor24DieSlope(args[0] as i32);
                0
            }
            0x1e9720 => {
                self.actor24DieDrop(args[0] as i32);
                0
            }
            0x1e974c => {
                self.actor25Chain4(args[0] as i32);
                0
            }
            0x1e979c => {
                self.actor25ChooseThird(args[0] as i32);
                0
            }
            0x1e9830 => {
                self.actor25Chain2(args[0] as i32);
                0
            }
            0x1e9884 => {
                self.actor25Combo(args[0] as i32);
                0
            }
            0x1e98e8 => {
                self.actor25Attack51(args[0] as i32);
                0
            }
            0x1e99a0 => {
                self.actor25Special60(args[0] as i32);
                0
            }
            0x1e9af0 => {
                self.actor25Special53(args[0] as i32);
                0
            }
            0x1e9d60 => {
                self.actor25Attack53(args[0] as i32);
                0
            }
            0x1e9dc8 => {
                self.actor25Grabbed67(args[0] as i32);
                0
            }
            0x1ea09c => {
                self.actor25KillFront(args[0] as i32);
                0
            }
            0x1ea0cc => {
                self.actor25KillBack(args[0] as i32);
                0
            }
            0x1ea0fc => {
                self.actor25KillSideA(args[0] as i32);
                0
            }
            0x1ea12c => {
                self.actor25KillSideB(args[0] as i32);
                0
            }
            0x1ea15c => {
                self.actor25KillSlope(args[0] as i32);
                0
            }
            0x1ea18c => {
                self.actor25KillDrop(args[0] as i32);
                0
            }
            0x1ea1bc => {
                self.actor25DieFront(args[0] as i32);
                0
            }
            0x1ea1dc => {
                self.actor25DieBack(args[0] as i32);
                0
            }
            0x1ea210 => {
                self.actor25DieSideA(args[0] as i32);
                0
            }
            0x1ea230 => {
                self.actor25DieSideB(args[0] as i32);
                0
            }
            0x1ea250 => {
                self.actor25DieSlope(args[0] as i32);
                0
            }
            0x1ea274 => {
                self.actor25DieDrop(args[0] as i32);
                0
            }
            0x1ea2a0 => {
                self.actor26Attack51(args[0] as i32);
                0
            }
            0x1ea308 => {
                self.actor26Grabbed67(args[0] as i32);
                0
            }
            0x1ea334 => {
                self.actor26KillFront(args[0] as i32);
                0
            }
            0x1ea364 => {
                self.actor26KillBack(args[0] as i32);
                0
            }
            0x1ea394 => {
                self.actor26KillSideA(args[0] as i32);
                0
            }
            0x1ea3c4 => {
                self.actor26KillSideB(args[0] as i32);
                0
            }
            0x1ea3f4 => {
                self.actor26KillSlope(args[0] as i32);
                0
            }
            0x1ea424 => {
                self.actor26KillDrop(args[0] as i32);
                0
            }
            0x1ea454 => {
                self.actor26DieFront(args[0] as i32);
                0
            }
            0x1ea474 => {
                self.actor26DieBack(args[0] as i32);
                0
            }
            0x1ea4a8 => {
                self.actor26DieSideA(args[0] as i32);
                0
            }
            0x1ea4c8 => {
                self.actor26DieSideB(args[0] as i32);
                0
            }
            0x1ea4e8 => {
                self.actor26DieSlope(args[0] as i32);
                0
            }
            0x1ea50c => {
                self.actor26DieDrop(args[0] as i32);
                0
            }
            0x1ea538 => {
                self.actor27Chain3(args[0] as i32);
                0
            }
            0x1ea588 => {
                self.actor27Chain2(args[0] as i32);
                0
            }
            0x1ea5dc => {
                self.actor27Combo(args[0] as i32);
                0
            }
            0x1ea640 => {
                self.actor27Attack51(args[0] as i32);
                0
            }
            0x1ea6f8 => {
                self.actor27Attack52(args[0] as i32);
                0
            }
            0x1ea7b0 => {
                self.actor27KillFront(args[0] as i32);
                0
            }
            0x1ea7e0 => {
                self.actor27KillBack(args[0] as i32);
                0
            }
            0x1ea810 => {
                self.actor27KillSideA(args[0] as i32);
                0
            }
            0x1ea840 => {
                self.actor27KillSideB(args[0] as i32);
                0
            }
            0x1ea870 => {
                self.actor27KillSlope(args[0] as i32);
                0
            }
            0x1ea8a0 => {
                self.actor27KillDrop(args[0] as i32);
                0
            }
            0x1ea8d0 => {
                self.actor27DieFront(args[0] as i32);
                0
            }
            0x1ea8f0 => {
                self.actor27DieBack(args[0] as i32);
                0
            }
            0x1ea928 => {
                self.actor27DieSideA(args[0] as i32);
                0
            }
            0x1ea948 => {
                self.actor27DieSideB(args[0] as i32);
                0
            }
            0x1ea968 => {
                self.actor27DieSlope(args[0] as i32);
                0
            }
            0x1ea98c => {
                self.actor27DieDrop(args[0] as i32);
                0
            }
            0x1ea9b8 => {
                self.actor28Chain3(args[0] as i32);
                0
            }
            0x1eaa08 => {
                self.actor28Chain2(args[0] as i32);
                0
            }
            0x1eaa5c => {
                self.actor28Combo(args[0] as i32);
                0
            }
            0x1eaac0 => {
                self.actor28Attack51(args[0] as i32);
                0
            }
            0x1eab78 => {
                self.actor28Attack52(args[0] as i32);
                0
            }
            0x1eac30 => {
                self.actor28KillFront(args[0] as i32);
                0
            }
            0x1eac60 => {
                self.actor28KillBack(args[0] as i32);
                0
            }
            0x1eac90 => {
                self.actor28KillSideA(args[0] as i32);
                0
            }
            0x1eacc0 => {
                self.actor28KillSideB(args[0] as i32);
                0
            }
            0x1eacf0 => {
                self.actor28KillSlope(args[0] as i32);
                0
            }
            0x1ead20 => {
                self.actor28KillDrop(args[0] as i32);
                0
            }
            0x1ead50 => {
                self.actor28DieFront(args[0] as i32);
                0
            }
            0x1ead70 => {
                self.actor28DieBack(args[0] as i32);
                0
            }
            0x1eada4 => {
                self.actor28DieSideA(args[0] as i32);
                0
            }
            0x1eadc4 => {
                self.actor28DieSideB(args[0] as i32);
                0
            }
            0x1eade4 => {
                self.actor28DieSlope(args[0] as i32);
                0
            }
            0x1eae08 => {
                self.actor28DieDrop(args[0] as i32);
                0
            }
            0x1eae34 => {
                self.actor32Finisher(args[0] as i32);
                0
            }
            0x1eae54 => {
                self.actor32Chain3(args[0] as i32);
                0
            }
            0x1eaea8 => {
                self.actor32Chain2(args[0] as i32);
                0
            }
            0x1eaefc => {
                self.actor32Combo(args[0] as i32);
                0
            }
            0x1eaf60 => {
                self.actor32Attack51(args[0] as i32);
                0
            }
            0x1eb018 => {
                self.actor32Attack52(args[0] as i32);
                0
            }
            0x1eb0d0 => {
                self.actor32KillFront(args[0] as i32);
                0
            }
            0x1eb100 => {
                self.actor32KillBack(args[0] as i32);
                0
            }
            0x1eb130 => {
                self.actor32KillSideA(args[0] as i32);
                0
            }
            0x1eb160 => {
                self.actor32KillSideB(args[0] as i32);
                0
            }
            0x1eb190 => {
                self.actor32KillSlope(args[0] as i32);
                0
            }
            0x1eb1c0 => {
                self.actor32KillDrop(args[0] as i32);
                0
            }
            0x1eb1f0 => {
                self.actor32DieFront(args[0] as i32);
                0
            }
            0x1eb210 => {
                self.actor32DieBack(args[0] as i32);
                0
            }
            0x1eb248 => {
                self.actor32DieSideA(args[0] as i32);
                0
            }
            0x1eb268 => {
                self.actor32DieSideB(args[0] as i32);
                0
            }
            0x1eb288 => {
                self.actor32DieSlope(args[0] as i32);
                0
            }
            0x1eb2ac => {
                self.actor32DieDrop(args[0] as i32);
                0
            }
            0x1eb2d8 => {
                self.actor31Special(args[0] as i32);
                0
            }
            0x1eb5c8 => {
                self.actor31Attack51(args[0] as i32);
                0
            }
            0x1eb630 => {
                self.actor31Attack53(args[0] as i32);
                0
            }
            0x1eb698 => {
                self.actor31Attack52(args[0] as i32);
                0
            }
            0x1eb700 => {
                self.actor31KillFront(args[0] as i32);
                0
            }
            0x1eb730 => {
                self.actor31KillBack(args[0] as i32);
                0
            }
            0x1eb760 => {
                self.actor31KillSideA(args[0] as i32);
                0
            }
            0x1eb790 => {
                self.actor31KillSideB(args[0] as i32);
                0
            }
            0x1eb7c0 => {
                self.actor31KillSlope(args[0] as i32);
                0
            }
            0x1eb7f0 => {
                self.actor31KillDrop(args[0] as i32);
                0
            }
            0x1eb820 => {
                self.actor31DieFront(args[0] as i32);
                0
            }
            0x1eb840 => {
                self.actor31DieBack(args[0] as i32);
                0
            }
            0x1eb874 => {
                self.actor31DieSideA(args[0] as i32);
                0
            }
            0x1eb894 => {
                self.actor31DieSideB(args[0] as i32);
                0
            }
            0x1eb8b4 => {
                self.actor31DieSlope(args[0] as i32);
                0
            }
            0x1eb8d8 => {
                self.actor31DieDrop(args[0] as i32);
                0
            }
            0x1eb904 => {
                self.actor54End(args[0] as i32);
                0
            }
            0x1eb90c => {
                self.actor54Chain3(args[0] as i32);
                0
            }
            0x1eb974 => {
                self.actor54Chain2(args[0] as i32);
                0
            }
            0x1eb9dc => {
                self.actor54Attack51(args[0] as i32);
                0
            }
            0x1eba40 => {
                self.actor54Attack61(args[0] as i32);
                0
            }
            0x1ebb74 => {
                self.actor54Grab68(args[0] as i32);
                0
            }
            0x1ebe6c => {
                self.actor54Grabbed69(args[0] as i32);
                0
            }
            0x1ebeb0 => {
                self.actor54Grab66(args[0] as i32);
                0
            }
            0x1ebedc => {
                self.actor54Grabbed67(args[0] as i32);
                0
            }
            0x1ebf08 => {
                self.actor51AutoTurnEnd(args[0] as i32);
                0
            }
            0x1ebf10 => {
                self.actor51AutoEnd(args[0] as i32);
                0
            }
            0x1ebf18 => {
                self.actor51AutoFinish(args[0] as i32);
                0
            }
            0x1ebf80 => {
                self.actor51AutoTurn(args[0] as i32);
                0
            }
            0x1ec030 => {
                self.actor51StraightEnd(args[0] as i32);
                0
            }
            0x1ec038 => {
                self.actor51StraightFinish(args[0] as i32);
                0
            }
            0x1ec0a0 => {
                self.actor51Straight(args[0] as i32);
                0
            }
            0x1ec150 => {
                self.actor51RepeatEnd(args[0] as i32);
                0
            }
            0x1ec158 => {
                self.actor51RepeatFinish(args[0] as i32);
                0
            }
            0x1ec1c0 => {
                self.actor51RepeatTwice(args[0] as i32);
                0
            }
            0x1ec270 => {
                self.actor51Repeat(args[0] as i32);
                0
            }
            0x1ec320 => {
                self.actor51ReverseEnd(args[0] as i32);
                0
            }
            0x1ec328 => {
                self.actor51ReverseFinish(args[0] as i32);
                0
            }
            0x1ec390 => {
                self.actor51ReverseFourth(args[0] as i32);
                0
            }
            0x1ec3f8 => {
                self.actor51ReverseThird(args[0] as i32);
                0
            }
            0x1ec460 => {
                self.actor51Reverse(args[0] as i32);
                0
            }
            0x1ec510 => {
                self.actor51Attack51(args[0] as i32);
                0
            }
            0x1ec5bc => {
                self.actor51Attack53(args[0] as i32);
                0
            }
            0x1ec744 => {
                self.actor51Grab66(args[0] as i32);
                0
            }
            0x1ec770 => {
                self.actor51Grabbed67(args[0] as i32);
                0
            }
            0x1ec7b4 => {
                self.actor49Turn1(args[0] as i32);
                0
            }
            0x1ec804 => {
                self.actor49Turn4(args[0] as i32);
                0
            }
            0x1ec854 => {
                self.actor49Turn3(args[0] as i32);
                0
            }
            0x1ec8a4 => {
                self.actor49Turn2(args[0] as i32);
                0
            }
            0x1ec8f4 => {
                self.actor49Chain4(args[0] as i32);
                0
            }
            0x1ec97c => {
                self.actor49Chain3(args[0] as i32);
                0
            }
            0x1eca50 => {
                self.actor49Chain2(args[0] as i32);
                0
            }
            0x1ecb24 => {
                self.actor49Attack51(args[0] as i32);
                0
            }
            0x1ecbd0 => {
                self.actor49SelectItem(args[0] as i32);
                0
            }
            0x1ecccc => {
                self.actor49Grab66(args[0] as i32);
                0
            }
            0x1ed0fc => {
                self.actor49Grabbed67(args[0] as i32);
                0
            }
            0x1ed708 => {
                self.actor50End(args[0] as i32);
                0
            }
            0x1ed710 => {
                self.actor50Chain6(args[0] as i32);
                0
            }
            0x1ed778 => {
                self.actor50Chain5(args[0] as i32);
                0
            }
            0x1ed7e0 => {
                self.actor50Chain4(args[0] as i32);
                0
            }
            0x1ed848 => {
                self.actor50Chain3(args[0] as i32);
                0
            }
            0x1ed8b0 => {
                self.actor50Chain2(args[0] as i32);
                0
            }
            0x1ed918 => {
                self.actor50Attack51(args[0] as i32);
                0
            }
            0x1ed97c => {
                self.actor50Attack61(args[0] as i32);
                0
            }
            0x1edb30 => {
                self.actor50Grab68(args[0] as i32);
                0
            }
            0x1eddfc => {
                self.actor50Grabbed69(args[0] as i32);
                0
            }
            0x1ee138 => {
                self.actor50Grab66(args[0] as i32);
                0
            }
            0x1ee164 => {
                self.actor50Grabbed67(args[0] as i32);
                0
            }
            0x1ee1a8 => {
                self.actor50Attack53(args[0] as i32);
                0
            }
            0x1ee384 => {
                self.actor50Grab70(args[0] as i32);
                0
            }
            0x1ee53c => {
                self.actor50Grabbed71(args[0] as i32);
                0
            }
            0x1eeae4 => self.cleanupPitfalls(args[0] as i32) as i32,
            0x1eebdc => {
                self.updatePitfalls(args[0] as i32);
                0
            }
            0x1ef6a8 => {
                self.actor99ReverseEnd(args[0] as i32);
                0
            }
            0x1ef6f8 => {
                self.actor99Chain3(args[0] as i32);
                0
            }
            0x1ef76c => {
                self.actor99Chain2(args[0] as i32);
                0
            }
            0x1ef7d8 => {
                self.actor99Attack51(args[0] as i32);
                0
            }
            0x1ef884 => {
                self.actor99Attack56(args[0] as i32);
                0
            }
            0x1efeb4 => {
                self.actor99SelectItem(args[0] as i32);
                0
            }
            0x1effb8 => {
                self.actor101ReverseChain4(args[0] as i32);
                0
            }
            0x1f001c => {
                self.actor101ReverseChain3(args[0] as i32);
                0
            }
            0x1f0084 => {
                self.actor101ReverseFinish(args[0] as i32);
                0
            }
            0x1f00e8 => {
                self.actor101Reverse(args[0] as i32);
                0
            }
            0x1f0198 => {
                self.actor101StraightChain4(args[0] as i32);
                0
            }
            0x1f01fc => {
                self.actor101StraightChain3(args[0] as i32);
                0
            }
            0x1f0264 => {
                self.actor101StraightFinish(args[0] as i32);
                0
            }
            0x1f02c8 => {
                self.actor101Straight(args[0] as i32);
                0
            }
            0x1f0378 => {
                self.actor101Attack51(args[0] as i32);
                0
            }
            0x1f0424 => {
                self.actor101Grab66(args[0] as i32);
                0
            }
            0x1f0720 => {
                self.actor101Grabbed67(args[0] as i32);
                0
            }
            0x1f0c10 => {
                self.actor101Attack61(args[0] as i32);
                0
            }
            0x1f0e10 => {
                self.actor101Grab70(args[0] as i32);
                0
            }
            0x1f121c => {
                self.actor101Grabbed71(args[0] as i32);
                0
            }
            0x1f140c => {
                self.actor101Attack52(args[0] as i32);
                0
            }
            0x1f15c0 => {
                self.actor101AltChain3(args[0] as i32);
                0
            }
            0x1f1610 => {
                self.actor101AltChain2(args[0] as i32);
                0
            }
            0x1f1664 => {
                self.actor101Attack53(args[0] as i32);
                0
            }
            0x1f1a60 => {
                self.actor101ChainStrike(args[0] as i32);
                0
            }
            0x1f2010 => {
                self.actor101Struck(args[0] as i32);
                0
            }
            0x1f2498 => {
                self.actor106End(args[0] as i32);
                0
            }
            0x1f24a0 => {
                self.actor106Chain2(args[0] as i32);
                0
            }
            0x1f24f4 => {
                self.actor106Attack51(args[0] as i32);
                0
            }
            0x1f2598 => {
                self.actor106Grab66(args[0] as i32);
                0
            }
            0x1f25c4 => {
                self.actor106Grabbed67(args[0] as i32);
                0
            }
            0x1f25f0 => {
                self.actor106Attack61(args[0] as i32);
                0
            }
            0x1f2768 => {
                self.actor106Grab68(args[0] as i32);
                0
            }
            0x1f2794 => {
                self.actor106Grabbed69(args[0] as i32);
                0
            }
            0x1f27d8 => {
                self.actor106Attack53(args[0] as i32);
                0
            }
            0x1f2a30 => {
                self.actor107End(args[0] as i32);
                0
            }
            0x1f2a38 => {
                self.actor107Attack51(args[0] as i32);
                0
            }
            0x1f2a9c => {
                self.actor107Burst(args[0] as i32);
                0
            }
            0x1f2da8 => {
                self.actor107Attack61(args[0] as i32);
                0
            }
            0x1f2e88 => {
                self.actor107Grab68(args[0] as i32);
                0
            }
            0x1f30b8 => {
                self.actor107Grabbed69(args[0] as i32);
                0
            }
            0x1f3418 => {
                self.actor107Grab66(args[0] as i32);
                0
            }
            0x1f370c => {
                self.actor107Grabbed67(args[0] as i32);
                0
            }
            0x1f38bc => {
                self.actor109End(args[0] as i32);
                0
            }
            0x1f38c4 => {
                self.actor109Attack51(args[0] as i32);
                0
            }
            0x1f3928 => {
                self.actor109Grab66(args[0] as i32);
                0
            }
            0x1f3954 => {
                self.actor109Grabbed67(args[0] as i32);
                0
            }
            0x1f3d18 => {
                self.actor109Attack53(args[0] as i32);
                0
            }
            0x1f3e90 => {
                self.actor109Grab68(args[0] as i32);
                0
            }
            0x1f3f20 => {
                self.actor109Grabbed69(args[0] as i32);
                0
            }
            0x1f4268 => {
                self.actor109Attack61(args[0] as i32);
                0
            }
            0x1f44dc => {
                self.actor109Attack52(args[0] as i32);
                0
            }
            0x1f461c => {
                self.startExtras(args[0] as i32);
                0
            }
            0x1f467c => {
                self.updateExtras(args[0] as i32);
                0
            }
            0x1f9a1c => {
                self.startTitleHelp(args[0] as i32);
                0
            }
            0x1f9a7c => {
                self.updateTitleHelp(args[0] as i32);
                0
            }
            0x1f9f20 => {
                self.updateEditorHelp(args[0] as i32);
                0
            }
            0x1fa1fc => {
                self.startConstructionHelp(args[0] as i32);
                0
            }
            0x1fa25c => {
                self.updateConstructionHelp(args[0] as i32);
                0
            }
            0x1fa850 => {
                self.updateRanking(args[0] as i32);
                0
            }
            0x1fca0c => {
                self.actor52WaitForTarget(args[0] as i32);
                0
            }
            0x1fcaa4 => {
                self.actor52WaitForCalm(args[0] as i32);
                0
            }
            _ => panic!("Unknown Taizen callback {callback:#x}"),
        }
    }
}
