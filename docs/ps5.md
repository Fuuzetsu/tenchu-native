# PlayStation 5 homebrew

This experimental build of **Tenchu Native** runs **Shinobi Gaisen**
through [PS5 RetroArch v4.7.0-beta-4](https://github.com/mihawk-99/PS5_RetroArch/releases/tag/v4.7.0-beta-4).
It needs that homebrew frontend already running on your PS5. The ZIP
contains a native core for its loader. Stock consoles cannot install it
as a standalone game. Physical PS5 testing is pending.

## Install

1. Close RetroArch. Open its installed title folder, usually
   `/data/homebrew/PPSA99169/`. Back up `savefiles/` if updating.
2. Extract **`tenchu-ps5.zip`** there. Merge the folders so that
   `cores/tenchu_libretro.so` and `info/tenchu_libretro.info` sit
   alongside the existing cores and their info files. Keep the other
   cores and settings in place.
3. Use your own Japanese **SLPS-019.01** disc. Find
   `TRACK 01 MODE2/2352` in the CUE and copy the BIN named immediately
   above that line to **`content/tenchu.gaisen`**. A single BIN starting
   at Track 1 works too. Keep your original dump intact. The new
   extension lets RetroArch identify this game. A cooked ISO lacks
   the audio sectors.
4. Start the **RetroArch** menu. Choose **Load Core → Tenchu Native**
   and **Load Content → /app0/content/tenchu.gaisen**. The game checks
   `MAIN.EXE` and opens mission selection. Leave the track available
   while playing.

Use the RetroArch menu for manual loading. Other PS5 frontends and
desktop cores use different loaders. No BIOS, game data or frontend
is included.

## DualSense

Press **Up/Down** to select a row, then **Left/Right** to change the
mission, hero, difficulty, layout or language. The launcher stays in
English. Press **Cross** for equipment. **Right** packs an item and
**Left** puts it back. Press **Cross** again to begin or **Circle**
to go back. Training has a fixed kit.

| Default control | Action |
| --- | --- |
| D-pad or left stick | Move and turn |
| Cross | Jump |
| Square | Draw weapon or attack |
| Circle or R1 | Crouch |
| L1 and directions | Look or aim |
| L2 or R2 | Cycle items |
| Triangle | Use item |
| Hold touchpad button (Select) | Map |
| Options (Start) | Pause, resume, retry or return to mission selection |

## Progress

The core updates RetroArch save RAM on mission launch and at mission
end. Use **Close Content** to let RetroArch write the `.srm` file
under `savefiles/` before turning off the system. **Restart** returns to
the last saved selection. There are no mid-mission save states. If the
save checksum fails, close content and restore a backup before retrying.

## Scope and testing

Training, ten missions, both heroes, equipment, in-game scenes and sound
use the shared console campaign. The frontend requests 30 frames per
second. Each call during play advances one game tick, produces a
360×270 software frame in 4:3 and supplies 1,600 stereo sample frames
at 48 kHz. A slow frontend can slow play. The original title menus,
movies, endings, mission editor, Trials, multiplayer, graphics presets,
HD packs, Tenchu 2 and Return from Darkness are outside this build.

The packaged core ran through the PS5 frontend's own loader compiled
for Linux x86-64. Checks covered Mission 1, equipment, pause and audio
resumption, training as Ayame, Japanese selection, save reload and
rejection of damaged progress. RetroArch 1.22.2 on Linux also loaded
the same core through a test bridge to that loader, opened the track
and reloaded the 791-byte save. Physical DualSense input, display,
sound output, storage and performance on a console remain unverified.

An instrumented PS5 core also replayed all ten missions through the same
loader with the existing BizHawk input, draw-skip and swap recording.
All 33,404 recorded clock and RNG comparisons matched. The run produced
34,304 software frames and audio batches including the extra cinematic
ticks. On a Ryzen 9 9950X3D running Linux, the unpaced mission loops took
35.1 seconds in total, about 1.02 ms per tick. That measures host CPU work
without display, audio-device or frame pacing costs. PS5 frame rate is
unknown.

## Build from source

On x86-64 Linux with Nix flakes, run `nix build .#ps5`. Find
`tenchu-ps5.zip` and `SHA256SUMS` under `result/`. The flake pins Rust,
the frontend's linker script, ABI check and loader, the matching
RetroArch header and the PS5 library import declarations. No proprietary
SDK or disc is needed to build. The build checks the actual core with
a deliberately invalid track. Keep real tracks and saves outside the
source tree and ZIP.
