use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn callback(&mut self, id: u32, actor: u32) -> Result<()> {
        match id {
            call::ACROSS_STEP_STEALTH => self.follow(actor, op::StepStealth),
            call::ACROSS_STEP_VICTIM => self.victim(actor, 5),
            call::ADVANCE_ENEMY => self.advance_enemy(actor),
            call::ADVANCE_FALL => self.advance_fall(actor),
            call::ADVANCE_FORWARD_OFFSET => self
                .request(op::StepOffset, [actor, 0, call::IDLE_ACTOR, 0])
                .map(drop),
            call::ADVANCE_JUMP => self
                .request(
                    op::JumpMotion,
                    [
                        actor,
                        0,
                        self.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                        0,
                    ],
                )
                .map(drop),
            call::ADVANCE_WALL_REBOUND => self
                .request(
                    op::JumpMotion,
                    [
                        actor,
                        1,
                        self.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                        0,
                    ],
                )
                .map(drop),
            call::AIR_ATTACK => self.run(actor, op::AirStrike),
            call::AIR_STEALTH => self.attack(actor, 4),
            call::AIR_STEALTH_VICTIM => self.victim(actor, 4),
            call::ALARMED_CIVILIAN => self.stride_run(actor, op::CivilianIdle, 0, 1, 0).map(drop),
            call::ALARMED_NPC00 => self.stride_run(actor, op::CivilianIdle, 1, 1, 0).map(drop),
            call::ALTERNATE_COMBO => self.hero_action(actor, op::AlternateCombo),
            call::ALTERNATE_DOUBLE_STRIKE => self.hero_action(actor, op::AlternateDouble),
            call::ALTERNATE_SINGLE_STRIKE => self.hero_action(actor, op::AlternateSingle),
            call::ANIMATE => self.hazard(8, actor).map(drop),
            call::ARM_MINE => self.world_items_flight(op::ArmMine, actor, 0).map(drop),
            call::ARM_POWDER_BOX => self.world_items_flight(op::ArmPowder, actor, 0).map(drop),
            call::AYAME_AIR_STEALTH => self.follow(actor, op::AyameAir),
            call::AYAME_COMBO => self.hero_action(actor, op::AyameCombo),
            call::AYAME_GRAB_ACTION => self.stride_run(actor, op::AyameGrab, 0, 0, 0).map(drop),
            call::AYAME_HELD_ACTION => self.held(actor, op::AyameHeld, 0),
            call::AYAME_MIND_CONTROL => self.stride_run(actor, op::MindControl, 1, 0, 0).map(drop),
            call::AYAME_WRATH => self.wrath_action(actor, op::AyameWrath),
            call::AYAME_WRATH_VICTIM => self.wrath_action(actor, op::AyameWrathVictim),
            call::BACK_AWAY_CIVILIAN => self.stride_run(actor, op::BackCivilian, 0, 0, 0).map(drop),
            call::BACK_JUMP => self.run(actor, op::PlayerBack),
            call::BACKDROP => self.request(op::StepBackdrop, [actor, 0, 0, 0]).map(drop),
            call::BARRIER_HIT_ACTION => self
                .stride_run(
                    actor,
                    op::HitBarrier,
                    call::LAND_FROM_HIT,
                    call::MOVE_LAUNCHED_ACTOR,
                    0,
                )
                .map(drop),
            call::BASIC_GUARD_COMBO => self.guard_string(actor, op::BasicGuardCombo, 0),
            call::BEGIN_EVENT => self.begin_event(actor),
            call::BLADE_CLASH_ACTION => self
                .stride_run(
                    actor,
                    op::BladeClash,
                    call::LEAD_BLADE_CLASH,
                    call::FOLLOW_BLADE_CLASH,
                    call::WATCH_CLASH,
                )
                .map(drop),
            call::BOSS_DOOR => self.scenery_run(actor, 8, call::RELEASE_STAGE_PROP, 0),
            call::BOUNCE_BAIT => self.world_items_flight(op::BounceBait, actor, 0).map(drop),
            call::BOUNCE_CALTROP => self
                .world_items_flight(op::BounceCaltrop, actor, 0)
                .map(drop),
            call::BOUNCE_DROPPED_ITEM => {
                self.world_items_flight(op::DropBounce, actor, 0).map(drop)
            }
            call::BOUNCE_GRENADE => self
                .world_items_flight(op::BounceGrenade, actor, 0)
                .map(drop),
            call::BOUNCE_MAGAZINE => self
                .world_items_flight(op::BounceMagazine, actor, 0)
                .map(drop),
            call::BOUNCE_PINWHEEL => self
                .world_items_flight(op::BouncePinwheel, actor, 0)
                .map(drop),
            call::BOUNCE_REVIVAL_ITEM => self.charm(op::BounceCharm, actor),
            call::BOUNCE_SMOKE_BOMB => self.world_items_flight(op::BounceSmoke, actor, 0).map(drop),
            call::BOUNCE_WORLD_ITEM => self.world_items_flight(op::BounceItem, actor, 0).map(drop),
            call::BREAK_EGG => self.world_items_flight(op::BreakEgg, actor, 0).map(drop),
            call::BS00_GRAB => self.held(actor, op::Bs00Grab, 0),
            call::BS00_HELD => self.held(actor, op::Bs00Held, 0),
            call::BS00_ICE_FAN => self.stride_run(actor, op::IceFanAction, 0, 0, 0).map(drop),
            call::BS00_ROCKS => self.stride_run(actor, op::RocksAction, 0, 0, 0).map(drop),
            call::BS00_THUNDER => self.stride_run(actor, op::ThunderAction, 0, 0, 0).map(drop),
            call::BS00_WARP => self
                .stride_run(actor, op::MagicWarpAction, 0, 0, 0)
                .map(drop),
            call::BS01_CAPTURE => self.held(actor, op::Bs01Capture, 0),
            call::BS01_CAPTURE_HIT => self.held(actor, op::Bs01CaptureHit, 0),
            call::BS01_CAPTURE_VICTIM => self.held(actor, op::Bs01CaptureVictim, 0),
            call::BS01_COMBO => self.boss_chain(actor, op::Bs01Combo),
            call::BS01_DIRECTIONAL_ATTACK => self.boss_chain(actor, op::Bs01DirectionalAttack),
            call::BS01_FIFTH => self.boss_chain(actor, op::Bs01Fifth),
            call::BS01_FOURTH => self.boss_chain(actor, op::Bs01Fourth),
            call::BS01_GRAB => self.held(actor, op::Bs01Grab, 0),
            call::BS01_HELD => self.held(actor, op::Bs01Held, 0),
            call::BS01_RUSH => self.boss_chain(actor, op::Bs01Rush),
            call::BS01_SECOND => self.boss_chain(actor, op::Bs01Second),
            call::BS01_SIXTH => self.boss_chain(actor, op::Bs01Sixth),
            call::BS01_THIRD => self.boss_chain(actor, op::Bs01Third),
            call::BS01_THROW => self.held(actor, op::Bs01Throw, 0),
            call::BS01_THROWN => self.held(actor, op::Bs01Thrown, 0),
            call::BS02_AFTER_FORWARD => self.boss_chain(actor, op::Bs02AfterForward),
            call::BS02_AFTER_OPENING => self.boss_chain(actor, op::Bs02AfterOpening),
            call::BS02_ATTACK58 => self.boss_chain(actor, op::Bs02Attack58),
            call::BS02_CAPTURE => self.bs02_action(actor, op::Bs02Capture),
            call::BS02_CAPTURE_VICTIM => self.bs02_action(actor, op::Bs02CaptureVictim),
            call::BS02_COMBO => self.boss_chain(actor, op::Bs02Combo),
            call::BS02_FINISH_CHAIN => self.boss_chain(actor, op::Bs02FinishChain),
            call::BS02_GRAB => self.bs02_action(actor, op::Bs02Grab),
            call::BS02_GUARD_COMBO => self.boss_chain(actor, op::Bs02GuardCombo),
            call::BS02_GUARD_FINISH => self.boss_chain(actor, op::Bs02GuardFinish),
            call::BS02_GUARD_SECOND => self.boss_chain(actor, op::Bs02GuardSecond),
            call::BS02_GUARD_SLIDE => self.boss_chain(actor, op::Bs02GuardSlide),
            call::BS02_GUARD_THIRD => self.boss_chain(actor, op::Bs02GuardThird),
            call::BS02_HEAVY_ATTACK => self.bs02_action(actor, op::Bs02HeavyAttack),
            call::BS02_HELD => self.bs02_action(actor, op::Bs02Held),
            call::BS02_REPEAT_FORWARD => self.boss_chain(actor, op::Bs02RepeatForward),
            call::BS02_REPEAT_SLIDE => self.boss_chain(actor, op::Bs02RepeatSlide),
            call::BS02_SLIDE_CHAIN => self.boss_chain(actor, op::Bs02SlideChain),
            call::BS02_SLIDE_FINISH => self.boss_chain(actor, op::Bs02SlideFinish),
            call::BS02_SPECIAL => self.boss_chain(actor, op::Bs02Special),
            call::BS02_THIRD => self.boss_chain(actor, op::Bs02Third),
            call::BS02_THROW => self.bs02_action(actor, op::Bs02Throw),
            call::BS02_THROWN => self.bs02_action(actor, op::Bs02Thrown),
            call::BS03_ATTACK57 => self.heavy_attack(actor, op::Bs03Attack57),
            call::BS03_ATTACK58 => self.heavy_attack(actor, op::Bs03Attack58),
            call::BS03_ATTACK59 => self.heavy_attack(actor, op::Bs03Attack59),
            call::BS03_CAPTURE => self.held(actor, op::Bs03Capture, data::BS03_CAPTURE_EVENTS),
            call::BS03_CAPTURE_VICTIM => self.held(actor, op::Bs03CaptureVictim, 0),
            call::BS03_GRAB => self.held(actor, op::Bs03Grab, 0),
            call::BS03_HELD => self.held(actor, op::Bs03Held, 0),
            call::BS03_SPECIAL => self.heavy_attack(actor, op::Bs03Special),
            call::BS03_STRIKE => self.heavy_attack(actor, op::Bs03Strike),
            call::BS04_CHARGE => self.heavy_attack(actor, op::Bs04Charge),
            call::BS04_GRAB => self.held(actor, op::Bs04Grab, 0),
            call::BS04_HELD => self.held(actor, op::Bs04Held, 0),
            call::BS04_STRIKE => self.heavy_attack(actor, op::Bs04Strike),
            call::BS04_VOLLEY => self.heavy_attack(actor, op::Bs04Volley),
            call::BS04_WHIRL => self.heavy_attack(actor, op::Bs04Whirl),
            call::BS05_ALTERNATE_ATTACK => self.boss_chain(actor, op::Bs05AlternateAttack),
            call::BS05_CAPTURE => self.held(actor, op::Bs05Capture, 0),
            call::BS05_CAPTURE_VICTIM => self.held(actor, op::Bs05CaptureVictim, 0),
            call::BS05_COMBO => self.boss_chain(actor, op::Bs05Combo),
            call::BS05_GUARD_COMBO => self.boss_chain(actor, op::Bs05GuardCombo),
            call::BS05_RUSH => self.boss_chain(actor, op::Bs05Rush),
            call::BS05_STRIKE => self.boss_chain(actor, op::Bs05Strike),
            call::BS06_AIR_ATTACK => self.seal_action(actor, op::SealAir),
            call::BS06_ATTACK58 => self.stride_run(actor, op::SealSpread, 0, 0, 0).map(drop),
            call::BS06_COMBO => self.seal_action(actor, op::SealCombo),
            call::BS06_COUNTER => self
                .stride_run(actor, op::CharmCounterAction, 0, 0, 0)
                .map(drop),
            call::BS06_DELAYED_SHOT => self.stride_run(actor, op::SealDelay, 0, 0, 0).map(drop),
            call::BS06_ENEMY_WARP => self.stride_run(actor, op::SealWarp, 0, 0, 0).map(drop),
            call::BS06_SPECIAL => self.seal_action(actor, op::SealSpecial),
            call::BS06_WARP => self.stride_run(actor, op::SealMove, 0, 0, 0).map(drop),
            call::BS08_ATTACK59 => self.stride_run(actor, op::Bs08Attack59, 0, 0, 0).map(drop),
            call::BS08_COMBO => self.guard_string(actor, op::Bs08Combo, 0),
            call::BS08_DIRECTIONAL_ATTACK => self
                .stride_run(actor, op::Bs08DirectionalAttack, 0, 0, 0)
                .map(drop),
            call::BS08_GRAB => self.stride_run(actor, op::Bs08Grab, 0, 0, 0).map(drop),
            call::BS08_GUARD_COMBO => self.guard_string(actor, op::Bs08GuardCombo, 0),
            call::BS08_GUARD_SECOND => self.guard_string(actor, op::Bs08GuardCombo, 2),
            call::BS08_GUARD_THIRD => self.guard_string(actor, op::Bs08GuardCombo, 3),
            call::BS08_ITEM_STANCE => self.bs08_item_stance(actor),
            call::BS08_SECOND => self.guard_string(actor, op::Bs08Combo, 2),
            call::BS08_SPECIAL => self.stride_run(actor, op::Bs08Special, 0, 0, 0).map(drop),
            call::BS08_THIRD => self.guard_string(actor, op::Bs08Combo, 3),
            call::BS10_ATTACK59 => self
                .stride_run(
                    actor,
                    op::Bs10Attack59,
                    self.ram.read::<u32>(data::BS03_EVENTS + 28)?,
                    0,
                    0,
                )
                .map(drop),
            call::BS10_BOW => self
                .stride_run(actor, op::Bs10Bow, 0, call::RESTORE_BS10_BOW, 0)
                .map(drop),
            call::BS10_GATOTU => self.strike_action(actor, op::Bs10Gatotu, 0),
            call::BS11_ATTACK58 => self.stride_run(actor, op::Bs11Attack58, 0, 0, 0).map(drop),
            call::BS11_BLOOD_ATTACK => self
                .stride_run(actor, op::Bs11BloodAttack, 0, 0, 0)
                .map(drop),
            call::BS11_COMBO => self.stride_run(actor, op::Bs11Combo, 0, 0, 0).map(drop),
            call::BS11_DIRECTIONAL_ATTACK => self
                .stride_run(actor, op::Bs11DirectionalAttack, 0, 0, 0)
                .map(drop),
            call::BS11_GRAB => self.held(actor, op::Bs11Grab, 0),
            call::BS11_HELD => self.held(actor, op::Bs11Held, 0),
            call::BS11_THROW => self.held(actor, op::Bs11Throw, 0),
            call::BS11_THROWN => self.held(actor, op::Bs11Thrown, 0),
            call::BS13_COMBO => self.stride_run(actor, op::Bs13Combo, 0, 0, 0).map(drop),
            call::BS13_GRAB => self.held(actor, op::Bs13Grab, data::BS13_GRAB_EVENTS),
            call::BS13_HELD => self.held(actor, op::Bs13Held, 0),
            call::BS13_SPECIAL => self.stride_run(actor, op::Bs13Special, 0, 0, 0).map(drop),
            call::BS16_COMBO => self
                .stride_run(
                    actor,
                    op::Bs16Combo,
                    data::BOSS_WINDOWS + 12,
                    call::BS16_SECOND,
                    data::PAIR_TURNS,
                )
                .map(drop),
            call::BS16_GRAB => self.held(actor, op::Bs16Grab, 0),
            call::BS16_GUARD_RUSH => self.stride_run(actor, op::Bs16Rush, 0, 0, 0).map(drop),
            call::BS16_HELD => self.held(actor, op::Bs16Held, 0),
            call::BS16_QUAKE => self
                .stride_run(
                    actor,
                    op::Bs16Quake,
                    0,
                    u32::from(!((self.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000) == 0)),
                    0,
                )
                .map(drop),
            call::BS16_SECOND => self
                .stride_run(
                    actor,
                    op::Bs16Hit,
                    data::BOSS_WINDOWS + 18,
                    call::BS16_THIRD,
                    2,
                )
                .map(drop),
            call::BS16_THIRD => self
                .stride_run(
                    actor,
                    op::Bs16Hit,
                    data::BOSS_WINDOWS + 18,
                    call::IDLE_ACTOR,
                    3,
                )
                .map(drop),
            call::BS17_CAPTURE => self.held(actor, op::Bs17Capture, 0),
            call::BS17_CAPTURE_VICTIM => self.held(actor, op::Bs17CaptureVictim, 0),
            call::BS17_COMBO => self
                .stride_run(
                    actor,
                    op::Bs17Combo,
                    data::BOSS_WINDOWS + 24,
                    call::BS17_SECOND,
                    data::PAIR_TURNS,
                )
                .map(drop),
            call::BS17_GRAB => self.held(actor, op::Bs17Grab, 0),
            call::BS17_HELD => self.held(actor, op::Bs17Held, 0),
            call::BS17_POISON => self.stride_run(actor, op::Bs17Poison, 0, 0, 0).map(drop),
            call::BS17_RUSH => self.stride_run(actor, op::Bs17Rush, 0, 0, 0).map(drop),
            call::BS17_SECOND => self
                .stride_run(
                    actor,
                    op::Bs17Hit,
                    data::BOSS_WINDOWS + 30,
                    call::BS17_THIRD,
                    2,
                )
                .map(drop),
            call::BS17_THIRD => self
                .stride_run(
                    actor,
                    op::Bs17Hit,
                    data::BOSS_WINDOWS + 30,
                    call::IDLE_ACTOR,
                    3,
                )
                .map(drop),
            call::BS18_ATTACK58 => self
                .stride_run(actor, op::Bs18Attack58, data::BS18_BLANK_SOUND, 0, 0)
                .map(drop),
            call::BS18_ATTACK59 => self.bs18_chain(
                actor,
                op::Bs18Attack59,
                call::READ_CHAIN_BUTTONS,
                data::CHAIN_WINDOWS + 480,
            ),
            call::BS18_COMBO => self.bs18_chain(
                actor,
                op::Bs18Combo,
                call::POLL_CHAIN_BUTTONS,
                data::CHAIN_WINDOWS + 474,
            ),
            call::BS18_GRAB => self.stride_run(actor, op::Bs18Grab, 0, 0, 0).map(drop),
            call::BS18_HELD => self.held(actor, op::Bs18Held, 0),
            call::BS18_SINGLE_SHOT => self
                .stride_run(actor, op::Bs18SingleShot, data::BS18_BLANK_SOUND, 0, 0)
                .map(drop),
            call::BS18_SPECIAL => self
                .stride_run(actor, op::Bs18Special, data::BS18_BLANK_SOUND, 0, 0)
                .map(drop),
            call::BS18_VOLLEY => self
                .stride_run(actor, op::Bs18Volley, data::BS18_BLANK_SOUND, 0, 0)
                .map(drop),
            call::BS18_WIRE_THROW => self.stride_run(actor, op::Bs18WireThrow, 0, 0, 0).map(drop),
            call::BS18_WIRE_VICTIM => self
                .stride_run(actor, op::Bs18WireVictim, data::BS18_WIRE_EVENTS, 0, 0)
                .map(drop),
            call::BS19_ARM_CAPTURE => self.held(actor, op::Bs19ArmCapture, 0),
            call::BS19_ARM_VICTIM => self.held(actor, op::Bs19ArmVictim, 0),
            call::BS19_ATTACK58 => self
                .stride_run(
                    actor,
                    op::Bs19Attack58,
                    0,
                    call::TURN_ATTACK_NEGATIVE,
                    call::TURN_ATTACK_POSITIVE,
                )
                .map(drop),
            call::BS19_ATTACK59 => self.stride_run(actor, op::Bs19Attack59, 0, 0, 0).map(drop),
            call::BS19_COMBO => self.bs19_combo(actor),
            call::BS19_GRAB => self.held(actor, op::Bs19Grab, data::BS19_GRAB_EVENTS),
            call::BS19_HADOU => self.cast_action(actor, 2),
            call::BS19_HELD => self.held(actor, op::Bs19Held, 0),
            call::BS19_SLIDE => self.stride_run(actor, op::Bs19Slide, 0, 0, 0).map(drop),
            call::BS21_ATTACK58 => self
                .stride_run(actor, op::Bs21Attack58, data::BS21_ATTACK58_EVENTS, 0, 0)
                .map(drop),
            call::BS21_ATTACK59 => self.stride_run(actor, op::Bs21Attack59, 0, 0, 0).map(drop),
            call::BS21_CAPTURE => self.stride_run(actor, op::Bs21Capture, 0, 0, 0).map(drop),
            call::BS21_CAPTURE_VICTIM => self.held(actor, op::Bs21CaptureVictim, 0),
            call::BS21_CHARGE => self.stride_run(actor, op::Bs21Charge, 0, 0, 0).map(drop),
            call::BS21_COMBO => self.guard_string(actor, op::Bs21Combo, 0),
            call::BS21_GRAB => self.stride_run(actor, op::Bs21Grab, 0, 0, 0).map(drop),
            call::BS21_GUARD_COMBO => self.guard_string(actor, op::Bs21GuardCombo, 0),
            call::BS21_GUARD_SECOND => self.guard_string(actor, op::Bs21GuardCombo, 2),
            call::BS21_GUARD_THIRD => self.guard_string(actor, op::Bs21GuardCombo, 3),
            call::BS21_HELD => self.stride_run(actor, op::Bs21Held, 0, 0, 0).map(drop),
            call::BS21_SECOND => self.guard_string(actor, op::Bs21Combo, 2),
            call::BS21_THIRD => self.guard_string(actor, op::Bs21Combo, 3),
            call::BS22_AFTER_BACK => self.bs22_chain(actor, op::Bs22Input, 1),
            call::BS22_AFTER_REPEAT => self.bs22_chain(actor, op::Bs22Input, 2),
            call::BS22_ATTACK58 => self
                .stride_run(
                    actor,
                    op::Bs22Attack58,
                    data::BS22_WINDUP,
                    data::BS22_RELEASE,
                    0,
                )
                .map(drop),
            call::BS22_ATTACK59 => self.stride_run(actor, op::Bs22Attack59, 0, 0, 0).map(drop),
            call::BS22_COMBO => self.bs22_chain(actor, op::Bs22Combo, 0),
            call::BS22_FIFTH => self.bs22_chain(actor, op::Bs22Input, 7),
            call::BS22_FINISH => self.bs22_chain(actor, op::Bs22Input, 4),
            call::BS22_FOURTH => self.bs22_chain(actor, op::Bs22Input, 6),
            call::BS22_GRAB => self.stride_run(actor, op::Bs22Grab, 0, 0, 0).map(drop),
            call::BS22_GUARD_AFTER_BACK => self.bs22_chain(actor, op::Bs22GuardInput, 1),
            call::BS22_GUARD_AFTER_REPEAT => self.bs22_chain(actor, op::Bs22GuardInput, 2),
            call::BS22_GUARD_COMBO => self.bs22_chain(actor, op::Bs22GuardCombo, 0),
            call::BS22_GUARD_FIFTH => self.bs22_chain(actor, op::Bs22GuardInput, 7),
            call::BS22_GUARD_FINISH => self.bs22_chain(actor, op::Bs22GuardInput, 4),
            call::BS22_GUARD_FOURTH => self.bs22_chain(actor, op::Bs22GuardInput, 6),
            call::BS22_GUARD_REPEAT_INPUT => self.bs22_chain(actor, op::Bs22GuardInput, 3),
            call::BS22_GUARD_SECOND => self.bs22_chain(actor, op::Bs22GuardInput, 0),
            call::BS22_GUARD_THIRD => self.bs22_chain(actor, op::Bs22GuardInput, 5),
            call::BS22_HELD => self.held(actor, op::Bs22Held, 0),
            call::BS22_REPEAT_INPUT => self.bs22_chain(actor, op::Bs22Input, 3),
            call::BS22_SECOND => self.bs22_chain(actor, op::Bs22Input, 0),
            call::BS22_THIRD => self.bs22_chain(actor, op::Bs22Input, 5),
            call::BURNING_LIST => self
                .request(
                    op::PollBurning,
                    [actor, self.ram.read::<u32>(data::STAGE_SIGNALS)? & 1, 0, 0],
                )
                .map(drop),
            call::BURST_FIRE_ARROW => self.flight(actor, 3),
            call::CANCEL_WEAPON_EFFECT => self.cancel_weapon_effect(actor),
            call::CASTLE => self.scenery_run(actor, 2, call::RELEASE_STAGE_PROP, 0),
            call::CAUGHT_BY_CORD => self.caught_by_cord(actor),
            call::CEILING => self.ceiling(actor),
            call::CEILING_CLING => self.ceiling_cling(actor),
            call::CHANGE_EQUIPMENT_ACTION => self.change_equipment_action(actor),
            call::CHECK_EVENT => self.check_event(actor),
            call::CHECK_PINWHEEL_TRIGGER => self.check_pinwheel_trigger(actor),
            call::CHOOSE_BS01_CHAIN => self.stride_run(actor, op::ChooseBs01, 0, 0, 0).map(drop),
            call::CHOOSE_BS02_CHAIN => self.boss_chain(actor, op::ChooseBs02Chain),
            call::CHOOSE_BS06_CHAIN => self
                .stride_run(actor, op::SealChainChoice, 0, 0, 0)
                .map(drop),
            call::CHOOSE_BS21_CHAIN => self
                .stride_run(actor, op::ChooseBs21Chain, 0, 0, 0)
                .map(drop),
            call::CHOOSE_BS22_CHAIN => self
                .stride_run(actor, op::ChooseBs22Chain, 0, 0, 0)
                .map(drop),
            call::CHOOSE_EM00_BLOCK => self.stride_run(actor, op::Em00Block, 0, 0, 0).map(drop),
            call::CHOOSE_EM02_BLOCK => self.stride_run(actor, op::Em02Block, 0, 0, 0).map(drop),
            call::CHOOSE_EM02_TYPE52_COMBO => self.guard_string(actor, op::Em02Type52Combo, 1),
            call::CHOOSE_EM02_TYPE53_COMBO => self.guard_string(actor, op::Em02Type53Combo, 1),
            call::CHOOSE_EM03_COMBO => self.guard_string(actor, op::Em03Combo, 1),
            call::CHOOSE_EM04_TYPE98_COMBO => self.guard_string(actor, op::Em04Type98Combo, 1),
            call::CHOOSE_EM04_TYPE99_COMBO => self.guard_string(actor, op::Em04Type99Combo, 1),
            call::CHOOSE_EM05_BLOCK => self.stride_run(actor, op::Em05Block, 0, 0, 0).map(drop),
            call::CHOOSE_EM07_COMBO => self.guard_string(actor, op::Em07Combo, 1),
            call::CHOOSE_EM10_BLOCK => self.stride_run(actor, op::Em10Block, 0, 0, 0).map(drop),
            call::CHOOSE_EM10_COMBO => self.guard_string(actor, op::Em10Combo, 1),
            call::CHOOSE_EM11_BLOCK => self.stride_run(actor, op::Em11Block, 0, 0, 0).map(drop),
            call::CHOOSE_EM18_BLOCK => self.stride_run(actor, op::Em18Block, 0, 0, 0).map(drop),
            call::CHOOSE_EM23_BLOCK => self.stride_run(actor, op::Em23Block, 0, 0, 0).map(drop),
            call::CHOOSE_EM23_COMBO => self.guard_string(actor, op::Em23Combo, 1),
            call::CHOOSE_EM28_COMBO => self.guard_string(actor, op::Em28Combo, 1),
            call::CHOOSE_EM29_COMBO => self.guard_string(actor, op::Em29Combo, 1),
            call::CHOOSE_ENEMY_CLASH_INPUT => self.choose_enemy_clash_input(actor),
            call::CHOOSE_PL01_CHAIN => self.stride_run(actor, op::ChoosePl01, 0, 0, 0).map(drop),
            call::CHOOSE_PL20_CHAIN => self.stride_run(actor, op::ChoosePl20, 0, 0, 0).map(drop),
            call::CHOOSE_THREE_HIT_CHAIN => self
                .stride_run(actor, op::ChooseThreeHits, 0, 0, 0)
                .map(drop),
            call::CLEAR_BS11_INPUT => self.stride_run(actor, op::Bs11Neutral, 0, 0, 0).map(drop),
            call::CLEAR_VERSUS => self.clear_versus(actor),
            call::COOPERATIVE => self.objective(actor, false),
            call::CORD_ATTACK => self
                .stride_run(actor, op::CordAttack, call::UPDATE_ANGLED_CORD, 0, 0)
                .map(drop),
            call::CRAWL_PASSAGE => self.crawl_passage(actor),
            call::CROUCH_BACK => self.stride_run(actor, op::CrouchBack, 0, 0, 0).map(drop),
            call::CROUCH_FLIP => self.stride_run(actor, op::CrouchFlip, 0, 0, 0).map(drop),
            call::CROUCH_FORWARD => self.stride_run(actor, op::CrouchForward, 0, 0, 0).map(drop),
            call::CROUCH_IDLE => self.stride_run(actor, op::CrouchIdle, 0, 0, 0).map(drop),
            call::CROUCH_LEFT => self.stride_run(actor, op::CrouchLeft, 0, 0, 0).map(drop),
            call::CROUCH_RIGHT => self.stride_run(actor, op::CrouchRight, 0, 0, 0).map(drop),
            call::CROUCH_WALK => self.stride_run(actor, op::CrouchWalk, 0, 0, 0).map(drop),
            call::DEFEAT => self.defeat_scene(actor, 0),
            call::DEFLECT_NEEDLE => self
                .world_items_flight(op::DeflectNeedle, actor, 0)
                .map(drop),
            call::DEFLECT_SHURIKEN => self
                .world_items_flight(op::DeflectShuriken, actor, 0)
                .map(drop),
            call::DEFLECTED_ACTION => self.stride_run(actor, op::Deflected, 0, 0, 0).map(drop),
            call::DELAY_FALL => self.delay_fall(actor),
            call::DESTROY_ON_STAGE_END => self.destroy_on_stage_end(actor),
            call::DIRECTIONAL_RUN => self
                .stride_run(actor, op::DirectionalRun, 0, 0, 0)
                .map(drop),
            call::DIRECTIONAL_STEP_BACK => self.stride_run(actor, op::StepBack, 0, 0, 0).map(drop),
            call::DIRECTIONAL_STEP_FORWARD => {
                self.stride_run(actor, op::StepForward, 0, 0, 0).map(drop)
            }
            call::DIRECTIONAL_STEP_LEFT => self.stride_run(actor, op::StepLeft, 0, 0, 0).map(drop),
            call::DIRECTIONAL_STEP_RIGHT => {
                self.stride_run(actor, op::StepRight, 0, 0, 0).map(drop)
            }
            call::DISPATCH_ITEM_ACTION => self.dispatch_item_action(actor),
            call::DOUBLE_JUMP => self.run(actor, op::PlayerDouble),
            call::DRAG_BODY_ACTION => self.drag_body_action(actor),
            call::DRAGGED_BODY_ACTION => self.dragged_body_action(actor),
            call::DRAW => self.submit(actor, 2),
            call::DRAW_ACTOR_PROP => self.prop_task(actor, op::ActorProp),
            call::DRAW_ALERT_DISPLAY => self.alert(op::AlertSymbol, actor, false),
            call::DRAW_ALERT_SPARKS => self.alert(op::AlertSparks, actor, false),
            call::DRAW_ARM_EFFECT => self.arm(op::StepArmEffect, actor, false),
            call::DRAW_ARM_SPARK => self.arm(op::StepArmSpark, actor, false),
            call::DRAW_ATTACHED_BLADE => self.draw_blade(actor, op::StuckPinwheelBlade),
            call::DRAW_ATTACHED_PROP => self.prop_task(actor, op::AttachedProp),
            call::DRAW_AURA => self.body_aura(actor, false),
            call::DRAW_AURA_BREATH => self.breath_aura(actor, false),
            call::DRAW_AURA_SMOKE => self.aura_frame(op::StepAuraSmoke, actor, false),
            call::DRAW_BREAKABLE => self.step(4, actor),
            call::DRAW_CHARACTER_PART => self.character_part(actor, true),
            call::DRAW_DOORS => self.door_call(op::DrawDoors, actor, 0),
            call::DRAW_ECTOPLASM => self.spirit_frame(actor, false, false),
            call::DRAW_ENEMY => self.tick(actor, false, true),
            call::DRAW_EQUIPPED_PROP => self.prop_task(actor, op::EquippedProp),
            call::DRAW_EVENT_ACTOR => self.actor_task(actor, op::DrawRole),
            call::DRAW_EYE_GLOW => self.eye_glow(actor, false),
            call::DRAW_FALLING_PANEL => self.scenery_run(actor, 24, call::RELEASE_STAGE_PROP, 0),
            call::DRAW_FIRE => self.joint_fire(actor, false),
            call::DRAW_FIRE_BREATHS => self.draw_fire_breaths(actor),
            call::DRAW_FLIGHT => self.ofuda(actor, false, op::StepFlight),
            call::DRAW_FREE_BLADE => self.draw_blade(actor, op::FreePinwheelBlade),
            call::DRAW_FUSE => self.fuse_frame(actor, false),
            call::DRAW_GAUGE_AWARD => self.draw_gauge_award(actor),
            call::DRAW_GAUGE_FRAGMENTS => self.display(op::GaugeFragments, actor, false),
            call::DRAW_GAUGE_INCREASE => self.draw_gauge_increase(actor),
            call::DRAW_GEAR_PAIR => self.scenery_run(actor, 38, call::RELEASE_STAGE_PROP, 0),
            call::DRAW_GUARD_CANCEL => self.guard_effects_step(actor, false, false),
            call::DRAW_GUILLOTINE => self.scenery_run(actor, 36, call::RELEASE_STAGE_PROP, 0),
            call::DRAW_HADOU => self.draw_hadou(actor),
            call::DRAW_HANDLE => self.puppet(op::StepPuppetHandle, actor, false),
            call::DRAW_HEAD_EFFECT => self.aura_frame(op::StepHeadEffect, actor, false),
            call::DRAW_HELD_BLADE => self.draw_blade(actor, op::HeldPinwheelBlade),
            call::DRAW_HUD_FRAME => self.draw_hud_frame(actor),
            call::DRAW_ICE => self.ice_model(actor, false),
            call::DRAW_ITEM_MANAGER => self.draw_item_manager(actor),
            call::DRAW_ITEM_SHADOWS => self.draw_item_shadows(actor),
            call::DRAW_JAPANESE_TITLE => self.title_tick(actor, op::DrawTitle, 1),
            call::DRAW_KAGURA_WOLF_EFFECT => self.kagura(actor, false),
            call::DRAW_KIKU => self.scenery_run(actor, 52, call::RELEASE_STAGE_PROP, 0),
            call::DRAW_LARGE_GEAR => self.scenery_run(actor, 40, call::RELEASE_STAGE_PROP, 0),
            call::DRAW_LAYERED_PROP => self.prop_task(actor, op::LayeredProp),
            call::DRAW_MAGIC_GUARD => self.guard_effects_step(actor, true, false),
            call::DRAW_MENU_BACKDROP => self.request(op::StepPaper, [actor, 0, 0, 0]).map(drop),
            call::DRAW_MINI_MAP => self.map_frame(actor, true),
            call::DRAW_MISSION_INTRO => self.banner(actor, 3, true, false),
            call::DRAW_MISSION_VERDICT => self.banner(actor, 7, true, false),
            call::DRAW_MOVING_GEAR => self.scenery_run(actor, 44, call::RELEASE_STAGE_PROP, 0),
            call::DRAW_OFUDA => self.ofuda(actor, false, op::StepOfuda),
            call::DRAW_PINWHEEL_BLADE => self.draw_pinwheel_blade(actor),
            call::DRAW_PLAYER_JOINT_EFFECT => self.mist(actor, false),
            call::DRAW_PROP_CHIPS => self.step(19, actor),
            call::DRAW_PROP_DUST => self.step(18, actor),
            call::DRAW_PUPPET => self.puppet(op::StepPuppet, actor, false),
            call::DRAW_REMOTE_ENEMY => self.tick(actor, true, true),
            call::DRAW_ROUND_INTRO => self.banner(actor, 4, true, false),
            call::DRAW_SCENE_ACTOR => self.draw_scene_actor(actor),
            call::DRAW_SCENE_PROP => self.prop_task(actor, op::SceneProp),
            call::DRAW_SCENERY => self.scenery_run(actor, 27, call::RELEASE_STAGE_PROP, 0),
            call::DRAW_SCENERY_PROP => self.scenery_run(actor, 32, call::RELEASE_STAGE_PROP, 0),
            call::DRAW_SEALS => self.call(7, actor, 0).map(drop),
            call::DRAW_SECOND_AURA => self.heat(actor, false),
            call::DRAW_SELECTION_PART => {
                self.request(op::StepRosterPart, [actor, 0, 0, 0]).map(drop)
            }
            call::DRAW_SHARD => self.step(11, actor),
            call::DRAW_SIKI_TRAIL => self.spirit_frame(actor, true, false),
            call::DRAW_SKULL_AURA => self.aura_frame(op::StepSkullAura, actor, false),
            call::DRAW_SPECIAL_DAMAGE => self.draw_damage(actor, false),
            call::DRAW_SPHERE => self.ofuda(actor, false, op::StepOfudaSphere),
            call::DRAW_STAGE16_BELL_TOWER => {
                self.scenery_run(actor, 30, call::RELEASE_STAGE_PROP, 0)
            }
            call::DRAW_STAGE20_STATUS => self.objectives_display(actor, 20),
            call::DRAW_STAGE22_STATUS => self.objectives_display(actor, 22),
            call::DRAW_STAGE23_STATUS => self.objectives_display(actor, 23),
            call::DRAW_STAGE7_LIFT => self.scenery_run(actor, 42, call::RELEASE_STAGE_PROP, 0),
            call::DRAW_STAGE7_TIMER => self.draw_stage7_timer(actor),
            call::DRAW_STAGE_PROP => self.scenery_run(actor, 16, call::RELEASE_STAGE_PROP, 0),
            call::DRAW_STEALTH_GAUGE => self.display(op::GaugeMeter, actor, false),
            call::DRAW_TIME_UP => self.banner(actor, 5, true, false),
            call::DRAW_TITLE_BACKGROUND => self.request(op::DrawLogo, [actor, 0, 0, 0]).map(drop),
            call::DRAW_TITLE_FLASH => self.request(op::DrawLogo, [actor, 1, 0, 0]).map(drop),
            call::DRAW_TITLE_GLYPH => self.request(op::DrawLogo, [actor, 2, 0, 0]).map(drop),
            call::DRAW_TITLE_LETTERING => self.request(op::DrawLogo, [actor, 3, 0, 0]).map(drop),
            call::DRAW_TITLE_SHADOW => self.request(op::DrawLogo, [actor, 4, 0, 0]).map(drop),
            call::DRAW_TRAP_SHADOWS => self.traps_run(5, actor).map(drop),
            call::DRAW_TRAPDOOR => self.trapdoor(actor, true),
            call::DRAW_VERSUS_INTRO => self.banner(actor, 0, true, false),
            call::DRAW_VERSUS_RESULTS => self.banner(actor, 6, true, false),
            call::DRAW_VERSUS_TIMER => self.draw_versus_timer(actor),
            call::DRAW_VERSUS_VERDICT => self.banner(actor, 1, true, false),
            call::DRAW_WEAPON_EFFECTS => self.each_weapon(actor, true),
            call::DRAW_WORLD_ITEM => self.draw_item(op::DrawWorldItem, actor),
            call::DRAW_WORLD_KEY => self.draw_item(op::DrawWorldKey, actor),
            call::DRAW_X_RAY => self
                .request(
                    op::StepXRay,
                    [
                        actor,
                        0,
                        self.ram.read::<f32>(data::VIEWPORTS + 8)?.to_bits(),
                        0,
                    ],
                )
                .map(drop),
            call::DROP_LEDGE_ACTION => self.drop_ledge_action(actor),
            call::DROP_LOADOUT => self.placement(op::DropLoadout, actor, 0).map(drop),
            call::DROP_LOST_ITEMS => self
                .spawn(
                    op::DropLost,
                    actor,
                    (self.ram.read::<u32>(data::STAGE_SIGNALS)? & 1) as i32,
                    0,
                )
                .map(drop),
            call::DROPPED_HIT_ACTION => self
                .stride_run(
                    actor,
                    op::DroppedHit,
                    call::LAND_FROM_HIT,
                    call::MOVE_LAUNCHED_ACTOR,
                    0,
                )
                .map(drop),
            call::EAT_BAIT_ACTION => self
                .stride_run(actor, op::ActorEatBait, data::ITEM_DEFINITIONS, 0, 0)
                .map(drop),
            call::EM02_SPECIAL => self
                .stride_run(actor, op::GuardSpecial, data::EM02_SPECIAL_EVENTS, 0, 0)
                .map(drop),
            call::EM02_TYPE52_COMBO => self.guard_string(actor, op::Em02Type52Combo, 0),
            call::EM02_TYPE52_SECOND => self.guard_string(actor, op::Em02Type52Combo, 2),
            call::EM02_TYPE52_THIRD => self.guard_string(actor, op::Em02Type52Combo, 3),
            call::EM02_TYPE53_COMBO => self.guard_string(actor, op::Em02Type53Combo, 0),
            call::EM02_TYPE53_SECOND => self.guard_string(actor, op::Em02Type53Combo, 2),
            call::EM02_TYPE53_THIRD => self.guard_string(actor, op::Em02Type53Combo, 3),
            call::EM03_COMBO => self.guard_string(actor, op::Em03Combo, 0),
            call::EM03_SECOND => self.guard_string(actor, op::Em03Combo, 2),
            call::EM03_THIRD => self.guard_string(actor, op::Em03Combo, 3),
            call::EM04_BLAST_RUSH => self.guard_defeat(actor, op::Em04BlastRush),
            call::EM04_CAPTURE => self.stride_run(actor, op::Em04Capture, 0, 0, 0).map(drop),
            call::EM04_CAPTURE_VICTIM => self
                .stride_run(actor, op::Em04CaptureVictim, 0, 0, 0)
                .map(drop),
            call::EM04_RUSH => self.stride_run(actor, op::Em04Rush, 0, 0, 0).map(drop),
            call::EM04_SPECIAL => self
                .stride_run(actor, op::GuardSpecial, data::EM04_SPECIAL_EVENTS, 0, 0)
                .map(drop),
            call::EM04_TYPE98_COMBO => self.guard_string(actor, op::Em04Type98Combo, 0),
            call::EM04_TYPE98_SECOND => self.guard_string(actor, op::Em04Type98Combo, 2),
            call::EM04_TYPE98_THIRD => self.guard_string(actor, op::Em04Type98Combo, 3),
            call::EM04_TYPE99_COMBO => self.guard_string(actor, op::Em04Type99Combo, 0),
            call::EM04_TYPE99_SECOND => self.guard_string(actor, op::Em04Type99Combo, 2),
            call::EM04_TYPE99_THIRD => self.guard_string(actor, op::Em04Type99Combo, 3),
            call::EM05_GRAB => self.held(actor, op::Em05Grab, 0),
            call::EM05_HELD => self.stride_run(actor, op::Em05Held, 0, 0, 0).map(drop),
            call::EM05_SLIDE => self.stride_run(actor, op::Em05Slide, 0, 0, 0).map(drop),
            call::EM06_ALERT_STANCE => self
                .stride_run(actor, op::Em06AlertStance, 0, 0, 0)
                .map(drop),
            call::EM06_ATTACK => self
                .stride_run(actor, op::Em06Attack, data::EM06_ATTACK_EVENTS, 0, 0)
                .map(drop),
            call::EM06_BACK => self.stride_run(actor, op::Em06Back, 0, 0, 0).map(drop),
            call::EM06_PATROL_STANCE => self
                .stride_run(actor, op::Em06PatrolStance, 0, 0, 0)
                .map(drop),
            call::EM06_RUN => self.stride_run(actor, op::Em06Run, 0, 0, 0).map(drop),
            call::EM06_TURN_LEFT => self.stride_run(actor, op::Em06TurnLeft, 0, 0, 0).map(drop),
            call::EM06_TURN_RIGHT => self.stride_run(actor, op::Em06TurnRight, 0, 0, 0).map(drop),
            call::EM06_WALK => self.stride_run(actor, op::Em06Walk, 0, 0, 0).map(drop),
            call::EM07_COMBO => self.guard_string(actor, op::Em07Combo, 0),
            call::EM07_SECOND => self.guard_string(actor, op::Em07Combo, 2),
            call::EM07_THIRD => self.guard_string(actor, op::Em07Combo, 3),
            call::EM08_COMBO => self.em08_attack(actor, op::Em08Combo),
            call::EM08_FLIGHT => self
                .stride_run(actor, op::Em08Flight, data::LANDING_EVENTS, 0, 0)
                .map(drop),
            call::EM08_GRAB => self.held(actor, op::Em08Grab, 0),
            call::EM08_HELD => self.stride_run(actor, op::Em08Held, 0, 0, 0).map(drop),
            call::EM08_IDLE => self.stride_run(actor, op::Em08Idle, 0, 0, 0).map(drop),
            call::EM08_PICKUP => self
                .stride_run(
                    actor,
                    op::Em08Pickup,
                    0,
                    data::EXTRA_ITEMS,
                    data::MISSION_STATS,
                )
                .map(drop),
            call::EM08_SECOND => self
                .stride_run(
                    actor,
                    op::Em08Hit,
                    data::CHAIN_WINDOWS + 522,
                    call::EM08_THIRD,
                    2,
                )
                .map(drop),
            call::EM08_SLIDE => self.stride_run(actor, op::Em08Slide, 0, 0, 0).map(drop),
            call::EM08_THIRD => self
                .stride_run(
                    actor,
                    op::Em08Hit,
                    data::CHAIN_WINDOWS + 528,
                    call::IDLE_ACTOR,
                    3,
                )
                .map(drop),
            call::EM08_THROW => self.em08_throw(actor),
            call::EM08_VOLLEY => self.stride_run(actor, op::Em08Volley, 0, 0, 0).map(drop),
            call::EM08_WHIRL => self.strike_action(actor, op::Em08Whirl, 0),
            call::EM09_CAPTURE => self.em09_capture(actor),
            call::EM09_CAPTURED => self.em09_captured(actor),
            call::EM09_CAST => self
                .stride_run(actor, op::Em09Cast, call::UPDATE_EM09_CLOUD, 0, 0)
                .map(drop),
            call::EM09_TRAIL => self
                .stride_run(
                    actor,
                    op::Em09Trail,
                    call::UPDATE_SIKI_TRAIL,
                    call::DRAW_SIKI_TRAIL,
                    0,
                )
                .map(drop),
            call::EM10_COMBO => self.guard_string(actor, op::Em10Combo, 0),
            call::EM10_HADOU => self.cast_action(actor, 0),
            call::EM10_LUNGE_END => self.guard_string(actor, op::Em10Combo, 4),
            call::EM10_RUSH => self.cast_action(actor, 4),
            call::EM10_SECOND_STRIKE => self.guard_string(actor, op::Em10Combo, 2),
            call::EM10_SLIDE => self.cast_action(actor, 3),
            call::EM10_THIRD_STRIKE => self.guard_string(actor, op::Em10Combo, 3),
            call::EM11_MELEE => self.stride_run(actor, op::Em11Melee, 0, 0, 0).map(drop),
            call::EM11_SINGLE_SHOT => self
                .stride_run(actor, op::Em11SingleShot, 0, 0, 0)
                .map(drop),
            call::EM11_STRIKE => self
                .stride_run(actor, op::Em11Strike, 0, data::EM11_STRIKE_EVENTS, 0)
                .map(drop),
            call::EM11_VOLLEY => self.stride_run(actor, op::Em11Volley, 0, 0, 0).map(drop),
            call::EM12_ALERT_STANCE => self
                .stride_run(actor, op::Em12AlertStance, 0, 0, 0)
                .map(drop),
            call::EM12_EAT_BAIT => self
                .stride_run(actor, op::Em12EatBait, data::ITEM_DEFINITIONS, 0, 0)
                .map(drop),
            call::EM12_GRAB => self.stride_run(actor, op::Em12Grab, 0, 0, 0).map(drop),
            call::EM12_GRAB_HIT => self.held(actor, op::Em12GrabHit, 5),
            call::EM12_HELD => self.stride_run(actor, op::Em12Held, 0, 0, 0).map(drop),
            call::EM12_LEAP => self.strike_action(actor, op::Em12Leap, 0),
            call::EM12_PATROL_STANCE => self
                .stride_run(actor, op::Em12PatrolStance, 0, 0, 0)
                .map(drop),
            call::EM12_RUN => self.stride_run(actor, op::Em12Run, 0, 0, 0).map(drop),
            call::EM12_TURN_LEFT => self.stride_run(actor, op::Em12TurnLeft, 0, 0, 0).map(drop),
            call::EM12_TURN_RIGHT => self.stride_run(actor, op::Em12TurnRight, 0, 0, 0).map(drop),
            call::EM12_TYPE68_GRAB => self.held(actor, op::Em12Type68Grab, 0),
            call::EM12_TYPE68_HELD => self
                .stride_run(actor, op::Em12Type68Held, 0, 0, 0)
                .map(drop),
            call::EM12_TYPE68_LEAP => self.strike_action(actor, op::Em12Leap, 0),
            call::EM12_WALK => self.stride_run(actor, op::Em12Walk, 0, 0, 0).map(drop),
            call::EM15_BACK_LUNGE => self
                .stride_run(actor, op::Em15BackLunge, 0, data::EM15_LUNGE_EVENTS, 0)
                .map(drop),
            call::EM15_CHARGE => self
                .stride_run(actor, op::Em15Charge, 0, data::EM15_CHARGE_EVENTS, 0)
                .map(drop),
            call::EM15_GRAB => self.held(actor, op::Em15Grab, 0),
            call::EM15_HELD => self.held(actor, op::Em15Held, data::EM15_DROP_EVENTS),
            call::EM15_LEFT_LUNGE => self
                .stride_run(actor, op::Em15LeftLunge, 0, data::EM15_LUNGE_EVENTS, 0)
                .map(drop),
            call::EM15_LUNGE => self
                .stride_run(actor, op::Em15Lunge, 0, data::EM15_LUNGE_EVENTS, 0)
                .map(drop),
            call::EM15_RIGHT_LUNGE => self
                .stride_run(actor, op::Em15RightLunge, 0, data::EM15_LUNGE_EVENTS, 0)
                .map(drop),
            call::EM22_DOUBLE_STRIKE => self
                .stride_run(actor, op::Em22DoubleStrike, 0, data::EM22_DOUBLE_EVENTS, 0)
                .map(drop),
            call::EM22_GRAB => self.stride_run(actor, op::Em22Grab, 0, 0, 0).map(drop),
            call::EM22_HELD => self.em22_held(actor),
            call::EM22_STRIKE => self
                .stride_run(actor, op::Em22Strike, 0, data::EM22_STRIKE_EVENTS, 0)
                .map(drop),
            call::EM23_ATTACK58 => self
                .stride_run(actor, op::GuardRisingRush, 0, 0, 0)
                .map(drop),
            call::EM23_ATTACK59 => self.stride_run(actor, op::GuardSlide, 0, 0, 0).map(drop),
            call::EM23_COMBO => self.guard_string(actor, op::Em23Combo, 0),
            call::EM23_GUARD_COMBO => self.guard_string(actor, op::Em23GuardCombo, 0),
            call::EM23_GUARD_LUNGE_END => self.guard_string(actor, op::Em23GuardCombo, 4),
            call::EM23_GUARD_SECOND_STRIKE => self.guard_string(actor, op::Em23GuardCombo, 2),
            call::EM23_GUARD_THIRD_STRIKE => self.guard_string(actor, op::Em23GuardCombo, 3),
            call::EM23_HADOU => self.cast_action(actor, 1),
            call::EM23_LUNGE_END => self.guard_string(actor, op::Em23Combo, 4),
            call::EM23_SECOND_STRIKE => self.guard_string(actor, op::Em23Combo, 2),
            call::EM23_SPECIAL => self
                .stride_run(
                    actor,
                    op::Em23Special,
                    data::EM23_SPECIAL_EVENTS,
                    call::TURN_ATTACK_NEGATIVE,
                    call::TURN_ATTACK_POSITIVE,
                )
                .map(drop),
            call::EM23_THIRD_STRIKE => self.guard_string(actor, op::Em23Combo, 3),
            call::EM25_BURST => self.stride_run(actor, op::Em25Burst, 0, 0, 0).map(drop),
            call::EM25_SINGLE_SHOT => self
                .stride_run(actor, op::Em25SingleShot, 0, 0, 0)
                .map(drop),
            call::EM25_STRIKE => self
                .stride_run(actor, op::Em25Strike, 0, data::EM25_STRIKE_EVENTS, 0)
                .map(drop),
            call::EM28_COMBO => self.guard_string(actor, op::Em28Combo, 0),
            call::EM28_PLAYER_SECOND => self.guard_string(actor, op::Em28Combo, 5),
            call::EM28_PLAYER_THIRD => self.guard_string(actor, op::Em28Combo, 6),
            call::EM28_SECOND => self.guard_string(actor, op::Em28Combo, 2),
            call::EM28_THIRD => self.guard_string(actor, op::Em28Combo, 3),
            call::EM29_COMBO => self.guard_string(actor, op::Em29Combo, 0),
            call::EM29_SECOND => self.guard_string(actor, op::Em29Combo, 2),
            call::EM29_THIRD => self.guard_string(actor, op::Em29Combo, 3),
            call::EM30_COMBO => self.guard_string(actor, op::Em30Combo, 0),
            call::EM30_SECOND => self.guard_string(actor, op::Em30Combo, 2),
            call::EM30_THIRD => self.guard_string(actor, op::Em30Combo, 3),
            call::EMPTY_TASK => self.empty_task(actor),
            call::END_DEATHS => self.end_deaths(actor),
            call::END_NEGATIVE => self.end_negative(actor),
            call::ENEMY_ATTACK57 => self.hero_action(actor, op::EnemyStrike57),
            call::ENEMY_ATTACK58 => self.hero_action(actor, op::EnemyRise),
            call::ENEMY_BACK_JUMP => self.run(actor, op::EnemyBack),
            call::ENEMY_CROUCH_IDLE => self.stride_run(actor, op::CrouchGuard, 0, 0, 0).map(drop),
            call::ENEMY_DOUBLE_JUMP => self.run(actor, op::EnemyDouble),
            call::ENEMY_FALL_ACTION => self.run(actor, op::EnemyFall),
            call::ENEMY_FLIP_JUMP => self.run(actor, op::EnemyFlip),
            call::ENEMY_RUNNING_JUMP => self.enemy_running_jump(actor),
            call::ENEMY_STANDING_JUMP => self.run(actor, op::EnemyStand),
            call::ENRAGE_ACTION => self
                .stride_run(actor, op::Enrage, data::COMBO_TRACKS + 292, 0, 0)
                .map(drop),
            call::EVADE_ACTION => self.stride_run(actor, op::PlayerEvade, 0, 0, 0).map(drop),
            call::EXIT_EVENT => self.exit_event(actor),
            call::EXPLODE_GRENADE => self
                .world_items_flight(op::BlastGrenade, actor, 0)
                .map(drop),
            call::EXPLODE_PINWHEEL => self
                .world_items_flight(op::BlastPinwheel, actor, 0)
                .map(drop),
            call::FAILURE_DEFEAT => self.defeat_scene(actor, 1),
            call::FAILURE_DEFEAT_10 => self.defeat_scene(actor, 10),
            call::FAILURE_DEFEAT_11 => self.defeat_scene(actor, 11),
            call::FAILURE_DEFEAT_12 => self.defeat_scene(actor, 12),
            call::FAILURE_DEFEAT_13 => self.defeat_scene(actor, 13),
            call::FAILURE_DEFEAT_14 => self.defeat_scene(actor, 14),
            call::FAILURE_DEFEAT_15 => self.defeat_scene(actor, 15),
            call::FAILURE_DEFEAT_2 => self.defeat_scene(actor, 2),
            call::FAILURE_DEFEAT_3 => self.defeat_scene(actor, 3),
            call::FAILURE_DEFEAT_4 => self.defeat_scene(actor, 4),
            call::FAILURE_DEFEAT_5 => self.defeat_scene(actor, 5),
            call::FAILURE_DEFEAT_6 => self.defeat_scene(actor, 6),
            call::FAILURE_DEFEAT_7 => self.defeat_scene(actor, 7),
            call::FAILURE_DEFEAT_8 => self.defeat_scene(actor, 8),
            call::FAILURE_DEFEAT_9 => self.defeat_scene(actor, 9),
            call::FEIGN_DEATH => self.feign_death(actor),
            call::FENCE => self.scenery_run(actor, 7, call::RELEASE_PROP_GROUP, 0),
            call::FINISH_EVENT => self.handoff_advance(op::StoryFinish, actor).map(drop),
            call::FINISH_SKIPPED_STEALTH => self.follow(actor, op::StealthRecovery),
            call::FIRE_ARROW => self.throw_item(actor, 18, 1, op::UseProjectile, 0),
            call::FIRE_ARROW_HIT_ACTION => {
                self.stride_run(actor, op::HitFireArrow, 0, 0, 0).map(drop)
            }
            call::FIRE_BAMBOO_GUN => self
                .world_items_flight(op::FireBambooGun, actor, 0)
                .map(drop),
            call::FIRE_BLOWPIPE => self
                .world_items_flight(op::FireBlowpipe, actor, 0)
                .map(drop),
            call::FIRE_BREATH_ACTION => self.fire_breath_action(actor),
            call::FIRE_DART => self.throw_item(actor, 7, 1, op::UseProjectile, 0),
            call::FIRE_ITEM_CANNON => self.traps_run(9, actor).map(drop),
            call::FIRE_LOW_ARROW => self.throw_item(actor, 18, 2, op::UseProjectile, 0),
            call::FIRE_LOW_DART => self.throw_item(actor, 7, 2, op::UseProjectile, 0),
            call::FIRE_TRAP_CANNON => self.traps_run(8, actor).map(drop),
            call::FLINCH_ACTION => self.stride_run(actor, op::Flinch, 0, 0, 0).map(drop),
            call::FLIP_JUMP => self.run(actor, op::PlayerFlip),
            call::FOLLOW_BLADE_CLASH => self.stride_run(actor, op::FollowClash, 0, 0, 0).map(drop),
            call::FOLLOW_RETRIEVING_HOOK => self.follow_retrieving_hook(actor),
            call::FREE_MOVEMENT => self.stride_run(actor, op::PlayerFree, 0, 0, 0).map(drop),
            call::FRONT_STEALTH => self.attack(actor, 0),
            call::FRONT_STEALTH_VICTIM => self.victim(actor, 0),
            call::GATE => self.scenery_run(actor, 10, call::RELEASE_STAGE_PROP, 0),
            call::GERO_ACTION => self.gero_action(actor),
            call::GRAPPLE_FOLLOWUP => self
                .stride_run(
                    actor,
                    op::FollowGrapple,
                    0,
                    call::TURN_AIM_NEGATIVE,
                    call::TURN_AIM_POSITIVE,
                )
                .map(drop),
            call::GUARD_ALERT_STANCE => self
                .stride_run(actor, op::GuardAlertStance, data::STAGE_ACTORS, 0, 0)
                .map(drop),
            call::GUARD_BLAST_DEFEAT => self.guard_defeat(actor, op::GuardBlastDefeat),
            call::GUARD_BOW => self
                .stride_run(
                    actor,
                    op::GuardBow,
                    self.ram.read::<u32>(data::WEAPON_MASTER)?,
                    call::UPDATE_LOOSE_EFFECT,
                    0,
                )
                .map(drop),
            call::GUARD_BREAK_ACTION => self.stride_run(actor, op::GuardBreak, 0, 0, 0).map(drop),
            call::GUARD_FORWARD_STRIKE => self
                .stride_run(actor, op::GuardForwardStrike, 0, 0, 0)
                .map(drop),
            call::GUARD_HIT_ACTION => self.guard_hit_action(actor),
            call::GUARD_IDLE_STANCE => self
                .stride_run(actor, op::GuardIdleStance, data::STAGE_ACTORS, 0, 0)
                .map(drop),
            call::GUARD_ITEM_DEFEAT => self.guard_defeat(actor, op::GuardItemDefeat),
            call::GUARD_RUN => self.stride_run(actor, op::GuardRun, 0, 0, 0).map(drop),
            call::GUARD_SECOND => self.guard_string(actor, op::BasicGuardCombo, 2),
            call::GUARD_SELF_HIT => self.guard_defeat(actor, op::GuardSelfHit),
            call::GUARD_THIRD => self.guard_string(actor, op::BasicGuardCombo, 3),
            call::GUARD_TURN_LEFT => self.stride_run(actor, op::GuardTurnLeft, 0, 0, 0).map(drop),
            call::GUARD_TURN_RIGHT => self
                .stride_run(actor, op::GuardTurnRight, 0, 0, 0)
                .map(drop),
            call::GUARD_WALK => self.stride_run(actor, op::GuardWalk, 0, 0, 0).map(drop),
            call::GUARD_WALL_JUMP => self
                .stride_run(actor, op::GuardWallJump, data::WALL_JUMP_EVENTS, 0, 0)
                .map(drop),
            call::GUEST => self.objective(actor, true),
            call::HANG_LEDGE_ACTION => self.hang_ledge_action(actor),
            call::HEAVY_KNOCKBACK => self
                .stride_run(actor, op::HeavyHit, data::REACTIONS, 0, 0)
                .map(drop),
            call::HELD_BLOCK => self.stride_run(actor, op::PlayerBlock, 0, 0, 0).map(drop),
            call::HIT_DART => self.world_items_flight(op::HitDart, actor, 0).map(drop),
            call::HIT_SPREAD_SHOT => self.world_items_flight(op::HitSpread, actor, 0).map(drop),
            call::HOLD_ENEMY => self.hold_enemy(actor),
            call::HOLD_GRAPPLE => self.grapple_update(op::HoldGrapple, actor),
            call::HOLD_WORLD_ITEM => self.hold_world_item(actor),
            call::HOOKED_ACTOR_ACTION => self
                .stride_run(actor, op::HookedActor, call::LAND_HOOKED_ACTOR, 0, 0)
                .map(drop),
            call::IDLE_ACTOR => self.idle_actor(actor),
            call::IDLE_CIVILIAN => self.stride_run(actor, op::CivilianIdle, 0, 0, 0).map(drop),
            call::IDLE_EVENT => self.idle_event(actor),
            call::IDLE_NPC00 => self.stride_run(actor, op::CivilianIdle, 1, 0, 0).map(drop),
            call::IDLE_TASK => self.idle_task(actor),
            call::INIT_BREAKABLE => self.step(2, actor),
            call::INIT_FLYING_EFFECT => self.launch_arrow(actor, true),
            call::INIT_VERSUS_RESULTS => self.banner(actor, 6, false, true),
            call::JOINT_ATTACKER => self.role(actor, 9),
            call::JOINT_JOINT_ATTACKER => self.role(actor, 10),
            call::JOINT_JOINT_ATTACKER_2 => self.role(actor, 12),
            call::JOINT_JOINT_ATTACKER_3 => self.role(actor, 13),
            call::JOINT_JOINT_ATTACKER_4 => self.role(actor, 20),
            call::JOINT_JOINT_ATTACKER_5 => self.role(actor, 21),
            call::JOINT_JOINT_ATTACKER_6 => self.role(actor, 110),
            call::JOINT_JOINT_ATTACKER_7 => self.role(actor, 111),
            call::JOINT_JOINT_VICTIM => self.role(actor, 14),
            call::JOINT_JOINT_VICTIM_2 => self.role(actor, 22),
            call::JOINT_JOINT_VICTIM_3 => self.role(actor, 112),
            call::JOINT_VICTIM => self.role(actor, 11),
            call::KEY => self.scenery_run(actor, 11, call::RELEASE_STAGE_PROP, 0),
            call::KNOCKBACK_ACTION => self
                .stride_run(actor, op::Knockback, data::REACTIONS, 0, 0)
                .map(drop),
            call::LAND_BAIT => self.world_items_flight(op::LandBait, actor, 0).map(drop),
            call::LAND_CALTROP => self.world_items_flight(op::LandCaltrop, actor, 0).map(drop),
            call::LAND_COLORED_RICE => self.world_items_flight(op::LandRice, actor, 0).map(drop),
            call::LAND_DOG_WHISTLE => self.world_items_flight(op::LandWhistle, actor, 0).map(drop),
            call::LAND_FLASH_BOMB => self.world_items_flight(op::LandFlash, actor, 0).map(drop),
            call::LAND_FROM_HIT => self
                .stride_run(actor, op::LandFromHit, data::THROWN_LANDING_EVENTS, 0, 0)
                .map(drop),
            call::LAND_FROM_SPIN => self
                .stride_run(actor, op::LandFromSpin, data::THROWN_LANDING_EVENTS, 0, 0)
                .map(drop),
            call::LAND_FRONT_HIT => self
                .stride_run(
                    actor,
                    op::LandFront,
                    call::MOVE_FIRST_HIT,
                    data::THROWN_LANDING_EVENTS,
                    0,
                )
                .map(drop),
            call::LAND_GRENADE => self.world_items_flight(op::LandGrenade, actor, 0).map(drop),
            call::LAND_HEAVY_KNOCKBACK => self
                .stride_run(
                    actor,
                    op::LandHeavy,
                    call::MOVE_HEAVY_KNOCKBACK,
                    data::THROWN_LANDING_EVENTS,
                    0,
                )
                .map(drop),
            call::LAND_HOOKED_ACTOR => self
                .stride_run(
                    actor,
                    op::LandHooked,
                    call::MOVE_HOOKED_ACTOR,
                    data::THROWN_LANDING_EVENTS,
                    0,
                )
                .map(drop),
            call::LAND_KEY => self.settle(op::LandKey, actor),
            call::LAND_MAGAZINE => self
                .world_items_flight(op::LandMagazine, actor, 0)
                .map(drop),
            call::LAND_NEEDLE => self.world_items_flight(op::LandNeedle, actor, 0).map(drop),
            call::LAND_PINWHEEL => self
                .world_items_flight(op::LandPinwheel, actor, 0)
                .map(drop),
            call::LAND_POTION => self.world_items_flight(op::LandPotion, actor, 0).map(drop),
            call::LAND_REAR_HIT => self
                .stride_run(actor, op::LandRear, call::MOVE_FIRST_HIT, 0, 0)
                .map(drop),
            call::LAND_REPEAT_HIT => self.stride_run(actor, op::LandRepeat, 0, 0, 0).map(drop),
            call::LAND_REVIVAL_ITEM => self.charm(op::LandCharm, actor),
            call::LAND_SHURIKEN => self
                .world_items_flight(op::LandShuriken, actor, 0)
                .map(drop),
            call::LAND_SMOKE_BOMB => self.world_items_flight(op::LandSmoke, actor, 0).map(drop),
            call::LAUNCH_FIREWORKS => self.launch_fireworks(actor),
            call::LAUNCH_HIT_ACTION => self
                .stride_run(
                    actor,
                    op::LaunchHit,
                    call::LAND_FROM_HIT,
                    call::MOVE_LAUNCHED_ACTOR,
                    0,
                )
                .map(drop),
            call::LAUNCH_HOOK => self.world_items_flight(op::LaunchHook, actor, 0).map(drop),
            call::LAUNCH_PINWHEEL => self
                .world_items_flight(op::LaunchPinwheel, actor, 0)
                .map(drop),
            call::LEAD_BLADE_CLASH => self
                .stride_run(actor, op::LeadClash, 0, 0, call::WATCH_CLASH)
                .map(drop),
            call::LEFT_STEALTH => self.attack(actor, 2),
            call::LEFT_STEALTH_VICTIM => self.victim(actor, 2),
            call::LETHAL_HIT_ACTION => self
                .stride_run(
                    actor,
                    op::LethalHit,
                    data::PLAYER_STATUS,
                    data::STAGE_ACTORS + 706,
                    self.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000,
                )
                .map(drop),
            call::LEVEL_GRAPPLE_PITCH => self.motion_request(op::LevelGrapple, actor, 0).map(drop),
            call::LOAD => self.load(actor),
            call::LOAD_CHARACTER_MENU => self.character_part(actor, false),
            call::LOAD_EVENT => self.load_event(actor),
            call::LOAD_HIVE => self.swarm(1, actor).map(drop),
            call::LOAD_ITEM_SELECTION => self.load_item_selection(actor),
            call::LOAD_JOINT_ACTOR => self.scene_actor_load(actor, 0),
            call::LOAD_MULTIPLAYER_MENU => self.load_multiplayer_menu(actor),
            call::LOAD_PLAYER => self.load_player(actor),
            call::LOAD_SCENE_PLAYER => self.scene_actor_load(actor, call::PERFORM),
            call::LOAD_STAGE_ITEMS => self.placement(op::LoadStageItems, actor, 0).map(drop),
            call::LOAD_STAGE_TRAPS => self.traps_run(1, actor).map(drop),
            call::LOCKED_MOVEMENT => self.stride_run(actor, op::PlayerLocked, 0, 0, 0).map(drop),
            call::LOW_PICKUP => self.pickup_action(op::LowPickup, actor),
            call::MENUS_PORTRAIT => self.portrait(actor, 0, false),
            call::MENUS_PORTRAIT_2 => self.portrait(actor, 1, true),
            call::MENUS_PORTRAIT_3 => self.portrait(actor, 1, false),
            call::MENUS_PORTRAIT_4 => self.portrait(actor, 2, true),
            call::MENUS_PORTRAIT_5 => self.portrait(actor, 2, false),
            call::MOVE_FIRST_HIT => self
                .request(
                    op::MoveFirst,
                    [
                        actor,
                        self.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                        0,
                        0,
                    ],
                )
                .map(drop),
            call::MOVE_GRAPPLE => self.grapple_update(op::MoveGrapple, actor),
            call::MOVE_HEAVY_KNOCKBACK => self
                .request(
                    op::MoveHeavy,
                    [
                        actor,
                        self.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                        0,
                        0,
                    ],
                )
                .map(drop),
            call::MOVE_HOOKED_ACTOR => self
                .request(
                    op::HookPull,
                    [
                        actor,
                        self.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                        0,
                        0,
                    ],
                )
                .map(drop),
            call::MOVE_LAUNCHED_ACTOR => self
                .request(
                    op::MoveLaunched,
                    [
                        actor,
                        self.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                        0,
                        0,
                    ],
                )
                .map(drop),
            call::MOVE_PLAYER_ACTION => self.stride_run(actor, op::PlayerMove, 0, 0, 0).map(drop),
            call::MOVE_REPEAT_HIT => self
                .request(
                    op::MoveRepeat,
                    [
                        actor,
                        self.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                        0,
                        0,
                    ],
                )
                .map(drop),
            call::OPEN_TRAP => self.world_items_flight(op::OpenTrap, actor, 0).map(drop),
            call::OPTION_SOUND => self
                .request(
                    op::StepOptionSound,
                    [
                        actor,
                        self.ram.read::<u32>(data::SHARED_BUTTONS)?
                            | self.ram.read::<u32>(data::SHARED_STICK_BUTTONS)?,
                        0,
                        0,
                    ],
                )
                .map(drop),
            call::ORNAMENTS => self.scenery_run(actor, 3, call::RELEASE_STAGE_PROP, 0),
            call::PAIRED_HELPER_ACTION => self.role(actor, 165),
            call::PAIRED_LEAD_ACTION => self.role(actor, 164),
            call::PAIRED_VICTIM_ACTION => self.role(actor, 166),
            call::PARRY_ACTION => self.stride_run(actor, op::Parry, 0, 0, 0).map(drop),
            call::PAUSE_CHARM_COUNTER => self.counter_body(actor, false),
            call::PERFORM => self
                .request(
                    op::SceneAnimation,
                    [
                        actor,
                        call::DRAW_SCENE_ACTOR,
                        data::MODEL_RESOURCES,
                        data::MODEL_FILES,
                    ],
                )
                .map(drop),
            call::PL01_DUEL_COMBO => self.duel_combo(actor, op::Pl01Combo),
            call::PL02_DUEL_COMBO => self.duel_combo(actor, op::Pl02Combo),
            call::PL20_DUEL_COMBO => self.duel_combo(actor, op::Pl20Combo),
            call::PL20_GRAB => self.stride_run(actor, op::DuelGrab, 0, 0, 0).map(drop),
            call::PL20_HELD => self.held(actor, op::DuelHeld, call::STEP_THROWN_ACTOR),
            call::PLACE_COLORED_RICE => self.world_items_flight(op::PlaceRice, actor, 0).map(drop),
            call::PLACE_EXPLOSIVE => self
                .world_items_flight(op::PlaceExplosive, actor, 0)
                .map(drop),
            call::PLACE_POWDER_BOX => self.world_items_flight(op::PlacePowder, actor, 0).map(drop),
            call::PLACE_TRAP => self.world_items_flight(op::PlaceTrap, actor, 0).map(drop),
            call::PLAY_EVENT => self.play_event(actor),
            call::PLAYER_ATTACK58 => self.hero_action(actor, op::PlayerRise),
            call::PLAYER_EAT_BAIT => self.pickup_action(op::EatBait, actor),
            call::PLAYER_FALL_ACTION => self.run(actor, op::PlayerFall),
            call::PLAYER_IDLE => self.stride_run(actor, op::PlayerIdle, 0, 0, 0).map(drop),
            call::PLAYER_SPECIAL => self.hero_action(actor, op::PlayerSpecial),
            call::POLL_CHAIN_ACTION => self.try_chain_action(actor).map(drop),
            call::POLL_CHAIN_BUTTONS => self.try_chain_buttons(actor).map(drop),
            call::PORT => self.scenery_run(actor, 1, call::RELEASE_STAGE_PROP, 0),
            call::PORTRAIT => self.portrait(actor, 0, true),
            call::POSITION_CHARM_CIRCLE => self
                .request(
                    op::StepCounterCircle,
                    [
                        actor,
                        data::PROJECTION,
                        u32::from(!((self.ram.read::<u32>(data::STAGE_SIGNALS)? & 1) == 0)),
                        0,
                    ],
                )
                .map(drop),
            call::PREPARE_EVENT => self.handoff_advance(op::StoryPrepare, actor).map(drop),
            call::PRISON => self.scenery_run(actor, 12, call::RELEASE_STAGE_PROP, 0),
            call::PROMPT => self.prompt(actor),
            call::PRONE_HIT_ACTION => self.stride_run(actor, op::HitProne, 0, 0, 0).map(drop),
            call::PRONE_STRIKE => self.hero_action(actor, op::ProneStrike),
            call::PULL_TO_GRAPPLE => self.pull_to_grapple(actor),
            call::READ_ALTERNATE_SECOND => self.hero_action(actor, op::AlternateSecond),
            call::READ_AYAME_FINISH => self.hero_action(actor, op::AyameFinish),
            call::READ_AYAME_FOURTH => self.hero_action(actor, op::AyameFourth),
            call::READ_AYAME_SECOND => self.hero_action(actor, op::AyameSecond),
            call::READ_AYAME_THIRD => self.hero_action(actor, op::AyameThird),
            call::READ_BS01_FOLLOWUP => self.stride_run(actor, op::DuelFollowup, 0, 0, 0).map(drop),
            call::READ_BS01_GUARD => self.stride_run(actor, op::Bs01Guard, 0, 0, 0).map(drop),
            call::READ_BS02_GUARD => self.boss_chain(actor, op::ReadBs02Guard),
            call::READ_BS03_GUARD => self.heavy_attack(actor, op::ReadBs03Guard),
            call::READ_BS05_CHAIN => self.boss_chain(actor, op::ReadBs05Chain),
            call::READ_BS05_GUARD_CHAIN => self.boss_chain(actor, op::ReadBs05GuardChain),
            call::READ_BS06_CHAIN => self.seal_action(actor, op::SealNext),
            call::READ_BS06_GUARD => self
                .stride_run(actor, op::SealGuardChoice, 0, 0, 0)
                .map(drop),
            call::READ_BS06_GUARD_CHAIN => self.seal_action(actor, op::SealGuardNext),
            call::READ_BS08_SWINGS => self.stride_run(actor, op::Swing117, 0, 0, 0).map(drop),
            call::READ_BS10_SWINGS => self.stride_run(actor, op::Swing117, 0, 0, 0).map(drop),
            call::READ_BS18_GUARD => self.stride_run(actor, op::ReadBs18Guard, 0, 0, 0).map(drop),
            call::READ_BS19_GUARD => self.stride_run(actor, op::ReadBs19Guard, 0, 0, 0).map(drop),
            call::READ_CHAIN_BUTTONS => self.chain_input(op::ReadChainButtons, actor).map(drop),
            call::READ_DUEL_FOLLOWUP => self.stride_run(actor, op::DuelFollowup, 0, 0, 0).map(drop),
            call::READ_EM08_SWINGS => self.stride_run(actor, op::Swing118, 0, 0, 0).map(drop),
            call::READ_PLAYER_CHAIN_ACTION => self.try_player_chain_action(actor).map(drop),
            call::READ_QUEUED_CHAIN => self.chain_input(op::ReadQueuedChain, actor).map(drop),
            call::READ_RIKIMARU_FINISH => self.hero_action(actor, op::RikimaruFinish),
            call::READ_RIKIMARU_SECOND => self.hero_action(actor, op::RikimaruSecond),
            call::READ_RIKIMARU_THIRD => self.hero_action(actor, op::RikimaruThird),
            call::READ_TESSHU_FINISH => self.hero_action(actor, op::TesshuFinish),
            call::READ_TESSHU_SECOND => self.hero_action(actor, op::TesshuSecond),
            call::READ_WEAPON5_SECOND => self.hero_action(actor, op::Weapon5Second),
            call::READ_WEAPON5_THIRD => self.hero_action(actor, op::Weapon5Third),
            call::REAR_STEALTH => self.attack(actor, 1),
            call::REAR_STEALTH_VICTIM => self.victim(actor, 1),
            call::REDRAW_CORD => self.step_cord(actor, false),
            call::REDRAW_DAMAGE_TRAIL => self.life(op::DamageTrail, actor, false),
            call::REDRAW_DART => self.draw_dart(actor),
            call::REDRAW_GRAPPLE => self.redraw_grapple(actor),
            call::REDRAW_HAND_TRAP => self.hands(2, actor).map(drop),
            call::REDRAW_HEALTH_DISPLAY => self.bars(actor, false),
            call::REDRAW_HEART => self.heart(actor, false),
            call::REDRAW_HIVE => self.swarm(3, actor).map(drop),
            call::REDRAW_ITEM_CURSOR => self.cursor(actor, 0),
            call::REDRAW_ITEM_DISPLAY => self.redraw_item_display(actor),
            call::REDRAW_MODEL_ATTACHMENT => self.redraw_model_attachment(actor),
            call::REDRAW_OUTGOING_HOOK => self.redraw_outgoing_hook(actor),
            call::REDRAW_PAIRED_ATTACHMENT => self.redraw_paired_attachment(actor),
            call::REDRAW_PASSAGE_PLAYER => self.player_tick(actor, 1, true),
            call::REDRAW_PLAYER_GAUGE => self.life(op::PlayerGauge, actor, false),
            call::REDRAW_RETURNING_HOOK => self.redraw_returning_hook(actor),
            call::REDRAW_REVIVING_PLAYER => self.player_tick(actor, 2, true),
            call::REDRAW_SPINNING_ITEM => self.draw_spinning_item(actor),
            call::REDRAW_SPREAD_SHOT => self.draw_spread_shot(actor),
            call::REDRAW_STAGE_PLAYER => self.player_tick(actor, 0, true),
            call::REDRAW_STAGE_TRAPS => self.traps_run(3, actor).map(drop),
            call::RELEASE => self.release(actor),
            call::RELEASE_BREAKABLE => self.step(5, actor),
            call::RELEASE_DOORS => self.door_call(op::ReleaseDoors, actor, 0),
            call::RELEASE_ENEMY => self.roster_retire(actor, op::ReleaseEnemy).map(drop),
            call::RELEASE_EVENT_PROP => self.prop_task(actor, op::ReleaseSceneProp),
            call::RELEASE_HAND_TRAP => self.hands(4, actor).map(drop),
            call::RELEASE_HAZARD => self.release_hazard(actor),
            call::RELEASE_HIVE => self.swarm(5, actor).map(drop),
            call::RELEASE_JOINT => self.scene_actor_release(actor, true),
            call::RELEASE_LARGE_GEAR => self.release_fixture(actor, 46),
            call::RELEASE_PAIR => self.release_fixture(actor, 21),
            call::RELEASE_PLAYER => self.release_player(actor),
            call::RELEASE_PROP_GROUP => self.release_fixture(actor, 19),
            call::RELEASE_SCENE_PLAYER => self.scene_actor_release(actor, false),
            call::RELEASE_SCENERY => self.release_fixture(actor, 34),
            call::RELEASE_SCENERY_ACTOR => self.release_fixture(actor, 18),
            call::RELEASE_SHARD => self.step(12, actor),
            call::RELEASE_STAGE_MECHANISM => self.release_fixture(actor, 20),
            call::RELEASE_STAGE_PROP => self.release_fixture(actor, 17),
            call::RELEASE_STAGE_TRAPS => self.traps_run(4, actor).map(drop),
            call::RELEASE_WEAPON_EFFECTS => self.release_weapon_effects(actor),
            call::REMOVE_DEFEATED_ACTOR => self.stage_defeat(actor, 0),
            call::RESTORE_BOW_EQUIPMENT => self.restore_weapon(actor, 0),
            call::RESTORE_BS10_BOW => self.restore_weapon(actor, data::BS10_TYPE94_ANIMATIONS),
            call::RESUME_EVENT_ACTOR => self.actor_task(actor, op::ResumeRole),
            call::RETIRE => self.hazard(9, actor).map(drop),
            call::RETIRE_ATTACHMENT => self.retire_attachment(actor),
            call::RETURN_HOOK => self.world_items_flight(op::ReturnHook, actor, 0).map(drop),
            call::REVERSE_FORWARD_OFFSET => self
                .request(op::StepOffset, [actor, 1, call::IDLE_ACTOR, 0])
                .map(drop),
            call::REVOLVING_DRAW => self.revolving_draw(actor),
            call::REVOLVING_RELEASE => self.revolving_release(actor),
            call::REVOLVING_RUN => self.revolving_run(actor),
            call::RIGHT_STEALTH => self.attack(actor, 3),
            call::RIGHT_STEALTH_VICTIM => self.victim(actor, 3),
            call::RIKIMARU_COMBO => self.hero_action(actor, op::RikimaruCombo),
            call::RIKIMARU_COMBO_WITH_WEAPON5 => self.hero_action(actor, op::Weapon5Combo),
            call::RIKIMARU_GRAB_ACTION => {
                self.stride_run(actor, op::RikimaruGrab, 0, 0, 0).map(drop)
            }
            call::RIKIMARU_HELD_ACTION => self.rikimaru_held_action(actor),
            call::RIKIMARU_MIND_CONTROL => {
                self.stride_run(actor, op::MindControl, 0, 0, 0).map(drop)
            }
            call::RISING_HIT => self
                .stride_run(actor, op::RisingHit, data::REACTIONS, 0, 0)
                .map(drop),
            call::RUN_CIVILIAN => self.stride_run(actor, op::CivilianRun, 0, 0, 0).map(drop),
            call::RUN_ENEMY => self.tick(actor, false, false),
            call::RUN_GAME_OVER => self.run_game_over(actor),
            call::RUN_INTO_LEAP => self.stride_run(actor, op::PlayerDash, 0, 0, 0).map(drop),
            call::RUN_JAPANESE_TITLE => self.title_tick(actor, op::RunTitle, 1),
            call::RUN_LOCALIZED_OPTIONS => self.run_localized_options(actor),
            call::RUN_LOCALIZED_TITLE => self.title_tick(actor, op::RunTitle, 0),
            call::RUN_MISSION_PREVIEW => self.run_mission_preview(actor),
            call::RUN_NPC00 => self.stride_run(actor, op::CivilianRun, 1, 0, 0).map(drop),
            call::RUN_REMOTE_ENEMY => self.tick(actor, true, false),
            call::RUN_SCENE_LOAD => self.run_scene_load(actor),
            call::RUN_SELECTION => self.run_selection(actor),
            call::RUN_TUTORIAL => self.run_tutorial(actor),
            call::RUNNING_JUMP => self.run(actor, op::PlayerRun),
            call::SAVE_UPDATE => self.save_update(actor),
            call::SCATTER_CALTROP => self
                .world_items_flight(op::ScatterCaltrop, actor, 0)
                .map(drop),
            call::SEALS_GATE => self.call(3, actor, 0).map(drop),
            call::SEALS_STONE => self.call(5, actor, 0).map(drop),
            call::SELECT_AYAME_COMBO => {
                self.choose_strike(actor, call::AYAME_COMBO, call::ALTERNATE_COMBO, 0, 0, false)
            }
            call::SELECT_AYAME_SPECIAL => self.choose_strike(
                actor,
                call::PLAYER_SPECIAL,
                call::SELECT_AYAME_COMBO,
                0,
                0,
                false,
            ),
            call::SELECT_BS01_ATTACK58 => {
                self.choose_strike(actor, 0, call::ALTERNATE_DOUBLE_STRIKE, 0, 0, false)
            }
            call::SELECT_BS01_COMBO => self.choose_strike(
                actor,
                call::BS01_COMBO,
                call::ALTERNATE_COMBO,
                0,
                call::BS01_DIRECTIONAL_ATTACK,
                false,
            ),
            call::SELECT_BS02_ATTACK58 => self.choose_strike(
                actor,
                call::BS02_ATTACK58,
                call::ALTERNATE_DOUBLE_STRIKE,
                0,
                0,
                false,
            ),
            call::SELECT_BS02_COMBO => {
                self.choose_strike(actor, call::BS02_COMBO, call::ALTERNATE_COMBO, 0, 0, false)
            }
            call::SELECT_BS02_SPECIAL => self.choose_strike(
                actor,
                call::BS02_SPECIAL,
                call::ALTERNATE_COMBO,
                0,
                0,
                false,
            ),
            call::SELECT_BS04_ATTACK => self.heavy_attack(actor, op::SelectBs04Attack),
            call::SELECT_BS05_ATTACK58 => self.choose_strike(
                actor,
                call::WEAPON_WAVE_ACTION,
                call::ALTERNATE_DOUBLE_STRIKE,
                0,
                0,
                false,
            ),
            call::SELECT_BS05_ATTACK59 => self.choose_strike(
                actor,
                call::BS05_STRIKE,
                call::ALTERNATE_SINGLE_STRIKE,
                0,
                0,
                false,
            ),
            call::SELECT_BS05_COMBO => self.choose_strike(
                actor,
                call::BS05_COMBO,
                call::ALTERNATE_COMBO,
                0,
                call::WEAPON_WAVE_ACTION,
                false,
            ),
            call::SELECT_BS05_SPECIAL => {
                self.choose_strike(actor, call::BS05_STRIKE, call::ALTERNATE_COMBO, 0, 0, false)
            }
            call::SELECT_BS06_AIR_ATTACK => {
                self.choose_strike(actor, call::BS06_AIR_ATTACK, call::AIR_ATTACK, 0, 0, false)
            }
            call::SELECT_BS06_ATTACK58 => self.choose_strike(
                actor,
                call::BS06_ATTACK58,
                call::ALTERNATE_DOUBLE_STRIKE,
                0,
                0,
                false,
            ),
            call::SELECT_BS06_COMBO => self.seal_action(actor, op::SealSelect),
            call::SELECT_BS06_SPECIAL => self.choose_strike(
                actor,
                call::BS06_SPECIAL,
                call::ALTERNATE_COMBO,
                0,
                0,
                false,
            ),
            call::SELECT_BS08_ATTACK59 => self.choose_strike(
                actor,
                call::BS08_ATTACK59,
                call::ALTERNATE_SINGLE_STRIKE,
                0,
                0,
                false,
            ),
            call::SELECT_BS08_COMBO => self.choose_strike(
                actor,
                call::BS08_COMBO,
                call::ALTERNATE_COMBO,
                0,
                call::BS08_DIRECTIONAL_ATTACK,
                false,
            ),
            call::SELECT_BS08_SPECIAL => self.choose_strike(
                actor,
                call::BS08_SPECIAL,
                call::ALTERNATE_COMBO,
                0,
                0,
                false,
            ),
            call::SELECT_BS10_ATTACK => self.choose_strike(
                actor,
                call::BS08_COMBO,
                call::ALTERNATE_COMBO,
                0,
                call::BS10_BOW,
                true,
            ),
            call::SELECT_BS10_ATTACK59 => self.choose_strike(
                actor,
                call::BS10_ATTACK59,
                call::ALTERNATE_SINGLE_STRIKE,
                0,
                0,
                false,
            ),
            call::SELECT_BS18_ATTACK58 => self.choose_strike(
                actor,
                call::BS18_ATTACK58,
                call::ALTERNATE_DOUBLE_STRIKE,
                0,
                0,
                false,
            ),
            call::SELECT_BS18_ATTACK59 => self.choose_strike(
                actor,
                call::BS18_ATTACK59,
                call::ALTERNATE_SINGLE_STRIKE,
                0,
                0,
                false,
            ),
            call::SELECT_BS18_COMBO => {
                self.choose_strike(actor, call::BS18_COMBO, call::ALTERNATE_COMBO, 0, 0, false)
            }
            call::SELECT_BS18_GRAB => self.choose_strike(
                actor,
                call::BS18_GRAB,
                call::STANDARD_ENEMY_GRAB,
                0,
                0,
                false,
            ),
            call::SELECT_BS18_HELD => self.select_armed_hold(actor, call::BS18_HELD),
            call::SELECT_BS19_ATTACK58 => self.choose_strike(
                actor,
                call::BS19_ATTACK58,
                call::ALTERNATE_DOUBLE_STRIKE,
                0,
                0,
                false,
            ),
            call::SELECT_BS19_ATTACK59 => self.choose_strike(
                actor,
                call::BS19_ATTACK59,
                call::ALTERNATE_SINGLE_STRIKE,
                0,
                0,
                false,
            ),
            call::SELECT_BS19_COMBO => {
                self.choose_strike(actor, call::BS19_COMBO, call::ALTERNATE_COMBO, 0, 0, false)
            }
            call::SELECT_BS21_ATTACK58 => self.choose_strike(
                actor,
                call::BS21_ATTACK58,
                call::ALTERNATE_DOUBLE_STRIKE,
                0,
                0,
                false,
            ),
            call::SELECT_BS21_ATTACK59 => self.choose_strike(
                actor,
                call::BS21_ATTACK59,
                call::ALTERNATE_SINGLE_STRIKE,
                0,
                0,
                false,
            ),
            call::SELECT_BS21_COMBO => {
                self.choose_strike(actor, call::BS21_COMBO, call::ALTERNATE_COMBO, 0, 0, false)
            }
            call::SELECT_BS21_GRAB => self.choose_strike(
                actor,
                call::BS21_GRAB,
                call::STANDARD_ENEMY_GRAB,
                0,
                0,
                false,
            ),
            call::SELECT_BS21_HELD => self.select_armed_hold(actor, call::BS21_HELD),
            call::SELECT_BS22_ATTACK58 => self.choose_strike(
                actor,
                call::BS22_ATTACK58,
                call::ALTERNATE_DOUBLE_STRIKE,
                0,
                0,
                false,
            ),
            call::SELECT_BS22_ATTACK59 => self.choose_strike(
                actor,
                call::BS22_ATTACK59,
                call::ALTERNATE_SINGLE_STRIKE,
                0,
                0,
                false,
            ),
            call::SELECT_BS22_COMBO => {
                self.choose_strike(actor, call::BS22_COMBO, call::ALTERNATE_COMBO, 0, 0, false)
            }
            call::SELECT_BS22_GRAB => self.choose_strike(
                actor,
                call::BS22_GRAB,
                call::STANDARD_ENEMY_GRAB,
                0,
                0,
                false,
            ),
            call::SELECT_BS22_HELD => self.select_armed_hold(actor, call::BS22_HELD),
            call::SELECT_EM04_SPECIAL => self.choose_strike(
                actor,
                call::EM04_SPECIAL,
                call::ALTERNATE_COMBO,
                0,
                0,
                false,
            ),
            call::SELECT_EM04_TYPE98_COMBO => self.choose_strike(
                actor,
                call::EM04_TYPE98_COMBO,
                call::ALTERNATE_COMBO,
                0,
                0,
                false,
            ),
            call::SELECT_EM04_TYPE99_COMBO => self.choose_strike(
                actor,
                call::EM04_TYPE99_COMBO,
                call::ALTERNATE_COMBO,
                0,
                0,
                false,
            ),
            call::SELECT_EM08_ATTACK => self.em08_attack(actor, op::SelectEm08Attack),
            call::SELECT_EM23_ATTACK58 => self.choose_strike(
                actor,
                call::EM23_ATTACK58,
                call::ALTERNATE_DOUBLE_STRIKE,
                0,
                0,
                false,
            ),
            call::SELECT_EM23_ATTACK59 => self.choose_strike(
                actor,
                call::EM23_ATTACK59,
                call::ALTERNATE_SINGLE_STRIKE,
                0,
                0,
                false,
            ),
            call::SELECT_EM23_COMBO => {
                self.choose_strike(actor, call::EM23_COMBO, call::ALTERNATE_COMBO, 0, 0, false)
            }
            call::SELECT_EM23_SPECIAL => self.choose_strike(
                actor,
                call::EM23_SPECIAL,
                call::ALTERNATE_COMBO,
                0,
                0,
                false,
            ),
            call::SELECT_EM28_COMBO => {
                self.choose_strike(actor, call::EM28_COMBO, call::ALTERNATE_COMBO, 0, 0, false)
            }
            call::SELECT_ENEMY_ATTACK58 => self.choose_strike(
                actor,
                call::ENEMY_ATTACK58,
                call::ALTERNATE_DOUBLE_STRIKE,
                0,
                0,
                false,
            ),
            call::SELECT_ENEMY_ATTACK59 => self.choose_strike(
                actor,
                call::SLIDING_STRIKE,
                call::ALTERNATE_SINGLE_STRIKE,
                0,
                0,
                false,
            ),
            call::SELECT_PICKUP => self.pickup_action(op::SelectPickup, actor),
            call::SELECT_PLAYER_ATTACK58 => self.choose_strike(
                actor,
                call::PLAYER_ATTACK58,
                call::ALTERNATE_DOUBLE_STRIKE,
                0,
                0,
                false,
            ),
            call::SELECT_PLAYER_ATTACK59 => self.choose_strike(
                actor,
                call::SLIDING_STRIKE,
                call::ALTERNATE_SINGLE_STRIKE,
                call::SLIDING_STRIKE_WITH_WEAPON5,
                0,
                false,
            ),
            call::SELECT_PRONE_STRIKE => self.choose_strike(
                actor,
                call::PRONE_STRIKE,
                call::ALTERNATE_COMBO,
                0,
                0,
                false,
            ),
            call::SELECT_RIKIMARU_COMBO => self.choose_strike(
                actor,
                call::RIKIMARU_COMBO,
                call::ALTERNATE_COMBO,
                call::RIKIMARU_COMBO_WITH_WEAPON5,
                0,
                false,
            ),
            call::SELECT_RIKIMARU_SPECIAL => self.choose_strike(
                actor,
                call::PLAYER_SPECIAL,
                call::SELECT_RIKIMARU_COMBO,
                0,
                0,
                false,
            ),
            call::SELECT_TESSHU_COMBO => self.choose_strike(
                actor,
                call::TESSHU_COMBO,
                call::ALTERNATE_COMBO,
                0,
                0,
                false,
            ),
            call::SELECT_TESSHU_SPECIAL => self.choose_strike(
                actor,
                call::PLAYER_SPECIAL,
                call::SELECT_TESSHU_COMBO,
                0,
                0,
                false,
            ),
            call::SETTLE_GRAPPLE => self.grapple_update(op::SettleGrapple, actor),
            call::SETTLE_WORLD_ITEM => self.settle(op::SettleItem, actor),
            call::SETUP_PINWHEEL_BLADE => self.setup_pinwheel_blade(actor),
            call::SETUP_REVIVAL_ITEM => self.setup_hand_item(actor, true),
            call::SETUP_STAGE_PICKUP => self.setup_stage_pickup(actor),
            call::SETUP_WORLD_ITEM => self.setup_hand_item(actor, false),
            call::SHOOT_HELD_ACTOR => self.shoot_held_actor(actor),
            call::SHOW => self.call(4, actor, 0).map(drop),
            call::SHOW_MONZEN => self.show_monzen(actor),
            call::SHOW_SHUTTER => self.scenery_run(actor, 13, call::RELEASE_STAGE_MECHANISM, 5),
            call::SHUTDOWN_WORLD_ITEM => self.shutdown_world_item(actor),
            call::SHUTTER => self.scenery_run(actor, 13, call::RELEASE_STAGE_MECHANISM, 0),
            call::SIDE_JUMP => self.enemy_running_jump(actor),
            call::SKILL_DRAW => self.skill_submit(actor, false),
            call::SKILL_STEP => self.skill_submit(actor, true),
            call::SLIDING_STRIKE => self.hero_action(actor, op::SlidingStrike),
            call::SLIDING_STRIKE_WITH_WEAPON5 => self.hero_action(actor, op::WeaponSlide),
            call::SOLO => self.solo(actor),
            call::SOURCED_DAMAGE_ACTION => self.stride_damage_effect(actor, op::SourcedDamage),
            call::SPIN_DROPPED_ITEM => self.request(op::SpinItem, [actor, 0, 0, 0]).map(drop),
            call::SPINNING_HIT_ACTION => self
                .stride_run(
                    actor,
                    op::SpinningHit,
                    call::LAND_FROM_SPIN,
                    call::MOVE_LAUNCHED_ACTOR,
                    0,
                )
                .map(drop),
            call::STAGE_DEFEAT_ACTION => self.stage_defeat(actor, call::REMOVE_DEFEATED_ACTOR),
            call::STAND_BY_ACTION => self.stride_run(actor, op::Standby, 0, 0, 0).map(drop),
            call::STANDARD_ENEMY_GRAB => self.stride_run(actor, op::EnemyGrab, 0, 0, 0).map(drop),
            call::STANDARD_ENEMY_HELD => self.held(actor, op::EnemyHeld, 0),
            call::STANDING_JUMP => self.run(actor, op::PlayerStand),
            call::STANDING_PICKUP => self.pickup_action(op::StandingPickup, actor),
            call::STEALTH_DEFEAT_ACTION => self
                .stride_run(actor, op::StealthDefeat, data::STAGE_ACTORS + 706, 0, 0)
                .map(drop),
            call::STEP_AWARD => self.request(op::StepReward, [actor, 0, 0, 0]).map(drop),
            call::STEP_HIT_RECOIL => self
                .request(op::HitRecoil, [actor, call::IDLE_ACTOR, 0, 0])
                .map(drop),
            call::STEP_THROWN_ACTOR => self.request(op::StepThrown, [actor, 0, 0, 0]).map(drop),
            call::STONE => self.scenery_run(actor, 14, call::RELEASE_STAGE_MECHANISM, 0),
            call::STOP_CIVILIAN => self.stride_run(actor, op::StopCivilian, 0, 0, 0).map(drop),
            call::STOP_HOOK => self.world_items_flight(op::StopHook, actor, 0).map(drop),
            call::SWAP_EQUIPMENT_MODEL => {
                self.stride_run(actor, op::EquipMotion, 113, 0, 0).map(drop)
            }
            call::SWITCH_EQUIPMENT_SET => self
                .stride_run(
                    actor,
                    op::EquipMotion,
                    158,
                    data::EQUIPMENT_ANIMATIONS,
                    data::ALTERNATE_EQUIPMENT_ANIMATIONS,
                )
                .map(drop),
            call::TESSHU_AIR_STEALTH => self.follow(actor, op::TesshuAir),
            call::TESSHU_ANIMAL_CALL => self.stride_run(actor, op::TesshuCall, 0, 0, 0).map(drop),
            call::TESSHU_ATTACK58 => self.choose_strike(
                actor,
                call::UPPER_STRAIGHT_COMBO,
                call::ALTERNATE_DOUBLE_STRIKE,
                0,
                0,
                false,
            ),
            call::TESSHU_ATTACK59 => self.choose_strike(
                actor,
                call::TESSHU_SLIDING_STRIKE,
                call::ALTERNATE_SINGLE_STRIKE,
                0,
                0,
                false,
            ),
            call::TESSHU_CHARGE_ACTION => self
                .stride_run(
                    actor,
                    op::TesshuCharge,
                    data::COMBO_TRACKS + 292,
                    call::TURN_ATTACK_NEGATIVE,
                    call::TURN_ATTACK_POSITIVE,
                )
                .map(drop),
            call::TESSHU_COMBO => self.hero_action(actor, op::TesshuCombo),
            call::TESSHU_GRAB_ACTION => self.stride_run(actor, op::TesshuGrab, 0, 0, 0).map(drop),
            call::TESSHU_HELD_ACTION => self.held(actor, op::TesshuHeld, 0),
            call::TESSHU_SLIDING_STRIKE => self.hero_action(actor, op::TesshuSlide),
            call::TEXT => self
                .request(
                    op::StepDefeatText,
                    [
                        actor,
                        u32::from((self.ram.read::<u16>(data::GAME_LANGUAGE)? as i32) == 0),
                        0,
                        0,
                    ],
                )
                .map(drop),
            call::THROW_BAIT => self.world_items_flight(op::ThrowBait, actor, 0).map(drop),
            call::THROW_FLASH_BOMB => self.world_items_flight(op::ThrowFlash, actor, 0).map(drop),
            call::THROW_GRENADE => self
                .world_items_flight(op::ThrowGrenade, actor, 0)
                .map(drop),
            call::THROW_IRON_SPIKE => self.world_items_flight(op::ThrowSpike, actor, 0).map(drop),
            call::THROW_NEEDLE => self.world_items_flight(op::ThrowNeedle, actor, 0).map(drop),
            call::THROW_SHURIKEN => self
                .world_items_flight(op::ThrowShuriken, actor, 0)
                .map(drop),
            call::THROW_SMOKE_BOMB => self.world_items_flight(op::ThrowSmoke, actor, 0).map(drop),
            call::THROW_SPREAD_SHOT => self.world_items_flight(op::ThrowSpread, actor, 0).map(drop),
            call::THROW_WORLD_ITEM => self.world_items_flight(op::ThrowItem, actor, 0).map(drop),
            call::TICK_FIRE => self.joint_fire(actor, true),
            call::TICK_FLIGHT => self.ofuda(actor, true, op::StepFlight),
            call::TICK_OFUDA => self.ofuda(actor, true, op::StepOfuda),
            call::TICK_PROMPT => self
                .request(
                    op::TickPrompt,
                    [
                        actor,
                        self.ram.read::<u16>(data::GAME_MODE)? as u32,
                        self.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                        self.ram.read::<i32>(data::PAUSE_SELECTION)? as u32,
                    ],
                )
                .map(drop),
            call::TICK_SPHERE => self.ofuda(actor, true, op::StepOfudaSphere),
            call::TIMED_BARRIER_HIT_ACTION => self
                .stride_run(
                    actor,
                    op::HitTimedBarrier,
                    call::LAND_FROM_HIT,
                    call::MOVE_LAUNCHED_ACTOR,
                    0,
                )
                .map(drop),
            call::TIMED_DAMAGE_ACTION => self.stride_damage_effect(actor, op::TimedDamage),
            call::TOSS_BAIT_ASIDE => self.world_items_flight(op::TossBait, actor, 0).map(drop),
            call::TOSS_DOG_WHISTLE => self.world_items_flight(op::TossWhistle, actor, 0).map(drop),
            call::TOSS_MAGAZINE => self
                .world_items_flight(op::TossMagazine, actor, 0)
                .map(drop),
            call::TOSS_POTION => self.world_items_flight(op::TossPotion, actor, 0).map(drop),
            call::TRAPPED_ACTION => self.stride_run(actor, op::Trapped, 0, 0, 0).map(drop),
            call::TURN_AIM_NEGATIVE => self
                .request(op::StepAim, [actor, 0, call::IDLE_ACTOR, 0])
                .map(drop),
            call::TURN_AIM_POSITIVE => self
                .request(op::StepAim, [actor, 1, call::IDLE_ACTOR, 0])
                .map(drop),
            call::TURN_ATTACK_NEGATIVE => self
                .request(
                    op::TurnAttack,
                    [
                        actor,
                        0,
                        self.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                        call::IDLE_ACTOR,
                    ],
                )
                .map(drop),
            call::TURN_ATTACK_POSITIVE => self
                .request(
                    op::TurnAttack,
                    [
                        actor,
                        1,
                        self.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                        call::IDLE_ACTOR,
                    ],
                )
                .map(drop),
            call::TURN_BACKWARD => self.stride_run(actor, op::TurnBack, 0, 0, 0).map(drop),
            call::TURN_CIVILIAN_LEFT => self.stride_run(actor, op::CivilianTurn, 0, 1, 0).map(drop),
            call::TURN_CIVILIAN_RIGHT => {
                self.stride_run(actor, op::CivilianTurn, 0, 0, 0).map(drop)
            }
            call::TURN_CROUCHING_BACK => self.stride_run(actor, op::TurnLow, 0, 0, 0).map(drop),
            call::TURN_NPC00_LEFT => self.stride_run(actor, op::CivilianTurn, 1, 1, 0).map(drop),
            call::TURN_NPC00_RIGHT => self.stride_run(actor, op::CivilianTurn, 1, 0, 0).map(drop),
            call::UKEMI_ACTION => self.stride_run(actor, op::Ukemi, 0, 0, 0).map(drop),
            call::UKEMI_ROLL_ACTION => self.stride_run(actor, op::Ukemi, 1, 0, 0).map(drop),
            call::UPDATE => self.update(actor),
            call::UPDATE_ALERT_DISPLAY => self.alert(op::AlertSymbol, actor, true),
            call::UPDATE_ALERT_SPARKS => self.alert(op::AlertSparks, actor, true),
            call::UPDATE_AMBIENT => self.update_ambient(actor),
            call::UPDATE_ANGLED_CORD => self.step_cord(actor, true),
            call::UPDATE_ARM_EFFECT => self.arm(op::StepArmEffect, actor, true),
            call::UPDATE_ARM_SPARK => self.arm(op::StepArmSpark, actor, true),
            call::UPDATE_ARROW => self.flight(actor, 0),
            call::UPDATE_AURA => self.body_aura(actor, true),
            call::UPDATE_AURA_BREATH => self.breath_aura(actor, true),
            call::UPDATE_AURA_SMOKE => self.aura_frame(op::StepAuraSmoke, actor, true),
            call::UPDATE_BAMBOO_PIECE => self.step(9, actor),
            call::UPDATE_BODY_CONTACTS => self.update_body_contacts(actor),
            call::UPDATE_BREAKABLE => self.step(3, actor),
            call::UPDATE_CALTROP_GROUP => self.update_caltrop_group(actor),
            call::UPDATE_CAMERA_SEQUENCE => self.update_camera_sequence(actor),
            call::UPDATE_CASTLE_GATE => {
                self.scenery_run(actor, 45, call::RELEASE_STAGE_MECHANISM, 0)
            }
            call::UPDATE_CHARM_CIRCLE => self
                .request(
                    op::StepCounterCircle,
                    [
                        actor,
                        data::PROJECTION,
                        u32::from(!((self.ram.read::<u32>(data::STAGE_SIGNALS)? & 1) == 0)),
                        1,
                    ],
                )
                .map(drop),
            call::UPDATE_CHARM_COUNTER => self.counter_body(actor, true),
            call::UPDATE_CLEAR_EVENT => self.update_clear_event(actor),
            call::UPDATE_CREDITS => self.update_credits(actor),
            call::UPDATE_CURVING_ROCKS => self.spell(5, 0, actor, 0.),
            call::UPDATE_DAMAGE_TRAIL => self.life(op::DamageTrail, actor, true),
            call::UPDATE_DEATHS => self.update_deaths(actor),
            call::UPDATE_DELAYED_CHARM => self.step_charm(actor, 1),
            call::UPDATE_DIVING_CHARM => self.step_charm(actor, 2),
            call::UPDATE_DOG_WHISTLE => self.update_dog_whistle(actor),
            call::UPDATE_DOOR_LOCK => self.door_call(op::DoorLock, actor, 0),
            call::UPDATE_DOORS => self.door_call(op::UpdateDoors, actor, 0),
            call::UPDATE_DROPPED_ITEM => {
                self.world_items_flight(op::DropFlight, actor, 0).map(drop)
            }
            call::UPDATE_ECTOPLASM => self.spirit_frame(actor, false, true),
            call::UPDATE_EM09_CLOUD => self.update_em09_cloud(actor),
            call::UPDATE_EM10_HADOU => self.fly_hadou(actor, self.ram.read::<u32>(data::EM10)?),
            call::UPDATE_EM23_HADOU => self.fly_hadou(actor, self.ram.read::<u32>(data::EM23)?),
            call::UPDATE_EMBEDDED_ARROW => self.flight(actor, 2),
            call::UPDATE_EMPTY_ATTACHMENT => self.weapons_held(actor, 2, false),
            call::UPDATE_ENEMY => self.update_enemy(actor),
            call::UPDATE_ENEMY_INPUT => self.update_enemy_input(actor),
            call::UPDATE_ENEMY_MASTER => self.update_enemy_master(actor),
            call::UPDATE_EQUIPMENT => self.update_equipment(actor),
            call::UPDATE_EVENT_DOOR => self.scenery_run(actor, 15, call::RELEASE_PAIR, 0),
            call::UPDATE_EVENT_PLAYER => self.actor_task(actor, op::PlayRole),
            call::UPDATE_EYE_GLOW => self.eye_glow(actor, true),
            call::UPDATE_FIRE_ARROW => self.flight(actor, 1),
            call::UPDATE_FIRE_BREATHS => self.update_fire_breaths(actor),
            call::UPDATE_FIXED_HAZARD => self.update_wall_hazard(actor),
            call::UPDATE_FUNDS_DISPLAY => self.update_funds_display(actor),
            call::UPDATE_FUSE => self.fuse_frame(actor, true),
            call::UPDATE_GAS_TRAP => self.traps_run(6, actor).map(drop),
            call::UPDATE_GAUGE_AWARD => self.update_gauge_award(actor),
            call::UPDATE_GAUGE_DECREASE => self.gauge(op::StepDecrease, actor, 0, 0).map(drop),
            call::UPDATE_GAUGE_FRAGMENTS => self.display(op::GaugeFragments, actor, true),
            call::UPDATE_GAUGE_INCREASE => self.update_gauge_increase(actor),
            call::UPDATE_GEAR_PAIR => self.scenery_run(actor, 37, call::RELEASE_PROP_GROUP, 0),
            call::UPDATE_GERO_CONTACT => self.update_gero_contact(actor),
            call::UPDATE_GRENADE_TIMER => self.update_grenade_timer(actor),
            call::UPDATE_GUARD_CANCEL => self.guard_effects_step(actor, false, true),
            call::UPDATE_GUILLOTINE => {
                self.scenery_run(actor, 35, call::RELEASE_STAGE_MECHANISM, 0)
            }
            call::UPDATE_HADOU => self.update_hadou(actor),
            call::UPDATE_HADOU_PULSE => self.fly_hadou(actor, self.ram.read::<u32>(data::BS19)?),
            call::UPDATE_HAND_TRAP => self.hands(1, actor).map(drop),
            call::UPDATE_HANDLE => self.puppet(op::StepPuppetHandle, actor, true),
            call::UPDATE_HANGING_PROP => self.scenery_run(actor, 54, call::RELEASE_STAGE_PROP, 0),
            call::UPDATE_HEAD_EFFECT => self.aura_frame(op::StepHeadEffect, actor, true),
            call::UPDATE_HEALTH_DISPLAY => self.bars(actor, true),
            call::UPDATE_HEART => self.heart(actor, true),
            call::UPDATE_HIVE => self.swarm(2, actor).map(drop),
            call::UPDATE_HOT_SPRING => self.hazard(1, actor).map(drop),
            call::UPDATE_ICE => self.ice_model(actor, true),
            call::UPDATE_ICE_SHOT => self.spell(0, 0, actor, 0.),
            call::UPDATE_ITEM_CURSOR => self.cursor(actor, 1),
            call::UPDATE_ITEM_DISPLAY => self.update_item_display(actor),
            call::UPDATE_ITEM_MANAGER => self.update_item_manager(actor),
            call::UPDATE_JAPANESE_TITLE => self.title_tick(actor, op::InitTitle, 1),
            call::UPDATE_JOINT_SCENE => self.playback(actor, false),
            call::UPDATE_KAGURA_WOLF_EFFECT => self.kagura(actor, true),
            call::UPDATE_KARYU_CONTACT => self.world_items_contact(op::UpdateKaryuContact, actor),
            call::UPDATE_KEKKAI_CONTACT => self.world_items_contact(op::UpdateKekkaiContact, actor),
            call::UPDATE_KIKU => self.scenery_run(actor, 51, call::RELEASE_SCENERY, 0),
            call::UPDATE_KIKU_SCENERY => self.scenery_run(actor, 53, call::RELEASE_PROP_GROUP, 0),
            call::UPDATE_LARGE_GEAR => self.scenery_run(actor, 39, call::RELEASE_LARGE_GEAR, 0),
            call::UPDATE_LOADING_SCREEN => self.update_loading_screen(actor),
            call::UPDATE_LOCALIZED_TITLE => self.title_tick(actor, op::InitTitle, 0),
            call::UPDATE_LOOSE_EFFECT => self.launch_arrow(actor, false),
            call::UPDATE_MAGIC_GUARD => self.guard_effects_step(actor, true, true),
            call::UPDATE_MAGMA_TRAP => self.traps_run(7, actor).map(drop),
            call::UPDATE_MINI_MAP => self.map_frame(actor, false),
            call::UPDATE_MISSION_INTRO => self.banner(actor, 3, false, false),
            call::UPDATE_MISSION_SELECTION => self.update_mission_selection(actor),
            call::UPDATE_MISSION_TIMER => self.update_mission_timer(actor),
            call::UPDATE_MISSION_VERDICT => self.banner(actor, 7, false, false),
            call::UPDATE_MODEL_ATTACHMENT => self.weapons_held(actor, 0, false),
            call::UPDATE_MOVING_GEAR => {
                self.scenery_run(actor, 43, call::RELEASE_STAGE_MECHANISM, 0)
            }
            call::UPDATE_NEGATIVE => self.update_negative(actor),
            call::UPDATE_ONLINE_VERDICT => self.banner(actor, 2, false, false),
            call::UPDATE_PAIRED_ATTACHMENT => self.weapons_held(actor, 1, false),
            call::UPDATE_PAIRED_SCENE => self.playback(actor, true),
            call::UPDATE_PASSAGE_PLAYER => self.player_tick(actor, 1, false),
            call::UPDATE_PAUSE_TASK => self.update_pause_task(actor),
            call::UPDATE_PINWHEEL_BLADE => self.update_pinwheel_blade(actor),
            call::UPDATE_PLACED_ITEM => self.settle(op::PlacedItem, actor),
            call::UPDATE_PLAYER_GAUGE => self.life(op::PlayerGauge, actor, true),
            call::UPDATE_PLAYER_JOINT_EFFECT => self.mist(actor, true),
            call::UPDATE_PLAYER_VIEW => self.update_player_view(actor),
            call::UPDATE_POISON_PULSE => self.spell(7, 0, actor, 0.),
            call::UPDATE_PROP_CHIPS => self.step(16, actor),
            call::UPDATE_PROP_DUST => self.step(17, actor),
            call::UPDATE_PROP_LIGHT => self.prop_task(actor, op::PropLight),
            call::UPDATE_PROP_SHAKE => self.step(6, actor),
            call::UPDATE_PUPPET => self.puppet(op::StepPuppet, actor, true),
            call::UPDATE_PUPPETS => self
                .request(
                    op::StepPuppets,
                    [
                        actor,
                        data::PUPPET_MANAGER,
                        self.ram.read::<u32>(data::STAGE_SIGNALS)? & 1,
                        0,
                    ],
                )
                .map(drop),
            call::UPDATE_QUAKE_PULSE => self.spell(6, 0, actor, 0.),
            call::UPDATE_RANGED_SHOT => self.world_items_contact(op::UpdateRangedShot, actor),
            call::UPDATE_REMOTE_ATTACHMENT => self.weapons_held(actor, 0, true),
            call::UPDATE_REMOTE_EMPTY => self.weapons_held(actor, 2, true),
            call::UPDATE_REMOTE_PAIR => self.weapons_held(actor, 1, true),
            call::UPDATE_RESOURCE_READ => self.update_resource_read(actor),
            call::UPDATE_RESULTS => self.update_results(actor),
            call::UPDATE_REVIVAL_CONTACT => self.charm(op::CharmContact, actor),
            call::UPDATE_REVIVING_PLAYER => self.player_tick(actor, 2, false),
            call::UPDATE_ROCK_STRIKE => self.spell(4, 0, actor, 0.),
            call::UPDATE_ROCK_WAVE => self.spell(2, 0, actor, 0.),
            call::UPDATE_ROUND_INTRO => self.banner(actor, 4, false, false),
            call::UPDATE_SCENE_ACTOR => self.update_scene_actor(actor),
            call::UPDATE_SCENERY_FILE => self.scenery_run(actor, 5, call::RELEASE_STAGE_PROP, 0),
            call::UPDATE_SCENERY_PROP => self.scenery_run(actor, 31, call::RELEASE_STAGE_PROP, 0),
            call::UPDATE_SEALS => self.call(6, actor, 0).map(drop),
            call::UPDATE_SECOND_AURA => self.heat(actor, true),
            call::UPDATE_SHARD => self.step(10, actor),
            call::UPDATE_SIKI_TRAIL => self.spirit_frame(actor, true, true),
            call::UPDATE_SKILL_DEMO => self.update_skill_demo(actor),
            call::UPDATE_SKILL_DISPLAY => self.update_skill_display(actor),
            call::UPDATE_SKULL_AURA => self.aura_frame(op::StepSkullAura, actor, true),
            call::UPDATE_SLIDING_SCREEN => self.scenery_run(actor, 22, call::RELEASE_STAGE_PROP, 0),
            call::UPDATE_SMOKE_BOMB => self.update_smoke_bomb(actor),
            call::UPDATE_SPECIAL_DAMAGE => self.draw_damage(actor, true),
            call::UPDATE_SPREAD_CHARM => self.step_charm(actor, 0),
            call::UPDATE_SPREAD_GROUP => self
                .spawn(
                    op::UpdateSpread,
                    actor,
                    (self.ram.read::<u32>(data::STAGE_SIGNALS)? & 1) as i32,
                    (self.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000) as i32,
                )
                .map(drop),
            call::UPDATE_STAGE0_BOSS => self.encounter(actor, 0, false),
            call::UPDATE_STAGE16_BELL_TOWER => {
                self.scenery_run(actor, 29, call::RELEASE_STAGE_PROP, 0)
            }
            call::UPDATE_STAGE16_GIRL => self.scenery_run(actor, 28, call::RELEASE_SCENERY, 0),
            call::UPDATE_STAGE21_PAIR => self.update_stage21_pair(actor),
            call::UPDATE_STAGE2_BOSS => self.encounter(actor, 0, true),
            call::UPDATE_STAGE3_NPC => self.scenery_run(actor, 47, call::RELEASE_SCENERY, 0),
            call::UPDATE_STAGE4_BODY => self.scenery_run(actor, 48, call::RELEASE_SCENERY, 0),
            call::UPDATE_STAGE4_BREAKABLE => self.step(15, actor),
            call::UPDATE_STAGE4_MASK => self.scenery_run(actor, 49, call::RELEASE_STAGE_PROP, 0),
            call::UPDATE_STAGE4_SWITCH => self.step(14, actor),
            call::UPDATE_STAGE4_TREE => self.scenery_run(actor, 25, call::RELEASE_SCENERY, 0),
            call::UPDATE_STAGE4_WALL => self.step(13, actor),
            call::UPDATE_STAGE5_BIRD => self.scenery_run(actor, 33, call::RELEASE_STAGE_PROP, 0),
            call::UPDATE_STAGE5_NPC => self.scenery_run(actor, 50, call::RELEASE_SCENERY, 0),
            call::UPDATE_STAGE5_TREE => self.scenery_run(actor, 26, call::RELEASE_SCENERY, 0),
            call::UPDATE_STAGE7_LIFT => {
                self.scenery_run(actor, 41, call::RELEASE_STAGE_MECHANISM, 0)
            }
            call::UPDATE_STAGE9_SWAP => self.update_stage9_swap(actor),
            call::UPDATE_STAGE_HUD => self.update_stage_hud(actor),
            call::UPDATE_STAGE_LESSON => self.update_stage_lesson(actor),
            call::UPDATE_STAGE_PLAYER => self.player_tick(actor, 0, false),
            call::UPDATE_STAGE_TRAPS => self.traps_run(2, actor).map(drop),
            call::UPDATE_START_PROMPT => self
                .request(
                    op::TickLogo,
                    [
                        actor,
                        5,
                        call::DRAW_TITLE_LETTERING,
                        self.ram.read::<i32>(data::TITLE_RETURN)? as u32,
                    ],
                )
                .map(drop),
            call::UPDATE_STEALTH_EFFECT => self.update_stealth_effect(actor),
            call::UPDATE_STEALTH_GAUGE => self.display(op::GaugeMeter, actor, true),
            call::UPDATE_STEALTH_NEEDLE => self.update_stealth_needle(actor),
            call::UPDATE_THUNDER_RING => self.spell(3, 0, actor, 0.),
            call::UPDATE_THUNDER_STRIKE => self.spell(1, 0, actor, 0.),
            call::UPDATE_TIME_UP => self.banner(actor, 5, false, false),
            call::UPDATE_TITLE_BACKGROUND => self
                .request(
                    op::TickLogo,
                    [
                        actor,
                        0,
                        call::DRAW_TITLE_BACKGROUND,
                        self.ram.read::<i32>(data::TITLE_RETURN)? as u32,
                    ],
                )
                .map(drop),
            call::UPDATE_TITLE_FLASH => self
                .request(
                    op::TickLogo,
                    [
                        actor,
                        1,
                        call::DRAW_TITLE_FLASH,
                        self.ram.read::<i32>(data::TITLE_RETURN)? as u32,
                    ],
                )
                .map(drop),
            call::UPDATE_TITLE_GLYPH => self
                .request(
                    op::TickLogo,
                    [
                        actor,
                        2,
                        call::DRAW_TITLE_GLYPH,
                        self.ram.read::<i32>(data::TITLE_RETURN)? as u32,
                    ],
                )
                .map(drop),
            call::UPDATE_TITLE_LETTERING => self
                .request(
                    op::TickLogo,
                    [
                        actor,
                        3,
                        call::DRAW_TITLE_LETTERING,
                        self.ram.read::<i32>(data::TITLE_RETURN)? as u32,
                    ],
                )
                .map(drop),
            call::UPDATE_TITLE_SHADOW => self
                .request(
                    op::TickLogo,
                    [
                        actor,
                        4,
                        call::DRAW_TITLE_SHADOW,
                        self.ram.read::<i32>(data::TITLE_RETURN)? as u32,
                    ],
                )
                .map(drop),
            call::UPDATE_TRANSOM => self.scenery_run(actor, 23, call::RELEASE_STAGE_PROP, 0),
            call::UPDATE_TRAPDOOR => self.trapdoor(actor, false),
            call::UPDATE_VERSUS_INTRO => self.banner(actor, 0, false, false),
            call::UPDATE_VERSUS_RESULTS => self.banner(actor, 6, false, false),
            call::UPDATE_VERSUS_VERDICT => self.banner(actor, 1, false, false),
            call::UPDATE_VERTICAL_CORD => self.step_cord(actor, true),
            call::UPDATE_WALL_HAZARD => self.update_wall_hazard(actor),
            call::UPDATE_WAVE_LIGHT => self.update_wave_light(actor),
            call::UPDATE_WEAPON_EFFECTS => self.each_weapon(actor, false),
            call::UPDATE_WORLD_ITEM => self.update_world_item(actor),
            call::UPDATE_X_RAY => self.update_x_ray(actor),
            call::UPPER_STRAIGHT_COMBO => self.hero_action(actor, op::UpperStraight),
            call::USE_ANTIDOTE => self.consume_item(actor, 4),
            call::USE_BAMBOO_GUN => self.throw_item(actor, 26, 0, op::UseProjectile, 0),
            call::USE_BLOWPIPE => self.throw_item(actor, 7, 0, op::UseProjectile, 0),
            call::USE_BOW => self.throw_item(actor, 33, 1, op::UseProjectile, 0),
            call::USE_CALTROP => self.throw_item(actor, 8, 0, op::SelectHandItem, 0),
            call::USE_CAMOUFLAGE_SCROLL => self.throw_item(actor, 17, 0, op::UseScroll, 0),
            call::USE_CHARM => self.throw_item(actor, 43, 0, op::SelectHandItem, 0),
            call::USE_COLORED_RICE => self.throw_item(actor, 13, 0, op::SelectHandItem, 0),
            call::USE_DISGUISE => self.throw_item(
                actor,
                20,
                0,
                op::UseScroll,
                self.ram.read::<i8>(data::STAGE_EVENT_INDEX)? as u32,
            ),
            call::USE_DOG_WHISTLE => self.throw_item(actor, 24, 0, op::SelectHandItem, 0),
            call::USE_EGG => self.consume_item(actor, 46),
            call::USE_FIRE_ARROW => self.throw_item(actor, 18, 0, op::UseProjectile, 0),
            call::USE_FIREWORKS => self.throw_item(actor, 42, 0, op::SelectHandItem, 0),
            call::USE_FLASH_BOMB => self.throw_item(actor, 59, 0, op::SelectHandItem, 0),
            call::USE_GRAPPLE => self.use_grapple(actor),
            call::USE_GRENADE => self.throw_item(actor, 9, 0, op::SelectHandItem, 0),
            call::USE_HEALING_POTION => self.consume_item(actor, 3),
            call::USE_IRON_SPIKE => self.throw_item(actor, 1, 0, op::UseProjectile, 0),
            call::USE_KARYU_SCROLL => self.throw_item(actor, 15, 0, op::UseScroll, 0),
            call::USE_LONGEVITY_POTION => self.consume_item(actor, 58),
            call::USE_LOW_BOW => self.throw_item(actor, 33, 2, op::UseProjectile, 0),
            call::USE_MAGAZINE => self.throw_item(actor, 25, 0, op::UseProjectile, 0),
            call::USE_MINE => self.throw_item(actor, 10, 0, op::SelectHandItem, 0),
            call::USE_NEEDLE => self.throw_item(actor, 6, 0, op::UseProjectile, 0),
            call::USE_PINWHEEL => self.throw_item(actor, 30, 0, op::UseProjectile, 0),
            call::USE_POISONED_RICE => self.throw_item(actor, 12, 0, op::SelectHandItem, 0),
            call::USE_POWDER_BOX => self.throw_item(actor, 50, 0, op::SelectHandItem, 0),
            call::USE_RETRIEVING_HOOK => self.throw_item(actor, 2, 0, op::UseProjectile, 0),
            call::USE_REVIVAL => self.use_revival(actor),
            call::USE_REVIVAL_ITEM => self.charm(op::UseCharm, actor),
            call::USE_RICE_BALL => self.consume_item(actor, 48),
            call::USE_SCROLL51 => self.throw_item(actor, 51, 0, op::SelectHandItem, 0),
            call::USE_SHURIKEN => self.throw_item(actor, 5, 0, op::UseProjectile, 0),
            call::USE_SMOKE_BOMB => self.throw_item(actor, 11, 0, op::SelectHandItem, 0),
            call::USE_SPREAD_SHOT => self.throw_item(actor, 23, 0, op::UseProjectile, 0),
            call::USE_STRENGTH_POTION => self.consume_item(actor, 14),
            call::USE_TRAP => self.throw_item(actor, 41, 0, op::SelectHandItem, 0),
            call::VERSUS_IDLE => self.stride_run(actor, op::VersusIdle, 0, 0, 0).map(drop),
            call::WAIT_FOR_EVENT_FADE => self.wait_for_event_fade(actor),
            call::WAIT_FOR_GRAPPLE_END => self.grapple_update(op::WaitGrapple, actor),
            call::WAIT_FOR_HAND_TRAP => self.hands(3, actor).map(drop),
            call::WAIT_FOR_HIVE => self.swarm(4, actor).map(drop),
            call::WAIT_FOR_MISSION => self.actor_task(actor, op::WaitRole),
            call::WAIT_TO_REPLACE_ITEM => self.wait_to_replace_item(actor),
            call::WAIT_TO_TOSS_BAIT => self.wait_to_toss_bait(actor),
            call::WALK_BACKWARD => self.stride_run(actor, op::WalkBack, 0, 0, 0).map(drop),
            call::WALK_CIVILIAN => self.stride_run(actor, op::CivilianWalk, 0, 0, 0).map(drop),
            call::WALK_NPC00 => self.stride_run(actor, op::CivilianWalk, 1, 0, 0).map(drop),
            call::WALL => self.call(2, actor, 0).map(drop),
            call::WALL_CLING_ACTION => self.stride_run(actor, op::CoverAction, 0, 0, 0).map(drop),
            call::WALL_IMPACT_ACTION => self.stride_run(actor, op::WallImpact, 0, 0, 0).map(drop),
            call::WALL_JUMP_ACTION => self.run(actor, op::WallJump),
            call::WALL_JUMP_BACK_ACTION => self.run(actor, op::WallJumpBack),
            call::WALL_JUMP_LEFT_ACTION => self.run(actor, op::WallJumpLeft),
            call::WALL_JUMP_RIGHT_ACTION => self.run(actor, op::WallJumpRight),
            call::WALL_KICK_ACTION => self.run(actor, op::StepKick),
            call::WALL_REBOUND => self.run(actor, op::Rebound),
            call::WATCH_CLASH => self
                .request(
                    op::WatchClash,
                    [actor, self.ram.read::<u32>(data::STAGE_SIGNALS)? & 1, 0, 0],
                )
                .map(drop),
            call::WEAPON_WAVE_ACTION => self.stride_run(actor, op::Bs05Wave, 0, 0, 0).map(drop),
            call::WRATH_CHARGE => self.wrath_action(actor, op::WrathCharge),
            call::WRATH_DRAW => self.wrath_step(actor, false),
            call::WRATH_PRAYER => self.wrath_action(actor, op::WrathPrayer),
            call::WRATH_TICK => self.wrath_step(actor, true),
            call::WRATH_VICTIM => self.wrath_action(actor, op::WrathVictim),
            _ => Err(format!("Unknown RFD callback {id}")),
        }
    }

    pub(super) fn test_callback(&mut self, id: u32, actor: u32, argument: i32) -> Result<i32> {
        match id {
            call::ANIMATE_STAGE_MODEL => self.animate_stage_model(actor, argument),
            call::STAGE1_FALL_ZONE => self.stage1_fall_zone(actor, argument),
            call::STAGE2_ENEMY_LAYER => self.stage2_enemy_layer(actor, argument),
            call::STAGE2_FALL_ZONE => self.stage2_fall_zone(actor, argument),
            call::STAGE30_FALL_ZONE => self.stage30_fall_zone(actor, argument),
            call::STAGE4_FALL_ZONE => self.stage4_fall_zone(actor, argument),
            call::STAGE6_FALL_ZONE => self.stage6_fall_zone(actor, argument),
            call::STAGE7_FALL_ZONE => self.stage7_fall_zone(actor, argument),
            call::STAGE8_FALL_ZONE => self.stage8_fall_zone(actor, argument),
            call::STAGE9_ENEMY_LAYER => self.stage9_enemy_layer(actor, argument),
            call::STAGE9_FALL_ZONE => self.stage9_fall_zone(actor, argument),
            _ => Err(format!("Unknown RFD test_callback {id}")),
        }
    }

    pub(super) fn pair_callback(&mut self, id: u32, actor: u32, argument: u32) -> Result<()> {
        match id {
            call::BS05_CAPTURE_HIT => self.bs05_capture_hit(actor, argument),
            call::DAMAGE_SCENE_PLAYER => self.damage_scene_player(actor, argument),
            call::DAMAGE_SHOT_SUBJECT => self.damage_shot_subject(actor, argument),
            call::DRAW_CURVED_GRAPPLE => self.draw_curved_grapple(actor, argument),
            call::DRAW_LOOSE_GRAPPLE => self.draw_loose_grapple(actor, argument),
            call::DRAW_TIGHT_GRAPPLE => self.draw_tight_grapple(actor, argument),
            call::EM04_CAPTURE_HIT => self.em04_capture_hit(actor, argument),
            _ => Err(format!("Unknown RFD pair_callback {id}")),
        }
    }
}
