Tenchu Native — Windows x64

Extract the whole archive. Double-click tenchu-native.exe and choose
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

To start directly from PowerShell, use the matching command.
  .\tenchu-native.exe play-taizen 'C:\Games\Tenchu\Shinobi Taizen.iso'
  .\tenchu-native.exe play-kurenai 'C:\Games\Tenchu\Tenchu Kurenai.iso'
  .\tenchu-native.exe play-rfd 'C:\Games\Tenchu\Return from Darkness.iso'
  .\tenchu-native.exe play 'C:\Games\Tenchu\game.cue'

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

The former tenchu-pc.exe is included for existing shortcuts and scripts.

Startup opens the last game you played. To choose each time you have
several games available, set F1 > General > Game at startup to Ask every time.
One playable game opens directly. An explicit disc path takes priority.
F1 > General > Controls remaps keyboard/controller inputs and saves the bindings.
F1 > Vibration adjusts global and per-action controller strength (0-200%).

Gaisen movies use the built-in decoder when FFmpeg is absent.
For video export or browser preparation, install Windows FFmpeg and add its
bin directory to PATH, or set:
  $env:TENCHU_FFMPEG = 'C:\Tools\ffmpeg\bin\ffmpeg.exe'
Windows builds are linked from https://ffmpeg.org/download.html.
An invalid explicit path reports an error. Remove the override or set
TENCHU_RUST_MOVIES=1 to use the built-in movie decoder.

For Shinobi Gaisen, keep the CUE and referenced BIN files
together. Startup verifies MAIN.EXE, MENU.EXE, ENDING.EXE and DATA.VOL against
the original SLPS-019.01 SHA-256 hashes. Add --quick to open the development launcher. F1 opens PC settings;
F6 opens the development launcher from the original menu.

For optional Gaisen artwork, put tenchu-hd.tar.zst from artwork-v5 beside
the executable/launcher. It is found and cached automatically. F1 > Visual assets
controls it. TENCHU_ASSET_PACK also accepts an archive or unpacked directory;
an empty value disables pack loading.
Mixed textures are reconstructed from your disc in Rust; Python is not needed.
Standalone saves/settings use %APPDATA%\tenchu-native, unless TENCHU_SAVE or
TENCHU_SETTINGS overrides the paths. No original disc assets are bundled.
If that directory is absent, the existing %APPDATA%\tenchu-shinobi-gaisen-pc
directory is used for both reading and writing, including all campaign folders.

F1 > General > Benchmarks runs fixed performance scenes and can select an
Auto-optimised preset for your FPS target. Presets / save as offers Low, Medium,
High, Ultra and persistent named user presets. Fresh preferences use Modern Low.

build-info.json and --version identify this download. Keep licenses/ with the
program. The dependency-source download covers shared libraries in the Linux
bundle; it is not needed for this Windows download. This executable is not
code-signed; obtain it from the project's release page and check SHA256SUMS.

Controller troubleshooting: F1 > General > Controls > Controller connection and
input test switches between SDL automatic (default), gilrs, XInput-only and
WGI-only modes without restarting. Saved choices still apply after upgrading.
For 8BitDo, select SDL automatic and press Start. If the pad does not respond,
check it in Windows (Win + R, joy.cpl) and reconnect in the model's Windows
mode (XInput if available). Use a Steam Gamepad layout with extra
buttons mapped to keyboard keys; keep the standard gamepad outputs enabled.
Select the intended device, test/release each button, add connection/Steam notes,
then Save diagnostic report after comparing modes. See docs/controllers.md in
the source repository for the complete comparison checklist.
Keep the bundled SDL3.dll beside tenchu-native.exe. No separate SDL install is needed.
