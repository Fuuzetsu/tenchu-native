"""Prepare layout declarations for the remaining local adapters."""
from pathlib import Path
import sys

out = Path(sys.argv[1])
include = out / "include"

# The bag now carries the stage rule number in the old callback slot.
path = include / "loadout.h"
text = path.read_text()
original = "int (*stageAction)(int item);"
assert original in text
path.write_text(text.replace(original, "unsigned itemStage;"))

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
void nativePlaceFlames(unsigned);
void nativeVisibleFlames(unsigned, int);
""")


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
with (include / "stage_collision.h").open("a") as header:
    header.write("\nvoid nativeDisable(CollisionGroup *, bool);\n")
# The WABT build uses one instance per game. No Xbox threads, graphics
# programs, CRT startup/shutdown, platform fonts or console error loops.
# Filenames are resolved from the disc once per instance.
path = include / "model.h"
text = path.read_text()
original = "extern const ModelFiles modelFiles[ModelResourceCount];"
assert original in text
path.write_text(text.replace(original, "extern ModelFiles modelFiles[ModelResourceCount];"))

flags = [
    "--target=wasm32-unknown-unknown", "-std=c++17", "-O2", "-ffreestanding",
    "-ffp-contract=off", "-fno-strict-aliasing", "-fno-exceptions", "-fno-rtti",
    "-fno-threadsafe-statics", "-ffunction-sections", "-fdata-sections",
    "-fwrapv", "-fshort-wchar", "-fno-builtin", "-D__stdcall=", "-D__declspec(x)=",
    "-Wno-c++11-narrowing", "-Wno-dynamic-class-memaccess", "-Wno-nontrivial-memcall",
    "-Wno-switch", "-Wno-pointer-bool-conversion", "-Wno-tautological-constant-out-of-range-compare",
]
(out / "flags").write_text("\n".join(flags) + "\n")
