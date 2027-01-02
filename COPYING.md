# Distribution and attribution

The project's original code, documentation and resources are available under
the [MIT License](LICENSE), unless a file or its accompanying notice states
otherwise. This permits reuse, modification and redistribution, including
commercial use, with the copyright and license notice retained. The software
is provided as is, without warranty; see LICENSE for the full terms.

Third-party components retain their respective licenses. Binary downloads carry
their notices in `licenses/`; the Nix package installs them under
`share/doc/tenchu-native/`. The separate dependency-sources download
contains matching source, patches and build recipes for the copyleft shared
libraries in the portable Linux download, plus the unmodified MPL-2.0 Symphonia and wmv-decoder
media decoder crates used on all platforms. Keep it available beside game bundles.
`bundled-libraries.json` identifies the shipped libraries and their source entries.
Permissively licensed components retain their notices without a duplicate source
download; the archive excludes the Rust compiler and permissive Cargo dependencies.

The Linux, Windows and Android downloads include a separate FFmpeg
executable for PSP playback, built with networking disabled. The matching
source, build recipe, LGPL 2.1 text and FFmpeg notices are in
`licenses/ffmpeg/` on desktop and `assets/licenses/ffmpeg/` in the APK.

The Vita VPK links VitaSDK's pthread-embedded (LGPL-2.0-or-later, with
MIT-licensed Vita patches). It includes that library's source and notices,
the Newlib, libgloss and Vita header notices, and
[relinking instructions](docs/vita.md#build-from-source).

The PlayStation 2 ELF uses [PS2SDK](https://github.com/ps2dev/ps2sdk)
(Academic Free License 2.0), including its USB and audio modules. The
ZIP carries the SDK license and author list, Newlib, libgloss, dlmalloc,
Rust dependency and font notices. The SDK and build inputs are pinned in
[`packaging/ps2/default.nix`](packaging/ps2/default.nix).

The PlayStation 4 application uses the
[OpenOrbis toolchain](https://github.com/OpenOrbis/OpenOrbis-PS4-Toolchain)
and [LibOrbisPkg](https://github.com/OpenOrbis/LibOrbisPkg) as build tools.
Its startup code and C library come from [OpenOrbis musl](https://github.com/OpenOrbis/musl).
The ZIP includes the musl, dlmalloc, Rust dependency and font notices.
The toolchain and console system libraries are not distributed. See
[the pinned inputs](packaging/ps4/default.nix).

The PlayStation 5 core uses the libretro API header (MIT), Rust, dlmalloc
and the same fonts. The ZIP includes their notices. The build uses the
[PS5 RetroArch](https://github.com/mihawk-99/PS5_RetroArch) linker script,
ABI checker and loader for testing, and links against import declarations
from [ps5-payload-dev/sdk](https://github.com/ps5-payload-dev/sdk). The
frontend, loader and SDK are separate tools. See the pinned inputs in
[`packaging/ps5/default.nix`](packaging/ps5/default.nix).

The vendored gilrs 0.11.2 carries its MIT/Apache-2.0 licenses and the targeted
upstream vibration-worker shutdown fix. See [vendor/gilrs/PORT-PATCH.md](vendor/gilrs/PORT-PATCH.md)
for the source checksum, exact upstream commit and local changes. SDL's zlib
notice is included with the native dependency notices.
Windows SDL input also uses the Windows entries in gilrs' bundled
[SDL_GameControllerDB](vendor/gilrs/SDL_GameControllerDB/) to fill missing
DirectInput mappings. The [database license](vendor/gilrs/SDL_GameControllerDB/LICENSE)
and original mapping rows are retained in the source tree.

The outline and Japanese bitmap fonts are modified, renamed/subsetted OFL fonts;
their provenance and upstream notices are in their respective data directories.
The egui default fonts are covered by the Rust dependency notices. Image recipe
resampling/compositing carries the Pillow/PIL MIT-CMU notice in
`crates/tenchu-pc/data/image-compat/`. The portable movie decoder’s Huffman
table carries the MIT notice in `crates/tenchu-assets/data/mdec/`.

This is an unofficial reimplementation. Tenchu's original game data, artwork,
music and trademarks are not licensed by this project. Supply your own supported
disc. Do not redistribute the disc, extracted `data/` directories, BIOS files,
emulator memory captures or private reference images. The separately distributed HD
pack and disc-backed recipes have their own [provenance record](artwork/README.md);
the MIT grant covers original contributions, not underlying Tenchu designs or
trademarks. Additional artwork packs need their own distribution review.

[SOURCES.md](SOURCES.md) records the reverse-engineering and algorithm references.
It is provenance documentation, not a claim that the implementation was developed
in a clean room or a grant of rights to the original game.
