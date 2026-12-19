"""Compile the recovered scalar Xbox game with its 32-bit data layout."""
import concurrent.futures
import os
import re
from pathlib import Path
import subprocess
import sys

out = Path(sys.argv[1])
include = out / "include"

# The two skill particle batches can read through the end of a command.
# Store the Xbox identifiers in the queue even for effects still emitted
# by the transitional runtime. The Rust pass dispatches by identifier.
path = include / "effect_queue.h"
text = path.read_text()
original = "#define EFFECT_ADDRESS(callback) ((unsigned)(unsigned long)(EffectCallback)(callback))"
assert original in text
path.write_text(text.replace(original, "#define EFFECT_ADDRESS(callback) (callback)"))

# The bag now carries the stage rule number in the old callback slot.
path = include / "loadout.h"
text = path.read_text()
original = "int (*stageAction)(int item);"
assert original in text
path.write_text(text.replace(original, "unsigned itemStage;"))

path = include / "effect_render.h"
text = path.read_text()
declarations = []
templates = set()
for line in (include / "effects.def").read_text().splitlines():
    _, value, name = line.split(maxsplit=2)
    if "<" in name:
        family = name.split("<")[0]
        if family not in templates:
            declarations.append(f"template<int...> constexpr unsigned {family} = 0;")
            templates.add(family)
        declarations.append("template<>")
    declarations.append(f"inline constexpr unsigned {name} = {value};")
start = text.index("template <int Primitive")
end = text.index("struct TexturedPoint;")
cylinder = next(line for line in text.splitlines() if line.startswith("void drawCylinder("))
path.write_text(text[:start] + "\n".join(declarations + [cylinder, ""]) + text[end:])

# Linker aliases in the XBE point into the two result records. Use the
# fields directly so writes by either name remain visible to both users.
for header, declaration in [
    ("stage_props.h", "extern unsigned short stageLayout;"),
    ("stage_resources.h", "extern unsigned short stageLayout, secondLayout;"),
]:
    path = include / header
    text = path.read_text()
    assert text.count(declaration) == 1
    path.write_text(text.replace(declaration, '#include "layout_aliases.h"'))

(include / "layout_aliases.h").write_text("""#pragma once
#include "results.h"
#define stageLayout missionStats[0].character
#define secondLayout missionStats[1].character
""")

# Hook the original calculations at their source. The off paths keep the
# same RNG calls, damage reactions, enemy range gates and timer updates.
(include / "native_tools.h").write_text("""#pragma once
struct Vec4;
void nativeRoomAmbient(int stage, int slot);
int nativeFixedLights(int stage, int start);
void nativeBeginLights(int group);
int nativeRoomLights(int stage, int set, const Vec4 *, int first);
void setTerrainMap(int);
void setAlternateGround(bool);
void clearTerrainMaps();
void nativeReleaseMaps(int);
int nativeSwapHeights(int);
int nativeChangeArea(int, int);
void nativeArrive(int, int);
struct Actor;
bool nativeUndetected();
struct Model;
bool nativeActiveModel(Model *);
struct FlameTask;
void nativeEquipmentFlames();
void nativeClearFlames(unsigned);
void nativeDropFlame(FlameTask *);
void nativeFlames(FlameTask *, bool);
void nativePlaceFlames(unsigned);
void nativeVisibleFlames(unsigned, int);
""")


def instrument(name, *changes):
    source = Path(f"src/{name}.cpp")
    text = source.read_text()
    for before, after in changes:
        assert text.count(before) == 1, (name, before)
        text = text.replace(before, after)
    source.chmod(0o644)
    source.write_text('#include "native_tools.h"\n' + text)


# Attach the source before equal-strength motor commands merge. Require
# explicit tags so a newly ported call cannot silently become a menu pulse.
path = include / "input.h"
original = "void vibrate(int player,"
text = path.read_text()
assert text.count(original) == 1
path.write_text(text.replace(original, """enum class Pulse {
    Options, Attack, Hit, Grab, Slam, BossStep, HardLanding, Ceiling, Trapdoor, Alert
};
void vibrate(Pulse source, int player,"""))

for file, tags in {
    "ceiling_cling.cpp": ["HardLanding", "Ceiling", "Ceiling"],
}.items():
    path = Path("src/stage") / file
    parts = path.read_text().split("vibrate(")
    assert len(parts) == len(tags) + 1, file
    path.chmod(0o644)
    path.write_text(parts[0] + "".join(
        f"vibrate(Pulse::{tag}, {rest}" for tag, rest in zip(tags, parts[1:])
    ))


# Only the listener and bank commands are still invoked as methods by
# untranslated game tasks. The Rust mixer owns all object storage.
audio = include / "audio.h"
text = audio.read_text()
audio.write_text(text[:text.index("struct GameAudio {")] + """struct GameAudio {
    void setListener(int value);
    void setDistanceOnly(bool value);
    void closeStageBank();
    void closeSceneBank();
    void closePlayerBanks();
    void clearBankCache();
};

""" + text[text.index("extern GameAudio *gameAudio;"):])
# The offline voice service has no Xbox device or effects image.
# Guard and boss decisions dispatch by placement ID in Rust.
responses = Path("src/stage/enemy_responses.cpp")
text, count = re.subn(r"\bfightEm\w+\b", "fightGuard", responses.read_text())
assert count == 44
text, count = re.subn(r"\bfight(?:Bs|Pl)\w+\b", "fightBoss", text)
assert count == 24
responses.chmod(0o644)
responses.write_text("struct Actor;\nunsigned fightGuard(Actor *);\nunsigned fightBoss(Actor *);\n" + text)

voice = Path("src/stage/voice_start.cpp").read_text()
instrument("stage/voice_start",
           (voice[voice.index("void *AudioMixer::effectImage()"):voice.index("int voiceState()")], ""),
           ("voiceDevice = gameAudio->soundDevice();", "voiceDevice = nullptr;"),
           ("config.effects = gameAudio->getMixer()->effectImage();", "config.effects = nullptr;"))
# Keep startDefeatShot with the camera task for now.
position = Path("src/stage/position.cpp").read_text()
instrument("stage/position", (position[position.index("void moveActor("):], ""))

missions = Path("src/stage/start_missions.cpp").read_text()
changes = []
for stage in (2, 17):
    first = missions.index(f"createCandles(stage{stage}Candles0")
    begin = missions.rindex("    fixedFlameCounts[0]", 0, first)
    end = missions.index("\n", missions.index("&fixedFlameCounts[2]", first))
    changes.append((missions[begin:end], f"    nativePlaceFlames({stage});"))
instrument("stage/start_missions", *changes)
scenes = Path("src/stage/fixed_scenes.cpp").read_text()
instrument("stage/fixed_scenes",
           (scenes[scenes.index("DATA_SECTION Vec4 stage10Candles"):scenes.index("void resetAreaDraws()")], ""))
early = Path("src/stage/early_areas.cpp").read_text()
first = early.index("    if (activeAreaMask & 0x40200) {\n        fixedFlameCounts")
last = early.index("    drawMask = stage2DrawMasks", first)
storm = "        fixedFlameCounts[0] = 0;\n        fixedFlameCounts[1] = 0;\n        fixedFlameCounts[2] = 8;"
assert early.count(storm) == 2
storm_body = early[early.index(storm):early.rindex(storm) + len(storm)]
instrument("stage/early_areas",
           (early[first:last], "    nativeVisibleFlames(2, 0);\n"),
           (storm_body, storm_body.replace(storm, "        nativeVisibleFlames(2, 1);")))
extra = Path("src/stage/extra_areas.cpp").read_text()
first = extra.index("    if (lightSet == 5) {\n        fixedFlameCounts")
last = extra.index("    for (i = 0; i < stage17LightSets", first)
instrument("stage/extra_areas", (extra[first:last],
                                 "    nativeVisibleFlames(17, lightSet);\n    lightSet = lightSet == 5;\n"))
instrument("stage/extra_areas", ("flames[1].count = 0;", "nativeClearFlames(2);"))
# Preserve resource pool allocation order until the shared task pool is retired.
path = Path("src/stage/flame_tasks.cpp")
text = path.read_text()
assert text.count("destroyTask((Task *)task);") == 3
path.chmod(0o644)
path.write_text(text.replace("destroyTask((Task *)task);", "nativeDropFlame(effect);\n        destroyTask((Task *)task);"))
changes = []
for name, plural in (("CANDLE", "Candles"), ("TORCH", "Torches"), ("LANTERN", "Lanterns")):
    changes.append((f"    {name}_LAYERS(update)\n    draw{plural}(task);", "    nativeFlames(effect, true);"))
    changes.append((f"    {name}_LAYERS(draw)", "    nativeFlames(effect, false);"))
instrument("stage/flame_tasks", *changes)
stage_control = Path("src/stage/control.cpp").read_text()
instrument("stage/control",
    (stage_control[stage_control.index("    for (i = 0; i < 16; ++i) {"):stage_control.index("    for (i = 7; i >= 0; --i) {")],
     "    nativeReleaseMaps(0);\n"),
    (stage_control[stage_control.index("    for (i = 7; i >= 0; --i) {\n        if (heightMaps"):stage_control.index("    stage4GroupCount = 0;")],
     "    nativeReleaseMaps(1);\n    clearTerrainMaps();\n"),
    ("        heightMaps[i] = 0;", ""),
    ("    for (i = 0; i < 16; ++i)\n        areaMaps[i] = 0;", ""),
    ("findHeightMap = 0;", "clearTerrainMaps();"))
# Area scripts now select a disc-backed list by stage and index.
for unit in ("stage0_areas", "early_areas", "stage3_areas", "garden_areas", "stage6_areas",
             "stage7_areas", "late_areas", "extra_areas", "bonus_areas"):
    path = Path("src/stage") / (unit + ".cpp")
    text = path.read_text()
    text = re.sub(r"replaceStageAreas\(&stage(\d+)AreaChanges\[(\w+)\]\)", r"nativeChangeArea(\1, \2)", text)
    text = text.replace("replaceStageAreas(stage0AlternateAreaChanges)", "nativeChangeArea(0, 4)")
    text = text.replace("replaceStageHeights(&stage0HeightChanges[areaChangeIndex])",
                        "nativeSwapHeights(areaChangeIndex)")
    text = re.sub(r"relocatePlayer\(&stage(\d+)Arrivals\[(.*?)\], [01], 1\)", r"nativeArrive(\1, \2)", text)
    assert "replaceStageAreas(" not in text and "relocatePlayer(" not in text
    path.chmod(0o644)
    path.write_text('#include "native_tools.h"\n' + text)

for name in ("stage0_areas", "fixed_start"):
    path = Path("src/stage") / (name + ".cpp")
    text = path.read_text()
    for slot in [0, 1, 3, 9, 17, 30]:
        text = text.replace(f"findHeightMap = stage{slot}HeightMap;", f"setTerrainMap({slot});")
    text = text.replace("findHeightMap = firstHeightMap;", "setTerrainMap(255);")
    text = text.replace("alternateHeightMap = 0;", "setAlternateGround(false);")
    text = text.replace("alternateHeightMap = heightMaps[3];", "setAlternateGround(true);")
    assert "findHeightMap" not in text and "alternateHeightMap" not in text
    path.chmod(0o644)
    path.write_text('#include "native_tools.h"\n' + text)


# Keep only the room callback's choice of set. Rust reads the groups,
# their lamps and the original ambient colors from the user's disc.
for unit in ("start_early", "start_gardens", "start_missions", "start_scenery"):
    path = Path("src/stage") / (unit + ".cpp")
    changes = [(line, f"nativeRoomAmbient({stage}, {slot});")
               for line, slot, stage in re.findall(
                   r"(setAmbientColor\(([38]), &stage(\d+)Ambient\2\);)", path.read_text())]
    assert changes
    instrument("stage/" + unit, *changes)
instrument("stage/start_gardens", ("loadAreaLights(stage5Group1, &current, 4);",
                                  "current += nativeFixedLights(5, current);"))
instrument("stage/early_areas", ("loadLight(1, stage2Group1);", "nativeFixedLights(2, 1);"))
instrument("stage/fixed_scenes", ("for (int i = 10; i < 25; ++i)\n        loadLight(i, &stage12Lights[i]);",
                                  "nativeFixedLights(12, 10);"))
stage0 = Path("src/stage/stage0_areas.cpp").read_text()
instrument("stage/stage0_areas", (
    stage0[stage0.index("void setStage0Lights"):stage0.index("void updateStage0Area(")],
    "void setStage0Lights(int mesh) { nativeBeginLights(mesh ? 2 : 1); }\n\n"))
instrument("stage/late_areas", (
    "areaLights.count = 1;\n        areaLights.entries[0].preset = &stage9BossLight;",
    "nativeBeginLights(3);"))

for unit in ("stage0_areas", "early_areas", "stage3_areas", "garden_areas",
             "stage6_areas", "stage7_areas", "late_areas", "extra_areas", "bonus_areas"):
    path = Path("src/stage") / (unit + ".cpp")
    text = path.read_text().replace("areaLights.count = 0;", "nativeBeginLights(0);")
    text = re.sub(
        r"for \((\w+) = 0; \1 < stage(\d+)LightSets\[(\w+)\].count; \+\+\1\)\s*"
        r"selectAreaLights\(&areaLights, focus, &stage\2LightGroups\[stage\2LightSets\[\3\].groups\[\1\]\]\);",
        r"\1 = nativeRoomLights(\2, \3, focus, 0);", text)
    text = re.sub(
        r"selectAreaLights\(&areaLights, focus, &stage(\d+)LightGroups\[stage\1LightSets\[(\w+)\].groups\[0\]\]\);",
        r"nativeRoomLights(\1, \2, focus, 1);", text)
    text = text.replace("selectAreaLights(&areaLights, focus, &stage16LightGroup);",
                        "nativeRoomLights(16, 0, focus, 1);")
    assert "areaLights" not in text and "nativeRoomLights(" in text, unit
    path.chmod(0o644)
    path.write_text('#include "native_tools.h"\n' + text)

# Static geometry and the search tree are read in Rust before addresses
# are relocated. The prop tasks still refer to their original group headers.
bonus = Path("src/stage/bonus_areas.cpp").read_text()
instrument("stage/bonus_areas", (
    bonus[bonus.index("// Stage 29 checks"):bonus.index("void selectStage29View")],
    """signed char stage29AreaAt(const Vec4 *, signed char);
signed char stage30AreaAt(const Vec4 *, signed char);

"""))
instrument("stage/garden_areas",
    ("extern unsigned stage5AreaMasks[18];", "unsigned nativeGardenMask(int);"),
    ("stage5AreaMasks[stage5Room]", "nativeGardenMask(stage5Room)"))
(include / "stage_collision.h").chmod(0o644)
with (include / "stage_collision.h").open("a") as header:
    header.write("\nvoid nativeDisable(CollisionGroup *, bool);\n")
changes = 0
for path in Path("src/stage").iterdir():
    if path.suffix not in (".cpp", ".inl"):
        continue
    text = path.read_text()
    if "GroupDisabled" not in text:
        continue
    text, count = re.subn(r"([a-zA-Z0-9.>_\[\]-]+)->flags (\|= |&= ~)GroupDisabled;",
        lambda m: f"nativeDisable({m[1]}, {'true' if m[2].startswith('|') else 'false'});", text)
    assert "GroupDisabled" not in text, path
    changes += count
    path.chmod(0o644)
    path.write_text(text)
assert changes == 53


# Result backdrop tasks still use the original structure offsets.
for name in ("result_task.h", "result_art.h"):
    (include / name).write_bytes((Path("src/results") / name).read_bytes())

# The WABT build uses one instance per game. No Xbox threads, graphics
# programs, CRT startup/shutdown, platform fonts or console error loops.
excluded = {
    "results/monzen.cpp",
    "results/credits.cpp",
    "results/digits.cpp",
    "title/options_art.cpp",
    "title/options_load.cpp",
    "title/options_menu.cpp",
    "title/options_transition.cpp",
    "title/options_controls.cpp",
    "title/options_prompts.cpp",
    "title/options_records.cpp",
    "title/options_save.cpp",
    "title/options_skills.cpp",
    "title/options_sound.cpp",
    "title/options_volume.cpp",
    "title/multiplayer_art.cpp",
    "title/multiplayer_load.cpp",
    "title/multiplayer_stage.cpp",
    "title/versus_roster.cpp",
    "title/coop_roster.cpp",
    "title/tutorial_art.cpp",
    "title/tutorial_load.cpp",
    "title/tutorial_menu.cpp",
    "title/tutorial_clip.cpp",
    "title/character_art.cpp",
    "title/character_equipment.cpp",
    "title/character_figure.cpp",
    "title/character_labels.cpp",
    "title/character_lights.cpp",
    "title/character_load.cpp",
    "title/character_menu.cpp",
    "title/character_pose.cpp",
    "title/character_scenery.cpp",
    "title/character_shadow.cpp",
    "title/character_wave.cpp",
    "title/item_load.cpp",
    "title/item_menu.cpp",
    "title/item_room.cpp",
    "title/item_room_data.cpp",
    "results/start.cpp",
    "results/mission.cpp",
    "results/stage28.cpp",
    "results/master_backdrop.cpp",
    "results/stage_backdrop.cpp",
    "results/tesshu_backdrop.cpp",
    "results/backdrop_art.cpp",
    "results/result_index.cpp",
    "results/result_art.cpp",
    "results/money.cpp",
    "results/verdict.cpp",
    "results/show_rewards.cpp",
    "results/show_scores.cpp",
    "results/reward_line.cpp",
    "results/reward_art.cpp",
    "results/funds.cpp",
    "audio/actor_sound.cpp",
    "audio/ambient.cpp",
    "audio/ambient_cues.cpp",
    "audio/ambient_levels.cpp",
    "audio/hive.cpp",
    "audio/river.cpp",
    "audio/stage3_cue.cpp",

    "audio/bank_loader.cpp",
    "audio/bank_paths.cpp",
    "audio/banks.cpp",
    "audio/effects.cpp",
    "audio/init.cpp",
    "audio/level.cpp",
    "audio/listener.cpp",
    "audio/locks.cpp",
    "audio/mix.cpp",
    "audio/mix_levels.cpp",
    "audio/mixer.cpp",
    "audio/mixer_create.cpp",
    "audio/mixer_init.cpp",
    "audio/music.cpp",
    "audio/names.cpp",
    "audio/playback.cpp",
    "audio/position.cpp",
    "audio/reverb.cpp",
    "audio/sample.cpp",
    "audio/sound.cpp",
    "audio/spatial.cpp",
    "audio/stream.cpp",
    "audio/thread.cpp",
    "audio/timer.cpp",
    "audio/track_cache.cpp",
    "audio/volume.cpp",
    "model/shaders.cpp",
    "system/disc_error.cpp",
    "system/font_startup.cpp",
    "system/main.cpp",
    "system/warnings.cpp",
    "draw/fog.cpp",
    "draw/environment.cpp",
    "draw/dialog.cpp",
    "draw/message_window.cpp",
    "system/application.cpp",
    "system/dashboard.cpp",
    "system/initialize.cpp",
    "system/frame_update.cpp",
    "system/archive.cpp",
    "system/media_archive.cpp",
    "system/media_index.cpp",
    "system/media_read.cpp",
    "system/texture_index.cpp",
    "model/mesh.cpp",
    "model/mesh_data.cpp",
    "model/requests.cpp",
    "model/load_parts.cpp",
    "model/pool.cpp",
    "model/pool_init.cpp",
    "model/cache.cpp",
    "model/cache_init.cpp",
    "model/open.cpp",
    "model/frame.cpp",
    "draw/stencil.cpp",
    "model/frame_nodes.cpp",
    "model/stage_draw.cpp",
    "model/stage_mesh.cpp",
    "model/stage_geometry.cpp",
    "model/stage_visibility.cpp",
    "model/stage_archive.cpp",
    "model/legacy_archive.cpp",
    "draw/textures.cpp",
    "draw/texture_names.cpp",
    "draw/movie.cpp",
    "draw/movie_open.cpp",
    "draw/movie_paths.cpp",
    "draw/movie_draw.cpp",
    "draw/queue.cpp",
    "draw/fade.cpp",
    "draw/frame_effects.cpp",
    "draw/indicator.cpp",
    "draw/overlay.cpp",
    "draw/screen.cpp",
    "draw/debug_text.cpp",
    "draw/text.cpp",
    "draw/submit.cpp",
    "draw/flush.cpp",
    "draw/instance.cpp",
    "draw/packet_api.cpp",
    "system/file_queue.cpp",
    "system/resource.cpp",
    "system/read_task.cpp",
    "system/block_pool.cpp",
    "system/task.cpp",
    "system/empty_task.cpp",
    # Ported to tenchu-rfd/src/input, including the shared title pad.
    "system/input.cpp",
    "system/poll_input.cpp",
    "system/shared_input.cpp",
    "system/input_codes.cpp",
    "system/frame_render.cpp",
    "system/controller.cpp",
    "system/pause.cpp",
    "system/update_input.cpp",
    "system/input_state.cpp",
    "system/menu_input.cpp",
    # Rust owns the save payload and transfer tasks.
    "save/progress.cpp",
    "save/storage.cpp",
    "save/auto_load.cpp",
    "save/manual.cpp",
    "save/warnings.cpp",
    "stage/skills.cpp",
    "stage/actor_status.cpp",
    "stage/aim_turn.cpp",
    "stage/attack_chain.cpp",
    "stage/guard_bow.cpp",
    "stage/guard_stance.cpp",
    "stage/stance_frames.cpp",
    "stage/guard_movement.cpp",
    "stage/guard_chain.cpp",
    "stage/combo_step.cpp",
    "stage/attack_direction.cpp",
    "stage/chain_input.cpp",
    "stage/attack_target.cpp",
    "stage/lock_target.cpp",
    "stage/get_up_target.cpp",
    "stage/actor_offset.cpp",
    "stage/actor_position.cpp",
    "stage/actor_movement.cpp",
    "stage/actor_pair_motion.cpp",
    "stage/actor_ground.cpp",
    "stage/actor_vertical.cpp",
    "stage/actor_footing.cpp",
    "stage/actor_walls.cpp",
    "stage/actor_steps.cpp",
    "stage/terrain_walls.cpp",
    "stage/wall_probes.cpp",
    "stage/ledge_grip.cpp",
    "stage/ledge_move.cpp",
    "stage/ledge_action.cpp",
    "stage/ledge_align.cpp",
    "stage/ledge.cpp",
    "stage/ledge_axis.cpp",
    "stage/ledge_terrain.cpp",
    "stage/ledge_faces.cpp",
    "stage/ledge_clearance.cpp",
    "stage/actor_contact.cpp",
    "stage/grapple_ground.cpp",
    "stage/grapple_target.cpp",
    "stage/grapple.cpp",
    "stage/grapple_draw.cpp",
    "stage/grapple_curve.cpp",
    "stage/grapple_action.cpp",
    "stage/grapple_pull.cpp",
    "stage/revival_action.cpp",
    "stage/revival_search.cpp",
    "stage/revival_point.cpp",
    "stage/fall_motion.cpp",
    "stage/fall_action.cpp",
    "stage/actor_jump.cpp",
    "stage/jump_action.cpp",
    "stage/wall_jump.cpp",
    "stage/air_attack.cpp",
    "stage/fall_attack.cpp",
    "stage/wall_kick.cpp",
    "stage/actor_attack.cpp",
    "stage/actor_action.cpp",
    "stage/enemy_input.cpp",
    "stage/player.cpp",
    "stage/player_starts.cpp",
    "stage/player_load.cpp",
    "stage/player_frame.cpp",
    "stage/passage.cpp",
    "stage/revival_player.cpp",
    "stage/player_input.cpp",
    "stage/command_actions.cpp",
    "stage/command_patterns.cpp",
    "stage/actor_commands.cpp",
    "stage/player_motion.cpp",
    "stage/standby.cpp",
    "stage/guard_input.cpp",
    "stage/civilian_input.cpp",
    "stage/directional_dodge.cpp",
    "stage/directional_input.cpp",
    "stage/backward.cpp",
    "stage/bounds.cpp",
    "stage/box_queries.cpp",
    "stage/revolving_walls.cpp",
    "stage/fall_zones.cpp",
    "stage/actor_fall.cpp",
    "stage/health_queue.cpp",
    "stage/health_hud.cpp",
    "stage/player_gauge.cpp",
    "stage/player_hud.cpp",
    "stage/alert_display.cpp",
    "stage/alert_symbol.cpp",
    "stage/alert_sparks.cpp",
    "stage/item_pickup.cpp",
    "stage/item_collect.cpp",
    "stage/item_draw.cpp",
    "stage/pickup_action.cpp",
    "stage/item_use.cpp",
    "stage/aimed_shot.cpp",
    "stage/bow.cpp",
    "stage/ranged_actions.cpp",
    "stage/item_effect_contacts.cpp",
    "stage/item_release.cpp",
    "stage/item_throw_action.cpp",
    "stage/item_set_action.cpp",
    "stage/item_recovery.cpp",
    "stage/disguise.cpp",
    "stage/equipment_action.cpp",
    "stage/item_callbacks.cpp",
    "stage/attachment.cpp",
    "stage/weapon_effects.cpp",
    "stage/arrow_start.cpp",
    "stage/arrow_flight.cpp",
    "stage/flying_model.cpp",
    "stage/attack_segment.cpp",
    "stage/attachment_transform.cpp",
    "stage/attachment_model.cpp",
    "stage/attachment_pair.cpp",
    "stage/attachment_ribbon.cpp",
    "stage/guard.cpp",
    "stage/guard_action.cpp",
    "stage/grab.cpp",
    "stage/grab_select.cpp",
    "stage/grab_action.cpp",
    "stage/drag_body.cpp",
    "stage/ayame_grab.cpp",
    "stage/bs21_grab.cpp",
    "stage/bs21_actions.cpp",
    "stage/bs21_decisions.cpp",
    "stage/bs22_grab.cpp",
    "stage/bs22_chains.cpp",
    "stage/bs22_actions.cpp",
    "stage/tesshu_grab.cpp",
    "stage/rikimaru_grab.cpp",
    "stage/thrown_actor.cpp",
    "stage/duel_grab.cpp",
    "stage/enemy_grab.cpp",
    "stage/gun_effect.cpp",
    "stage/gun_effect_draw.cpp",
    "stage/gun_particles.cpp",
    "stage/gun_hit.cpp",
    "stage/gun_hit_draw.cpp",
    "stage/gunshot.cpp",
    "stage/bs00_magic.cpp",
    "stage/bs16_magic.cpp",
    "stage/enemy_block.cpp",
    "stage/guard_special.cpp",
    "stage/bs01_events.cpp",
    "stage/bs02_events.cpp",
    "stage/bs03_events.cpp",
    "stage/actor_cues.cpp",
    "stage/paired_events.cpp",
    "stage/bs04_events.cpp",
    "stage/bs00_grab.cpp",
    "stage/bs16_grab.cpp",
    "stage/bs17_grab.cpp",
    "stage/em04_capture.cpp",
    "stage/em04_rush.cpp",
    "stage/em05_grab.cpp",
    "stage/em06_input.cpp",
    "stage/em06_motion.cpp",
    "stage/em06_stance.cpp",
    "stage/em08_actions.cpp",
    "stage/em08_flight.cpp",
    "stage/em08_grab.cpp",
    "stage/siki_trail.cpp",
    "stage/siki_draw.cpp",
    "stage/ectoplasm.cpp",
    "stage/ectoplasm_draw.cpp",
    "stage/em09_actions.cpp",
    "stage/em09_capture.cpp",
    "stage/em22_grab.cpp",
    "stage/em11_actions.cpp",
    "stage/em15_actions.cpp",
    "stage/em22_actions.cpp",
    "stage/em25_actions.cpp",
    "stage/em12_bait.cpp",
    "stage/em12_grab.cpp",
    "stage/em12_leap.cpp",
    "stage/em12_input.cpp",
    "stage/em12_motion.cpp",
    "stage/em12_stance.cpp",
    "stage/guard_defeat.cpp",
    "stage/em15_grab.cpp",
    "stage/bs03_grab.cpp",
    "stage/bs04_grab.cpp",
    "stage/bs08_actions.cpp",
    "stage/bs10_actions.cpp",
    "stage/bs11_actions.cpp",
    "stage/bs13_actions.cpp",
    "stage/bs01_grab.cpp",
    "stage/bs02_grab.cpp",
    "stage/bs02_capture.cpp",
    "stage/bs13_grab.cpp",
    "stage/bs18_grab.cpp",
    "stage/bs18_actions.cpp",
    "stage/bs11_grab.cpp",
    "stage/bs05_capture.cpp",
    "stage/bs03_actions.cpp",
    "stage/bs04_actions.cpp",
    "stage/bs05_events.cpp",
    "stage/bs01_actions.cpp",
    "stage/bs02_actions.cpp",
    "stage/bs05_actions.cpp",
    "stage/enemy_combo.cpp",
    "stage/guard_strikes.cpp",
    "stage/lunge_combo.cpp",
    "stage/three_hit.cpp",
    "stage/attack_selection.cpp",
    "stage/player_strikes.cpp",
    "stage/tesshu_combo.cpp",
    "stage/player_chains.cpp",
    "stage/bs00_events.cpp",
    "stage/bs16_actions.cpp",
    "stage/bs16_chains.cpp",
    "stage/bs00_actions.cpp",
    "stage/bs06_actions.cpp",
    "stage/bs06_enemy.cpp",
    "stage/charm_counter.cpp",
    "stage/charm_shots.cpp",
    "stage/bs04_shot.cpp",
    "stage/em08_shot.cpp",
    "stage/em11_shot.cpp",
    "stage/em10_actions.cpp",
    "stage/em10_hadou.cpp",
    "stage/hadou.cpp",
    "stage/hadou_arcs.cpp",
    "stage/hadou_draw.cpp",
    "stage/sphere_glow.cpp",
    "stage/cut_sphere.cpp",
    "stage/sphere_draw.cpp",
    "stage/enchantment.cpp",
    "stage/enchant_motion.cpp",
    "stage/enchant_burst.cpp",
    "stage/enchant_draw.cpp",
    "stage/em23_hadou.cpp",
    "stage/bs19_hadou.cpp",
    "stage/guard_blast.cpp",
    "stage/em25_shot.cpp",
    "stage/guard_cancel.cpp",
    "stage/guard_cancel_draw.cpp",
    "stage/magic_guard.cpp",
    "stage/item_light.cpp",
    "stage/item_light_draw.cpp",
    "stage/second_aura.cpp",
    "stage/second_aura_draw.cpp",
    "stage/aura_smoke.cpp",
    "stage/aura_breath.cpp",
    "stage/aura.cpp",
    "stage/aura_motion.cpp",
    "stage/aura_lines.cpp",
    "stage/aura_draw.cpp",
    "stage/skull.cpp",
    "stage/skull_draw.cpp",
    "stage/head_aura.cpp",
    "stage/head_draw.cpp",
    "stage/special_damage.cpp",
    "stage/special_damage_draw.cpp",
    "stage/damage_variants.cpp",
    "stage/fuse.cpp",
    "stage/fuse_draw.cpp",
    "stage/cut_fuse.cpp",
    "stage/cut_fade.cpp",
    "stage/cut_lights.cpp",
    "stage/wand_light.cpp",
    "stage/iza_light.cpp",
    "stage/iza_light_draw.cpp",
    "stage/ayame_sparks.cpp",
    "stage/ayame_sparks_draw.cpp",
    "stage/arm_effect.cpp",
    "stage/arm_spark.cpp",
    "stage/arm_draw.cpp",
    "stage/eye_glow.cpp",
    "stage/eye_draw.cpp",
    "stage/enemy_effects.cpp",
    "stage/aura_presets.cpp",
    "stage/fly.cpp",
    "stage/breath.cpp",
    "stage/breath_draw.cpp",
    "stage/bubbles.cpp",
    "stage/foot_splash.cpp",
    "stage/foot_splash_draw.cpp",
    "stage/ripple_source.cpp",
    "stage/ripple_motion.cpp",
    "stage/ripple_draw.cpp",
    "stage/spray.cpp",
    "stage/spray_motion.cpp",
    "stage/spray_draw.cpp",
    "stage/smoke.cpp",
    "stage/smoke_draw.cpp",
    "stage/smoke_wind.cpp",
    "stage/change_cloud.cpp",
    "stage/change_cloud_draw.cpp",
    "stage/timed_flash.cpp",
    "stage/match_banner.cpp",
    "stage/match_results.cpp",
    "stage/stage_lesson.cpp",
    "stage/clear_setup.cpp",
    "stage/clear_event.cpp",
    "stage/clear_versus.cpp",
    "stage/clear_special.cpp",
    "stage/clear_waves.cpp",
    "stage/clear_sequences.cpp",
    "stage/clear_extra.cpp",
    "stage/clear_conditions.cpp",
    "stage/clear_timer.cpp",
    "stage/coop_status.cpp",
    "stage/coop_rounds.cpp",
    "stage/clear_coop.cpp",
    "stage/civilian_route.cpp",
    "stage/mission.cpp",
    "stage/mission_load.cpp",
    "stage/mission_run.cpp",
    "stage/mission_end.cpp",
    "system/game_state.cpp",
    "stage/mission_menu.cpp",
    "stage/mission_results.cpp",
    "stage/coop_results.cpp",
    "stage/mission_failure.cpp",
    "stage/cut_flash.cpp",
    "stage/ofuda_flight.cpp",
    "stage/ofuda_flight_draw.cpp",
    "stage/ofuda_ring.cpp",
    "stage/ofuda_sphere.cpp",
    "stage/ofuda_sphere_draw.cpp",
    "stage/ofuda_fall.cpp",
    "stage/ofuda_draw.cpp",
    "stage/ofuda_smoke.cpp",
    "stage/burning.cpp",
    "stage/joint_flames.cpp",
    "stage/joint_flame_draw.cpp",
    "stage/cut_aura.cpp",
    "stage/cut_curse.cpp",
    "stage/cut_dust.cpp",
    "stage/cut_moth.cpp",
    "stage/cut_sprites_draw.cpp",
    "stage/smoke_ball.cpp",
    "stage/smoke_ball_draw.cpp",
    "stage/smoke_shadow.cpp",
    "stage/attachment_dust.cpp",
    "stage/weapon_dust.cpp",
    "stage/ground_dust.cpp",
    "stage/colored_dust.cpp",
    "stage/dust_draw.cpp",
    "stage/ribbon_draw.cpp",
    "stage/hook_action.cpp",
    "stage/hook_hit.cpp",
    "stage/actor_hit.cpp",
    "stage/damage_credit.cpp",
    "stage/damage_dispatch.cpp",
    "stage/special_contact.cpp",
    "stage/item_resistance.cpp",
    "stage/actor_damage.cpp",
    "stage/damage_reaction.cpp",
    "stage/player_damage.cpp",
    "stage/enemy_damage.cpp",
    "stage/guard_damage.cpp",
    "stage/model_damage.cpp",
    "stage/knockback.cpp",
    "stage/knockback_motion.cpp",
    "stage/knockback_landing.cpp",
    "stage/ukemi.cpp",
    "stage/caltrop_group.cpp",
    "stage/item_loss.cpp",
    "stage/flinch.cpp",
    "stage/hit_setup.cpp",
    "stage/hit_launch.cpp",
    "stage/hit_landing.cpp",
    "stage/prone_hit.cpp",
    "stage/barrier_hit.cpp",
    "stage/arrow_fire_hit.cpp",
    "stage/arrow_fire.cpp",
    "stage/arrow_fire_particles.cpp",
    "stage/fire_effect.cpp",
    "stage/fire_action.cpp",
    "stage/fire_breath.cpp",
    "stage/fire_breath_draw.cpp",
    "stage/fire_sprites.cpp",
    "stage/fire_sprite_draw.cpp",
    "stage/fire_trail.cpp",
    "stage/fire_trail_draw.cpp",
    "stage/wall_impact.cpp",
    "stage/lethal_hit.cpp",
    "stage/defeat.cpp",
    "stage/equipment_pickup.cpp",
    "stage/hit_animation.cpp",
    "stage/defeat_drops.cpp",
    "stage/get_up_events.cpp",
    "stage/enemy_knockdown.cpp",
    "stage/player_knockdown.cpp",
    "stage/aimed_throw.cpp",
    "stage/projectile_actions.cpp",
    "stage/hook_pickup.cpp",
    "stage/hook_launch.cpp",
    "stage/hook_return.cpp",
    "stage/hook_draw.cpp",
    "stage/item_attachment.cpp",
    "stage/item_hold.cpp",
    "stage/item_fuse.cpp",
    "stage/item_flight.cpp",
    "stage/item_drop.cpp",
    "stage/item_bait.cpp",
    "stage/item_place.cpp",
    "stage/item_explosion.cpp",
    "stage/item_devices.cpp",
    "stage/item_potion.cpp",
    "stage/item_bombs.cpp",
    "stage/item_projectile_hit.cpp",
    "stage/item_projectile.cpp",
    "stage/item_spawn.cpp",
    "stage/item_spread.cpp",
    "stage/item_projectile_draw.cpp",
    "stage/motion_trail.cpp",
    "stage/item_projectile_aim.cpp",
    "stage/item_placement.cpp",
    "stage/item_settle.cpp",
    "stage/item_shadow.cpp",
    "stage/item_shadow_draw.cpp",
    "stage/item_icons.cpp",
    "stage/pickup_notice.cpp",
    "stage/item_display.cpp",
    "stage/item_controls.cpp",
    "stage/item_cursor.cpp",
    "stage/item_tiles.cpp",
    "stage/health_digits.cpp",
    "stage/health_bars.cpp",
    "stage/trapdoors.cpp",
    "stage/wall_alignment.cpp",
    "stage/wall_follow.cpp",
    "stage/wall_cling.cpp",
    "stage/wall_action.cpp",
    "stage/wall_views.cpp",
    "stage/crouch.cpp",
    "stage/actor_drop.cpp",
    "stage/actor_events.cpp",
    "stage/stealth_victim.cpp",
    "stage/actor_pairing.cpp",
    "stage/stealth_attacks.cpp",
    "stage/motion_offset.cpp",
    "stage/stealth_step.cpp",
    "stage/stealth_drop.cpp",
    "stage/tesshu_air.cpp",
    "stage/stealth_skip.cpp",
    "stage/stealth_check.cpp",
    "stage/stealth.cpp",
    "stage/stealth_gauge.cpp",
    "stage/stealth_needle.cpp",
    "draw/stealth_gauge.cpp",
    "draw/gauge_fragments.cpp",
    "draw/gauge_award.cpp",
    "stage/skill_demo.cpp",
    "stage/skill_cast.cpp",
    "stage/skill_motion.cpp",
    "stage/skill_glyphs.cpp",
    "stage/skill_draw.cpp",
    "stage/skill_dust.cpp",
    "stage/wrath.cpp",
    "stage/wrath_action.cpp",
    "stage/wrath_arcs.cpp",
    "stage/wrath_motion.cpp",
    "stage/wrath_draw.cpp",
    "stage/wrath_lightning.cpp",
    "stage/wrath_sprites.cpp",
    "stage/wrath_smoke.cpp",
    "stage/scene_actor.cpp",
    "stage/joint_selection.cpp",
    "stage/joint_scene.cpp",
    "stage/joint_actions.cpp",
    "stage/joint_effect.cpp",
    "stage/joint_effect_draw.cpp",
    "stage/actor_floor.cpp",
    "stage/actor_animation.cpp",
    "stage/actor_tasks.cpp",
    "draw/billboard.cpp",
    "draw/effect_render.cpp",
    "draw/effect_pass.cpp",
    "draw/skill_fragments.cpp",
    "draw/skill_smoke.cpp",
    "draw/skill_panels.cpp",
    "draw/skill_rings.cpp",
    "draw/skill_symbols.cpp",
    "draw/skill_light.cpp",
    "draw/skill_overlay.cpp",
    "stage/landscape.cpp",
    "stage/moon.cpp",
    "stage/sky.cpp",
    "stage/sky_color.cpp",
    "stage/sky_draw.cpp",
    "stage/sky_grid.cpp",
    "stage/sky_points.cpp",
    "stage/sky_stars.cpp",
    "stage/sky_tables.cpp",
    "stage/rain.cpp",
    "stage/rain_particles.cpp",
    "stage/rain_draw.cpp",
    "stage/rain_splash.cpp",
    "stage/model_rain.cpp",
    "stage/model_rain_draw.cpp",
    "stage/weather_region.cpp",
    "stage/stage_mist.cpp",
    "stage/stage_mist_draw.cpp",
    "stage/cherry.cpp",
    "stage/maple.cpp",
    "stage/foliage_draw.cpp",
    "stage/stage3_dust.cpp",
    "stage/crystal_wind.cpp",
    "stage/stage6_wind.cpp",
    "stage/haze.cpp",
    "stage/snowfall.cpp",
    "stage/snowfall_draw.cpp",
    "stage/snow.cpp",
    "stage/snow_draw.cpp",
    "stage/snow_motion.cpp",
    "stage/snow_tracks.cpp",
    "stage/player_snow.cpp",
    "stage/pool_steam.cpp",
    "model/actor.cpp",
    "model/legacy.cpp",
    "model/submit.cpp",
    "model/draw_list.cpp",
    "model/pose.cpp",
    "model/bindings.cpp",
    "model/channels.cpp",
    "model/materials.cpp",
    "model/detail.cpp",
    "model/axes.cpp",
    "model/occlusion.cpp",
    "model/passes.cpp",
    "model/legacy_cache.cpp",
    "model/legacy_cache_init.cpp",
    "model/legacy_mesh.cpp",
    "model/legacy_slots.cpp",
    "model/legacy_draw.cpp",
    "model/legacy_item.cpp",
    "model/cloth.cpp",
    "model/cloth_draw.cpp",
    "model/camouflage.cpp",
    "model/stage_cloth.cpp",
    "model/cloth_transform.cpp",
    "model/cloth_motion.cpp",
    "model/resources.cpp",
    "model/banks.cpp",
    "model/bones.cpp",
    "model/fit_pose.cpp",
    "model/step.cpp",
    "model/motion.cpp",
    "model/offset_motion.cpp",
    "model/visibility.cpp",
    "model/playback.cpp",
    "model/evaluate.cpp",
    "model/keys.cpp",
    "model/sample.cpp",
    "model/detached.cpp",
    "model/break_apart.cpp",
    "stage/frame_effects.cpp",
    "stage/hit_effects.cpp",
    "stage/model_sounds.cpp",
    "stage/cut_spray.cpp",
    "stage/cut_draw.cpp",
    "stage/cut_motion.cpp",
    "stage/attachment_blood.cpp",
    "stage/gero_action.cpp",
    "stage/item_contact.cpp",
    "stage/item_move.cpp",
    "stage/item_aim.cpp",
    "stage/item_revival.cpp",
    "stage/gero.cpp",
    "stage/gero_draw.cpp",
    "stage/gero_marks.cpp",
    "stage/gero_ground.cpp",
    "stage/oni_mist.cpp",
    "stage/hya_effects.cpp",
    "stage/hya_draw.cpp",
    "stage/bo_blood.cpp",
    "stage/bo_ground.cpp",
    "stage/bo_draw.cpp",
    "stage/bleed.cpp",
    "stage/bleed_motion.cpp",
    "stage/bleed_draw.cpp",
    "stage/blood_marks.cpp",
    "stage/blood_draw.cpp",
    "stage/blood_surface.cpp",
    "stage/death.cpp",
    "stage/death_draw.cpp",
    "stage/thunder.cpp",
    "stage/izu_thunder.cpp",
    "stage/lightning.cpp",
    "draw/screen_quad.cpp",
    "stage/stage_animals.cpp",
    "stage/animal_routes.cpp",
    "stage/animal_motion.cpp",
    "stage/animal_paths.cpp",
    "model/floor.cpp",
    "stage/event_transition.cpp",
    "lighting/presets.cpp",
    "stage/flame_placements.cpp",
    "stage/flame_contact.cpp",
    "stage/flame_lists.cpp",
    "stage/event_lights.cpp",
    "stage/fixed_flames.cpp",
    "stage/visible_flames.cpp",
    "stage/campfire.cpp",
    "stage/cascade.cpp",
    "stage/cascade_face.cpp",
    "stage/cascade_stream.cpp",
    "stage/pool_particles.cpp",
    "stage/pool_particle_draw.cpp",
    "stage/fall_rings.cpp",
    "stage/fall_ring_draw.cpp",
    "stage/waterfall.cpp",
    "stage/waterfall_particles.cpp",
    "stage/waterfall_draw.cpp",
    "stage/waterfall_spray.cpp",
    "stage/fall_stream.cpp",
    "stage/fall_stream_draw.cpp",
    "stage/water_pillar.cpp",
    "stage/water_pillar_draw.cpp",
    "stage/stage26_spray.cpp",
    "stage/stage26_foot_splash.cpp",
    "stage/stage26_river.cpp",
    "stage/river_particles.cpp",
    "stage/river_particle_draw.cpp",
    "stage/river_flash.cpp",
    "stage/stage26_flare.cpp",
    "stage/lens_flare.cpp",
    "stage/flare_presets.cpp",
    "stage/river_draw.cpp",
    "stage/river_grid.cpp",
    "stage/wind.cpp",
    "stage/stage_wind.cpp",
    "stage/flame_motion.cpp",
    "stage/flame_glow.cpp",
    "stage/flame_particles.cpp",
    "stage/flame_sprites.cpp",
    "stage/flame_heat.cpp",
    "stage/flame_views.cpp",
    "stage/area_lights.cpp",
    "stage/light_tables.cpp",
    "lighting/query.cpp",
    "lighting/lights.cpp",
    "lighting/nearest.cpp",
    "lighting/stage.cpp",
    "model/lighting.cpp",
    "model/render_actor.cpp",
    "model/local_lights.cpp",
    "lighting/areas.cpp",
    "lighting/patch.cpp",
    "lighting/patch_data.cpp",
    "camera/visibility.cpp",
    "stage/enemy_update.cpp",
    "stage/enemy_init.cpp",
    "stage/enemy_placements.cpp",
    "stage/archive_pages.cpp",
    "stage/model_lists.cpp",
    "stage/scene_load.cpp",
    "stage/stage_resources.cpp",
    "stage/common_resources.cpp",
    "stage/startup_resources.cpp",
    "stage/opening.cpp",
    "stage/title.cpp",
    "title/loading_start.cpp",
    "title/loading_path.cpp",
    "title/loading_routes.cpp",
    "title/loading_draw.cpp",
    "title/loading_hints.cpp",
    "title/mission_select.cpp",
    "title/mission_load.cpp",
    "title/mission_art.cpp",
    "title/preview.cpp",
    "title/preview_data.cpp",
    "title/art.cpp",
    "title/start.cpp",
    "title/menu.cpp",
    "title/localized.cpp",
    "title/menu_draw.cpp",
    "title/background.cpp",
    "title/flash.cpp",
    "title/glyph.cpp",
    "title/lettering.cpp",
    "title/prompt.cpp",
    "stage/stage9_swap.cpp",
    "stage/multiplayer.cpp",
    "stage/selection_resources.cpp",
    "stage/preview.cpp",
    "stage/enemy_data.cpp",
    "stage/item_locations.cpp",
    "stage/actor_actions.cpp",
    "stage/actor_behaviors.cpp",
    "stage/actor_types.cpp",
    "stage/boss_profiles.cpp",
    "stage/civilian_profiles.cpp",
    "stage/enemy_profiles.cpp",
    "stage/equipment_profiles.cpp",
    "stage/player_profiles.cpp",
    "stage/voice_cues.cpp",
    "stage/enemy_spawn.cpp",
    "stage/enemy_roster.cpp",
    "stage/enemy_run.cpp",
    "stage/enemy_remote.cpp",
    "stage/enemy_master.cpp",
    "stage/enemy_defeat.cpp",
    "stage/enemy_exit.cpp",
    "stage/enemy_floor.cpp",
    "stage/enemy_focus.cpp",
    "stage/enemy_proximity.cpp",
    "stage/enemy_retreat.cpp",
    "stage/enemy_sight.cpp",
    "stage/enemy_trace.cpp",
    "stage/enemy_path.cpp",
    "stage/enemy_target.cpp",
    "stage/enemy_alert.cpp",
    "stage/enemy_area.cpp",
    "stage/enemy_layer.cpp",
    "stage/enemy_decision.cpp",
    "stage/enemy_behavior.cpp",
    "stage/fallen.cpp",
    "stage/item_notice.cpp",
    "stage/stage_items.cpp",
    "stage/stage_loadout.cpp",
    "stage/stage_pickup.cpp",
    "stage/enemy_funds.cpp",
    "stage/item_manager.cpp",
    "stage/item_lifetime.cpp",
    "stage/item_pool.cpp",
    "stage/item_sound.cpp",
    "stage/enemy_notice.cpp",
    "stage/item_dispatch.cpp",
    "stage/item_actions.cpp",
    "stage/item_boxes.cpp",
    "stage/triggers.cpp",
    "stage/area.cpp",
    "stage/area_active.cpp",
    "stage/area_layers.cpp",
    "stage/area_change.cpp",
    "stage/area_transition.cpp",
    "stage/area_files.cpp",
    "stage/area_tables.cpp",
    "stage/load.cpp",
    "stage/load_maps.cpp",
    "stage/map_tables.cpp",
    "stage/init_stage.cpp",
    "stage/relocate.cpp",
    "stage/replacements.cpp",
    "stage/area_load.cpp",
    "stage/area_queue.cpp",
    "stage/area_reads.cpp",
    "stage/initial_areas.cpp",
    # Unreferenced retail scene directories refer to the old geometry tables.
    "stage/event_areas.cpp",
    "stage/caption_tables.cpp",
    "stage/event_tables.cpp",
    "stage/event_load.cpp",
    "stage/event_playback.cpp",
    "stage/event_cut.cpp",
    "stage/event_commands.cpp",
    "stage/event_choice.cpp",
    "stage/event_camera.cpp",
    "stage/event_state.cpp",
    "stage/event_setup.cpp",
    "stage/event_finish.cpp",
    "stage/event_music.cpp",
    "stage/event_banks.cpp",
    "stage/event_actor.cpp",
    "stage/event_track.cpp",
    "stage/event_timing.cpp",
    "stage/event_props.cpp",
    "stage/event_prop_types.cpp",
    "stage/event_triggers.cpp",
    "stage/event_bosses.cpp",
    "stage/events.cpp",
    "stage/tesshu_charge.cpp",
    "stage/tesshu_skills.cpp",
    "stage/blast_traps.cpp",
    "stage/gas_trap.cpp",
    "stage/magma_trap.cpp",
    "stage/spike_launch.cpp",
    "stage/spike_motion.cpp",
    "stage/spike_rows.cpp",
    "stage/ceiling_trap.cpp",
    "stage/bee_behavior.cpp",
    "stage/bee_flight.cpp",
    "stage/bee_target.cpp",
    "stage/hive.cpp",
    "stage/hive_draw.cpp",
    "stage/hive_load.cpp",
    "stage/hive_sites.cpp",
    "stage/nearest_actor.cpp",
    "stage/hot_spring.cpp",
    "stage/wall_hazard.cpp",
    "stage/hand_grip.cpp",
    "stage/hand_trap.cpp",
    "stage/trap_hand.cpp",
    "stage/seal_gates.cpp",
    "stage/seal_draw.cpp",
    "stage/seals.cpp",
    "stage/spikes.cpp",
    "stage/trap_cannon.cpp",
    "stage/trap_master.cpp",
    "stage/trap_shadows.cpp",
    "stage/trap_zones.cpp",
    "stage/gear_traps.cpp",
    "stage/gears.cpp",
    "stage/guillotines.cpp",
    "stage/bamboo.cpp",
    "stage/breakable.cpp",
    "stage/props.cpp",
    "stage/prop_handlers.cpp",
    "stage/prop_hit.cpp",
    "stage/stage4_walls.cpp",
    "stage/prop_particles.cpp",
    "stage/shard.cpp",
    "stage/shard_data.cpp",
    "stage/shard_slots.cpp",
    "stage/scenery_tasks.cpp",
    "stage/falling_panels.cpp",
    "stage/prop_task.cpp",
    "stage/fixtures.cpp",
    "stage/scenery_files.cpp",
    "stage/event_gates.cpp",
    "stage/event_door.cpp",
    "stage/drop_doors.cpp",
    "stage/door_zone.cpp",
    "stage/door_slide.cpp",
    "stage/door_data.cpp",
    "stage/door_lock.cpp",
    "stage/register_door.cpp",
    "stage/doors.cpp",
    "stage/water_region.cpp",
    "stage/map_select.cpp",
    "stage/map_area.cpp",
    "stage/map_bounds.cpp",
    "stage/map_coordinates.cpp",
    "stage/map_draw.cpp",
    "stage/map_markers.cpp",
    "stage/map_objectives.cpp",
    "stage/map_tiles.cpp",
    "stage/mini_map.cpp",
    "stage/checkpoint.cpp",
    "stage/restore_player.cpp",
    "stage/pause_objective.cpp",
    "draw/pause_screen.cpp",
    "stage/terrain_contact.cpp",
    "stage/terrain_edges.cpp",
    "stage/actor_voice.cpp",
    "stage/enemy_reactions.cpp",
    "stage/enemy_pursuit.cpp",
    "stage/enemy_aim.cpp",
    "stage/enemy_tactics.cpp",
    "stage/guard_tactics.cpp",
    "stage/boss_attacks.cpp",
    "stage/boss_tactics.cpp",
    "stage/fight_bs00.cpp",
    "stage/fight_bs01.cpp",
    "stage/fight_bs02.cpp",
    "stage/fight_bs03.cpp",
    "stage/fight_bs04.cpp",
    "stage/fight_bs05.cpp",
    "stage/fight_bs05alternate.cpp",
    "stage/fight_bs06.cpp",
    "stage/fight_bs08.cpp",
    "stage/fight_bs10.cpp",
    "stage/fight_bs11.cpp",
    "stage/fight_bs13.cpp",
    "stage/fight_bs18.cpp",
    "stage/fight_bs19.cpp",
    "stage/fight_bs21.cpp",
    "stage/fight_bs22.cpp",
    "stage/fight_duel.cpp",
    "stage/fight_contact.cpp",
    "stage/fight_counter.cpp",
    "stage/fight_em00.cpp",
    "stage/fight_em02.cpp",
    "stage/fight_em09.cpp",
    "stage/fight_ranged.cpp",
    "stage/fight_special.cpp",
    "stage/fight_variants.cpp",
    "stage/enemy_investigation.cpp",
    "stage/guard_dialogue.cpp",
    "stage/guard_conversation.cpp",
    "stage/guard_scenery.cpp",
    "stage/idle_guard.cpp",
    "stage/civilian_motion.cpp",
    "stage/civilian_turn.cpp",
    "stage/civilian_gestures.cpp",
    "stage/civilian_alert.cpp",
    "stage/civilian_escape.cpp",
    "stage/civilian_patrol.cpp",
    "stage/guard_patrol.cpp",
    "stage/enemy_script.cpp",
    "stage/enemy_command.cpp",
    "stage/guard_search.cpp",
    "stage/boss_search.cpp",
    "stage/guard_watch.cpp",
    "stage/enemy_threat.cpp",
    "stage/enemy_switch.cpp",
    "stage/enemy_engage.cpp",
    "stage/enemy_attention.cpp",
    "stage/footsteps.cpp",
    "stage/surfaces.cpp",
    "camera/collision.cpp",
    "camera/tracking.cpp",
    "camera/controller.cpp",
    "camera/player.cpp",
    "camera/follow.cpp",
    "camera/look.cpp",
    "camera/modes.cpp",
    "camera/terrain.cpp",
    "camera/orbit.cpp",
    "camera/regions.cpp",
    "camera/presets.cpp",
    "camera/zones.cpp",
    "camera/shake.cpp",
    "camera/anchors.cpp",
    "camera/event.cpp",
    "camera/shots.cpp",
    "camera/data.cpp",
    "camera/load.cpp",
    "camera/motion.cpp",
    "camera/state.cpp",
    "camera/setup.cpp",
    "camera/projection.cpp",
    "camera/views.cpp",
    "camera/depth.cpp",
    "camera/aim.cpp",
    "camera/angles.cpp",
    "math/inverse.cpp",
    "stage/player_camera.cpp",
    # All active geometry, material and actor contact queries now live in Rust.
    *("collision/" + p.name for p in Path("src/collision").glob("*.cpp")),
    "math/random.cpp",
    "results/continue.cpp",
    "results/game_over.cpp",
    "results/score.cpp",
    "results/prizes.cpp",
    "results/rewards.cpp",
    # All inventory, bag operations, and item tables are owned in Rust.
    # The unused presets directory has no reader.
    *("items/" + p.name for p in Path("src/items").glob("*.cpp")),
}

flags = [
    "--target=wasm32-unknown-unknown", "-std=c++17", "-O2", "-ffreestanding",
    "-ffp-contract=off", "-fno-strict-aliasing", "-fno-exceptions", "-fno-rtti",
    "-fno-threadsafe-statics", "-ffunction-sections", "-fdata-sections",
    "-fwrapv", "-fshort-wchar", "-fno-builtin", "-D__stdcall=", "-D__declspec(x)=",
    "-Wno-c++11-narrowing", "-Wno-dynamic-class-memaccess", "-Wno-nontrivial-memcall",
    "-Wno-switch", "-Wno-pointer-bool-conversion", "-Wno-tautological-constant-out-of-range-compare",
]
(out / "flags").write_text("\n".join(flags) + "\n")


def compile_unit(source):
    obj = Path("obj") / (str(source).replace("/", "_") + ".o")
    subprocess.run([out / "bin/clang++", *flags, "-I", include, "-c", source, "-o", obj], check=True)
    return obj


sources = sorted(p for p in Path("src").rglob("*.cpp") if str(p.relative_to("src")) not in excluded)
with concurrent.futures.ThreadPoolExecutor(max(1, int(os.environ["NIX_BUILD_CORES"]))) as pool:
    objects = list(pool.map(compile_unit, sources))
subprocess.run([out / "bin/wasm-ld", "-r", "-o", out / "game.o", *objects], check=True)
