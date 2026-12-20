use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn initialize_data(&mut self) -> Result<()> {
        self.ram.write(text::D_MEDIA, b"D:\\Media\\\0")?;
        self.ram
            .write(text::UNKNOWN_FALL_ZONE, b"Unknown fall zone\0")?;
        self.ram
            .write(text::INVALID_FALL_EVENT, b"Invalid fall event\0")?;
        self.ram.write(text::DEAD_M, b"DeadM\0")?;
        self.ram.write(text::NEGATE, b"NEGATE\0")?;
        self.ram
            .write(text::INVALID_AIRBORNE_ACTION, b"Invalid airborne action\0")?;
        self.ram.write(text::D_MEDIA_T_CON, b"D:\\Media\\t.con\0")?;
        self.ram.write(text::D_MEDIA_G_CON, b"D:\\Media\\g.con\0")?;
        self.ram
            .write(text::INVALID_MOVIE_COMMAND, b"Invalid movie command\0")?;
        self.ram.write(text::E_HT_T_MAN, b"EHtTMan\0")?;
        self.ram
            .write(text::INVALID_LEDGE_EVENT, b"Invalid ledge event\0")?;
        self.ram
            .write(text::INVALID_REVIVAL_EVENT, b"Invalid revival event\0")?;
        self.ram
            .write(text::INVALID_OBJECT_COMMAND, b"Invalid object command\0")?;
        self.ram.write(text::STG_BOH_BIN_1, b"\\STG\\BOH.BIN;1\0")?;
        self.ram
            .write(text::INVALID_TICK_COMMAND, b"Invalid tick command\0")?;
        self.ram
            .write(text::RFD_DAMAGE_EVENT, b"RFD damage event\0")?;
        self.ram
            .write(text::INVALID_ENEMY_TICK, b"Invalid enemy tick\0")?;
        self.ram.write(text::E_MNG, b"EMng\0")?;
        self.ram.write(
            text::STG_MODEL_GAMEOVER3_GAMEOVER3_BGM,
            b"stg_model\\gameover3\\gameover3.bgm\0",
        )?;
        self.ram.write(
            text::STG_MODEL_GAMEOVER3_SUSUKI_BGM,
            b"stg_model\\gameover3\\susuki.bgm\0",
        )?;
        self.ram
            .write(text::INVALID_FRAME_CALLBACK, b"Invalid frame callback\0")?;
        self.ram.write(text::D_DEFAULT_XBE, b"D:\\default.xbe\0")?;
        self.ram.write(
            text::MISSING_XBOX_WARNING_TEXTURE,
            b"Missing Xbox warning texture\0",
        )?;
        self.ram
            .write(text::INVALID_GAME_OPERATION, b"Invalid game operation\0")?;
        self.ram
            .write(text::INVALID_GAUGE_AWARD, b"Invalid gauge award\0")?;
        self.ram
            .write(text::INVALID_GRAPPLE_EVENT, b"Invalid grapple event\0")?;
        self.ram.write(
            text::INVALID_RFD_PLAYER_STARTUP,
            b"Invalid RFD player startup\0",
        )?;
        self.ram.write(
            text::INVALID_REVIVAL_CHARM_EVENT,
            b"Invalid revival charm event\0",
        )?;
        self.ram
            .write(text::INVALID_JOINT_SCENE, b"Invalid joint scene\0")?;
        self.ram.write(
            text::STG_MODEL_ITEMSELECT_ITEM_BGM,
            b"stg_model\\itemselect\\item.bgm\0",
        )?;
        self.ram
            .write(text::INVALID_CAMPAIGN_ACTION, b"Invalid campaign action\0")?;
        self.ram.write(
            text::MOVIE_TARGET_CREATION_FAILED,
            b"Movie target creation failed\0",
        )?;
        self.ram.write(text::ST05_PE, b"ST05PE\0")?;
        self.ram.write(
            text::STG_MODEL_MONZENBARAI_MONZEN_BGM,
            b"stg_model\\monzenbarai\\monzen.bgm\0",
        )?;
        self.ram.write(
            text::INVALID_REVOLVING_WALL_COMMAND,
            b"Invalid revolving wall command\0",
        )?;
        self.ram
            .write(text::INVALID_TRAPDOOR_EVENT, b"Invalid trapdoor event\0")?;
        self.ram
            .write(text::INVALID_DOOR_ACTION, b"Invalid door action\0")?;
        self.ram.write(
            text::INVALID_SCENE_TARGET_ACTION,
            b"Invalid scene target action\0",
        )?;
        self.ram.write(
            text::UNEXPECTED_ROOM_CALLBACK,
            b"Unexpected room callback\0",
        )?;
        self.ram.write(
            text::INVALID_RFD_ENEMY_STARTUP,
            b"Invalid RFD enemy startup\0",
        )?;
        self.ram
            .write(text::STR_0123456789ABCDEF, b"0123456789abcdef\0")?;
        self.ram.write(
            text::UNKNOWN_RFD_FORMAT_SPECIFIER,
            b"Unknown RFD format specifier\0",
        )?;
        self.ram.write(
            text::UNEXPECTED_WIDE_FORMAT_STRING,
            b"Unexpected wide format string\0",
        )?;
        self.ram.write(text::MCGALOAD, b"MCGALOAD\0")?;
        self.ram.write(text::MCGSAVE, b"MCGSAVE\0")?;
        self.ram.write(
            text::INVALID_SCENE_MODEL_REQUEST,
            b"Invalid scene model request\0",
        )?;
        self.ram.write(
            text::INVALID_SCENE_RELEASE_REQUEST,
            b"Invalid scene release request\0",
        )?;
        self.ram.write(text::D_D, b"%d / %d\0")?;
        self.ram
            .write(text::INVALID_SCENERY_COMMAND, b"Invalid scenery command\0")?;
        self.ram
            .write(text::INVALID_SKILL_DEMO, b"Invalid skill demo\0")?;
        self.ram.write(
            text::INVALID_STAGE_PLAYER_STEP,
            b"Invalid stage player step\0",
        )?;
        self.ram.write(
            text::INVALID_STAGE_STARTUP_CALLBACK,
            b"Invalid stage startup callback\0",
        )?;
        self.ram.write(
            text::INVALID_STEALTH_EVENT_LIST,
            b"Invalid stealth event list\0",
        )?;
        self.ram
            .write(text::INVALID_STEALTH_EFFECT, b"Invalid stealth effect\0")?;
        self.ram
            .write(text::INVALID_PLAYER_MOTION, b"Invalid player motion\0")?;
        self.ram
            .write(text::INVALID_STEALTH_NEEDLE, b"Invalid stealth needle\0")?;
        self.ram
            .write(text::INVALID_TRAP_EFFECT, b"Invalid trap effect\0")?;
        self.setup_actions()?;
        self.setup_air()?;
        self.setup_appearance()?;
        self.setup_areas()?;
        self.setup_banks()?;
        self.setup_banners()?;
        self.setup_camera()?;
        self.setup_console()?;
        self.setup_failure()?;
        self.setup_files()?;
        self.setup_grapple()?;
        self.setup_guard_effects()?;
        self.setup_gunfire()?;
        self.setup_impacts()?;
        self.setup_items()?;
        self.setup_pool()?;
        self.setup_profiles()?;
        self.setup_queue()?;
        self.setup_screen()?;
        self.setup_startup()?;
        self.setup_stride()?;
        self.setup_transitions()?;
        self.setup_wrath()?;
        Ok(())
    }
}
