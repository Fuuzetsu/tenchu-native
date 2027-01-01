# Tenchu Native

<a href="https://recomplauncher.com/game/tenchu-native"><picture><source media="(prefers-color-scheme: dark)" srcset="https://recomplauncher.com/assets/press/launcher/badge-light.svg"><img alt="Get it on RecompLauncher" src="https://recomplauncher.com/assets/press/launcher/badge-dark.svg" height="48"></picture></a>

A portable Rust engine for **Tenchu: Shinobi Gaisen**, **Tenchu 2**,
**Return from Darkness** and **Tenchu Kurenai** with original game logic
and optional modern graphics.

**Each game runs with its own disc.** Choose the
game you want to play. The launcher remembers your selection on desktop.
[RecompLauncher setup](docs/install.md#recomplauncher) gives each game its own library tile.

| Game | Disc to select |
| --- | --- |
| [Shinobi Gaisen](docs/install.md) | Japanese PlayStation SLPS-019.01 |
| [Tenchu 2](docs/tenchu2-native.md) | Japanese PlayStation SLPS-030.40 |
| [Return from Darkness](docs/rfd.md) | Xbox USA/Asia 41560026, full ISO or game-partition XISO |
| [Tenchu Kurenai](docs/kurenai.md) · desktop and Android preview | Japanese PlayStation 2 SLPS-25384 ISO or CHD |

Keep PlayStation **.cue** files with their referenced **.bin** files, or use a raw CD **.chd**.
No PlayStation BIOS is needed. Original game data is not included.
The browser and experimental homebrew builds for [PlayStation Vita](docs/vita.md),
[PlayStation 2](docs/ps2.md), [PlayStation 4](docs/ps4.md) and [PlayStation 5](docs/ps5.md) support
Shinobi Gaisen. The console builds open directly at mission selection.

On desktop and Android, Shinobi Gaisen includes all ten missions, training, the original menus,
endings and the mission editor. Japanese Tenchu 2 has its own native
campaign. See [supported features and remaining limits](docs/tenchu2-native.md).

[Network multiplayer](docs/network-multiplayer.md) supports shared missions
and arena modes in Gaisen and two-player rooms in Tenchu 2, RFD and Kurenai.
Each player has their own camera. Gaisen rooms support more than two
players across desktop, Android and browser clients.

## Download and play

Open [Releases](https://github.com/Fuuzetsu/tenchu-native/releases).
Choose a versioned release for normal play, or
[HEAD (development)](https://github.com/Fuuzetsu/tenchu-native/releases/tag/head)
for the latest successful `master` build. Download your platform's archive under
**Assets**. Extract desktop and browser archives completely.
The [workflow](.github/workflows/build.yml) publishes version tags and refreshes
HEAD on `master`; release downloads do not have the Actions artifact expiry.
[What's changed](CHANGELOG.md).

[Step-by-step installation, HD artwork and updates](docs/install.md).

Formerly **Tenchu: Shinobi Gaisen PC**. New builds use `tenchu-native`;
`tenchu-pc` remains available for existing shortcuts and scripts. Older releases
(through v0.37.1) contain only `tenchu-pc`. Desktop saves/settings are found
automatically in their previous directories. [Upgrade details](docs/install.md#tenchu-native-rename).

| Platform | Download | Run |
| --- | --- | --- |
| Windows x64 | `tenchu-windows-x86_64.zip` | Double-click `tenchu-native.exe` and select your game disc. |
| Linux Intel/AMD | `tenchu-linux-x86_64.tar.gz` | Run `./tenchu-native`; keep the whole extracted directory together. |
| Linux ARM64 | `tenchu-linux-aarch64.tar.gz` | Same as Linux above. |
| Android ARM64 (9+) | `tenchu-android-arm64.apk` | Install the APK, then import your disc folder and optional HD pack. [Android guide](docs/android.md). |
| PlayStation Vita (experimental) | `tenchu-vita.vpk` | Install the VPK and copy Gaisen Track 1 to `ux0:data/tenchu/gaisen.bin`. [Vita guide](docs/vita.md). |
| PlayStation 2 (experimental) | `tenchu-ps2.zip` | Extract to FAT32 USB, add Gaisen Track 1 as `tenchu/gaisen.bin` and launch `tenchu/tenchu.elf`. [PS2 guide](docs/ps2.md). |
| PlayStation 4 (experimental) | `tenchu-ps4.zip` | Use the standalone homebrew PKG or shadPS4 folder. Add Gaisen Track 1 at `/data/tenchu/gaisen.bin`. [PS4 guide](docs/ps4.md). |
| PlayStation 5 (experimental) | `tenchu-ps5.zip` | Install the core in PS5 RetroArch and load your raw Gaisen Track 1 as `tenchu.gaisen`. [PS5 guide](docs/ps5.md). |
| Browser | `tenchu-wasm32.tar.gz` | Prepare your disc assets and serve the folder; see below. |
| Apple Silicon Mac | Build from source below | A real Mac runtime test is still needed. |

Or launch directly: `tenchu-native play "/path/to/game.cue"` (Windows:
`.\tenchu-native.exe play "C:\Games\Tenchu\game.cue"`). Linux downloads include their
shared libraries; Nix is not needed to run them. Use your OS's GPU drivers.
Launch without a path to reuse your last verified disc. If it is unavailable,
the launcher checks your other saved games before reopening the picker.
An explicit path always wins.
Opening/ending movies use the built-in decoder when **FFmpeg** is absent.
Video export and browser preparation require FFmpeg.
[Platform details](docs/guide.md#build-and-inspect-a-disc).

**F1** opens settings. **Tools → Benchmarks… → Auto-optimise graphics** tests your
hardware and saves **Auto-optimised** for your chosen FPS target. Low/Medium/High/
Ultra are available under **Presets / save as…**, along with save/rename for your
own presets. New installs use Modern Low; existing preferences are kept.
**F8** toggles original graphics. **F6** opens the quick launcher or, when you
start directly from Tenchu 2, its mission selection screen.
**F1 → Controls** remaps keyboard/controller inputs and saves your bindings.
**F1 → Vibration** sets global and per-action controller strength.
For bug reports, **F1 → Tools → Save diagnostic report…** exports portable JSON
with settings, build/GPU details, timings and gameplay state. See [diagnostics](docs/diagnostics.md).
**F7** opens the [randomizer](docs/randomizer.md): shareable seeds, full-disc player/
enemy pools, stage and item blacklists, HP and loadout rules, with separate run progress.
The title's **Mission editor** (or **F10** from the menus) opens all 16 original
trials and a [custom mission editor](docs/guide.md#mission-editor).
[Controls](docs/guide.md#play) · [Benchmarks and measured improvements](docs/performance.md)

## Build from source

[Nix](https://nixos.org/download/) with flakes enabled supplies the pinned Rust toolchain and dependencies:

```sh
nix build
./result/bin/tenchu-native play '/path/to/game.cue'
```

For development: `./dev.sh cargo run --release -- play '/path/to/game.cue'`.
Linux can cross-build Windows with `nix build .#windows`.
[Build and platform checks](docs/guide.md#build-and-inspect-a-disc).

## Browser

Extract the browser download into `web/`, then use a native build to prepare assets:

```sh
tenchu-native prepare-web '/path/to/game.cue' web/data
python3 web/serve-web.py web
```

Open **http://127.0.0.1:8000**. WebGPU is preferred; WebGL2 is available in the
renderer selector. Assets load from your server and cache in the browser.
From source, `./build-web.sh '/path/to/game.cue'` builds and prepares the site.
[Browser details](docs/guide.md#browser-build).

For HD artwork, download **`tenchu-hd.tar.zst`** from the
[artwork-v3 release](https://github.com/Fuuzetsu/tenchu-native/releases/tag/artwork-v3)
and place it beside the executable/launcher (or in the source checkout). It is
found and cached automatically. **F1 → Visual assets → Replacement artwork**
enables it; Modern presets enable it too. `TENCHU_ASSET_PACK` also accepts a
custom archive or unpacked directory. Some textures are reconstructed from your
disc in Rust; no Python or image service is needed to play.
[Artwork, editing and provenance](artwork/README.md).
[Full feature guide](docs/guide.md) · [Demos](DEMOS.md)

This is an unofficial port. Original project code/resources use the [MIT License](LICENSE),
without warranty. See [third-party attribution](COPYING.md) and
[release status / maintainer instructions](docs/releases.md). The dependency-source
archive supplies source for copyleft libraries bundled with Linux; it is not
needed to play or for Windows/browser redistribution.
