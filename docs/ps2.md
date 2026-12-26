# PlayStation 2 homebrew

This experimental build runs **Tenchu: Shinobi Gaisen** from your own
Japanese PlayStation disc (SLPS-019.01). It includes training, all ten
missions, both heroes, equipment, in-game scenes, stereo sound and
progress saves. The ZIP contains no game data or BIOS.

A [separate Tenchu 2 test build](#tenchu-2-test-build) uses the Japanese
sequel's disc. Both use the same PS2 video, controller and storage drivers.

## Install

Find `TRACK 01 MODE2/2352` in your disc's CUE sheet. Copy the raw BIN
named immediately above it as **`gaisen.bin`**. Leave your original dump
intact. A single BIN starting at Track 1 also works. A cooked ISO lacks
the audio sectors. The PS2 only needs the raw data track.

### USB

1. Extract **`tenchu-ps2.zip`** to the root of a writable FAT32 USB drive.
2. Put the copied track at **`tenchu/gaisen.bin`**, alongside
   **`tenchu/tenchu.elf`**.
3. On a PS2 set up for homebrew, connect a controller to port 1 and
   launch **`mass:/tenchu/tenchu.elf`**. Leave the drive connected
   throughout play. The USB path has yet to be tested on hardware.

### Play! emulator

Extract the ZIP and launch **`tenchu/tenchu.elf`** directly. Put
**`gaisen.bin`** in the root of the emulator's writable **`host:`**
drive. For the Play! libretro core tested on Linux, this is
`$XDG_CONFIG_HOME/Play Data Files/vfs/host/` (normally
`~/.config/Play Data Files/vfs/host/`). Use the emulator's 4:3 display
setting. Other emulators need to launch the ELF via `host:` or `host0:`
and support file reads and writes through `host:`.

In PCSX2, enable host filesystem access for this trusted homebrew and
put `gaisen.bin` beside the ELF in its own writable folder. A failed
open on this device can give the same error for an absent file and a
permission problem. The port checks the directory before creating a
save. If you see **Cannot read progress**, back up `progress.sav` and
`progress.bak` and check their permissions. The compatibility checks
simulated PCSX2's file errors in Play!. Full PCSX2 testing is pending.

The launcher checks `MAIN.EXE` on startup. Hold **Select** during startup
to check the complete base artwork too. Allow extra time for the scan.
If the track is missing, put it in place and press **Cross** to retry.

## Play

Use **Up/Down** to choose a row and **Left/Right** to change mission,
character, difficulty, layout or language. The launcher stays in English.
Press **Cross** for equipment. Use **Right** to pack an item and **Left**
to put one back. **Cross** starts the mission and **Circle** goes back.
Training has a fixed kit.

| Controller | Action |
| --- | --- |
| D-pad or left stick | Move and turn |
| Cross | Jump |
| Square | Draw weapon or attack |
| Circle or R1 | Crouch |
| L1 and directions | Look or aim |
| L2 or R2 | Cycle items |
| Triangle | Use item |
| Hold Select | Map |
| Start | Pause, resume, retry or return to mission selection |

The game saves your selection on mission launch and progress at mission
end. **`progress.sav`** and the previous checkpoint **`progress.bak`**
live next to the BIN. Back up both before updating the ELF. The game
tries the backup if the main file is missing or unreadable. There are
no mid-mission saves or memory card writes.

## Tenchu 2 test build

Build with `nix build .#ps2-tenchu2` on x86-64 Linux. Extract
`result/tenchu2-ps2.zip` and use **`tenchu/tenchu2.elf`**. Copy your own
Japanese **SLPS-030.40** raw MODE2/2352 Track 1 as **`tenchu2.bin`**
to the same USB or emulator location described above. The ELF loads
only Tenchu 2. It uses `tenchu2.sav` and `tenchu2.bak` for records and stock.
Back up these files before testing. Progress is written on the results
screen. Leaving an area early discards the current attempt.

- Use **Left/Right** to cycle through the 56 gameplay sequences, including
  later areas of a mission. **Up/Down** changes hero and **Select** changes
  difficulty. Press **Cross** to play. All three heroes are available.
- In equipment selection, the D-pad follows the original inventory grid.
  **Circle** packs an item, **Cross** removes one and **Start** launches.
  Hold **Select** and press **Start** to go back. Training has a fixed kit.
- In play, **Circle** guards and **R1** crouches. **Square** attacks,
  **Cross** jumps and **Triangle** uses the selected item. Press **Start**
  to pause, then **Start** to resume or **Select** to leave the mission.
- After a successful area, the launcher follows the game's sequence links,
  skipping movies and story scenes. **Cross** continues after results and
  **Circle** returns to selection.

This is an experimental single-player launcher. The original menus, story
presentation, training captions, editor and second player are absent.
The renderer and sound mix cover the main gameplay elements. Shadows,
weather, some effects, transitions and voices can differ or be missing.
A PS2 build of the existing Japanese training comparison matched all
2,320 complete recorded updates in Play! with no corrections after
initialization. The recording ends during the next update. Opening every
area is a separate smoke test. Full campaign completion is unverified.

In Play!, an instrumented ELF loaded the 56 areas in succession and
drew and mixed the first 45 updates of each with no controller input.
The 2,520 updates averaged 12.15 ms of work per tick, excluding loading
and deliberate waits. The slowest opening averaged 20.51 ms (sequence
22). The longest individual tick took 40.68 ms. The peak allocation
reached 18.10 MiB into the 19 MiB Rust heap. Longer play and heavy
combat may need more memory.

For the portable opening and sound-bank checks with your own track, run

```sh
TENCHU2_BIN=/path/to/tenchu2.bin ./dev.sh cargo test --release -p tenchu-console --test tenchu2 -- --include-ignored
```

### Tenchu 3

Neither ELF plays Tenchu 3. The native [Return from Darkness](rfd.md)
campaign uses the Xbox game. Its current implementation reserves 128 MiB
of contiguous memory before stage resources. The PS2 has 32 MiB of main
memory. A port would need a different memory and rendering design.
Wrath of Heaven is supported as a resource disc in the desktop engine.
It has no standalone native campaign here.

## Shinobi Gaisen performance and limits

An instrumented PS2 ELF ran the existing BizHawk campaign replay in
Play! (libretro 2026-07-11, Linux, OpenGL, `host:` storage). All ten
missions reached completion. The 33,404 recorded updates matched the
retail clock and RNG using the recording's draw-skip and swap schedule.
The run included audio mixing, GS drawing and the extra cinematic ticks.
Mission loading and launcher time are excluded.

| Measurement | v0.83.0 | Cached textures | Cache and audio changes |
| --- | ---: | ---: | ---: |
| Elapsed emulated seconds | 1,143.92 | 1,143.89 | 1,143.87 |
| Logic ticks | 34,304 | 34,304 | 34,304 |
| Frames submitted | 32,089 | 33,228 | 34,304 |
| Average frames per second | 28.05 | 29.05 | 29.99 |
| Fewest frames in a full second | 5 | 6 | 29 |
| Seconds with fewer than 26 frames | 168 | 71 | 0 |
| Seconds with fewer than 10 frames | 18 | 16 | 0 |
| 99th percentile frame gap | 87.2 ms | 76.4 ms | 47.3 ms |
| Longest frame gap | 219.4 ms | 218.9 ms | 68.5 ms |

Each pass covers 1,139 full, non-overlapping seconds starting at each
mission's first update. Frame gaps use GS submission times on the emulated
EE clock. The slowest second in v0.83.0 began 148 seconds into mission 5.
Texture uploads in mission 1 fell from 535 to 38 KiB per frame with the
cache change alone. The other large cost was mixing sound effects. Once a
voice reaches a stationary sustain level, the mixer can skip its envelope
calculation while continuing to play every sample. No voices were removed.

A repeat after integrating the Tenchu 2 renderer again submitted 34,304
frames in 1,143.89 emulated seconds. The lowest full second stayed at
29 frames. The 99th percentile gap was 50.5 ms and the maximum was
69.6 ms. All 33,404 retail checks matched on each pass.

These are replay results on Play! with an unthrottled host and no display
readback. A submission is not a guarantee that every frame reached the
screen. PCSX2 and real hardware timings remain unverified. Wall-clock
speed depends on the host. Busy scenes can show fewer frames, and a full
audio queue can cut sound short. Live play runs 30 logic ticks per second independently
of drawing. The GS renders at 512×448 with depth testing and indexed
textures. Blending and rasterization can differ from the original
PlayStation. Console speed, USB streaming and physical controller
compatibility still need hardware testing.

The Gaisen launcher goes straight to mission selection. It omits the
original title menus, movies, endings, mission editor, Trials, network
play, graphics presets and HD packs.

## Reporting slowdowns

For a local measurement, put an empty `benchmark.txt` beside the ELF
on `host:` before boot. Play the slow section and pause with **Start**.
Copy `performance.csv` before pausing again. Going back to a menu replaces
the file with the first 20 minutes of the latest uninterrupted play interval.
Remove the marker and restart to disable logging. The port keeps counters
in memory and only writes the file on return to a menu.

Each row gives elapsed second, duration in microseconds, logic ticks,
submitted frames, longest gap in microseconds and texture upload bytes.
Use rows of 1,000,000 microseconds for FPS. Include the mission, character,
location, emulator version, speed percentage, EE cycle and skip settings,
renderer, host CPU and GPU with the CSV. A low emulator speed percentage
can make the game slow even when it submits 30 frames per emulated second.
Keep the disc, BIOS and save files private.

## Build from source

On x86-64 Linux with Nix flakes, run `nix build .#ps2`. The ZIP and
`SHA256SUMS` appear in `result/`. The flake pins Rust, its standard
library sources and PS2DEV. The ELF includes the PS2SDK USB and audio
modules. To test the shared campaign with both heroes and your own
track, use the same disc test as the Vita port.

```sh
TENCHU_VITA_BIN=/path/to/gaisen.bin ./dev.sh cargo test --release -p tenchu-vita --test disc -- --ignored
```
