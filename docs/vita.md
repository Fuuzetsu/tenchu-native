# PlayStation Vita

The experimental Vita homebrew build runs **Tenchu: Shinobi Gaisen**
(SLPS-019.01) from your own Japanese PlayStation disc. You can select
training or any of the ten missions, choose Rikimaru or Ayame, pack items
and save mission results. The VPK contains no game data or BIOS.

## Install

1. On a Vita that can already run homebrew, install **tenchu-vita.vpk**
   from the [game releases](https://github.com/Fuuzetsu/tenchu-native/releases)
   using VitaShell. For Vita3K, use its VPK installer.
2. On your computer, open your disc's CUE file as text and find the BIN
   named just above `TRACK 01 MODE2/2352`. Copy that **raw Track 1 BIN**
   to the Vita as **`ux0:data/tenchu/gaisen.bin`**. Create the folders
   if needed. Keep your original dump and its names intact. A combined
   BIN with Track 1 at the start also works. A cooked ISO lacks the audio
   sectors. You do not need the CUE or additional tracks on the Vita.
   In Vita3K, put the copy under `ux0/data/tenchu/` in the emulator's
   file system.
3. Start **Tenchu Native**. The game checks the disc at startup.
   If the track is missing, copy it to the path on screen and press
   **Cross** to retry.

Install future VPKs over the same application (`TNCH00001`). Back up
`ux0:data/tenchu/progress.sav` and `progress.bak` first. The game saves
your selection at launch and updates progress at mission end. The backup
holds the previous checkpoint. If a write was interrupted and the main
file is missing, the game reads the backup. Saves do not resume mid-mission.

## Play

Use **Up/Down** to select a row and **Left/Right** to change its value.
Choose a mission, character, difficulty, layout and language. The launcher
stays in English. Press **Cross** for equipment, **Right** to pack an item,
**Left** to return it and **Cross** to start. **Circle** goes back.
Training provides a fixed kit.

| Vita control | Action |
| --- | --- |
| D-pad or left stick | Move and turn |
| Cross | Jump |
| Square | Draw weapon or attack |
| Circle or R | Crouch |
| L and directions | Look or aim |
| Right stick left / right | Previous / next item |
| Triangle | Use item |
| Hold Select | Map |
| Start | Pause, resume, retry or return to mission selection |

## Scope

This build uses a 4:3 software renderer, disc textures, in-game scenes,
the HUD and stereo sound. It runs the shared game logic at 30 ticks per
second independently of display updates. Frame rate and load times on
physical hardware remain unverified. Testing has been in Vita3K and with
disc-backed tests of the shared code. The Vita launcher skips the original
title flow, movies and endings. This version omits the mission editor,
Trials, network play, graphics presets, HD packs, Tenchu 2 and Return
from Darkness.

## Build from source

On x86-64 Linux with Nix flakes, run `nix build .#vita`. The VPK and
`SHA256SUMS` appear in `result/`. The flake pins Rust, its standard library
sources and VitaSDK. To check the mission openings with your own disc,
run the following from the repository root.

```sh
TENCHU_VITA_BIN=/path/to/gaisen.bin ./dev.sh cargo test --release -p tenchu-vita --test disc -- --ignored
```

The VPK includes the matching pthread-embedded source and licenses under
`licenses/`. To relink with a modified copy, unpack
`licenses/pthread-embedded.tar.gz`, build the modified library with the
VitaSDK pinned in `packaging/vita.nix`, and add a copy of your
`libpthread.a` over `$out/arm-vita-eabi/lib/libpthread.a` at the end of
the SDK's `installPhase`. Rebuild with `nix build .#vita` at the source
revision in `assets/build-info.json`. Include the matching modified
sources if you redistribute that build.
