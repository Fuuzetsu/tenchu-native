use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn actor_profile_storage(&mut self) -> Result<u32> {
        Ok(data::STORAGE)
    }

    pub(super) fn setup_profiles(&mut self) -> Result<()> {
        self.put(data::PROFILES_ACTIONS, [0x13c50, call::IDLE_ACTOR])?;
        self.put(data::PROFILES_ACTIONS + 8, [0x6a3a0, call::ADVANCE_ENEMY])?;
        self.put(data::PROFILES_ACTIONS + 16, [0x6a3c0, call::HOLD_ENEMY])?;
        self.put(
            data::PROFILES_ACTIONS + 24,
            [0x6a3e0, call::CHOOSE_THREE_HIT_CHAIN],
        )?;
        self.put(data::PROFILES_ACTIONS + 32, [0x6b7e0, call::BS00_WARP])?;
        self.put(data::PROFILES_ACTIONS + 40, [0x6c610, call::BS00_ICE_FAN])?;
        self.put(data::PROFILES_ACTIONS + 48, [0x6c8f0, call::BS00_ROCKS])?;
        self.put(data::PROFILES_ACTIONS + 56, [0x6cb30, call::BS00_THUNDER])?;
        self.put(data::PROFILES_ACTIONS + 64, [0x6d2b0, call::BS00_GRAB])?;
        self.put(data::PROFILES_ACTIONS + 72, [0x6d4f0, call::BS00_HELD])?;
        self.put(data::PROFILES_ACTIONS + 80, [0x6d7d0, call::BS16_QUAKE])?;
        self.put(data::PROFILES_ACTIONS + 88, [451200, call::BS16_GUARD_RUSH])?;
        self.put(data::PROFILES_ACTIONS + 96, [0x6e5b0, call::BS16_COMBO])?;
        self.put(data::PROFILES_ACTIONS + 104, [0x6e7a0, call::BS16_GRAB])?;
        self.put(data::PROFILES_ACTIONS + 112, [0x6e9d0, call::BS16_HELD])?;
        self.put(data::PROFILES_ACTIONS + 120, [0x6ed10, call::BS17_COMBO])?;
        self.put(data::PROFILES_ACTIONS + 128, [454400, call::BS17_POISON])?;
        self.put(data::PROFILES_ACTIONS + 136, [0x6f470, call::BS17_RUSH])?;
        self.put(data::PROFILES_ACTIONS + 144, [0x6f770, call::BS17_CAPTURE])?;
        self.put(
            data::PROFILES_ACTIONS + 152,
            [0x6f910, call::BS17_CAPTURE_VICTIM],
        )?;
        self.put(data::PROFILES_ACTIONS + 160, [0x6fd40, call::BS17_GRAB])?;
        self.put(data::PROFILES_ACTIONS + 168, [0x70040, call::BS17_HELD])?;
        self.put(
            data::PROFILES_ACTIONS + 176,
            [460000, call::READ_BS01_FOLLOWUP],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 184,
            [0x70530, call::CHOOSE_BS01_CHAIN],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 192,
            [0x70a00, call::READ_BS01_GUARD],
        )?;
        self.put(data::PROFILES_ACTIONS + 200, [0x71630, call::BS01_COMBO])?;
        self.put(
            data::PROFILES_ACTIONS + 208,
            [0x71870, call::BS01_DIRECTIONAL_ATTACK],
        )?;
        self.put(data::PROFILES_ACTIONS + 216, [0x71bd0, call::BS01_CAPTURE])?;
        self.put(
            data::PROFILES_ACTIONS + 224,
            [0x71db0, call::BS01_CAPTURE_VICTIM],
        )?;
        self.put(data::PROFILES_ACTIONS + 232, [0x72200, call::BS01_RUSH])?;
        self.put(data::PROFILES_ACTIONS + 240, [0x72470, call::BS01_THROW])?;
        self.put(data::PROFILES_ACTIONS + 248, [0x72660, call::BS01_THROWN])?;
        self.put(data::PROFILES_ACTIONS + 256, [0x72b60, call::BS01_GRAB])?;
        self.put(data::PROFILES_ACTIONS + 264, [0x72da0, call::BS01_HELD])?;
        self.put(
            data::PROFILES_ACTIONS + 272,
            [0x730c0, call::SELECT_BS01_COMBO],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 280,
            [0x73160, call::SELECT_BS01_ATTACK58],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 288,
            [0x734a0, call::CHOOSE_BS02_CHAIN],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 296,
            [0x73bb0, call::READ_BS02_GUARD],
        )?;
        self.put(data::PROFILES_ACTIONS + 304, [0x74600, call::BS02_SPECIAL])?;
        self.put(
            data::PROFILES_ACTIONS + 312,
            [0x746f0, call::SELECT_BS02_SPECIAL],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 320,
            [0x74a00, call::BS02_GUARD_COMBO],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 328,
            [0x75320, call::SELECT_BS02_COMBO],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 336,
            [0x75700, call::SELECT_BS02_ATTACK58],
        )?;
        self.put(data::PROFILES_ACTIONS + 344, [0x75760, call::BS02_GRAB])?;
        self.put(data::PROFILES_ACTIONS + 352, [0x75880, call::BS02_HELD])?;
        self.put(
            data::PROFILES_ACTIONS + 360,
            [0x760c0, call::BS02_HEAVY_ATTACK],
        )?;
        self.put(data::PROFILES_ACTIONS + 368, [0x763a0, call::BS02_CAPTURE])?;
        self.put(
            data::PROFILES_ACTIONS + 376,
            [0x76be0, call::BS02_CAPTURE_VICTIM],
        )?;
        self.put(data::PROFILES_ACTIONS + 384, [0x77020, call::BS02_THROW])?;
        self.put(data::PROFILES_ACTIONS + 392, [0x77170, call::BS02_THROWN])?;
        self.put(
            data::PROFILES_ACTIONS + 400,
            [0x778f0, call::READ_BS03_GUARD],
        )?;
        self.put(data::PROFILES_ACTIONS + 408, [0x77fc0, call::BS03_ATTACK59])?;
        self.put(data::PROFILES_ACTIONS + 416, [0x780e0, call::BS03_SPECIAL])?;
        self.put(data::PROFILES_ACTIONS + 424, [492000, call::BS03_ATTACK57])?;
        self.put(data::PROFILES_ACTIONS + 432, [0x782e0, call::BS03_STRIKE])?;
        self.put(data::PROFILES_ACTIONS + 440, [0x78440, call::BS03_GRAB])?;
        self.put(data::PROFILES_ACTIONS + 448, [0x78670, call::BS03_HELD])?;
        self.put(data::PROFILES_ACTIONS + 456, [0x78ba0, call::BS03_ATTACK58])?;
        self.put(data::PROFILES_ACTIONS + 464, [0x78d10, call::BS03_CAPTURE])?;
        self.put(
            data::PROFILES_ACTIONS + 472,
            [0x78ef0, call::BS03_CAPTURE_VICTIM],
        )?;
        self.put(data::PROFILES_ACTIONS + 480, [0x79380, call::BS04_CHARGE])?;
        self.put(data::PROFILES_ACTIONS + 488, [0x79780, call::BS04_WHIRL])?;
        self.put(data::PROFILES_ACTIONS + 496, [0x79da0, call::BS04_VOLLEY])?;
        self.put(data::PROFILES_ACTIONS + 504, [0x7a890, call::BS04_STRIKE])?;
        self.put(data::PROFILES_ACTIONS + 512, [0x7ae50, call::BS04_GRAB])?;
        self.put(data::PROFILES_ACTIONS + 520, [0x7b090, call::BS04_HELD])?;
        self.put(
            data::PROFILES_ACTIONS + 528,
            [0x7b6b0, call::SELECT_BS04_ATTACK],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 536,
            [0x7c6c0, call::BS05_GUARD_COMBO],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 544,
            [0x7ca30, call::SELECT_BS05_COMBO],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 552,
            [0x7ccb0, call::WEAPON_WAVE_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 560,
            [0x7d090, call::SELECT_BS05_ATTACK58],
        )?;
        self.put(data::PROFILES_ACTIONS + 568, [0x7d0f0, call::BS05_STRIKE])?;
        self.put(
            data::PROFILES_ACTIONS + 576,
            [0x7d260, call::SELECT_BS05_SPECIAL],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 584,
            [0x7d2c0, call::SELECT_BS05_ATTACK59],
        )?;
        self.put(data::PROFILES_ACTIONS + 592, [512800, call::BS05_RUSH])?;
        self.put(data::PROFILES_ACTIONS + 600, [0x7d650, call::BS05_CAPTURE])?;
        self.put(
            data::PROFILES_ACTIONS + 608,
            [0x7d950, call::BS05_CAPTURE_VICTIM],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 616,
            [0x7de20, call::BS05_ALTERNATE_ATTACK],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 624,
            [0x7e0c0, call::CHOOSE_BS06_CHAIN],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 632,
            [0x7e260, call::READ_BS06_GUARD],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 640,
            [0x7e2a0, call::BS06_ENEMY_WARP],
        )?;
        self.put(data::PROFILES_ACTIONS + 648, [0x7ed30, call::BS06_COMBO])?;
        self.put(data::PROFILES_ACTIONS + 656, [0x7eed0, call::BS06_ATTACK58])?;
        self.put(
            data::PROFILES_ACTIONS + 664,
            [0x7fff0, call::SELECT_BS06_ATTACK58],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 672,
            [0x80050, call::BS06_DELAYED_SHOT],
        )?;
        self.put(data::PROFILES_ACTIONS + 680, [0x801e0, call::BS06_WARP])?;
        self.put(
            data::PROFILES_ACTIONS + 688,
            [0x809b0, call::SELECT_BS06_SPECIAL],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 696,
            [0x80d80, call::SELECT_BS06_AIR_ATTACK],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 704,
            [0x80de0, call::SELECT_BS06_COMBO],
        )?;
        self.put(data::PROFILES_ACTIONS + 712, [0x81790, call::BS06_COUNTER])?;
        self.put(
            data::PROFILES_ACTIONS + 720,
            [0x81ad0, call::READ_BS18_GUARD],
        )?;
        self.put(data::PROFILES_ACTIONS + 728, [0x81b20, call::BS18_SPECIAL])?;
        self.put(data::PROFILES_ACTIONS + 736, [0x81d20, call::BS18_VOLLEY])?;
        self.put(
            data::PROFILES_ACTIONS + 744,
            [0x821f0, call::SELECT_BS18_ATTACK58],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 752,
            [0x82cd0, call::BS18_SINGLE_SHOT],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 760,
            [0x83060, call::BS18_WIRE_THROW],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 768,
            [537200, call::BS18_WIRE_VICTIM],
        )?;
        self.put(data::PROFILES_ACTIONS + 776, [0x83690, call::BS18_GRAB])?;
        self.put(
            data::PROFILES_ACTIONS + 784,
            [538800, call::SELECT_BS18_GRAB],
        )?;
        self.put(data::PROFILES_ACTIONS + 792, [0x83910, call::BS18_HELD])?;
        self.put(
            data::PROFILES_ACTIONS + 800,
            [0x83cc0, call::SELECT_BS18_HELD],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 808,
            [0x84510, call::SELECT_BS18_COMBO],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 816,
            [0x846f0, call::SELECT_BS18_ATTACK59],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 824,
            [542800, call::READ_BS08_SWINGS],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 832,
            [0x849b0, call::BS08_DIRECTIONAL_ATTACK],
        )?;
        self.put(data::PROFILES_ACTIONS + 840, [0x84b00, call::BS08_ATTACK59])?;
        self.put(
            data::PROFILES_ACTIONS + 848,
            [0x84da0, call::SELECT_BS08_ATTACK59],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 856,
            [0x84e00, call::BS08_ITEM_STANCE],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 864,
            [0x86180, call::BS08_GUARD_COMBO],
        )?;
        self.put(data::PROFILES_ACTIONS + 872, [0x86460, call::BS08_GRAB])?;
        self.put(
            data::PROFILES_ACTIONS + 880,
            [0x86480, call::SELECT_BS08_COMBO],
        )?;
        self.put(data::PROFILES_ACTIONS + 888, [0x86520, call::BS08_SPECIAL])?;
        self.put(
            data::PROFILES_ACTIONS + 896,
            [0x86700, call::SELECT_BS08_SPECIAL],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 904,
            [550800, call::READ_BS10_SWINGS],
        )?;
        self.put(data::PROFILES_ACTIONS + 912, [553200, call::BS10_GATOTU])?;
        self.put(
            data::PROFILES_ACTIONS + 920,
            [0x87ac0, call::SELECT_BS10_ATTACK59],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 928,
            [0x88000, call::SELECT_BS10_ATTACK],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 936,
            [0x880e0, call::CLEAR_BS11_INPUT],
        )?;
        self.put(data::PROFILES_ACTIONS + 944, [0x886a0, call::BS11_COMBO])?;
        self.put(
            data::PROFILES_ACTIONS + 952,
            [0x88850, call::BS11_DIRECTIONAL_ATTACK],
        )?;
        self.put(data::PROFILES_ACTIONS + 960, [0x88a00, call::BS11_ATTACK58])?;
        self.put(data::PROFILES_ACTIONS + 968, [0x88b10, call::BS11_THROW])?;
        self.put(data::PROFILES_ACTIONS + 976, [0x88cd0, call::BS11_THROWN])?;
        self.put(data::PROFILES_ACTIONS + 984, [0x891b0, call::BS11_GRAB])?;
        self.put(data::PROFILES_ACTIONS + 992, [0x89520, call::BS11_HELD])?;
        self.put(
            data::PROFILES_ACTIONS + 1000,
            [0x89980, call::BS11_BLOOD_ATTACK],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1008,
            [0x8a0a0, call::READ_DUEL_FOLLOWUP],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1016,
            [0x8a0f0, call::CHOOSE_PL20_CHAIN],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1024,
            [0x8a440, call::CHOOSE_PL01_CHAIN],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1032,
            [0x8c220, call::PL20_DUEL_COMBO],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1040,
            [0x8c710, call::PL01_DUEL_COMBO],
        )?;
        self.put(data::PROFILES_ACTIONS + 1048, [0x8c9a0, call::PL20_GRAB])?;
        self.put(data::PROFILES_ACTIONS + 1056, [0x8cc10, call::PL20_HELD])?;
        self.put(
            data::PROFILES_ACTIONS + 1064,
            [0x8d4a0, call::PL02_DUEL_COMBO],
        )?;
        self.put(data::PROFILES_ACTIONS + 1072, [0x8e120, call::BS13_SPECIAL])?;
        self.put(data::PROFILES_ACTIONS + 1080, [0x8e2c0, call::BS13_COMBO])?;
        self.put(data::PROFILES_ACTIONS + 1088, [0x8e5a0, call::BS13_GRAB])?;
        self.put(data::PROFILES_ACTIONS + 1096, [0x8e800, call::BS13_HELD])?;
        self.put(
            data::PROFILES_ACTIONS + 1104,
            [0x8ee00, call::READ_BS19_GUARD],
        )?;
        self.put(data::PROFILES_ACTIONS + 1112, [0x8f450, call::BS19_SLIDE])?;
        self.put(
            data::PROFILES_ACTIONS + 1120,
            [0x8f670, call::BS19_ATTACK59],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1128,
            [588000, call::SELECT_BS19_ATTACK59],
        )?;
        self.put(data::PROFILES_ACTIONS + 1136, [0x8f940, call::BS19_GRAB])?;
        self.put(data::PROFILES_ACTIONS + 1144, [0x8fba0, call::BS19_HELD])?;
        self.put(
            data::PROFILES_ACTIONS + 1152,
            [0x90150, call::BS19_ATTACK58],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1160,
            [0x90300, call::SELECT_BS19_ATTACK58],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1168,
            [0x90360, call::BS19_ARM_CAPTURE],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1176,
            [0x90510, call::BS19_ARM_VICTIM],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1184,
            [0x90900, call::SELECT_BS19_COMBO],
        )?;
        self.put(data::PROFILES_ACTIONS + 1192, [593600, call::BS19_HADOU])?;
        self.put(
            data::PROFILES_ACTIONS + 1200,
            [0x91300, call::CHOOSE_BS21_CHAIN],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1208,
            [0x924b0, call::BS21_GUARD_COMBO],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1216,
            [600000, call::SELECT_BS21_GRAB],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1224,
            [0x92ad0, call::SELECT_BS21_HELD],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1232,
            [0x92d80, call::SELECT_BS21_COMBO],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1240,
            [0x92de0, call::BS21_ATTACK59],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1248,
            [0x92f20, call::SELECT_BS21_ATTACK59],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1256,
            [0x92f80, call::BS21_ATTACK58],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1264,
            [0x93030, call::SELECT_BS21_ATTACK58],
        )?;
        self.put(data::PROFILES_ACTIONS + 1272, [0x93090, call::BS21_CHARGE])?;
        self.put(data::PROFILES_ACTIONS + 1280, [0x93330, call::BS21_CAPTURE])?;
        self.put(
            data::PROFILES_ACTIONS + 1288,
            [0x93600, call::BS21_CAPTURE_VICTIM],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1296,
            [0x93c00, call::CHOOSE_BS22_CHAIN],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1304,
            [0x96060, call::BS22_GUARD_COMBO],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1312,
            [0x964d0, call::SELECT_BS22_GRAB],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1320,
            [0x969c0, call::SELECT_BS22_HELD],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1328,
            [0x972b0, call::SELECT_BS22_COMBO],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1336,
            [0x97310, call::BS22_ATTACK59],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1344,
            [0x97420, call::SELECT_BS22_ATTACK59],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1352,
            [0x97480, call::BS22_ATTACK58],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1360,
            [0x97780, call::SELECT_BS22_ATTACK58],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1368,
            [0xa7970, call::DROP_LEDGE_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1376,
            [0xa7af0, call::HANG_LEDGE_ACTION],
        )?;
        self.put(data::PROFILES_ACTIONS + 1384, [0xa87c0, call::AIR_ATTACK])?;
        self.put(data::PROFILES_ACTIONS + 1392, [0xa9380, call::WALL_REBOUND])?;
        self.put(
            data::PROFILES_ACTIONS + 1400,
            [0xa9e00, call::ENEMY_STANDING_JUMP],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1408,
            [0xa9ee0, call::ENEMY_RUNNING_JUMP],
        )?;
        self.put(data::PROFILES_ACTIONS + 1416, [0xa9fa0, call::SIDE_JUMP])?;
        self.put(
            data::PROFILES_ACTIONS + 1424,
            [0xa9fc0, call::ENEMY_DOUBLE_JUMP],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1432,
            [696400, call::ENEMY_BACK_JUMP],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1440,
            [0xaa130, call::ENEMY_FLIP_JUMP],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1448,
            [0xab870, call::TURN_BACKWARD],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1456,
            [0xab9d0, call::TURN_CROUCHING_BACK],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1464,
            [0xabc40, call::DIRECTIONAL_STEP_FORWARD],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1472,
            [0xabd50, call::DIRECTIONAL_STEP_RIGHT],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1480,
            [0xabe30, call::DIRECTIONAL_STEP_LEFT],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1488,
            [0xabf10, call::DIRECTIONAL_STEP_BACK],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1496,
            [0xac0c0, call::WALK_BACKWARD],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1504,
            [0xac3e0, call::DIRECTIONAL_RUN],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1512,
            [0xacb60, call::STAND_BY_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1520,
            [0xace70, call::DRAG_BODY_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1528,
            [0xad2a0, call::DRAGGED_BODY_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1536,
            [0xadd50, call::PULL_TO_GRAPPLE],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1544,
            [0xb0880, call::CHANGE_EQUIPMENT_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1552,
            [0xb5960, call::DISPATCH_ITEM_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1560,
            [0xb62c0, call::SELECT_PICKUP],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1568,
            [0xb6310, call::PLAYER_EAT_BAIT],
        )?;
        self.put(data::PROFILES_ACTIONS + 1576, [0xb7010, call::USE_REVIVAL])?;
        self.put(
            data::PROFILES_ACTIONS + 1584,
            [0x1ad510, call::CHOOSE_ENEMY_CLASH_INPUT],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1592,
            [0x1aee30, call::GUARD_FORWARD_STRIKE],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1600,
            [0x1aefd0, call::GUARD_TURN_LEFT],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1608,
            [0x1af220, call::GUARD_TURN_RIGHT],
        )?;
        self.put(data::PROFILES_ACTIONS + 1616, [0x1af470, call::GUARD_WALK])?;
        self.put(data::PROFILES_ACTIONS + 1624, [0x1af740, call::GUARD_RUN])?;
        self.put(
            data::PROFILES_ACTIONS + 1632,
            [0x1afa50, call::BASIC_GUARD_COMBO],
        )?;
        self.put(data::PROFILES_ACTIONS + 1640, [0x1afb90, call::GUARD_BOW])?;
        self.put(
            data::PROFILES_ACTIONS + 1648,
            [0x1b0340, call::STANDARD_ENEMY_GRAB],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1656,
            [0x1b0410, call::STANDARD_ENEMY_HELD],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1664,
            [0x1b0860, call::GUARD_SELF_HIT],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1672,
            [0x1b20b0, call::CHOOSE_EM02_TYPE52_COMBO],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1680,
            [0x1b2250, call::CHOOSE_EM02_TYPE53_COMBO],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1688,
            [0x1b23f0, call::CHOOSE_EM02_BLOCK],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1696,
            [0x1b2620, call::GUARD_WALL_JUMP],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1704,
            [0x1b3ea0, call::EM02_SPECIAL],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1712,
            [0x1b3f30, call::EM02_TYPE52_COMBO],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1720,
            [0x1b4060, call::EM02_TYPE53_COMBO],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1728,
            [0x1b4350, call::CHOOSE_EM03_COMBO],
        )?;
        self.put(data::PROFILES_ACTIONS + 1736, [0x1b5280, call::EM03_COMBO])?;
        self.put(
            data::PROFILES_ACTIONS + 1744,
            [0x1b5440, call::GUARD_ITEM_DEFEAT],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1752,
            [0x1b5700, call::CHOOSE_EM04_TYPE98_COMBO],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1760,
            [0x1b58a0, call::CHOOSE_EM04_TYPE99_COMBO],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1768,
            [0x1b5a40, call::EM04_SPECIAL],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1776,
            [0x1b5ad0, call::SELECT_EM04_SPECIAL],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1784,
            [0x1b74e0, call::EM04_TYPE98_COMBO],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1792,
            [0x1b7610, call::SELECT_EM04_TYPE98_COMBO],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1800,
            [0x1b7670, call::EM04_TYPE99_COMBO],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1808,
            [0x1b77a0, call::SELECT_EM04_TYPE99_COMBO],
        )?;
        self.put(data::PROFILES_ACTIONS + 1816, [0x1b7a30, call::EM04_RUSH])?;
        self.put(data::PROFILES_ACTIONS + 1824, [1801600, call::EM04_CAPTURE])?;
        self.put(
            data::PROFILES_ACTIONS + 1832,
            [0x1b7f40, call::EM04_CAPTURE_VICTIM],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1840,
            [0x1b8340, call::EM04_BLAST_RUSH],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1848,
            [1804800, call::GUARD_BLAST_DEFEAT],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1856,
            [1806000, call::CHOOSE_EM05_BLOCK],
        )?;
        self.put(data::PROFILES_ACTIONS + 1864, [0x1b8f40, call::EM05_SLIDE])?;
        self.put(data::PROFILES_ACTIONS + 1872, [1809600, call::EM05_GRAB])?;
        self.put(data::PROFILES_ACTIONS + 1880, [0x1ba030, call::EM05_HELD])?;
        self.put(
            data::PROFILES_ACTIONS + 1888,
            [0x1ba850, call::EM06_PATROL_STANCE],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1896,
            [0x1bab40, call::EM06_ALERT_STANCE],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1904,
            [0x1bae30, call::EM06_TURN_LEFT],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1912,
            [0x1bb0a0, call::EM06_TURN_RIGHT],
        )?;
        self.put(data::PROFILES_ACTIONS + 1920, [0x1bb310, call::EM06_BACK])?;
        self.put(data::PROFILES_ACTIONS + 1928, [0x1bb420, call::EM06_WALK])?;
        self.put(data::PROFILES_ACTIONS + 1936, [1816400, call::EM06_RUN])?;
        self.put(data::PROFILES_ACTIONS + 1944, [0x1bbff0, call::EM06_ATTACK])?;
        self.put(data::PROFILES_ACTIONS + 1952, [0x1bc1a0, call::GERO_ACTION])?;
        self.put(
            data::PROFILES_ACTIONS + 1960,
            [0x1bc6a0, call::CHOOSE_EM07_COMBO],
        )?;
        self.put(data::PROFILES_ACTIONS + 1968, [0x1bd390, call::EM07_COMBO])?;
        self.put(
            data::PROFILES_ACTIONS + 1976,
            [0x1bd530, call::FIRE_BREATH_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 1984,
            [0x1bdb60, call::READ_EM08_SWINGS],
        )?;
        self.put(data::PROFILES_ACTIONS + 1992, [0x1bdc90, call::EM08_SLIDE])?;
        self.put(data::PROFILES_ACTIONS + 2000, [0x1bde00, call::EM08_WHIRL])?;
        self.put(data::PROFILES_ACTIONS + 2008, [0x1be0f0, call::EM08_VOLLEY])?;
        self.put(data::PROFILES_ACTIONS + 2016, [0x1be420, call::EM08_THROW])?;
        self.put(data::PROFILES_ACTIONS + 2024, [0x1bed50, call::EM08_COMBO])?;
        self.put(data::PROFILES_ACTIONS + 2032, [0x1bf3c0, call::EM08_PICKUP])?;
        self.put(data::PROFILES_ACTIONS + 2040, [0x1bf520, call::EM08_GRAB])?;
        self.put(data::PROFILES_ACTIONS + 2048, [0x1bf920, call::EM08_HELD])?;
        self.put(
            data::PROFILES_ACTIONS + 2056,
            [0x1bfcb0, call::SELECT_EM08_ATTACK],
        )?;
        self.put(data::PROFILES_ACTIONS + 2064, [0x1bfd10, call::EM08_FLIGHT])?;
        self.put(data::PROFILES_ACTIONS + 2072, [0x1c0430, call::EM08_IDLE])?;
        self.put(
            data::PROFILES_ACTIONS + 2080,
            [0x1c06b0, call::EM09_CAPTURE],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2088,
            [0x1c0b00, call::EM09_CAPTURED],
        )?;
        self.put(data::PROFILES_ACTIONS + 2096, [0x1c0d90, call::EM09_CAST])?;
        self.put(data::PROFILES_ACTIONS + 2104, [0x1c15e0, call::EM09_TRAIL])?;
        self.put(
            data::PROFILES_ACTIONS + 2112,
            [0x1c1cc0, call::CHOOSE_EM10_COMBO],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2120,
            [0x1c1e60, call::CHOOSE_EM10_BLOCK],
        )?;
        self.put(data::PROFILES_ACTIONS + 2128, [0x1c24f0, call::EM10_SLIDE])?;
        self.put(data::PROFILES_ACTIONS + 2136, [0x1c2810, call::EM10_COMBO])?;
        self.put(data::PROFILES_ACTIONS + 2144, [0x1c2bf0, call::EM10_RUSH])?;
        self.put(data::PROFILES_ACTIONS + 2152, [0x1c2e70, call::EM10_HADOU])?;
        self.put(
            data::PROFILES_ACTIONS + 2160,
            [0x1c37e0, call::CHOOSE_EM11_BLOCK],
        )?;
        self.put(data::PROFILES_ACTIONS + 2168, [0x1c4680, call::EM11_MELEE])?;
        self.put(data::PROFILES_ACTIONS + 2176, [0x1c48b0, call::EM11_VOLLEY])?;
        self.put(
            data::PROFILES_ACTIONS + 2184,
            [0x1c4b20, call::EM11_SINGLE_SHOT],
        )?;
        self.put(data::PROFILES_ACTIONS + 2192, [0x1c4cd0, call::EM11_STRIKE])?;
        self.put(data::PROFILES_ACTIONS + 2200, [0x1c5ae0, call::EM12_LEAP])?;
        self.put(
            data::PROFILES_ACTIONS + 2208,
            [0x1c5e30, call::EM12_TURN_LEFT],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2216,
            [1859600, call::EM12_TURN_RIGHT],
        )?;
        self.put(data::PROFILES_ACTIONS + 2224, [0x1c61f0, call::EM12_WALK])?;
        self.put(data::PROFILES_ACTIONS + 2232, [0x1c63f0, call::EM12_RUN])?;
        self.put(
            data::PROFILES_ACTIONS + 2240,
            [0x1c6580, call::EM12_PATROL_STANCE],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2248,
            [0x1c67d0, call::EM12_ALERT_STANCE],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2256,
            [0x1c6a50, call::EM12_EAT_BAIT],
        )?;
        self.put(data::PROFILES_ACTIONS + 2264, [0x1c6d40, call::EM12_GRAB])?;
        self.put(data::PROFILES_ACTIONS + 2272, [0x1c6fa0, call::EM12_HELD])?;
        self.put(
            data::PROFILES_ACTIONS + 2280,
            [0x1c79e0, call::EM12_TYPE68_LEAP],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2288,
            [0x1c7d30, call::EM12_TYPE68_GRAB],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2296,
            [0x1c7f80, call::EM12_TYPE68_HELD],
        )?;
        self.put(data::PROFILES_ACTIONS + 2304, [0x1c8a50, call::EM15_LUNGE])?;
        self.put(
            data::PROFILES_ACTIONS + 2312,
            [0x1c8cc0, call::EM15_BACK_LUNGE],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2320,
            [0x1c8fa0, call::EM15_RIGHT_LUNGE],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2328,
            [0x1c92b0, call::EM15_LEFT_LUNGE],
        )?;
        self.put(data::PROFILES_ACTIONS + 2336, [0x1c95c0, call::EM15_GRAB])?;
        self.put(data::PROFILES_ACTIONS + 2344, [0x1c97d0, call::EM15_HELD])?;
        self.put(data::PROFILES_ACTIONS + 2352, [0x1c9b40, call::EM15_CHARGE])?;
        self.put(
            data::PROFILES_ACTIONS + 2360,
            [0x1c9de0, call::CHOOSE_EM28_COMBO],
        )?;
        self.put(data::PROFILES_ACTIONS + 2368, [0x1cae40, call::EM28_COMBO])?;
        self.put(
            data::PROFILES_ACTIONS + 2376,
            [0x1cb030, call::SELECT_EM28_COMBO],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2384,
            [0x1cb090, call::UPDATE_ENEMY_INPUT],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2392,
            [0x1cb0b0, call::CHOOSE_EM18_BLOCK],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2400,
            [0x1ccb00, call::EM22_DOUBLE_STRIKE],
        )?;
        self.put(data::PROFILES_ACTIONS + 2408, [0x1ccc20, call::EM22_STRIKE])?;
        self.put(data::PROFILES_ACTIONS + 2416, [0x1cce30, call::EM22_GRAB])?;
        self.put(data::PROFILES_ACTIONS + 2424, [0x1cd140, call::EM22_HELD])?;
        self.put(
            data::PROFILES_ACTIONS + 2432,
            [0x1cd680, call::CHOOSE_EM23_COMBO],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2440,
            [0x1cdfa0, call::EM23_GUARD_COMBO],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2448,
            [0x1ce9e0, call::SELECT_EM23_COMBO],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2456,
            [0x1cea40, call::EM23_ATTACK58],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2464,
            [0x1ced10, call::SELECT_EM23_ATTACK58],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2472,
            [0x1cef00, call::SELECT_EM23_SPECIAL],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2480,
            [0x1cf0d0, call::SELECT_EM23_ATTACK59],
        )?;
        self.put(data::PROFILES_ACTIONS + 2488, [0x1cf600, call::EM23_HADOU])?;
        self.put(
            data::PROFILES_ACTIONS + 2496,
            [0x1cf7f0, call::CHOOSE_EM23_BLOCK],
        )?;
        self.put(data::PROFILES_ACTIONS + 2504, [0x1d0650, call::EM25_BURST])?;
        self.put(
            data::PROFILES_ACTIONS + 2512,
            [0x1d0ac0, call::EM25_SINGLE_SHOT],
        )?;
        self.put(data::PROFILES_ACTIONS + 2520, [0x1d0d10, call::EM25_STRIKE])?;
        self.put(
            data::PROFILES_ACTIONS + 2528,
            [0x1d0e60, call::CHOOSE_EM29_COMBO],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2536,
            [0x1d0f90, call::CHOOSE_EM00_BLOCK],
        )?;
        self.put(data::PROFILES_ACTIONS + 2544, [0x1d25f0, call::EM29_COMBO])?;
        self.put(data::PROFILES_ACTIONS + 2552, [1912400, call::EM30_COMBO])?;
        self.put(
            data::PROFILES_ACTIONS + 2560,
            [0x1dba90, call::ENEMY_FALL_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2568,
            [0x1dbb60, call::EAT_BAIT_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2576,
            [0x1dd230, call::PRONE_HIT_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2584,
            [0x1dda40, call::FLINCH_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2592,
            [0x1ddea0, call::LAUNCH_HIT_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2600,
            [0x1de3b0, call::SPINNING_HIT_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2608,
            [0x1de760, call::DROPPED_HIT_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2616,
            [0x1df1d0, call::KNOCKBACK_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2624,
            [0x1e09c0, call::HOOKED_ACTOR_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2632,
            [0x1e1320, call::WALL_IMPACT_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2640,
            [0x1e2150, call::FIRE_ARROW_HIT_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2648,
            [0x1e23c0, call::TIMED_BARRIER_HIT_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2656,
            [0x1e2720, call::BARRIER_HIT_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2664,
            [0x1e2c30, call::TRAPPED_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2672,
            [0x1e2e70, call::TIMED_DAMAGE_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2680,
            [0x1e33e0, call::SOURCED_DAMAGE_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2688,
            [0x1e38a0, call::LETHAL_HIT_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2696,
            [0x1e3f40, call::STEALTH_DEFEAT_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2704,
            [0x1e4940, call::STAGE_DEFEAT_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2712,
            [0x1e4e60, call::PARRY_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2720,
            [0x1e4f40, call::DEFLECTED_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2728,
            [1986800, call::GUARD_HIT_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2736,
            [0x1e54a0, call::FRONT_STEALTH_VICTIM],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2744,
            [0x1e5530, call::REAR_STEALTH_VICTIM],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2752,
            [0x1e55c0, call::LEFT_STEALTH_VICTIM],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2760,
            [0x1e5650, call::RIGHT_STEALTH_VICTIM],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2768,
            [0x1e56e0, call::AIR_STEALTH_VICTIM],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2776,
            [0x1e5770, call::ACROSS_STEP_VICTIM],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2784,
            [0x1e6380, call::BLADE_CLASH_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2792,
            [0x1eca80, call::PAIRED_LEAD_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2800,
            [0x1ecba0, call::PAIRED_HELPER_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2808,
            [0x1ecc50, call::PAIRED_VICTIM_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2816,
            [0x1f16c0, call::GUARD_IDLE_STANCE],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2824,
            [0x1f1a40, call::GUARD_ALERT_STANCE],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2832,
            [0x246490, call::STOP_CIVILIAN],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2840,
            [0x246690, call::TURN_NPC00_LEFT],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2848,
            [0x246790, call::TURN_NPC00_RIGHT],
        )?;
        self.put(data::PROFILES_ACTIONS + 2856, [0x246890, call::WALK_NPC00])?;
        self.put(data::PROFILES_ACTIONS + 2864, [0x246ab0, call::RUN_NPC00])?;
        self.put(data::PROFILES_ACTIONS + 2872, [0x246c00, call::IDLE_NPC00])?;
        self.put(
            data::PROFILES_ACTIONS + 2880,
            [0x246e50, call::ALARMED_NPC00],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2888,
            [0x247a00, call::BACK_AWAY_CIVILIAN],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2896,
            [0x248e70, call::TURN_CIVILIAN_LEFT],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2904,
            [0x248f70, call::TURN_CIVILIAN_RIGHT],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2912,
            [0x249070, call::WALK_CIVILIAN],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2920,
            [0x249300, call::RUN_CIVILIAN],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2928,
            [0x249470, call::IDLE_CIVILIAN],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2936,
            [0x2496c0, call::ALARMED_CIVILIAN],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2944,
            [0x2573b0, call::SELECT_RIKIMARU_COMBO],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2952,
            [0x257b10, call::WALL_KICK_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2960,
            [0x2587a0, call::WRATH_PRAYER],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2968,
            [0x258ac0, call::WRATH_CHARGE],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2976,
            [0x258e60, call::WRATH_VICTIM],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2984,
            [0x2593a0, call::RIKIMARU_MIND_CONTROL],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 2992,
            [0x259430, call::ENEMY_ATTACK57],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3000,
            [0x2594f0, call::ENEMY_ATTACK58],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3008,
            [0x2599f0, call::SELECT_PLAYER_ATTACK58],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3016,
            [0x259a50, call::SELECT_ENEMY_ATTACK58],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3024,
            [0x259ab0, call::SELECT_ENEMY_ATTACK59],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3032,
            [0x259b10, call::SLIDING_STRIKE],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3040,
            [0x259e80, call::SELECT_PLAYER_ATTACK59],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3048,
            [0x259f00, call::PLAYER_SPECIAL],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3056,
            [0x25a270, call::SELECT_RIKIMARU_SPECIAL],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3064,
            [0x25a2d0, call::PRONE_STRIKE],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3072,
            [0x25a3e0, call::SELECT_PRONE_STRIKE],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3080,
            [0x25a440, call::GUARD_BREAK_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3088,
            [0x25ab30, call::EVADE_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3096,
            [0x25b7e0, call::MOVE_PLAYER_ACTION],
        )?;
        self.put(data::PROFILES_ACTIONS + 3104, [0x25b890, call::VERSUS_IDLE])?;
        self.put(data::PROFILES_ACTIONS + 3112, [0x25bbf0, call::PLAYER_IDLE])?;
        self.put(
            data::PROFILES_ACTIONS + 3120,
            [0x25c110, call::RIKIMARU_GRAB_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3128,
            [0x25c740, call::RIKIMARU_HELD_ACTION],
        )?;
        self.put(data::PROFILES_ACTIONS + 3136, [0x25d1a0, call::FEIGN_DEATH])?;
        self.put(
            data::PROFILES_ACTIONS + 3144,
            [0x25d860, call::CEILING_CLING],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3152,
            [0x25e2d0, call::ACROSS_STEP_STEALTH],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3160,
            [0x25e980, call::UKEMI_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3168,
            [0x25eb90, call::UKEMI_ROLL_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3176,
            [0x25f490, call::SELECT_AYAME_COMBO],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3184,
            [0x25f4f0, call::SELECT_AYAME_SPECIAL],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3192,
            [0x25f550, call::AYAME_MIND_CONTROL],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3200,
            [0x25f5e0, call::AYAME_GRAB_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3208,
            [0x25f940, call::AYAME_HELD_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3216,
            [0x25fe00, call::AYAME_AIR_STEALTH],
        )?;
        self.put(data::PROFILES_ACTIONS + 3224, [0x2603d0, call::AYAME_WRATH])?;
        self.put(
            data::PROFILES_ACTIONS + 3232,
            [0x260ac0, call::AYAME_WRATH_VICTIM],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3240,
            [0x261280, call::SELECT_TESSHU_COMBO],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3248,
            [0x261310, call::TESSHU_CHARGE_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3256,
            [0x261ad0, call::TESSHU_ATTACK58],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3264,
            [0x261c80, call::TESSHU_ATTACK59],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3272,
            [0x261ce0, call::SELECT_TESSHU_SPECIAL],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3280,
            [0x261d40, call::TESSHU_ANIMAL_CALL],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3288,
            [0x261e50, call::ENRAGE_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3296,
            [0x262020, call::TESSHU_AIR_STEALTH],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3304,
            [0x262450, call::TESSHU_GRAB_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3312,
            [0x262640, call::TESSHU_HELD_ACTION],
        )?;
        self.put(data::PROFILES_ACTIONS + 3320, [0x262980, call::CORD_ATTACK])?;
        self.put(
            data::PROFILES_ACTIONS + 3328,
            [0x262b50, call::CAUGHT_BY_CORD],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3336,
            [0x296d00, call::RUN_INTO_LEAP],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3344,
            [0x296f60, call::PLAYER_FALL_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3352,
            [0x2970c0, call::STANDING_JUMP],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3360,
            [0x297210, call::RUNNING_JUMP],
        )?;
        self.put(data::PROFILES_ACTIONS + 3368, [0x297360, call::DOUBLE_JUMP])?;
        self.put(data::PROFILES_ACTIONS + 3376, [0x297410, call::BACK_JUMP])?;
        self.put(data::PROFILES_ACTIONS + 3384, [0x297530, call::FLIP_JUMP])?;
        self.put(
            data::PROFILES_ACTIONS + 3392,
            [0x298620, call::REAR_STEALTH],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3400,
            [0x298800, call::FRONT_STEALTH],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3408,
            [0x2989d0, call::LEFT_STEALTH],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3416,
            [0x298bd0, call::RIGHT_STEALTH],
        )?;
        self.put(data::PROFILES_ACTIONS + 3424, [0x298dd0, call::AIR_STEALTH])?;
        self.put(
            data::PROFILES_ACTIONS + 3432,
            [0x298f50, call::WALL_CLING_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3440,
            [0x29b040, call::WALL_JUMP_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3448,
            [0x29b0f0, call::WALL_JUMP_LEFT_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3456,
            [0x29b1c0, call::WALL_JUMP_RIGHT_ACTION],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3464,
            [0x29b290, call::WALL_JUMP_BACK_ACTION],
        )?;
        self.put(data::PROFILES_ACTIONS + 3472, [0x29b360, call::CROUCH_WALK])?;
        self.put(data::PROFILES_ACTIONS + 3480, [0x29b970, call::CROUCH_IDLE])?;
        self.put(
            data::PROFILES_ACTIONS + 3488,
            [0x29bd80, call::CROUCH_FORWARD],
        )?;
        self.put(data::PROFILES_ACTIONS + 3496, [0x29beb0, call::CROUCH_BACK])?;
        self.put(data::PROFILES_ACTIONS + 3504, [0x29c040, call::CROUCH_LEFT])?;
        self.put(
            data::PROFILES_ACTIONS + 3512,
            [0x29c1f0, call::CROUCH_RIGHT],
        )?;
        self.put(data::PROFILES_ACTIONS + 3520, [0x29c3a0, call::CROUCH_FLIP])?;
        self.put(
            data::PROFILES_ACTIONS + 3528,
            [0x29cb10, call::ENEMY_CROUCH_IDLE],
        )?;
        self.put(data::PROFILES_ACTIONS + 3536, [0x29cc20, call::HELD_BLOCK])?;
        self.put(
            data::PROFILES_ACTIONS + 3544,
            [0x29eb70, call::CRAWL_PASSAGE],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3552,
            [0x2a1fb0, call::JOINT_ATTACKER],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3560,
            [0x2a20d0, call::JOINT_JOINT_ATTACKER],
        )?;
        self.put(data::PROFILES_ACTIONS + 3568, [2761200, call::JOINT_VICTIM])?;
        self.put(
            data::PROFILES_ACTIONS + 3576,
            [0x2a22c0, call::JOINT_JOINT_ATTACKER_2],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3584,
            [0x2a23e0, call::JOINT_JOINT_ATTACKER_3],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3592,
            [0x2a2500, call::JOINT_JOINT_VICTIM],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3600,
            [0x2a25d0, call::JOINT_JOINT_ATTACKER_4],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3608,
            [0x2a26f0, call::JOINT_JOINT_ATTACKER_5],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3616,
            [0x2a2810, call::JOINT_JOINT_VICTIM_2],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3624,
            [0x2a28e0, call::JOINT_JOINT_ATTACKER_6],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3632,
            [0x2a2a00, call::JOINT_JOINT_ATTACKER_7],
        )?;
        self.put(
            data::PROFILES_ACTIONS + 3640,
            [0x2a2b20, call::JOINT_JOINT_VICTIM_3],
        )?;
        self.put(data::STORAGE, [data::RECORDS, 167936, data::ACTOR_TYPES])?;
        self.put(
            data::STORAGE + 12,
            [
                data::EQUIPMENT_ANIMATIONS,
                data::EQUIPMENT_BLENDS,
                data::ALTERNATE_EQUIPMENT_ANIMATIONS,
                data::ALTERNATE_EQUIPMENT_BLENDS,
            ],
        )?;
        self.put(
            data::STORAGE + 28,
            [data::RIKIMARU_ANIMATIONS, data::RIKIMARU_BLENDS],
        )?;
        self.put(
            data::STORAGE + 36,
            [
                data::RIKIMARU_ALTERNATE_ANIMATIONS,
                data::RIKIMARU_ALTERNATE_BLENDS,
            ],
        )?;
        self.put(
            data::STORAGE + 44,
            [data::AYAME_ANIMATIONS, data::AYAME_BLENDS],
        )?;
        self.put(
            data::STORAGE + 44 + 8,
            [
                data::AYAME_ALTERNATE_ANIMATIONS,
                data::AYAME_ALTERNATE_BLENDS,
            ],
        )?;
        self.put(
            data::STORAGE + 60,
            [data::TESSHU_ANIMATIONS, data::TESSHU_BLENDS],
        )?;
        self.put(
            data::STORAGE + 60 + 8,
            [
                data::TESSHU_ALTERNATE_ANIMATIONS,
                data::TESSHU_ALTERNATE_BLENDS,
            ],
        )?;
        self.put(
            data::STORAGE + 76,
            [
                data::BS10_TYPE94_ANIMATIONS,
                data::PROFILES_ACTIONS,
                3648 / 8,
            ],
        )?;
        Ok(())
    }
}
