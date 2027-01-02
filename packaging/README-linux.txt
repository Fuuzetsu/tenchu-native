Tenchu Native — Linux

Extract the whole archive. Run ./tenchu-native and choose
your own disc for the game you want to play.

  Shinobi Taizen         Japanese PSP ISO or CHD (ULJS-00018)
  Tenchu Kurenai         Japanese PS2 ISO or CHD (SLPS-25384)
  Return from Darkness   Xbox ISO or XISO (41560026)
  Tenchu 2               Japanese CUE or raw CD CHD (SLPS-030.40)
  Shinobi Gaisen         Japanese CUE or raw CD CHD (SLPS-019.01)

With RecompLauncher, select your disc in Easy Setup for the game you want.
Each library tile opens its game directly. RecompLauncher sessions keep
settings, logs and separate saves for each game under recompdata/. Existing
standalone profiles stay in place.

To start directly from a terminal, use the matching command.
  ./tenchu-native play-taizen '/path/to/Shinobi Taizen.iso'
  ./tenchu-native play-kurenai '/path/to/Tenchu Kurenai.iso'
  ./tenchu-native play-rfd '/path/to/Return from Darkness.iso'
  ./tenchu-native play '/path/to/game.cue'

For Shinobi Taizen, connect Time of the Assassins (Europe, ULES-00277)
in F1 > Settings to add English, French, German, Spanish and Italian.
F6 opens practice and local multiplayer. Keep the included
FFmpeg player with the game for Shinobi Taizen music and movies.
Optional Shinobi Taizen HD artwork is available in F1 > Visual assets.
Choose Download and install, then enable Replacement artwork. For manual
installation, place tenchu-taizen-hd.tar.zst beside the game launcher.
See docs/taizen.md in the source repository.

For Tenchu Kurenai, turn on F1 > General > English menu guide for help
with the Japanese menus. Press P for Start, Shift for Circle and Space
for Cross. F6 opens practice without changing campaign saves.
See docs/kurenai.md in the source repository.

For Return from Darkness, start a campaign at the Xbox title screen or
use F6 for practice. Practice leaves campaign saves unchanged. Use F1 for
controls, graphics, save states and rewind. Local multiplayer works offline.
Xbox Live is unavailable. See docs/rfd.md in the source repository.

The former tenchu-pc launcher is included for existing shortcuts and scripts.

Startup opens the last game you played. To choose each time you have
several games available, set F1 > General > Game at startup to Ask every time.
One playable game opens directly. An explicit disc path takes priority.
F1 > General > Controls remaps keyboard/controller inputs and saves the bindings.
F1 > Vibration adjusts global and per-action controller strength (0-200%).

This archive includes the program's shared libraries and dynamic loader. Nix
is not required. Keep lib/, libexec/ and share/ beside the tenchu-native launcher;
do not launch libexec/tenchu-native directly. Use the archive matching your CPU:
x86_64 for ordinary Intel/AMD PCs, aarch64 for 64-bit ARM Linux.

An installed Vulkan or OpenGL GPU driver, a graphical desktop and working
desktop audio are required for gameplay. GPU drivers are supplied by your OS.
Gaisen movies use the built-in decoder when FFmpeg is absent.
For video export or browser preparation, install FFmpeg through your distribution
or set TENCHU_FFMPEG to its executable. An invalid explicit
path reports an error; remove it or set TENCHU_RUST_MOVIES=1 for built-in playback.

For Shinobi Gaisen, keep the CUE and referenced BIN files
together. Startup verifies MAIN.EXE, MENU.EXE, ENDING.EXE and DATA.VOL against
the original SLPS-019.01 SHA-256 hashes. Add --quick to open the development launcher. F1 opens PC settings;
F6 opens the development launcher from the original menu.

For optional Gaisen artwork, put tenchu-hd.tar.zst from artwork-v5 beside
the executable/launcher. It is found and cached automatically. F1 > Visual assets
controls it. TENCHU_ASSET_PACK also accepts an archive or unpacked directory;
an empty value disables pack loading.
Mixed textures are reconstructed from your disc in Rust; Python is not needed.
Standalone saves/settings use the normal XDG directories, or TENCHU_SAVE/TENCHU_SETTINGS.
New installs use tenchu-native under those roots. Existing
tenchu-shinobi-gaisen-pc directories are used if the new directories are absent;
their saves, campaign folders, settings and artwork stay together.
No disc image or extracted game assets are included.

F1 > General > Benchmarks runs fixed performance scenes and can select an
Auto-optimised preset for your FPS target. Presets / save as offers Low, Medium,
High, Ultra and persistent named user presets. Fresh preferences use Modern Low.

The file picker uses your desktop portal, with Zenity as a fallback. If neither
is installed, use the explicit play command above.

build-info.json and --version identify this download. Keep licenses/ with the
program. The matching dependency-source archive is provided on the release page
for rebuilding/redistribution; it is not needed to play.

Controller troubleshooting: F1 > General > Controls > Controller connection and
input test switches between gilrs (default) and SDL without restarting. Windows
also offers XInput-only / WGI-only modes. Use a Steam Gamepad layout with extra
buttons mapped to keyboard keys; keep the standard gamepad outputs enabled.
Select the intended device, test/release each button, add connection/Steam notes,
then Save diagnostic report after comparing modes. See docs/controllers.md in
the source repository for the complete comparison checklist.
