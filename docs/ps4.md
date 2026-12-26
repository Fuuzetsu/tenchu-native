# PlayStation 4 homebrew

The experimental **Tenchu Native** PS4 app runs **Shinobi Gaisen**.
It starts directly at mission selection and works independently of
RetroArch. The PS4 ZIP includes both a homebrew package and the same
executable unpacked for shadPS4. It includes no game data or firmware.

## Set up your disc

Use your own Japanese **SLPS-019.01** disc. In its CUE, look for
`TRACK 01 MODE2/2352`. Copy the BIN named immediately above that line
as **`gaisen.bin`**. A single raw BIN starting at Track 1 also works.
Keep the original dump unchanged. A cooked ISO lacks the audio sectors.

Extract **`tenchu-ps4.zip`** and choose one of the following setups.

### PS4

1. Use a PS4 already set up to run OpenOrbis homebrew. The package
   cannot be installed on a stock console.
2. Install **`tenchu/tenchu.pkg`** with your homebrew package manager.
   Its title ID is `TNCH00004`.
3. Create **`/data/tenchu/`** and put **`gaisen.bin`** there. The
   application needs write access to the folder for progress saves.
4. Launch **Tenchu Native**. If the track was missing, put it in place
   and press **Cross** to retry.

### shadPS4

1. Keep **`tenchu/TNCH00004/`** intact, including `sce_sys/`.
2. In shadPS4's user directory, create **`data/tenchu/`** and put
   **`gaisen.bin`** inside it. On our Linux test installation this was
   `~/.local/share/shadPS4/data/tenchu/gaisen.bin`.
3. Open **`tenchu/TNCH00004/eboot.bin`** in the emulator. On Linux,
   from the extracted ZIP directory, the tested command is
   `shadps4 -g "$PWD/tenchu/TNCH00004/eboot.bin"`.

Use the emulator's configured controller bindings. The shadPS4 0.16.0
default keyboard bindings include the arrow keys, **N** for Cross,
**B** for Circle, **Enter** for Options and **Space** for the touchpad.

## DualShock 4

Use **Up/Down** to pick a row and **Left/Right** to change the mission,
character, difficulty, layout or language. The launcher stays in English.
Press **Cross** to choose equipment, **Right** to pack an item and
**Left** to put it back. Press **Cross** to start or **Circle** to go
back. Training has a fixed kit.

| Control | Action |
| --- | --- |
| D-pad or left stick | Move and turn |
| Cross | Jump |
| Square | Draw weapon or attack |
| Circle or R1 | Crouch |
| L1 and directions | Look or aim |
| L2 or R2 | Cycle items |
| Triangle | Use item |
| Hold the touchpad button | Map |
| Options | Pause, resume, retry or return to mission selection |

## Progress

The app saves at mission launch and at mission end. Keep **`progress.sav`**
and **`progress.bak`** next to the BIN. Back up both before updating.
The previous checkpoint is used if the current one is missing or damaged.
The app has no mid-mission saves.

## Scope and testing

Training and the ten missions support both characters, equipment,
in-game scenes and stereo sound. The shared software renderer scales a
360×270 image by four, centered in a 1920×1080 output. The game targets
30 logic updates per second and mixes 48 kHz stereo audio. The original
title menus, movies, endings, mission editor, Trials, multiplayer,
graphics presets, HD packs, Tenchu 2 and Return from Darkness are outside
this build.

On Linux, shadPS4 0.16.0 ran the standalone executable through a missing
disc retry, equipment, Mission 1, pause and resume, training with Ayame
and a cold restart with Japanese selected. With a truncated main save,
the app recovered the previous selection from the backup. Emulator
audio output went silent during pause and resumed with the game.

A separate instrumented PS4 executable replayed the existing BizHawk
inputs, draw-skip schedule and swaps in the same emulator. All ten
missions completed. All 33,404 recorded game clock and RNG checks
matched. The replay rendered every tick and sent stereo samples through
AudioOut using an emulated audio device.

| Measurement | Result |
| --- | ---: |
| Mission time on the emulated clock, excluding loading | 1,147.0 s |
| Logic ticks including extra cinematic ticks | 34,304 |
| Average ticks per second | 29.91 |
| Slowest mission average | 29.56 (Mission 4) |

The test host used a Ryzen 9 9950X3D, Linux and Vulkan software rendering
with lavapipe. The timing measures game updates. Display refresh was not measured.
Physical PS4 controller, sound, storage and speed remain unverified. PS5 backward compatibility
has not been tested. The separate [PS5 build](ps5.md) uses PS5 RetroArch.

## Build from source

On x86-64 Linux with Nix flakes, run `nix build .#ps4`. The output
directory contains `tenchu-ps4.zip` and `SHA256SUMS`. The flake pins
OpenOrbis, LLVM, Rust and the package tool. The build extracts its own
PKG to check that its executable matches the unpacked copy. No Sony
SDK, firmware or game disc is needed to build.
