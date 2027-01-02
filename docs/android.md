# Android preview

The native port targets **64-bit ARM phones/tablets running Android 9 or newer**.
It uses the same Rust game logic and renderer as desktop, with touch controls, a native gamepad adapter
and Android file pickers. APKs are published alongside the desktop downloads; this is not a Google Play release.

## Download and install

Download **`tenchu-android-arm64.apk`** from the game's
[Releases](https://github.com/Fuuzetsu/tenchu-native/releases), open it
on your phone and allow installation from that source when Android asks. Update
by installing the newer APK over the old one; keep the app installed to retain
its imported disc, artwork and saves. The HEAD download follows `master`.
The launcher then imports your disc as described below.

The Tenchu Native rename changes the package to `org.tenchu.nativeport`. The
first renamed build installs separately from the old `org.tenchu.port` app;
its private discs, artwork and saves are not transferred automatically. Import
your discs/artwork into Tenchu Native again. Subsequent Tenchu Native updates
retain their data when installed over the existing app.

## Build and install from source

On x86-64 Linux with Nix:

```sh
./tools/build-android.sh
adb install -r target/android/arm64-v8a/tenchu-0.15.6-arm64-v8a.apk
```

The script prints the actual versioned filename. You can also copy the APK to the
phone and open it there. The pinned flake supplies Rust, Android SDK 35, NDK r27,
Java and packaging tools; the first build downloads these dependencies. Android
SDK license acceptance is scoped to the Android development shells.

Local builds use a development signing key in `private/android/debug.keystore`.
Keep that key to install updates over your own builds. It is never committed.
`TENCHU_ANDROID_KEYSTORE=/path/to/keystore` selects a separate signing key and
asks for its password; automation can supply `TENCHU_ANDROID_KEYSTORE_PASSWORD`.
Local builds signed with a different key cannot replace the official APK in place. APKs contain the program and license notices, not game
assets. Native libraries are aligned for 16 KiB memory pages.

For an x86-64 Android emulator, use `./tools/build-android.sh --emulator`.
Cross-target linting uses `nix develop .#android --command cargo clippy
--lib -p tenchu-pc -- -D warnings` (or `.#android-emulator`).

## Choose a game on startup

After importing a disc, use **Play** to start the game. The next time you
open the app from a fresh start, it opens the last game you played. To pick
a game on each fresh start, select **Settings → General → Game at startup →
Ask every time**. With several playable games, the chooser also appears if
there is no saved choice. One playable game opens directly.

Use Android's **Back** at the title screen to return to the launcher for
disc imports, artwork or reports. You can also choose **Stay in launcher**
in the game chooser. Returning to the launcher and recovering a crash report
both skip automatic startup.

## Play Shinobi Taizen

Choose **Play Shinobi Taizen** and import the Japanese PSP ISO or CHD
(ULJS-00018). For the other five languages, use **Import Tenchu 2, PS2,
PSP, Xbox or another disc…** to import the European Time of the Assassins
image (ULES-00277) as well. Reopen Shinobi Taizen, tap Settings, choose
a language and apply it to return to the title. The APK includes a decoder
for the opening movie, cutscenes and music. Press **Start** to skip a movie.
See the
[Taizen guide](taizen.md) for controls, missions and saves.

To install the optional HD pack v2 or update v1 on game version v0.95.1,
choose **Settings → Visual assets → Shinobi Taizen HD artwork → Download
and install**. You can also download
[`tenchu-taizen-hd.tar.zst`](https://github.com/Fuuzetsu/tenchu-native/releases/tag/taizen-artwork-v2)
and select **Import Shinobi Taizen HD artwork (.tar.zst)…** in the launcher.
Choose **Use local pack** if a previous in-game download is still active.
Enable **Replacement artwork** and turn Retro comparison off.

## Play Tenchu Kurenai

Choose **Play Tenchu Kurenai**, then **CHD, ISO, XISO or ZIP/TAR archive**.
Select the Japanese PS2 ISO or DVD CHD (SLPS-25384). The app copies the
image into private storage (about 2.9 GiB for the ISO). Once the import
finishes, tap **Play Tenchu Kurenai**
again. This game works independently of the other discs.

For the optional [Kurenai HD pack](kurenai-artwork.md), open **Settings →
Visual assets** in the game. Tap **Download and install** under **Tenchu
Kurenai HD artwork**. Turn on **Replacement artwork** and leave retro
comparison off. This works from v0.86.0.

If you already have `tenchu-kurenai-hd.tar.zst`, return to the launcher
and tap **Import Tenchu Kurenai HD artwork (.tar.zst)…**. Pick the
archive as it is, then reopen Kurenai. Choose **Use local pack** in
**Visual assets** if a downloaded pack is selected.

Use **Settings** to configure the touch controls, **Quick** to start a
practice episode, and Android **Back** to close a panel or open settings.
At the title screen, **Back** returns to the launcher. Suspending the game
disconnects a network room. See the [Kurenai guide](kurenai.md) for
campaign saves, co-op and current verification limits.

## Play Return from Darkness

Choose **Play Return from Darkness**. The first time, select **CHD, ISO, XISO
or ZIP/TAR archive** and choose your Xbox disc image (title ID 41560026).
Wait for the import to finish, then tap **Play Return from Darkness** again.
Allow about 7.3 GiB for a full Xbox ISO or 2.2 GiB for a trimmed XISO,
plus temporary space for archive extraction.
You can play with just this disc. At the title prompt, tap **Start** to
continue or **Quick** to choose a practice mission. See the [Xbox guide](rfd.md)
for campaign saves, co-op, rewind and compatibility.

For the optional [RFD HD pack](rfd-artwork.md), open **Settings → Visual
assets** while playing and choose **Download and install** for Return
from Darkness. To install offline, use **Import Return from Darkness HD
artwork** in the launcher and select `tenchu-rfd-hd.tar.zst`.

The touchscreen sends Xbox input on port one. Use the left stick to walk
and the right stick for the camera. LS and RS press the stick buttons. Use
**Settings → Touch controls** to mirror, resize or hide the overlay.
The system Back button opens settings during play and closes an open panel.
The Xbox **Back** button on the overlay goes to the game.

## Supply the Shinobi Gaisen disc and optional artwork

1. Copy your supported **Shinobi Gaisen (SLPS-019.01)** CUE and its BIN tracks into
   one folder on the phone, for example `Download/Tenchu`.
2. Open Tenchu and choose **Import Shinobi Gaisen… → CUE/BIN folder**, select that folder, and allow
   access. The app copies the files into its own storage and verifies the game.
   Firefox's comma-to-underscore filename changes and case differences are
   handled automatically. For other renamed tracks, choose the corresponding
   BIN when prompted. Android restricts selecting the Downloads root itself,
   so use a subfolder. Import needs roughly 750 MB of free space.
3. Optional HD artwork: after starting the game, open **Settings → Visual assets →
   Download and install** for the game you want. Version, size, progress and cancellation
   are shown; files are verified before activation. For an offline import, choose
   **Import Shinobi Gaisen HD artwork (.tar.zst)…** in the launcher and select the existing
   [HD pack](https://github.com/Fuuzetsu/tenchu-native/releases/tag/artwork-v5).
   It is validated and unpacked during import. Allow room for both the archive and
   its extracted contents. **Use local pack** in Settings switches from a downloaded
   pack back to the launcher import.
4. Tap **Play Shinobi Gaisen**. Subsequent launches reuse the imported disc and artwork.

For a raw CD CHD, choose **CHD or ZIP/TAR archive** and select the file.
The game reads the imported CHD directly. You can also import a ZIP or TAR. TAR.GZ/TGZ,
TAR.XZ/TXZ and TAR.ZST/TZST are supported too. Keep one disc per archive, with
its CUE and BIN filenames intact. Import runs in the background and needs room
for both the compressed input and unpacked disc temporarily; the copied archive
is removed afterwards. Subsequent launches use the unpacked copy.

Original files remain untouched. Preferences, campaign progress, custom presets,
TRIAL missions and imports live in Android's app storage; uninstalling the app
removes them. The usual F1 diagnostic/rewind/TRIAL/seed exports use Android's
Save dialog so you can put those files outside app storage.

### Reclaim disc space

Tap **Manage discs…** in the launcher. Pick the game and edition, review
the amount of space and tap **Remove**. The launcher deletes its private
ISO or CUE/BIN copy, including files unpacked from an archive. Choose
**Unused disc files** to clear leftover imports. Original files, saved games,
settings and HD artwork stay in place. You can reimport a disc later.

While the game is open use **Quick → Connect another disc… → Manage discs…**.
Removing Shinobi Gaisen closes that session. You can still launch an installed
copy of Japanese Tenchu 2 or Return from Darkness.

## Physical controllers

Connect an Android-recognized USB or Bluetooth gamepad before or during play.
**Settings → Controls…** uses the **Android (native)** backend and the
same controller binding format as desktop. The connection/input test shows
controller names, button states, both sticks and triggers; diagnostic exports
include device IDs and motion ranges. The first deliberate input selects a pad;
the device selector can choose one explicitly when several are connected.

Default controls follow the desktop pad layout: D-pad/left stick move, south
jumps, west attacks, east/R1 provide the original stance inputs, north uses an
item, L1 looks, L2/R2 change items, Select opens the map and Start pauses. Menu
confirm/back keep their physical positions and the selected menu convention
when gameplay buttons are rebound. Camera-relative controls use the right stick;
clicking it recenters the camera. Optional draw/sheathe, bandage and style actions
can be rebound or left unassigned.

Touch remains available alongside a controller. The Settings/Pause/Back touch
strip remains accessible when the other touch controls are hidden. After a focus
change, release held buttons and center the sticks before continuing; a removed
controller releases its gameplay input. Controller vibration is not implemented
on Android.

This adapter has source-based input fixtures and an ARM64 cross-build. Physical
USB/Bluetooth devices have not yet been verified. A useful device report includes
the phone/tablet, Android version, controller, connection type and a controller
input diagnostic, plus gameplay, menus, reconnect and Home/resume observations.

## Touch controls

- **Move** is the left stick. Hold it while pressing actions with other fingers.
- **Attack, Jump, Crouch, Item, Look, R1, Item −/+, Map** are the original
  controller inputs. They retain the game's selected original controller layout.
- **Settings** opens/closes F1; **Pause** pauses; **Back** opens the inventory or
  backs out of a menu. Android's Back action does the same.
- In retail menus, **×** confirms and **○** cancels by default; F1's confirmation
  preference can reverse them. **Start** begins a mission from the shop.
  **Quick** opens the fast mission launcher.
- Turn on **Camera-relative controls** under Settings → Movement to add a right
  camera stick. **Center** recenters it. Classic controls remain available.
- In **Settings → Touch controls…**, choose **Classic** for the
  original labels, **Xbox** for colored A/B/X/Y buttons or **PlayStation** for
  ×/○/□/△. The style changes only the overlay. Touch areas, button assignments
  and in-game prompts stay the same. On Return from Darkness the white and
  black Xbox buttons correspond to L1 and R1 in the PlayStation style.
- Adjust size, opacity, handedness and visibility in the same panel.
  Settings, Pause and Back stay available when the other controls are hidden.
- Choose **Edit layout…** and drag a button or stick to move it. The title bar
  moves the panel out of your way. Select a control to change its size or
  opacity. **Gameplay** and **Menus** preview the available controls.
  **Tap to hold** keeps a gameplay button pressed until the next tap. A green
  ring shows which buttons are held. Opening the tools or entering a menu
  releases them. Tap **Save** to apply your changes or **Discard** to cancel.
  **Reset control** and **Reset all** restore the default layout.
- Settings → Player model → **Choose player model…** opens the searchable model
  grid in its own panel on small screens.
- Tap menu controls directly and swipe lists to scroll. Text fields open a native
  Android editor with the software keyboard and normal selection/copy/paste;
  **Apply** returns the edited value to the game. In the free camera, the sticks
  move/look; Rise, Descend and Boost control flight, Center finds the player and
  Back returns to gameplay. Tapping the world supports selection/teleport tools.

Graphics changes that need new GPU shaders show **Preparing graphics**. The game
pauses while those shaders compile; Android input, Home and background/resume
remain responsive. Repeating an unchanged size does not rebuild the effects.

Start with **Modern Low** or Original, then increase graphics as your phone allows.
HD artwork does not require the expensive lighting/weather presets. Desktop,
browser and Android preferences are separate; installing the APK does not alter
settings on the computer.

If the game closes during startup, try **Graphics compatibility → OpenGL ES**
in the Android launcher, then close and reopen the game. This uses the existing
GLES renderer instead of the phone's Vulkan driver; some advanced effects and
multisample antialiasing are unavailable. Automatic remains the default.
Return from Darkness also skips advanced lighting and post-processing if
the driver cannot render to the floating-point textures those effects use.

If a game ends unexpectedly, return to the launcher. The launcher recovers
the [game crash report](diagnostics.md) and offers **Save a copy…**. You can
also choose **Startup/crash report… → Save latest game crash report…**.
Send the compressed `tenchu-crash-…json.gz` file to the developer with a
description of what happened. Review it before sharing. The report can contain
settings, recent gameplay inputs and the full F1 diagnostic report.

For startup or native crashes also use **Startup/crash report… → Save startup
report…** to save the separate JSON file. **Copy startup report text** remains available,
but some chat apps and text fields truncate long reports, including the native
trace. The report collects the build, device/Android version, last
startup stage, GPU details when available, and Android's recent process-exit
reasons (Android 11+). Android 12+ also includes the newest game-process native
crash trace when the system still has it. Renderer checkpoints identify device
creation, shader compilation, texture uploads and presentation before the first
frame. Paste that text with a bug report. It does not attach disc files or saves,
and sends nothing automatically.

The optional `exits[].native_trace.data` is Android's tombstone protobuf,
compressed with gzip and encoded as base64 so the JSON can be read on any
platform. Decode base64, decompress gzip, then use the
[Android tombstone schema](https://android.googlesource.com/platform/system/core/+/refs/heads/main/debuggerd/proto/tombstone.proto)
to inspect native thread stacks. An unavailable/oversized trace is reported
without discarding the rest of the report.

The scene shader avoids a reproduced Mali compiler crash in alpha effects.
All scene entry points are checked with Arm's offline compiler for Mali-G76,
including Original, Modern Low/High/Ultra, rainstorm and blizzard settings.
That compiler is newer than the r26 driver in issue #173; its earlier startup
failure still needs a physical-phone retest and a complete crash report.

Developers with [Arm's Mali Offline Compiler](https://developer.arm.com/Tools%20and%20Software/Mali%20Offline%20Compiler)
can rerun the ignored Linux fixture. It uses the runtime's composed WGSL and
wgpu's pinned Naga version, checking both software and native image bounds
handling. `TENCHU_MALI_CORE` optionally changes the default `Mali-G76` target.
The output includes the composed WGSL, SPIR-V and compiler logs; it contains no
disc assets. This compiler check does not measure phone frame rates or validate
Android presentation.

```sh
WGPU_BACKEND=vulkan TENCHU_MALIOC=/path/to/malioc \
  TENCHU_MALI_REVIEW=/tmp/tenchu-mali \
  ./dev.sh cargo test --release -p tenchu-pc --lib \
  renderer::tests::mali::scene_shaders_compile -- --ignored --nocapture
```

## Verification and current limits

Tested in an Android 15 x86-64 emulator at phone-sized UI scaling: disc and HD
imports through Android's document picker, opening movie, shop, Mission 1 with
both heroes, independent two-finger movement/jump, settings scrolling, native
text entry and saved presets, model-grid selection, diagnostic export, paused
free-camera movement, and returning
to the same session after Home/Play. The portable movie decoder also passed full
disc checks for all five movie streams and comparisons against desktop decoding.

The ARM64 APK is cross-built, signed and checked for 16 KiB alignment; it still
needs testing on physical phones. Emulator performance does not predict phone
frame rates, battery use or driver compatibility. Android's audio output stream
was exercised, but speaker/headphone output needs a real-device check.

Touch controls and the native USB/Bluetooth gamepad adapter are available in this
preview. Physical controller verification remains open, and Android vibration is
not implemented. Built-in model selection works
through F1, but importing custom model folders through Android's document picker
is not implemented. Campaign saves persist; Android may terminate a background
app, so an unsaved mid-mission session is not guaranteed to survive that.

The touch controller follows the familiar independent-stick/button approach used
by mobile game ports, including [Dragon-Burst](https://github.com/dfdx047/Dragon-Burst),
which was reviewed as a design reference. No code or artwork was copied from it.

## T1 demo and regional artwork

**Import Tenchu 2, Xbox game or another disc…** in the launcher, or **Quick →
Connect another disc… → Browse…**, also accepts PAPX-90029, SLPS-01272 and
USA/Europe Stealth Assassins discs. The demo adds the unused town boss and
Mei-Oh guard variants to the **T1 demo** model tab. The retail discs unlock
**T1 HUD artwork** in **F1 → Graphics**. Gaisen is still required and these
resource imports do not add separate campaigns. See [disc setup](install.md#t1-demo-characters-and-regional-hud).

## Tenchu 2 disc

Tap **Play Tenchu 2**, choose your **Japanese** CUE/BIN folder, raw CD CHD or archive
(SLPS-030.40), and wait for the import. Tap **Play Tenchu 2** again for
the [original title and campaign](tenchu2-native.md). This works with just
the Japanese disc. The European edition adds optional English voices and
cinematics.

To add resources for use in Gaisen, use **Import Tenchu 2, Xbox game or another disc…** in the Android launcher, or **Quick → Connect another disc… →
Browse…** in the game. Select a CUE/BIN folder or archive containing the Europe (SLES-02452) or Japan
(SLPS-03040) disc. Both editions can remain imported together, separately from
Gaisen; the map selector and player-model gallery distinguish them. The map menu
and F1 player-model search then read its resources locally; see the
[Tenchu 2 sandbox guide](tenchu2-sandbox.md) for the current limits.

Its optional artwork is a separate **tenchu2-hd.tar.zst** download. Use
**Import Tenchu 2 HD artwork (.tar.zst)…** in the launcher, then restart the
game. This leaves the Gaisen pack installed. The Replacement artwork setting
toggles both packs; the Tenchu 2 disc is still required.

## Return from Darkness and Wrath of Heaven

Choose **Import Tenchu 2, Xbox game or another disc… → CHD, ISO, XISO or ZIP/TAR archive**.
Select your Xbox disc image (ISO or XISO) or the USA PS2 ISO. Allow about
7.3 GiB for a full Xbox copy, 2.2 GiB for a trimmed XISO or 3.7 GiB for PS2. Importing both
keeps both files. Choose either game in **Quick → Game** to open its stages or reclaim
the space for either game through **Manage discs…**. See the
[resource disc guide](darkness-assets.md) for heroes, combat styles,
stages, music and voices.
