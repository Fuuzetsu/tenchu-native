"""Compile the recovered scalar Xbox game with its 32-bit data layout."""
import concurrent.futures
import os
from pathlib import Path
import subprocess
import sys

out = Path(sys.argv[1])
include = out / "include"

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

# The WABT build uses one instance per game. No Xbox threads, graphics
# programs, CRT startup/shutdown, platform fonts or console error loops.
excluded = {
    "audio/thread.cpp",
    "model/shaders.cpp",
    "system/disc_error.cpp",
    "system/font_startup.cpp",
    "system/main.cpp",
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
