use super::*;
impl<S: ReadAt> Session<'_, S> {
    pub(super) fn initialize_stride_events(&mut self) -> Result<()> {
        self.with_frame(256, |this, frame_base| {
            this.request(
                op::ComboTracks,
                [data::COMBO_TRACKS, data::CHAIN_WINDOWS, 0, 0],
            )?;
            let tracks = frame_base;
            this.put(tracks, [data::STRIDE_RECORDS, 34560])?;
            this.put(
                tracks + 8,
                [
                    data::BS00_EVENTS,
                    data::BS16_EVENTS,
                    data::BS17_EVENTS,
                    data::BS01_EVENTS,
                    data::BS02_EVENTS,
                    data::BS04_EVENTS,
                    data::BS05_EVENTS,
                    data::BS05_ALTERNATE_EVENTS,
                    data::BS03_EVENTS,
                    data::BS06_TYPE31_EVENTS,
                    data::BS18_TYPE32_EVENTS,
                    data::BS08_TYPE33_EVENTS,
                    data::BS08_TYPE34_EVENTS,
                    data::BS10_TYPE36_EVENTS,
                    data::BS11_TYPE37_EVENTS,
                    data::PL20_TYPE83_EVENTS,
                    data::PL01_TYPE84_EVENTS,
                    data::PL02_TYPE85_EVENTS,
                    data::BS13_TYPE39_EVENTS,
                    data::BS19_TYPE45_EVENTS,
                    data::BS21_TYPE104_EVENTS,
                    data::BS22_TYPE105_EVENTS,
                    data::EM00_TYPE46_EVENTS,
                    data::EM00_TYPE47_EVENTS,
                    data::EM00_TYPE48_EVENTS,
                    data::BS09_TYPE35_EVENTS,
                    data::EM02_TYPE53_EVENTS,
                    data::EM03_TYPE54_EVENTS,
                    data::EM04_TYPE55_EVENTS,
                    data::EM04_TYPE56_EVENTS,
                    data::EM05_TYPE57_EVENTS,
                    data::EM06_TYPE60_EVENTS,
                    data::EM08_TYPE62_EVENTS,
                    data::EM09_TYPE63_EVENTS,
                    data::EM10_TYPE64_EVENTS,
                    data::NPC07_TYPE10_EVENTS,
                    data::EM28_TYPE71_EVENTS,
                    data::EM18_TYPE73_EVENTS,
                    data::EM18_TYPE74_EVENTS,
                    data::EM18_TYPE75_EVENTS,
                    data::EM24_TYPE81_EVENTS,
                    data::EM29_TYPE108_EVENTS,
                    data::EM30_TYPE111_EVENTS,
                    data::NPC00_TYPE3_EVENTS,
                    data::NPC01_TYPE4_EVENTS,
                    data::NPC06_TYPE9_EVENTS,
                    data::RIKIMARU_FRAME_EVENTS,
                    data::AYAME_FRAME_EVENTS,
                    data::TESSHU_FRAME_EVENTS,
                ],
            )?;
            this.put(
                tracks + 204,
                [
                    data::BS03_ATTACK58_EVENTS,
                    data::BS03_CAPTURE_EVENTS,
                    data::EM15_PAIRED_EVENTS,
                    data::BS05_PAIRED_EVENTS,
                ],
            )?;
            this.put(
                tracks + 220,
                [
                    call::DAMAGE_SHOT_SUBJECT,
                    call::BS01_CAPTURE_HIT,
                    call::BS05_CAPTURE_HIT,
                    call::SHOOT_HELD_ACTOR,
                    call::EM04_CAPTURE_HIT,
                    call::EM12_GRAB_HIT,
                    call::DAMAGE_SCENE_PLAYER,
                ],
            )?;
            let value1 = this.actor_profile_storage()?;
            this.put(tracks + 248, value1)?;
            this.request(
                op::StrideEvents,
                [
                    data::STRIDE_SCRIPTS,
                    data::PROJECTILE_ACTIONS,
                    data::BOSS_WINDOWS,
                    tracks,
                ],
            )?;
            Ok(())
        })
    }

    pub(super) fn stride_run(
        &mut self,
        actor: u32,
        service: u32,
        argument: u32,
        mask: u32,
        blend: u32,
    ) -> Result<i32> {
        self.with_frame(512, |this, frame_base| {
            let id: u32 = this.ram.read::<u8>(actor + 915)? as u32;
            let world = frame_base;
            this.put(
                world,
                [
                    data::MODEL_RESOURCES,
                    data::MODEL_FILES,
                    call::IDLE_ACTOR,
                    call::FREE_MOVEMENT,
                    call::LOCKED_MOVEMENT,
                    call::ADVANCE_FORWARD_OFFSET,
                    call::STAND_BY_ACTION,
                    this.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                    this.ram.read::<u32>(data::DISPLAY_FLAGS)?,
                    data::ACTIVE_SKILLS,
                    if crate::arena::is_player(id as u8) {
                        this.ram.read::<u32>(data::PLAYER_CAMERAS + id * 4)?
                    } else {
                        0
                    },
                ],
            )?;
            let value1 = if (crate::arena::is_player(id as u8))
                && (this.ram.read::<u32>(data::CAMERA_CONTROLLERS + id * 4)? != 0)
            {
                this.camera_state(id as i32)?
            } else {
                0
            };
            this.put(world + 44, value1)?;
            this.zero_memory(world + 48, 316)?;
            this.put(world + 364, [0, data::PROJECTION])?;
            this.put(world + 372, 0f32)?;
            this.put(world + 376, 0u32)?;
            this.put(world + 380, [argument, mask, blend])?;
            this.put(
                world + 392,
                [
                    data::ACTIVE_CLOTH,
                    data::STAGE_EFFECT_FLAGS,
                    this.ram.read::<i16>(data::CURRENT_STAGE)? as u32,
                    this.ram.read::<u32>(data::MISSION_FLAGS)?,
                ],
            )?;
            this.put(world + 408, this.ram.read::<i32>(data::ENEMY_MODE)?)?;
            let value2 = this.online_session_active()?;
            this.put(world + 412, value2)?;
            this.zero_memory(world + 416, 24)?;
            this.zero_memory(world + 440, 4)?;
            this.zero_memory(world + 444, 4)?;
            this.zero_memory(world + 448, 4)?;
            this.zero_memory(world + 452, 4)?;
            this.memcpy(world + 48, data::STRIDE_SCRIPTS, 316)?;
            let mut resume: u32 = 0;
            let mut success: u32 = 0;
            loop {
                resume = this.request(service, [actor, world, resume, success])?;
                'switch: {
                    match resume {
                        0 | 1 => {
                            return Ok(resume as i32);
                        }
                        141 | 2 => {
                            this.play_frame_events(actor, this.ram.read::<u32>(world + 364)?)?;
                        }
                        3 => {
                            success = this.try_running_grab(actor, 0)? as u32;
                        }
                        4 => {
                            success = (this.try_running_grab(
                                actor,
                                (this.ram.read::<u32>(actor + 1196)? & 0x30000) as i32,
                            )?) as u32;
                        }
                        5 => {
                            success = this.try_jump_attack(actor)? as u32;
                        }
                        6 => {
                            success = (this.try_wall_cling(
                                actor,
                                0,
                                this.ram.read::<f32>(actor + 288 + 4)?,
                            )?) as u32;
                        }
                        7 => {
                            success = this.use_actor_item(actor)? as u32;
                        }
                        8 => {
                            success = u32::from(this.try_air_stealth_attack(actor)? != 0);
                        }
                        9 => {
                            success = this.try_drag_body(actor, 0)? as u32;
                        }
                        10 => {
                            let value3 = this.check_stage_alignment(actor)? as u32;
                            this.put(world + 376, value3)?;
                        }
                        11 => {
                            success = (this.try_wall_cling(
                                actor,
                                1,
                                this.ram.read::<f32>(world + 372)?,
                            )?) as u32;
                        }
                        12 => {
                            success = this.try_grab_actor(actor)? as u32;
                        }
                        13 => {
                            success = this.use_enemy_item(actor)? as u32;
                        }
                        14 | 26 => {
                            let foot = frame_base + 456;

                            this.joint_position(
                                foot,
                                actor + 160,
                                if resume == 14 { 24 } else { 29 },
                            )?;
                            this.create_stage_ripple(foot)?;
                            break 'switch;
                        }
                        27 => {
                            this.play_actor_voice(
                                actor,
                                this.ram.read::<u32>(world + 380)? as i32,
                            )?;
                        }
                        28 => {
                            this.play_actor_sound(
                                this.ram.read::<u32>(world + 380)? as u16,
                                actor,
                            )?;
                        }
                        89 => {
                            if this.ram.read::<u32>(world + 380)? == 2 {
                                this.create_hadou_pulse(actor, 30.)?;
                            } else {
                                if this.ram.read::<u32>(world + 380)? == 1 {
                                    this.create_em23_hadou(actor)?;
                                } else {
                                    this.create_em10_hadou(actor)?;
                                }
                            }
                            if this.ram.read::<u32>(world + 380)? != 1 {
                                this.play_actor_sound(3880, actor)?;
                            }
                        }
                        90 => {
                            this.play_actor_voice(actor, 16)?;
                        }
                        91 => {
                            this.play_actor_voice(actor, 8)?;
                        }
                        94 => {
                            this.play_actor_voice(actor, 24)?;
                            this.play_actor_sound(3420, actor)?;
                            this.create_k_warp(actor + 160)?;
                        }
                        146 => {
                            this.create_nak_spark(actor + 160)?;
                        }
                        147 => {
                            this.create_wire_effect(actor + 600, actor + 744, actor + 160)?;
                        }
                        148 => {
                            this.create_gun_fire(
                                this.ram.read::<u32>(actor + 1760)? + 160,
                                world + 440,
                            )?;
                            this.shake_camera(-1, 1, 0, actor + 600)?;
                        }
                        151 => {
                            this.create_cut_effect(
                                actor,
                                actor + 160,
                                this.ram.read::<i16>(actor + 764)? as u16,
                                world + 440,
                                2,
                            )?;
                            this.play_actor_sound(1, actor)?;
                        }
                        152 => {
                            this.create_large_guard_blast(actor)?;
                        }
                        153 => {
                            this.create_guard_blast(actor)?;
                            return Ok(0);
                        }
                        154 => {
                            this.create_cut_effect(
                                this.ram.read::<u32>(actor + 1160)?,
                                this.ram.read::<u32>(actor + 1160)? + 160,
                                10,
                                world + 440,
                                0,
                            )?;
                            this.play_actor_sound(3, actor)?;
                        }
                        167 => {
                            success = this.try_wall_kick(actor)? as u32;
                        }
                        168 => {
                            this.record_noise(actor + 272, 4000000.)?;
                        }
                        169 => {
                            this.create_cut_effect(actor, actor + 160, 9, world + 440, 2)?;
                            this.play_actor_sound(1, actor)?;
                        }
                        165 => {
                            this.create_charge(id as i32)?;
                        }
                        170 => {
                            this.launch_weapon_wave(actor, 4)?;
                        }
                        166 => {
                            this.release_charge(id as i32)?;
                        }
                        164 => {
                            this.create_cut_effect(
                                this.ram.read::<u32>(actor + 1268)?,
                                this.ram.read::<u32>(actor + 1268)? + 160,
                                10,
                                world + 440,
                                0,
                            )?;
                        }
                        162 => {
                            this.fire_em11_shot(actor, 10)?;
                        }
                        163 => {
                            this.fire_em25_shot(actor, 4)?;
                        }
                        159 => {
                            this.fire_em08_shot(actor, 15)?;
                            this.fire_em08_shot(actor, 19)?;
                        }
                        160 => {
                            this.play_item_sound(actor, 7, 2, 18)?;
                        }
                        161 => {
                            this.create_cut_effect(
                                this.ram.read::<u32>(actor + 1160)?,
                                this.ram.read::<u32>(actor + 1160)? + 160,
                                10,
                                world + 440,
                                0,
                            )?;
                        }
                        155 => {
                            this.play_actor_voice(actor, 4)?;
                        }
                        156 => {
                            this.play_actor_voice(actor, 15)?;
                            this.play_actor_sound(65, actor)?;
                        }
                        157 => {
                            this.apply_timed_effect(
                                actor,
                                this.ram.read::<u32>(world + 380)? as i16,
                                0,
                                1,
                                this.ram.read::<u32>(actor + 920)?,
                            )?;
                        }
                        158 => {
                            this.create_cut_effect(
                                this.ram.read::<u32>(actor + 1160)?,
                                this.ram.read::<u32>(actor + 1160)? + 160,
                                4,
                                world + 440,
                                0,
                            )?;
                        }
                        150 => {
                            this.draw_screen_quad(0xffffff, 0xff808080, 1, 1)?;
                        }
                        149 => {
                            this.fire_blank(actor)?;
                        }
                        145 => {
                            this.play_actor_voice(
                                this.ram.read::<u32>(actor + 1160)?,
                                this.ram.read::<u32>(world + 380)? as i32,
                            )?;
                        }
                        143 => {
                            this.play_frame_events(
                                this.ram.read::<u32>(actor + 1760)?,
                                this.ram.read::<u32>(
                                    this.ram.read::<u32>(
                                        this.ram.read::<u32>(
                                            this.ram.read::<u32>(actor + 1760)? + 816,
                                        )? + 32,
                                    )? + 60,
                                )?,
                            )?;
                        }
                        144 => {
                            let victim: u32 = this.ram.read::<u32>(actor + 1160)?;
                            let direction = frame_base + 472;
                            this.put(direction, [0f32, 0., 1., 1.])?;
                            this.create_cut_effect(victim, victim + 160, 16, direction, 2)?;
                            this.create_cut_effect(victim, victim + 160, 16, world + 440, 2)?;
                            break 'switch;
                        }
                        142 => {
                            this.create_arm_spark(
                                actor + 160,
                                this.ram.read::<u32>(actor + 1160)? + 160,
                            )?;
                        }
                        138 => {
                            this.shake_camera(
                                -1,
                                this.ram.read::<u32>(world + 380)? as i32,
                                0,
                                actor + 600,
                            )?;
                        }
                        139 => {
                            this.vibrate(3, this.ram.read::<u32>(world + 380)? as i32, 1, 60, 5)?;
                        }
                        140 => {
                            this.vibrate(3, this.ram.read::<u32>(world + 380)? as i32, 1, 110, 15)?;
                        }
                        136 => {
                            this.create_bo_blood(actor + 160)?;
                            this.play_actor_sound(1, actor)?;
                        }
                        137 => {
                            this.create_blood_pulse(actor)?;
                        }
                        132 => {
                            this.create_gatotu(actor, id as i32)?;
                        }
                        133 => {
                            this.release_gatotu(id as i32)?;
                        }
                        134 => {
                            this.register_actor(actor + 952)?;
                        }
                        135 => {
                            this.unregister_actor(actor + 952)?;
                        }
                        129 => {
                            this.start_arrow_fire(actor + 160, 3., 1)?;
                        }
                        130 => {
                            let value4 = this.spawn_item(
                                actor,
                                this.ram.read::<u32>(world + 380)? as i32,
                                0,
                            )?;
                            this.put(actor + 804, value4)?;
                        }
                        131 => {
                            this.place_world_item(this.ram.read::<u32>(actor + 804)?, world + 440)?;
                        }
                        124 => {
                            this.spawn_material_effect(actor, actor + 32)?;
                        }
                        125 => {
                            this.create_colored_dust(world + 440, 0x303030)?;
                        }
                        126 => {
                            this.spawn_material_effect(actor, actor + 32)?;
                            this.shake_camera(-1, 2, 0, actor + 600)?;
                        }
                        127 => {
                            this.vibrate(4, this.ram.read::<u8>(actor + 915)? as i32, 1, 100, 3)?;
                        }
                        120 => {
                            this.create_hit_spark(world + 440)?;
                        }
                        121 => {
                            this.fire_bs04_shot(actor, 15)?;
                            this.fire_bs04_shot(actor, 19)?;
                        }
                        122 => {
                            let value5 = this.create_kim_to(actor + 160)?;
                            this.put(actor + 1388, value5)?;
                        }
                        118 => {
                            let value6 = this.spawn_item(actor, 2, 6)?;
                            this.put(actor + 804, value6)?;
                        }
                        119 => {
                            this.play_actor_sound(25, actor)?;
                            this.play_actor_sound(53, actor)?;
                            this.release_held_item(this.ram.read::<u32>(actor + 804)?)?;
                        }
                        110 => {
                            this.create_quake_pulse(actor)?;
                        }
                        111..=113 => {
                            this.create_curving_rocks(
                                actor,
                                f32::from_bits(this.ram.read::<u32>(world + 380)?),
                            )?;
                        }
                        114 => {
                            this.request(op::StartWave, [actor + 32, 0, 0, 0])?;
                            this.shake_camera(-1, 2, 0, actor + 32)?;
                        }
                        115 => {
                            let value7 = this.create_poison(
                                actor + 160,
                                this.ram.read::<u32>(world + 380)? as i32,
                            )?;
                            this.put(actor + 1388, value7)?;
                            this.play_actor_sound(3459, actor)?;
                        }
                        116 => {
                            this.launch_poison(actor)?;
                        }
                        106 => {
                            this.play_actor_sound(3434, actor)?;
                            this.play_actor_sound(3420, actor)?;
                            this.create_k_warp(actor + 160)?;
                        }
                        107 => {
                            this.cast_bs00_spell(
                                actor,
                                0,
                                f32::from_bits(this.ram.read::<u32>(world + 380)?),
                            )?;
                        }
                        108 => {
                            this.cast_bs00_spell(actor, 2, this.ram.read::<f32>(actor + 288 + 4)?)?;
                            this.play_actor_sound(3431, actor)?;
                        }
                        109 => {
                            this.cast_bs00_spell(actor, 1, this.ram.read::<f32>(actor + 288 + 4)?)?;
                            this.create_magic_spark(actor + 160)?;
                            this.create_thunder_ring(actor)?;
                            this.play_actor_sound(3433, actor)?;
                            this.play_actor_sound(75, actor)?;
                        }
                        96 => {
                            this.callback(this.ram.read::<u32>(actor + 1760)?, actor)?;
                        }
                        98 => {
                            this.clip_actor_step(actor, actor + 1760, world + 440)?;
                        }
                        99 => {
                            this.correct_actor_ceiling(actor, actor + 272, 1)?;
                        }
                        100 | 101 => {
                            this.launch_charm(
                                actor,
                                2,
                                world + 440,
                                this.ram.read::<u32>(world + 384)?,
                            )?;
                        }
                        102..=104 => {
                            this.shoot_charm(
                                actor,
                                0,
                                f32::from_bits(this.ram.read::<u32>(world + 380)?),
                            )?;
                        }
                        105 => {
                            this.shoot_charm(
                                actor,
                                1,
                                f32::from_bits(this.ram.read::<u32>(world + 380)?),
                            )?;
                        }
                        95 => {
                            this.play_actor_sound(3379, actor)?;
                            this.play_actor_sound(3421, actor)?;
                        }
                        93 => {
                            this.play_actor_sound(3420, actor)?;
                            this.create_k_warp(actor + 160)?;
                            this.create_charm_counter(actor)?;
                        }
                        92 => {
                            let direction_2 = frame_base + 488;
                            this.put(direction_2, [0f32, 0., 1., 0.])?;
                            this.create_cut_effect(actor, actor + 160, 10, direction_2, 1)?;
                            this.play_actor_sound(1, actor)?;
                            this.play_actor_voice(actor, 12)?;
                            break 'switch;
                        }
                        15 => {
                            success = this.check_stage_zone(actor)? as u32;
                        }
                        16 => {
                            this.change_camera_mode(
                                0,
                                0,
                                0,
                                actor + 272,
                                this.ram.read::<f32>(world + 372)?,
                                1,
                            )?;
                        }
                        17 => {
                            this.refresh_player_camera(id as i16)?;
                        }
                        18 => {
                            this.play_item_alert(actor, id as i16)?;
                        }
                        19 => {
                            this.play_actor_voice(this.ram.read::<u32>(actor + 1792)?, 20)?;
                        }
                        20 => {
                            success = this.in_stage_box(actor)? as u32;
                        }
                        21 => {
                            this.play_actor_sound(40, actor)?;
                        }
                        22 => {
                            this.start_item_explosion(actor, actor + 1744)?;
                        }
                        23 => {
                            this.play_actor_voice(actor, 11)?;
                        }
                        24 => {
                            this.detach_actor(actor)?;
                        }
                        128 | 25 => {
                            this.play_actor_voice(actor, 12)?;
                        }
                        29 => {
                            this.draw_aim_marker(1, 1, id as i32)?;
                            return Ok(0);
                        }
                        66 => {
                            let value8 = this.allocate_weapon_effect(
                                (this.ram.read::<u32>(world + 380)? >> 16) as i32,
                                this.ram.read::<u32>(world + 380)? as u16,
                                actor + 160,
                                actor,
                            )?;
                            this.put(actor + 1820, value8)?;
                        }
                        67 => {
                            let value9 =
                                this.replace_attachment(18, 4, this.ram.read::<u32>(actor + 876)?)?;
                            this.put(actor + 876, value9)?;
                        }
                        68 => {
                            this.unregister_actor(this.ram.read::<u32>(world + 380)?)?;
                        }
                        69 => {
                            this.create_gun_hit(world + 440)?;
                        }
                        70 => {
                            this.create_kekkai_contact(actor)?;
                        }
                        71 => {
                            this.create_sinm(actor + 600)?;
                            this.play_actor_sound(51, actor)?;
                        }
                        72 => {
                            this.create_violet_sinm(actor + 600)?;
                        }
                        73 => {
                            this.attach_sinm(
                                actor + 600,
                                actor + 160,
                                this.ram.read::<i16>(actor + 904)? as i32,
                                actor + 896,
                            )?;
                        }
                        74 => {
                            this.attach_gold_sinm(
                                actor + 600,
                                actor + 160,
                                this.ram.read::<i16>(actor + 1242)? as i32,
                                actor + 1236,
                            )?;
                        }
                        75 => {
                            this.play_actor_sound(51, actor)?;
                        }
                        76 => {
                            this.spawn_change_effect(
                                actor + 272,
                                this.ram.read::<u32>(world + 380)? as i32,
                            )?;
                        }
                        77 => {
                            this.start_timed_flash(4, 10)?;
                        }
                        78 => {
                            this.set_actor_appearance(
                                actor + 160,
                                this.ram.read::<u32>(world + 380)? as i32,
                            )?;
                        }
                        80 => {
                            let value10 = this.replace_attachment(
                                this.ram.read::<u32>(world + 380)? as i32,
                                5,
                                this.ram.read::<u32>(actor + 876)?,
                            )?;
                            this.put(actor + 876, value10)?;
                        }
                        81 => {
                            this.apply_timed_effect(actor, 17, 120, 2, 0)?;
                        }
                        82 => {
                            this.callback(this.ram.read::<u32>(actor + 780)?, actor)?;
                            return Ok(0);
                        }
                        87 => {
                            this.shake_camera(-1, 2, 0, actor + 600)?;
                            this.play_actor_sound(8, actor)?;
                        }
                        88 => {
                            this.reattach_actor(actor)?;
                        }
                        86 => {
                            this.vibrate(4, this.ram.read::<u8>(actor + 915)? as i32, 1, 100, 30)?;
                            this.shake_camera(-1, 1, 0, actor + 272)?;
                            this.play_actor_sound(8, actor)?;
                            this.play_actor_voice(actor, 10)?;
                        }
                        84 => {
                            this.shake_camera(-1, 1, 0, actor + 600)?;
                        }
                        85 => {
                            this.shake_camera(-1, 1, 0, actor + 272)?;
                            this.vibrate(4, this.ram.read::<u8>(actor + 915)? as i32, 1, 100, 30)?;
                        }
                        83 => {
                            this.create_magic_guard(actor + 160, world + 440, 80.)?;
                        }
                        79 => {
                            this.create_karyu_contact(actor)?;
                            this.shake_camera(-1, 1, 0, actor + 600)?;
                        }
                        30 => {
                            this.play_actor_voice(actor, 8)?;
                            this.play_hit_effects(actor, this.ram.read::<u32>(actor + 1760)?, 0)?;
                        }
                        31 => {
                            this.shake_camera(-1, 1, 0, actor + 272)?;
                            return Ok(0);
                        }
                        32 => {
                            this.callback(this.ram.read::<u32>(actor + 1800)?, actor)?;
                            return Ok(0);
                        }
                        35 => {
                            this.vibrate_attacker(this.ram.read::<u32>(actor + 1760)?)?;
                        }
                        37 => {
                            this.try_lose_items(actor)?;
                        }
                        38 => {
                            this.try_lose_items(actor)?;
                            return Ok(0);
                        }
                        39 => {
                            this.apply_timed_effect(
                                actor,
                                20,
                                0,
                                2,
                                this.ram.read::<u32>(actor + 1168)?,
                            )?;
                        }
                        40 => {
                            let value11 =
                                (if this.actor_effect(actor)? != 0 { 1 } else { 0 }) as u32;
                            this.display_actor_health(
                                actor,
                                this.ram.read::<u32>(actor + 1168)?,
                                1,
                                value11,
                            )?;
                        }
                        41 => {
                            this.record_noise(actor + 600, 6250000.)?;
                        }
                        42 => {
                            if this.ram.read::<i32>(world + 424)? >= 0 {
                                this.play_actor_voice(actor, this.ram.read::<i32>(world + 424)?)?;
                            }
                            this.play_hit_effects(
                                actor,
                                this.ram.read::<u32>(world + 416)?,
                                this.ram.read::<i32>(world + 428)?,
                            )?;
                        }
                        43 => {
                            this.update_attacker_effect(actor, this.ram.read::<u32>(world + 416)?)?;
                        }
                        47 => {
                            this.start_arrow_fire(actor + 160, 3., 0)?;
                        }
                        51 => {
                            this.start_timed_flash(1, 1)?;
                            return Ok(0);
                        }
                        52 => {
                            this.shake_camera(-1, 1, 0, actor + 272)?;
                        }
                        53 => {
                            this.create_wire_effect(world + 440, actor + 744, actor + 160)?;
                            return Ok(0);
                        }
                        55 => {
                            this.play_hit_effects(actor, this.ram.read::<u32>(actor + 1760)?, 1)?;
                        }
                        56 => {
                            this.update_attacker_effect(
                                actor,
                                this.ram.read::<u32>(actor + 1760)?,
                            )?;
                            this.vibrate_attacker(this.ram.read::<u32>(actor + 1760)?)?;
                        }
                        57 => {
                            let value12 =
                                (if this.actor_effect(actor)? != 0 { 1 } else { 0 }) as u32;
                            this.display_actor_health(
                                actor,
                                this.ram.read::<u32>(actor + 1168)?,
                                0,
                                value12,
                            )?;
                        }
                        58 => {
                            let value13 =
                                (if this.actor_effect(actor)? != 0 { 1 } else { 0 }) as u32;
                            this.display_actor_health(actor, 0, 0, value13)?;
                            this.drop_attached_bait(actor + 160)?;
                            this.create_death_aura(actor + 160)?;
                        }
                        59 => {
                            this.step_defeat(actor)?;
                            return Ok(0);
                        }
                        60 => {
                            this.lower_gauge(-1, 0)?;
                        }
                        61 => {
                            this.start_death_effect(world + 440)?;
                        }
                        62 => {
                            this.register_actor(this.ram.read::<u32>(world + 380)?)?;
                        }
                        63 => {
                            this.create_vanish(actor + 160)?;
                            this.play_actor_sound(3465, actor)?;
                        }
                        65 => {
                            let value14 =
                                (if this.actor_effect(actor)? != 0 { 1 } else { 0 }) as u32;
                            this.display_actor_health(actor, 0, 0, value14)?;
                            this.create_death_aura(actor + 160)?;
                        }
                        _ => {
                            return Err(this.failure(text::INVALID_PLAYER_MOTION, resume));
                        }
                    }
                }
            }
        })
    }

    pub(super) fn drag_body_action(&mut self, actor: u32) -> Result<()> {
        let work: u32 = self.ram.read::<u32>(data::SPRITE_BUFFER)?;
        self.stride_run(actor, op::DragBody, work + 1656, 0, 0)?;
        Ok(())
    }

    pub(super) fn dragged_body_action(&mut self, body: u32) -> Result<()> {
        let value1 = self.enemy_layer_map()?;
        let value2 = self.fall_map()?;
        self.stride_run(
            body,
            op::DraggedBody,
            data::MODEL_VIEW_TRANSFORM,
            value1,
            value2,
        )?;
        Ok(())
    }

    pub(super) fn held(&mut self, actor: u32, service: u32, context: u32) -> Result<()> {
        self.with_frame(160, |this, frame_base| {
            let damage = frame_base;
            this.init_damage_scene(damage)?;
            let health = frame_base + 104;
            this.init_native_health_queue(health)?;
            this.stride_run(actor, service, context, damage, health)?;
            Ok(())
        })
    }

    pub(super) fn rikimaru_held_action(&mut self, actor: u32) -> Result<()> {
        self.with_frame(16, |this, frame_base| {
            let context = frame_base;
            this.put(context, call::STEP_THROWN_ACTOR)?;
            let value1 = this.in_stage9_final_phase(actor)?;
            this.put(context + 4, value1)?;
            this.put(context + 8, this.ram.read::<u32>(data::INPUT_CODES)?)?;
            this.put(
                context + 12,
                [
                    this.ram.read::<u16>(data::MISSION_STATS + 18)?,
                    this.ram.read::<u16>(data::MISSION_STATS + 46)?,
                ],
            )?;
            this.held(actor, op::RikimaruHeld, context)?;
            Ok(())
        })
    }

    pub(super) fn select_armed_hold(&mut self, actor: u32, action: u32) -> Result<()> {
        self.request(
            op::SelectArmedHold,
            [actor, action, call::STANDARD_ENEMY_HELD, 0],
        )?;
        self.callback(self.ram.read::<u32>(actor + 780)?, actor)?;
        Ok(())
    }

    pub(super) fn step_defeat(&mut self, actor: u32) -> Result<()> {
        self.with_frame(48, |this, frame_base| {
            let factory = frame_base;
            this.init_native_item_factory(factory)?;
            this.stride_run(
                actor,
                op::StepDefeat,
                factory,
                data::PLAYER_ACTORS,
                this.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000,
            )?;
            Ok(())
        })
    }

    pub(super) fn guard_hit_action(&mut self, actor: u32) -> Result<()> {
        self.with_frame(48, |this, frame_base| {
            let queue = frame_base;
            this.init_native_health_queue(queue)?;
            this.stride_run(actor, op::GuardHit, 0, queue, 0)?;
            Ok(())
        })
    }

    pub(super) fn cast_action(&mut self, actor: u32, kind: u32) -> Result<()> {
        self.stride_run(
            actor,
            op::HadouAction,
            kind,
            call::TURN_ATTACK_NEGATIVE,
            call::TURN_ATTACK_POSITIVE,
        )?;
        Ok(())
    }

    pub(super) fn wrath_action(&mut self, actor: u32, service: u32) -> Result<()> {
        self.with_frame(176, |this, frame_base| {
            let damage = frame_base;
            this.init_damage_scene(damage)?;
            this.put(damage + 96, 16u32)?;
            let queue = frame_base + 104;
            this.init_native_health_queue(queue)?;
            let args = frame_base + 152;
            let value1 = this.wrath_callbacks()?;
            this.put(
                args,
                [
                    value1,
                    this.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000,
                    this.ram.read::<u32>(data::SOUND_GROUPS)?,
                ],
            )?;
            this.stride_run(actor, service, args, damage, queue)?;
            Ok(())
        })
    }

    pub(super) fn fire_breath_action(&mut self, actor: u32) -> Result<()> {
        if self.stride_run(
            actor,
            op::FireBreathAction,
            3190,
            self.ram.read::<u32>(data::FIRE_BREATHS)?,
            0,
        )? != 0
        {
            self.emit_fire_pulse(actor)?;
        }
        Ok(())
    }

    pub(super) fn turn_toward_target(&mut self, actor: u32) -> Result<()> {
        self.request(
            op::TurnToward,
            [
                actor,
                self.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                0,
                0,
            ],
        )?;
        Ok(())
    }

    pub(super) fn cancel_weapon_effect(&mut self, data: u32) -> Result<()> {
        if self.request(op::CancelWeapon, [data, 0, 0, 0])? != 0 {
            self.unregister_actor(data)?;
        }
        Ok(())
    }

    pub(super) fn restore_weapon(&mut self, data: u32, profile: u32) -> Result<()> {
        let change: u32 = self.request(
            op::RestoreBow,
            [
                data,
                self.ram.read::<u32>(data::STAGE_SIGNALS)? & 1,
                profile,
                0,
            ],
        )?;
        if change != 0 {
            let actor: u32 = self.ram.read::<u32>(data + 32)?;
            let value1 = self.replace_attachment(
                (change.wrapping_sub(1)) as i32,
                5,
                self.ram.read::<u32>(actor + 876)?,
            )?;
            self.put(actor + 876, value1)?;
            self.request(op::RestoredBow, [data, actor, profile, 0])?;
        }
        Ok(())
    }

    pub(super) fn throw_item(
        &mut self,
        actor: u32,
        item: i32,
        stance: u32,
        action: u32,
        context: u32,
    ) -> Result<()> {
        self.with_frame(112, |this, frame_base| {
            let id: u32 = this.ram.read::<u8>(actor + 915)? as u32;
            let actions = frame_base;
            this.init_native_item_factory(actions)?;
            this.put(
                actions + 48,
                [
                    call::TURN_AIM_NEGATIVE,
                    call::TURN_AIM_POSITIVE,
                    data::PROJECTILE_ACTIONS,
                ],
            )?;
            let value1 = if this.mission_loaded()? {
                this.ram
                    .read::<u32>(this.ram.read::<u32>(data::MISSION)? + 60)?
            } else {
                0
            };
            this.put(
                actions + 60,
                [
                    value1,
                    if crate::arena::is_player(id as u8) {
                        this.ram.read::<u32>(data::CAMERA_CONTROLLERS + id * 4)?
                    } else {
                        0
                    },
                ],
            )?;
            this.put(actions + 68, [call::FIRE_DART, call::FIRE_LOW_DART])?;
            this.put(actions + 76, [call::FIRE_ARROW, call::FIRE_LOW_ARROW])?;
            this.put(
                actions + 84,
                [
                    call::RESTORE_BOW_EQUIPMENT,
                    stance,
                    call::UPDATE_SPREAD_GROUP,
                    call::UPDATE_RANGED_SHOT,
                    data::RIKIMARU_ANIMATIONS,
                ],
            )?;
            this.stride_run(actor, action, context, item as u32, actions)?;
            Ok(())
        })
    }

    pub(super) fn change_equipment_action(&mut self, actor: u32) -> Result<()> {
        self.with_frame(128, |this, frame_base| {
            let loadout = frame_base;
            this.put(
                loadout,
                [
                    data::RIKIMARU_ANIMATIONS,
                    data::RIKIMARU_ALTERNATE_ANIMATIONS,
                ],
            )?;
            this.put(
                loadout + 8,
                [data::AYAME_ANIMATIONS, data::AYAME_ALTERNATE_ANIMATIONS],
            )?;
            this.put(
                loadout + 16,
                [data::TESSHU_ANIMATIONS, data::TESSHU_ALTERNATE_ANIMATIONS],
            )?;
            this.put(
                loadout + 24,
                [data::RIKIMARU_BLENDS, data::RIKIMARU_ALTERNATE_BLENDS],
            )?;
            this.put(
                loadout + 32,
                [data::AYAME_BLENDS, data::AYAME_ALTERNATE_BLENDS],
            )?;
            this.put(
                loadout + 40,
                [data::TESSHU_BLENDS, data::TESSHU_ALTERNATE_BLENDS],
            )?;
            this.put(
                loadout + 48,
                [
                    data::EQUIPMENT_ANIMATIONS,
                    data::ALTERNATE_EQUIPMENT_ANIMATIONS,
                ],
            )?;
            this.put(
                loadout + 56,
                [data::EQUIPMENT_BLENDS, data::ALTERNATE_EQUIPMENT_BLENDS],
            )?;
            this.put(
                loadout + 64,
                [call::SWITCH_EQUIPMENT_SET, call::SWAP_EQUIPMENT_MODEL],
            )?;
            this.put(loadout + 72, [call::USE_BOW, call::USE_LOW_BOW])?;
            this.init_native_health_queue(loadout + 80)?;
            this.stride_run(actor, op::ChangeEquipment, 0, loadout, 0)?;
            Ok(())
        })
    }

    pub(super) fn consume_item(&mut self, actor: u32, item: i32) -> Result<()> {
        self.with_frame(48, |this, frame_base| {
            let queue = frame_base;
            this.init_native_health_queue(queue)?;
            this.throw_item(actor, item, 0, op::UseRecovery, queue)?;
            Ok(())
        })
    }

    pub(super) fn read_actor_input(&mut self, actor: u32, _arg1: i32) -> Result<i32> {
        self.stride_run(
            actor,
            op::DigitalCommand,
            self.ram.read::<u32>(data::HELD_BUTTONS)?,
            self.ram.read::<u32>(data::RECENT_BUTTONS)?,
            0,
        )
    }

    pub(super) fn read_direction_input(&mut self, actor: u32, player: i32) -> Result<i32> {
        self.stride_run(
            actor,
            op::DirectionCommand,
            (self
                .ram
                .read::<f32>(data::STICK_HEADING + (player as u32) * 4)?)
            .to_bits(),
            self.ram.read::<u32>(data::CONTROL_LOCKS)?,
            0,
        )
    }

    pub(super) fn reset_action_state(&mut self, actor: u32) -> Result<()> {
        self.stride_run(actor, op::ResetAction, 0, 0, 0)?;
        Ok(())
    }

    pub(super) fn crawl_passage(&mut self, actor: u32) -> Result<()> {
        self.with_frame(48, |this, frame_base| {
            let scene = frame_base;
            this.put(
                scene,
                [call::UPDATE_PASSAGE_PLAYER, call::REDRAW_PASSAGE_PLAYER],
            )?;
            this.put(
                scene + 8,
                [call::UPDATE_STAGE_PLAYER, call::REDRAW_STAGE_PLAYER],
            )?;
            this.put(
                scene + 16,
                [data::HEALTH_BEFORE_CHANGE, data::HEALTH_AFTER_CHANGE],
            )?;
            this.put(
                scene + 24,
                [
                    this.ram.read::<u16>(data::STAGE_ACTORS + 666)? as i32,
                    this.ram.read::<i16>(data::CURRENT_STAGE)? as i32,
                ],
            )?;
            this.put(
                scene + 32,
                this.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000,
            )?;
            this.stride_run(actor, op::Crawl, scene, 0, 0)?;
            Ok(())
        })
    }

    pub(super) fn cover(&mut self, actor: u32, service: u32, check: i32) -> Result<i32> {
        self.with_frame(48, |this, frame_base| {
            let work: u32 = this.ram.read::<u32>(data::SPRITE_BUFFER)?;
            let world = frame_base;
            this.zero_memory(world, 4)?;
            this.zero_memory(world + 4, 4)?;
            this.zero_memory(world + 8, 4)?;
            this.zero_memory(world + 12, 4)?;
            this.put(
                world + 16,
                [0, this.ram.read::<i16>(data::CURRENT_STAGE)? as i32],
            )?;
            this.put(
                world + 24,
                this.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
            )?;
            this.put(
                world + 28,
                this.ram.read::<u16>(data::STAGE_ACTORS + 666)? as i32,
            )?;
            this.put(world + 32, work + 1656)?;
            this.put(world + 36, this.ram.read::<f32>(data::HEIGHT_MAP_SPACING)?)?;
            let value1 = this.query_stage_box(actor, world)?;
            this.put(world + 16, value1)?;
            Ok((this.request(service, [actor, world, check as u32, 0])?) as i32)
        })
    }

    pub(super) fn check_stage_alignment(&mut self, actor: u32) -> Result<i32> {
        self.cover(actor, op::AlignCover, 0)
    }

    pub(super) fn begin_wall_cling(&mut self, actor: u32, check: i32, _arg2: f32) -> Result<i32> {
        self.cover(actor, op::EnterCover, check)
    }

    pub(super) fn try_wall_cling(&mut self, actor: u32, check: i32, heading: f32) -> Result<i32> {
        self.begin_wall_cling(actor, check, heading)
    }

    pub(super) fn seal_action(&mut self, actor: u32, service: u32) -> Result<()> {
        self.with_frame(80, |this, frame_base| {
            let direction = frame_base;

            let hooks = frame_base + 16;
            this.put(
                hooks,
                [
                    call::BS06_COMBO,
                    call::ALTERNATE_COMBO,
                    call::BS06_DELAYED_SHOT,
                    call::READ_BS06_CHAIN,
                    call::READ_BS06_GUARD_CHAIN,
                    call::POLL_CHAIN_BUTTONS,
                    call::READ_CHAIN_BUTTONS,
                    call::TURN_ATTACK_NEGATIVE,
                    call::TURN_ATTACK_POSITIVE,
                    data::LANDING_EVENTS,
                    data::LONG_FALL_EVENTS,
                    data::BOSS_WINDOWS,
                    u32::from((this.ram.read::<u16>(data::RELEASE_LANGUAGE)? as i32) == 0),
                ],
            )?;
            this.stride_run(actor, service, 0, direction, hooks)?;
            Ok(())
        })
    }

    pub(super) fn hero_action(&mut self, actor: u32, service: u32) -> Result<()> {
        self.stride_run(
            actor,
            service,
            data::HOOKS,
            u32::from((self.ram.read::<u16>(data::RELEASE_LANGUAGE)? as i32) == 0),
            self.ram.read::<i8>(data::PROGRESS + 1)? as u32,
        )?;
        Ok(())
    }

    pub(super) fn guard_string(&mut self, actor: u32, style: u32, step: u32) -> Result<()> {
        self.stride_run(
            actor,
            style,
            step,
            data::STRIDE_HOOKS,
            u32::from((self.ram.read::<u16>(data::RELEASE_LANGUAGE)? as i32) == 0),
        )?;
        Ok(())
    }

    pub(super) fn duel_combo(&mut self, actor: u32, service: u32) -> Result<()> {
        self.with_frame(16, |this, frame_base| {
            let context = frame_base;
            this.put(
                context,
                [
                    call::TURN_ATTACK_NEGATIVE,
                    call::TURN_ATTACK_POSITIVE,
                    data::CHAIN_WINDOWS + 534,
                    data::PL20_FINISHER,
                ],
            )?;
            this.stride_run(actor, service, context, 0, 0)?;
            Ok(())
        })
    }

    pub(super) fn boss_chain(&mut self, a: u32, service: u32) -> Result<()> {
        self.stride_run(
            a,
            service,
            0,
            data::STRIDE_HOOKS_2,
            u32::from((self.ram.read::<u16>(data::RELEASE_LANGUAGE)? as i32) == 0),
        )?;
        Ok(())
    }

    pub(super) fn heavy_attack(&mut self, a: u32, service: u32) -> Result<()> {
        self.with_frame(48, |this, frame_base| {
            let hooks = frame_base;
            this.put(
                hooks,
                [call::TURN_ATTACK_NEGATIVE, call::TURN_ATTACK_POSITIVE],
            )?;
            this.put(
                hooks + 8,
                [
                    call::BS04_VOLLEY,
                    call::BS04_STRIKE,
                    data::BS03_ATTACK58_EVENTS,
                    data::SINGLE,
                ],
            )?;
            let value1 = this.in_stage9_final_phase(a)?;
            this.put(hooks + 24, value1)?;
            this.put(hooks + 28, this.ram.read::<u32>(data::INPUT_CODES)?)?;
            this.put(
                hooks + 32,
                [
                    this.ram.read::<u16>(data::MISSION_STATS + 18)?,
                    this.ram.read::<u16>(data::MISSION_STATS + 46)?,
                ],
            )?;
            this.put(hooks + 36, this.ram.read::<u32>(data::WEAPON_MASTER)?)?;
            this.stride_run(
                a,
                service,
                0,
                hooks,
                u32::from((this.ram.read::<u16>(data::RELEASE_LANGUAGE)? as i32) == 0),
            )?;
            Ok(())
        })
    }

    pub(super) fn bs05_capture_hit(&mut self, a: u32, value: u32) -> Result<()> {
        self.held(a, op::Bs05CaptureHit, self.ram.read::<u32>(value)?)?;
        Ok(())
    }

    pub(super) fn damage_scene_player(&mut self, a: u32, value: u32) -> Result<()> {
        self.held(a, op::DamageScenePlayer, self.ram.read::<u32>(value)?)?;
        Ok(())
    }

    pub(super) fn damage_shot_subject(&mut self, a: u32, value: u32) -> Result<()> {
        self.held(a, op::DamageShotSubject, self.ram.read::<u32>(value)?)?;
        Ok(())
    }

    pub(super) fn bs08_item_stance(&mut self, a: u32) -> Result<()> {
        self.with_frame(32, |this, frame_base| {
            let scene = frame_base;
            this.put(
                scene,
                [
                    this.ram.read::<u32>(data::PLAYER_CAMERAS)?,
                    data::CONTROL_LOCKS,
                    this.ram.read::<u32>(data::ACTOR_TYPES + 136)?,
                ],
            )?;
            this.put(
                scene + 12,
                [
                    (this.ram.read::<u32>(data::GAME_FLAGS)? & 0x4000000) as i32,
                    this.ram.read::<u16>(data::MISSION_STATS + 16)? as i32,
                    this.ram.read::<i8>(data::GAME_SAVE + 30)? as i32,
                ],
            )?;
            this.stride_run(a, op::Bs08ItemStance, 0, scene, 0)?;
            Ok(())
        })
    }

    pub(super) fn strike_action(&mut self, a: u32, service: u32, context: u32) -> Result<()> {
        self.with_frame(16, |this, frame_base| {
            let hooks = frame_base;
            let value1 = this.in_stage9_final_phase(a)?;
            this.put(hooks, value1)?;
            this.put(hooks + 4, this.ram.read::<u32>(data::INPUT_CODES)?)?;
            this.put(
                hooks + 8,
                [
                    this.ram.read::<u16>(data::MISSION_STATS + 18)?,
                    this.ram.read::<u16>(data::MISSION_STATS + 46)?,
                ],
            )?;
            this.stride_run(a, service, 0, hooks, context)?;
            Ok(())
        })
    }

    pub(super) fn launch_weapon_wave(&mut self, a: u32, _arg1: i32) -> Result<()> {
        self.request(
            op::StartWeaponWave,
            [a, self.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000, 0, 0],
        )?;
        Ok(())
    }

    pub(super) fn create_blood_pulse(&mut self, a: u32) -> Result<()> {
        self.request(
            op::StartBloodPulse,
            [
                a,
                self.ram.read::<u32>(data::DISPLAY_FLAGS)?,
                data::MODEL_RESOURCES,
                0,
            ],
        )?;
        Ok(())
    }

    pub(super) fn bs19_combo(&mut self, a: u32) -> Result<()> {
        self.with_frame(16, |this, frame_base| {
            let hooks = frame_base;
            this.put(hooks, [call::POLL_CHAIN_BUTTONS, data::CHAIN_WINDOWS + 468])?;
            this.stride_run(
                a,
                op::Bs19Combo,
                hooks,
                call::TURN_ATTACK_NEGATIVE,
                call::TURN_ATTACK_POSITIVE,
            )?;
            Ok(())
        })
    }

    pub(super) fn bs02_action(&mut self, actor: u32, service: u32) -> Result<()> {
        self.with_frame(176, |this, frame_base| {
            let damage = frame_base;
            this.init_damage_scene(damage)?;
            let health = frame_base + 104;
            this.init_native_health_queue(health)?;
            let context = frame_base + 152;
            this.put(context, [damage, call::LAND_FRONT_HIT, data::BS02_IMPACT])?;
            let value1 = u32::from(this.vibration_enabled(0)?);
            this.put(context + 12, value1)?;
            let value2 = u32::from(this.vibration_enabled(1)?);
            this.put(
                context + 16,
                [
                    value2,
                    this.ram.read::<u32>(data::SPRITE_BUFFER)? + 1632 + 24,
                ],
            )?;
            this.stride_run(actor, service, 0, context, health)?;
            Ok(())
        })
    }

    pub(super) fn bs18_chain(
        &mut self,
        actor: u32,
        service: u32,
        input: u32,
        window: u32,
    ) -> Result<()> {
        self.with_frame(16, |this, frame_base| {
            let chain = frame_base;
            this.put(chain, [input, window])?;
            this.stride_run(
                actor,
                service,
                chain,
                call::TURN_ATTACK_NEGATIVE,
                call::TURN_ATTACK_POSITIVE,
            )?;
            Ok(())
        })
    }

    pub(super) fn bs22_chain(&mut self, actor: u32, service: u32, step: u32) -> Result<()> {
        self.stride_run(
            actor,
            service,
            step,
            data::STRIDE_HOOKS_3,
            u32::from((self.ram.read::<u16>(data::RELEASE_LANGUAGE)? as i32) == 0),
        )?;
        Ok(())
    }

    pub(super) fn em04_capture_hit(&mut self, actor: u32, value: u32) -> Result<()> {
        self.held(actor, op::Em04CaptureHit, self.ram.read::<u32>(value)?)?;
        Ok(())
    }

    pub(super) fn guard_defeat(&mut self, actor: u32, service: u32) -> Result<()> {
        self.with_frame(64, |this, frame_base| {
            let factory = frame_base;
            this.init_native_item_factory(factory)?;
            let context = frame_base + 48;
            this.put(context, [factory, data::COMBO_TRACKS + 236])?;
            this.held(actor, service, context)?;
            Ok(())
        })
    }

    pub(super) fn caught_by_cord(&mut self, a: u32) -> Result<()> {
        self.with_frame(160, |this, frame_base| {
            let damage = frame_base;
            this.init_damage_scene(damage)?;
            let queue = frame_base + 104;
            this.init_native_health_queue(queue)?;
            this.stride_run(a, op::CordVictim, call::UPDATE_VERTICAL_CORD, damage, queue)?;
            Ok(())
        })
    }

    pub(super) fn ceiling_cling(&mut self, actor: u32) -> Result<()> {
        self.with_frame(16, |this, frame_base| {
            let context = frame_base;
            let value1 =
                u32::from(this.vibration_enabled(this.ram.read::<u8>(actor + 915)? as i32)?);
            this.put(
                context,
                [
                    value1,
                    this.ram.read::<i8>(data::GAME_SAVE + 28)? as u32,
                    call::ADVANCE_FALL,
                ],
            )?;
            this.stride_run(
                actor,
                op::CeilingCling,
                data::LANDING_EVENTS,
                data::LONG_FALL_EVENTS,
                context,
            )?;
            Ok(())
        })
    }

    pub(super) fn feign_death(&mut self, actor: u32) -> Result<()> {
        self.with_frame(112, |this, frame_base| {
            let damage = frame_base;
            this.init_damage_scene(damage)?;
            this.stride_run(
                actor,
                op::FeignDeath,
                damage,
                data::HEALTH_BEFORE_CHANGE,
                data::HEALTH_AFTER_CHANGE,
            )?;
            Ok(())
        })
    }

    pub(super) fn check_actor_effect(&mut self, actor: u32) -> Result<i32> {
        Ok(self.request(
            op::CheckActorEffect,
            [
                actor,
                self.ram.read::<u32>(data::MISSION_FLAGS)?,
                self.ram.read::<u32>(data::GAME_FLAGS)?,
                0,
            ],
        )? as i32)
    }

    pub(super) fn stride_damage_effect(&mut self, actor: u32, service: u32) -> Result<()> {
        self.with_frame(176, |this, frame_base| {
            let damage = frame_base;
            this.init_damage_scene(damage)?;
            this.put(damage + 96, 48u32)?;
            let health = frame_base + 104;
            this.init_native_health_queue(health)?;
            let context = frame_base + 152;
            this.put(context, [damage, health, data::PLAYER_STATUS])?;
            this.stride_run(
                actor,
                service,
                call::LAND_FROM_HIT,
                call::MOVE_LAUNCHED_ACTOR,
                context,
            )?;
            Ok(())
        })
    }

    pub(super) fn em08_throw(&mut self, a: u32) -> Result<()> {
        self.with_frame(48, |this, frame_base| {
            let factory = frame_base;
            this.init_native_item_factory(factory)?;
            this.stride_run(a, op::Em08Throw, 0, factory, 0)?;
            Ok(())
        })
    }

    pub(super) fn em08_attack(&mut self, a: u32, service: u32) -> Result<()> {
        self.with_frame(32, |this, frame_base| {
            let hooks = frame_base;
            this.put(
                hooks,
                [
                    data::CHAIN_WINDOWS + 516,
                    call::EM08_SECOND,
                    call::EM08_COMBO,
                    call::EM08_VOLLEY,
                    u32::from((this.ram.read::<u16>(data::RELEASE_LANGUAGE)? as i32) == 0),
                ],
            )?;
            this.stride_run(
                a,
                service,
                hooks,
                call::TURN_ATTACK_NEGATIVE,
                call::TURN_ATTACK_POSITIVE,
            )?;
            Ok(())
        })
    }

    pub(super) fn stick_press(&mut self, a: u32) -> Result<u32> {
        Ok(if crate::arena::is_player(self.ram.read::<u8>(a + 915)?) {
            self.ram
                .read::<u32>(data::STICK_PRESSED + (self.ram.read::<u8>(a + 915)? as u32) * 4)?
        } else {
            0
        })
    }

    pub(super) fn em09_capture(&mut self, a: u32) -> Result<()> {
        self.with_frame(112, |this, frame_base| {
            let damage = frame_base;
            this.init_damage_scene(damage)?;
            let context = frame_base + 104;
            this.put(context, [damage, data::STAGE_ACTORS + 716])?;
            this.strike_action(a, op::Em09Capture, context)?;
            Ok(())
        })
    }

    pub(super) fn em09_captured(&mut self, a: u32) -> Result<()> {
        let value1 = self.stick_press(a)?;
        self.stride_run(a, op::Em09Captured, data::STAGE_ACTORS + 716, value1, 0)?;
        Ok(())
    }

    pub(super) fn em22_held(&mut self, a: u32) -> Result<()> {
        self.with_frame(112, |this, frame_base| {
            let damage = frame_base;
            this.init_damage_scene(damage)?;
            let context = frame_base + 104;
            this.put(context, [damage, call::MOVE_LAUNCHED_ACTOR])?;
            let value1 = this.stick_press(a)?;
            this.stride_run(
                a,
                op::Em22Held,
                data::THROWN_LANDING_EVENTS,
                value1,
                context,
            )?;
            Ok(())
        })
    }

    pub(super) fn update_em09_cloud(&mut self, data: u32) -> Result<()> {
        self.with_frame(16, |this, frame_base| {
            let cloud: u32 = data;
            let effects = frame_base;
            this.put(effects, [call::UPDATE_ECTOPLASM, call::DRAW_ECTOPLASM])?;
            let action: u32 = this.request(
                op::StepEm09Cloud,
                [
                    cloud,
                    this.ram.read::<u32>(data::STAGE_SIGNALS)? & 1,
                    this.ram.read::<u32>(data::GAME_FLAGS)? & 0x8000000,
                    effects,
                ],
            )?;
            if action != 0 {
                this.unregister_actor(cloud)?;
            }
            if action == 2 {
                this.destroy_task(cloud)?;
            }
            Ok(())
        })
    }

    pub(super) fn setup_stride(&mut self) -> Result<()> {
        self.put(
            data::STRIDE_SCRIPTS,
            [
                data::STEP_FORWARD_EVENTS,
                data::STEP_RIGHT_EVENTS,
                data::STEP_LEFT_EVENTS,
                data::STEP_BACK_EVENTS,
                data::DASH_RUN,
                data::DASH_STOP,
                data::RIKIMARU_RUN,
                data::IDLE_SHIFT_EVENTS,
                data::SNEAK_FORWARD,
                data::SNEAK_BACK,
                data::SNEAK_TURN_EVENTS,
                data::CROUCH_FLIP_TRACK,
                data::WALL_STEP_A,
                data::WALL_STEP_B,
                data::RIKIMARU_HIDE,
                data::AYAME_HIDE,
                data::RIKIMARU_REVEAL,
                data::AYAME_REVEAL,
                data::HOOK_EVENTS,
                data::GET_UP_DEFAULT,
                data::GET_UP_CLIP54,
                data::GET_UP_CLIP37,
                data::GET_UP_CLIP38,
                data::RIKIMARU_ROLL,
                data::RIKIMARU_REVERSE_ROLL,
                data::RIKIMARU_UKEMI,
                data::AYAME_ROLL,
                data::AYAME_REVERSE_ROLL,
                data::AYAME_UKEMI,
                data::TESSHU_ROLL,
                data::TESSHU_REVERSE_ROLL,
                data::TESSHU_UKEMI,
                data::PRONE_HIT_EVENTS,
                data::TUMBLE_EVENTS,
                data::WALL_IMPACT_EVENTS,
                data::DEFEAT47_EVENTS,
                data::DEFEAT48_EVENTS,
                data::DEFEAT49_EVENTS,
                data::DEFEAT_TYPE67_EVENTS,
                data::BLOWPIPE_EVENTS,
                data::FIRE_ARROW_EVENTS,
                data::BAMBOO_GUN_EVENTS,
                data::THROWING_EVENTS,
                data::WHISTLE_EVENTS,
                data::CHARM_EVENTS,
                data::AYAME_PRAYER_EVENTS,
                data::TESSHU_SCROLL_EVENTS,
                data::RIKIMARU_RETURN,
                data::RIKIMARU_SWAP,
                data::RIKIMARU_ALTERNATE,
                data::AYAME_RETURN,
                data::AYAME_SWAP,
                data::AYAME_ALTERNATE,
                data::TESSHU_RETURN,
                data::TESSHU_ALTERNATE,
                data::LIFT_BODY,
                data::DRAG_BODY,
                data::DROP_BODY,
                data::AYAME_HELD,
                data::BS22_THROW,
                data::TESSHU_THROW,
                data::TESSHU_HELD,
                data::RIKIMARU_GRAB,
                data::RIKIMARU_CARRY,
                data::THROWN_LANDING_EVENTS,
                data::PRAYER,
                data::DASH,
                data::BIND,
                data::FALL,
                data::AYAME_DASH,
                data::FEIGN,
                data::AYAME_FEIGN,
                data::FEIGN_STRIKE,
                data::AYAME_FEIGN_STRIKE,
                data::RIKIMARU_CONTROL_EVENTS,
                data::AYAME_CONTROL_EVENTS,
                data::CORD_SOUNDS,
                data::CORD_VICTIM_EVENTS,
                data::CORD_RELEASE_EVENTS,
            ],
        )?;
        self.put(
            data::COMBO_TRACKS,
            [
                data::RIKIMARU_REVERSE,
                data::RIKIMARU_FIRST,
                data::RIKIMARU_SECOND,
                data::RIKIMARU_THIRD,
                data::RIKIMARU_ALT_FINISH,
                data::RIKIMARU_FINISH,
                data::RIKIMARU_ALT_LUNGE,
                data::RIKIMARU_LUNGE,
                data::RIKIMARU_OPENING,
                data::WEAPON5_FIRST,
                data::WEAPON5_SECOND,
                data::WEAPON5_THIRD,
                data::ALTERNATE_FIRST,
                data::ALTERNATE_SECOND,
                data::AYAME_FIRST,
                data::AYAME_SECOND,
                data::AYAME_EARLY_FINISH,
                data::AYAME_THIRD,
                data::AYAME_LATE_FINISH,
                data::AYAME_FOURTH,
                data::AYAME_OPENING,
                data::AYAME_REVERSE,
                data::TESSHU_REVERSE,
                data::TESSHU_FIRST,
                data::TESSHU_SECOND,
                data::ENEMY_ATTACK57_EVENTS,
                data::RIKIMARU_RISE,
                data::RIKIMARU_HOOK_RISE,
                data::AYAME_HOOK_RISE,
                data::AYAME_RISE,
                data::RIKIMARU_SLIDE,
                data::WEAPON5_SLIDE,
                data::WEAPON5_SPECIAL,
                data::RIKIMARU_SPECIAL,
                data::AYAME_SPECIAL,
                data::TESSHU_SPECIAL,
                data::RIKIMARU_PRONE,
                data::AYAME_PRONE,
                data::TESSHU_PRONE,
                data::ALTERNATE_SINGLE_HIT,
                data::ALTERNATE_DOUBLE_HIT,
                data::UPPER_STRAIGHT_EVENTS,
                data::EM07_FIRST_HIT,
                data::EM07_SECOND_HIT,
                data::EM07_THIRD_HIT,
                data::EM02_SPECIAL_EVENTS,
                data::EM04_SPECIAL_EVENTS,
                data::EM23_SPECIAL_EVENTS,
                data::BS01_DIRECTIONAL_EVENTS,
                data::BS01_RUSH_EVENTS,
                data::BS02_IMPACT,
                data::EM15_DROP_EVENTS,
                data::BS13_GRAB_EVENTS,
                data::BS19_GRAB_EVENTS,
                data::BS18_WIRE_EVENTS,
                data::BS18_BLANK_SOUND,
                data::BS22_WINDUP,
                data::BS22_RELEASE,
                data::BS21_ATTACK58_EVENTS,
                data::SELF_HIT_DEFAULT,
                data::SELF_HIT24,
                data::SELF_HIT17_OR21,
                data::SELF_HIT_UNARMED,
                data::ITEM_DEFEAT_EVENTS,
                data::BLAST_DEFEAT_EVENTS,
                data::BLAST_DEFEAT43_EVENTS,
                data::EM06_ATTACK_EVENTS,
                data::EM11_STRIKE_EVENTS,
                data::EM15_LUNGE_EVENTS,
                data::EM15_CHARGE_EVENTS,
                data::EM22_STRIKE_EVENTS,
                data::EM22_DOUBLE_EVENTS,
                data::EM25_STRIKE_EVENTS,
                data::TESSHU_QUICK_STRIKE,
                data::TESSHU_CHARGED_STRIKE,
                data::TESSHU_FULL_STRIKE,
                data::ENRAGE_EVENTS,
                data::PL20_FINISHER,
            ],
        )?;
        self.put(
            data::REACTIONS,
            [
                call::HEAVY_KNOCKBACK,
                call::RISING_HIT,
                call::LAND_HEAVY_KNOCKBACK,
                call::LAND_FRONT_HIT,
                call::LAND_REAR_HIT,
                call::LAND_REPEAT_HIT,
                call::MOVE_REPEAT_HIT,
            ],
        )?;
        self.put(
            data::PAIR_TURNS,
            [call::TURN_ATTACK_NEGATIVE, call::TURN_ATTACK_POSITIVE],
        )?;
        self.put(
            data::HOOKS,
            [call::TURN_ATTACK_NEGATIVE, call::TURN_ATTACK_POSITIVE],
        )?;
        self.put(
            data::HOOKS + 8,
            [call::POLL_CHAIN_ACTION, call::READ_QUEUED_CHAIN],
        )?;
        self.put(
            data::HOOKS + 16,
            [
                call::READ_RIKIMARU_SECOND,
                call::READ_RIKIMARU_THIRD,
                call::READ_RIKIMARU_FINISH,
            ],
        )?;
        self.put(data::HOOKS + 28, call::READ_ALTERNATE_SECOND)?;
        self.put(
            data::HOOKS + 32,
            [call::READ_WEAPON5_SECOND, call::READ_WEAPON5_THIRD],
        )?;
        self.put(
            data::HOOKS + 40,
            [
                call::READ_AYAME_SECOND,
                call::READ_AYAME_THIRD,
                call::READ_AYAME_FOURTH,
                call::READ_AYAME_FINISH,
            ],
        )?;
        self.put(
            data::HOOKS + 56,
            [call::READ_TESSHU_SECOND, call::READ_TESSHU_FINISH],
        )?;
        self.put(
            data::HOOKS + 64,
            [
                data::CHAIN_WINDOWS,
                data::COMBO_TRACKS,
                data::MISSION_STATS + 16,
                data::STAGE_EVENT_INDEX,
                call::GRAPPLE_FOLLOWUP,
                data::TESSHU_ANIMATIONS,
                call::TESSHU_COMBO,
                call::TESSHU_CHARGE_ACTION,
                call::UPPER_STRAIGHT_COMBO,
            ],
        )?;
        self.put(
            data::READERS,
            [call::BS08_GUARD_SECOND, call::BS08_GUARD_THIRD],
        )?;
        self.zero_memory(data::READERS + 8, 4)?;
        self.put(data::READERS + 12, [call::GUARD_SECOND, call::GUARD_THIRD])?;
        self.zero_memory(data::READERS + 20, 4)?;
        self.put(data::READERS + 24, [call::BS08_SECOND, call::BS08_THIRD])?;
        self.zero_memory(data::READERS + 32, 4)?;
        self.put(
            data::READERS + 36,
            [call::BS21_GUARD_SECOND, call::BS21_GUARD_THIRD],
        )?;
        self.zero_memory(data::READERS + 44, 4)?;
        self.put(data::READERS + 48, [call::BS21_SECOND, call::BS21_THIRD])?;
        self.zero_memory(data::READERS + 56, 4)?;
        self.put(
            data::READERS + 60,
            [call::EM02_TYPE52_SECOND, call::EM02_TYPE52_THIRD],
        )?;
        self.zero_memory(data::READERS + 68, 4)?;
        self.put(
            data::READERS + 72,
            [call::EM02_TYPE53_SECOND, call::EM02_TYPE53_THIRD],
        )?;
        self.zero_memory(data::READERS + 80, 4)?;
        self.put(
            data::READERS + 84,
            [call::EM04_TYPE98_SECOND, call::EM04_TYPE98_THIRD],
        )?;
        self.zero_memory(data::READERS + 92, 4)?;
        self.put(
            data::READERS + 96,
            [call::EM04_TYPE99_SECOND, call::EM04_TYPE99_THIRD],
        )?;
        self.zero_memory(data::READERS + 104, 4)?;
        self.put(data::READERS + 108, [call::EM07_SECOND, call::EM07_THIRD])?;
        self.zero_memory(data::READERS + 116, 4)?;
        self.put(data::READERS + 120, [call::EM29_SECOND, call::EM29_THIRD])?;
        self.zero_memory(data::READERS + 128, 4)?;
        self.put(data::READERS + 132, [call::EM30_SECOND, call::EM30_THIRD])?;
        self.zero_memory(data::READERS + 140, 4)?;
        self.put(data::READERS + 144, [call::EM03_SECOND, call::EM03_THIRD])?;
        self.zero_memory(data::READERS + 152, 4)?;
        self.put(data::READERS + 156, [call::EM28_SECOND, call::EM28_THIRD])?;
        self.zero_memory(data::READERS + 164, 4)?;
        self.put(
            data::READERS + 168,
            [
                call::EM10_SECOND_STRIKE,
                call::EM10_THIRD_STRIKE,
                call::EM10_LUNGE_END,
            ],
        )?;
        self.put(
            data::READERS + 180,
            [
                call::EM23_GUARD_SECOND_STRIKE,
                call::EM23_GUARD_THIRD_STRIKE,
                call::EM23_GUARD_LUNGE_END,
            ],
        )?;
        self.put(
            data::READERS + 192,
            [
                call::EM23_SECOND_STRIKE,
                call::EM23_THIRD_STRIKE,
                call::EM23_LUNGE_END,
            ],
        )?;
        self.put(
            data::STRIDE_HOOKS,
            [call::TURN_ATTACK_NEGATIVE, call::TURN_ATTACK_POSITIVE],
        )?;
        self.put(
            data::STRIDE_HOOKS + 8,
            [
                call::POLL_CHAIN_BUTTONS,
                call::READ_CHAIN_BUTTONS,
                call::POLL_CHAIN_ACTION,
                call::READ_QUEUED_CHAIN,
                call::READ_PLAYER_CHAIN_ACTION,
            ],
        )?;
        self.put(
            data::STRIDE_HOOKS + 28,
            [call::EM28_PLAYER_SECOND, call::EM28_PLAYER_THIRD],
        )?;
        self.put(
            data::STRIDE_HOOKS + 36,
            [
                data::CHAIN_WINDOWS + 138,
                data::COMBO_TRACKS + 168,
                data::READERS,
            ],
        )?;
        self.put(
            data::STRIDE_HOOKS_2,
            [call::TURN_ATTACK_NEGATIVE, call::TURN_ATTACK_POSITIVE],
        )?;
        self.put(data::STRIDE_HOOKS_2 + 8, call::POLL_CHAIN_ACTION)?;
        self.put(
            data::STRIDE_HOOKS_2 + 12,
            [
                call::BS01_SECOND,
                call::BS01_THIRD,
                call::BS01_FOURTH,
                call::BS01_FIFTH,
                call::BS01_SIXTH,
                call::BS02_GUARD_FINISH,
                call::BS02_GUARD_SLIDE,
                call::BS02_GUARD_THIRD,
                call::BS02_GUARD_SECOND,
                call::BS02_THIRD,
                call::BS02_FINISH_CHAIN,
                call::BS02_SLIDE_CHAIN,
                call::BS02_AFTER_FORWARD,
                call::BS02_REPEAT_FORWARD,
                call::BS02_AFTER_OPENING,
                call::BS02_SLIDE_FINISH,
                call::BS02_REPEAT_SLIDE,
                call::READ_BS05_GUARD_CHAIN,
                call::READ_BS05_CHAIN,
            ],
        )?;
        self.put(
            data::STRIDE_HOOKS_2 + 88,
            [data::CHAIN_WINDOWS + 420, data::BS02_EVENTS],
        )?;
        self.put(
            data::STRIDE_HOOKS_2 + 96,
            [data::BS01_DIRECTIONAL_EVENTS, data::BS01_RUSH_EVENTS],
        )?;
        self.zero_memory(data::SINGLE, 2)?;
        self.zero_memory(data::SINGLE + 2, 2)?;
        self.zero_memory(data::SINGLE + 4, 2)?;
        self.put(
            data::STRIDE_HOOKS_3,
            [call::TURN_ATTACK_NEGATIVE, call::TURN_ATTACK_POSITIVE],
        )?;
        self.put(data::STRIDE_HOOKS_3 + 8, call::POLL_CHAIN_ACTION)?;
        self.put(
            data::STRIDE_HOOKS_3 + 12,
            [
                call::BS22_GUARD_SECOND,
                call::BS22_GUARD_AFTER_BACK,
                call::BS22_GUARD_AFTER_REPEAT,
                call::BS22_GUARD_REPEAT_INPUT,
                call::BS22_GUARD_FINISH,
                call::BS22_GUARD_THIRD,
                call::BS22_GUARD_FOURTH,
                call::BS22_GUARD_FIFTH,
            ],
        )?;
        self.put(
            data::STRIDE_HOOKS_3 + 44,
            [
                call::BS22_SECOND,
                call::BS22_AFTER_BACK,
                call::BS22_AFTER_REPEAT,
                call::BS22_REPEAT_INPUT,
                call::BS22_FINISH,
                call::BS22_THIRD,
                call::BS22_FOURTH,
                call::BS22_FIFTH,
            ],
        )?;
        self.put(
            data::STRIDE_HOOKS_3 + 76,
            [data::CHAIN_WINDOWS + 486, data::BS22_TYPE105_EVENTS + 32],
        )?;
        Ok(())
    }
}
