# Install, update and enable HD artwork

For **PlayStation Vita** homebrew, follow the [VPK and disc setup guide](vita.md).
For **PlayStation 2** homebrew, see [USB and emulator setup](ps2.md).
For **PlayStation 4** homebrew, see [PKG and shadPS4 setup](ps4.md).
For **PlayStation 5** homebrew, see [PS5 RetroArch setup](ps5.md).
These console builds use the raw Shinobi Gaisen Track 1 BIN and open at mission selection.

## RecompLauncher

Install [Tenchu Native](https://recomplauncher.com/game/tenchu-native) once
on Windows or Linux. In a release with `recomplauncher.json`, **Easy Setup**
asks for the discs your game uses. Keep the files in place. Each
library tile opens its game directly, even if you usually ask for a game
chooser at startup.

| Tile | Your disc | Save folder in `recompdata/saves` |
| --- | --- | --- |
| Shinobi Gaisen | Japanese SLPS-01901 · CUE, BIN, CHD or ISO | `gaisen` |
| Tenchu 2 | Japanese SLPS-03040 · CUE, BIN, CHD or ISO | `tenchu2` |
| Return from Darkness | Xbox USA/Asia 41560026 · ISO or XISO | `rfd` |
| Tenchu Kurenai | Japanese SLPS-25384 · ISO or CHD | `kurenai` |
| Shinobi Taizen | Japanese ULJS-00018 · ISO or CHD | `taizen` |
| Time of the Assassins | Japanese ULJS-00018 and European ULES-00277 · ISO or CHD | `taizen` |

Both PSP tiles use the same saves. **Shinobi Taizen** opens in Japanese.
**Time of the Assassins** uses English on first launch or your saved
European language. Use F1 to change languages. See the [PSP guide](taizen.md).

For PlayStation CDs, select the CUE with its BIN tracks beside it or use a
raw Mode 2 CHD. An ISO with 2048-byte sectors omits XA audio and movie
data. Optional regional discs still connect inside the game. The verified
dump badge requires an exact match with a known dump. The game checks the
disc again on startup, including the Xbox title ID.

RecompLauncher manages game updates and sets `RECOMPLAUNCHER_DATA` to
`recompdata` in the installation folder. Each game has its own campaigns and
save states. **Open Saves Folder** shows all four locations once used.
Existing standalone saves stay where they are. To bring a campaign across,
close the game and copy its save file and any matching `.campaigns` directory
into the folder above. Back up any files already there first.

The launcher and **F1** share `recompdata/settings.json`. Big Picture starts
in fullscreen until you set a window preference. **Open Mods Folder** accepts
the same named [HD artwork archives](#add-hd-artwork) as the standalone game.
**Open Crash Reports** includes the last three launch logs when crash
reporting is enabled. Android uses its own disc importer and app storage.

## First run

1. Open the [latest versioned release](https://github.com/Fuuzetsu/tenchu-native/releases/latest)
   and expand **Assets**. Download **one** game archive:

   | Your computer | Download |
   | --- | --- |
   | Windows, Intel/AMD 64-bit | `tenchu-windows-x86_64.zip` |
   | Linux, Intel/AMD 64-bit | `tenchu-linux-x86_64.tar.gz` |
   | Linux, ARM64 | `tenchu-linux-aarch64.tar.gz` |

   GitHub's **Source code** downloads and `tenchu-dependency-sources.tar.gz`
   are not playable builds. Browser setup is [separate](guide.md#browser-build).

2. Extract the **whole** game archive into a folder you can write to.
   On Windows, run `tenchu-native.exe` from that folder, not from inside the ZIP.
   On Linux, run `./tenchu-native`; keep its accompanying files and directories.
   Releases through v0.37.1 use `tenchu-pc.exe` / `./tenchu-pc` instead.

3. Select your own game disc. The launcher verifies the disc and remembers
   your selection. Keep the files in place for your next session.

   Each game can start with its own disc alone. For the PlayStation games
   you can also pick a **CHD** directly. Use a raw Mode 2 CD image for
   Shinobi Gaisen or Tenchu 2 to preserve XA audio and movies. Use a DVD
   CHD for Kurenai. No separate extraction or conversion is needed.

   - For [Tenchu 2](tenchu2-native.md), choose the **Japanese** disc
     (SLPS-030.40). Select the `.cue` and keep its `.bin` files nearby. This
     opens the original title and uses your Tenchu 2 campaign saves.
     The European disc supplies optional voices and cinematics.
   - For [Return from Darkness](rfd.md), select the full Xbox ISO or
     game-partition XISO (`41560026`). This game runs on its own. Use **F6** for
     practice or start a campaign at the Xbox title.
   - For [Tenchu Kurenai](kurenai.md), choose the full **Japanese** PS2
     ISO (SLPS-25384). You can also select **Tenchu Kurenai** from any
     of the other desktop title screens.
   - For **Shinobi Gaisen (SLPS-019.01)**, choose the `.cue` and keep each
     `.bin` at the path named in it. No PlayStation BIOS is needed. Connect
     additional discs after startup to use their resources in Gaisen.

   Next time, Tenchu Native opens the last game you played. If you have
   several playable games and no previous choice, pick one in **Choose a
   game**. Use the mouse, the direction buttons and confirm, or the number
   beside a game. Press **Esc** to cancel without changing your selection.
   To see the chooser on every launch, set **F1 → General → Game at startup**
   to **Ask every time**. One playable game always opens directly.

4. Gaisen opening and ending movies use the built-in decoder if **FFmpeg** is not installed.
   Playback needs no extra download. An existing FFmpeg installation or explicit
   `TENCHU_FFMPEG` path is still supported; video export requires FFmpeg. See
   [platform details](guide.md#build-and-inspect-a-disc).

## T1 demo characters and regional HUD

Use **F6 → Connect another disc…** to connect your **PAPX-90029** demo,
**SLPS-01272** original Japanese RNK, or **SLUS-00706 / SLES-01374**
Stealth Assassins disc. Desktop and Android can use these resources alongside
Gaisen; they do not start separate campaigns.

The demo adds TUZI (the unused town boss), the gold ONIKERAI guard and two
other Mei-Oh guard variants under **F1 → Player model → T1 demo**. They are
also available to fighting styles and enemy replacements, using host rules,
equipment and voice fallbacks. **F1 → Graphics → T1 HUD artwork** selects SA
Ki symbols or RNK bars and Ki symbols from the matching retail disc. Gaisen
is the default and the fallback if that disc is unavailable. Ki detection and
animation still use Gaisen's behavior. The Demo gallery includes comparisons.

**Cinematic stealth-kill camera** in F1 → Graphics adds smooth T1 camera
transitions; Modern presets enable it and Original keeps the source camera.
**Hide cinematic black bars** in that menu removes T1/T2 in-engine letterbox
overlays while keeping subtitles and framing. **F1 → Player model** and the
**⚙ Kagami costume** gallery menu independently hide her cape and raised
collar/shoulder pads. Both controls are off by default.

## Remove a disc and free space

Open **F6 → Connect another disc… → Manage discs…**. On Android you can also
use system Back at the title screen to return to **Manage discs…** in the
launcher. Check the game,
path and space shown, then choose **Remove…** and confirm. Each Tenchu 2
edition has its own entry. Removing Gaisen during a Gaisen session closes
that session. You can still play Japanese Tenchu 2 or Return from Darkness
with its own disc.

Desktop ISO, XISO, BIN and CUE files stay where you put them. Removing a direct
path can show zero space to reclaim. Android imports private copies, and both
platforms unpack disc archives. The game removes those files when no other
connected disc uses them, including when replacing an import. **Unused disc
files** lets you clear leftovers from earlier imports. Your original files,
save data, settings, custom content and separately installed HD packs are kept.

## Add HD artwork

For more visible texture detail, set **F1 → Graphics → Rendering
resolution** to **Native**. This fits the game to the window in physical
pixels and preserves widescreen framing. Lower fixed settings reduce
the number of pixels drawn. Higher ones can smooth edges on a smaller
display. F1 stays at window resolution.

When borrowing a player model from another game, install that game's HD
pack as well. For example, to play as Rin in Taizen with her HD textures,
connect the Kurenai disc, install the Kurenai pack and enable **F1 →
Visual assets → Replacement artwork** in Taizen. Unmatched textures use
the original model artwork. You can toggle the setting during play.

For **Shinobi Taizen**, use **F1 → Visual assets → Shinobi Taizen HD artwork
→ Download and install** in v0.95.1 to install v2 or update v1. Enable
**Replacement artwork**. For manual installation on v0.94.0 or newer,
put `tenchu-taizen-hd.tar.zst` from
[taizen-artwork-v2](https://github.com/Fuuzetsu/tenchu-native/releases/tag/taizen-artwork-v2)
beside the executable or Linux launcher, or use **Import Shinobi Taizen HD
artwork** on Android. If an in-game download is active, select **Use local
pack** to use the manual copy. Keep your Japanese PSP disc connected.
The [Taizen guide](taizen.md#hd-artwork) covers loose PNGs and pack editing.

For **Tenchu Kurenai**, use v0.86.0 or newer and open **F1 → Visual assets →
Tenchu Kurenai HD artwork → Download and install**. Enable **Replacement
artwork**. For manual installation, put `tenchu-kurenai-hd.tar.zst` from
[kurenai-artwork-v1](https://github.com/Fuuzetsu/tenchu-native/releases/tag/kurenai-artwork-v1)
beside the executable or Linux launcher. On Android, select **Import Tenchu
Kurenai HD artwork** in the launcher. The Japanese PS2 disc is still
required. See [Kurenai artwork](kurenai-artwork.md) for coverage and local edits.

For Return from Darkness on v0.62.0 or later, use the in-game downloader below or place
[`tenchu-rfd-hd.tar.zst`](https://github.com/Fuuzetsu/tenchu-native/releases/tag/rfd-artwork-v3)
beside the executable or Linux launcher. Android has an **Import Return from
Darkness HD artwork** button. See the [Xbox artwork guide](rfd-artwork.md)
for compatible versions, local packs and texture export.

The game download and HD pack are separate. A graphics preset cannot supply a
missing pack.

On desktop or Android, open **F1 → Visual assets** (Settings on touch screens)
and choose **Download and install** beside the corresponding game. All five packs
can be installed independently. The menu shows the version, download size
and progress, and offers cancellation. The game verifies the archive's size,
SHA-256 and contents before activating it, then reloads the artwork. If download
or validation fails, the previous pack remains selected. Enable **Replacement
artwork** to display it. Graphics presets, including Original and Modern High /
Ultra, keep your existing artwork preference.

Downloaded packs live in your user data directory under
`tenchu-native/artwork` and survive game upgrades. They take priority
over packs bundled beside the executable. `TENCHU_ASSET_PACK`, `TENCHU2_ASSET_PACK`,
`TENCHU_RFD_ASSET_PACK`, `TENCHU_KURENAI_ASSET_PACK` and
`TENCHU_TAIZEN_ASSET_PACK` take priority over downloads, including an empty value
to disable the corresponding pack. `TENCHU_ARTWORK_DOWNLOADS` can move the download
directory. **Use local pack** switches back to a bundled or manually imported
pack without deleting the download. Manual installation and Android's local archive import still work.
The browser build uses artwork prepared by its host; its download links save
archives for desktop/Android use.

To install the Gaisen pack manually, follow these steps.

1. Download **`tenchu-hd.tar.zst`** from
   [artwork-v5](https://github.com/Fuuzetsu/tenchu-native/releases/tag/artwork-v5).
   Keep this filename. **Do not extract it** for a normal installation.
2. Put it next to the executable or Linux launcher, then start the game:

   ```text
   Tenchu/
     tenchu-native.exe       (Windows) or tenchu-native (Linux)
     tenchu-hd.tar.zst
     ...other files from the game archive...
   ```

3. During a mission, open **F1 → Visual assets**. Enable **Replacement artwork**.
   The status should say **Loaded for this mission: … textures, … models**
   and show the pack path. The count varies by mission; it is not the total
   number of files in the pack.
4. Toggle **Replacement artwork** to compare the same view. **F8** temporarily
   restores original graphics, including original textures; turn Retro comparison
   off when checking the pack. Lighting and model refinement have separate settings.

The first launch unpacks the archive into your user cache. Later launches reuse
it. Some artwork is reconstructed from your disc while loading a menu or mission;
no Python, external unpacker or image service is needed. Movie footage is unchanged.

If the status says **No replacement textures or models loaded**, check the
filename and placement, then reload from F1. An old `assets/hd/` folder beside the
game takes priority over an adjacent archive when no downloaded pack is selected.
Keep custom artwork in its
own folder and select it explicitly. See [editing packs](../artwork/README.md).
If loading fails, include the status message in a diagnostic report from
**F1 → Tools → Save diagnostic report…**.

## Update

The game checks GitHub for a newer stable version once per launch, in the
background. A notice at the top of F1 links to its release notes and downloads.
There is no automatic game installation. Disable **F1 → General → Check for game
updates at startup** to stop future startup checks (or set `check_for_updates`
to `false` in `settings.json` before launching). Failures do not interrupt play
and are not retried until the next launch. Artwork and development tags are
excluded from game-version comparisons.

For Tenchu 2, use its separate [disc and artwork setup](tenchu2-sandbox.md).
Its `tenchu2-hd.tar.zst` can be
installed alongside the Gaisen pack and reused across game updates too.

1. Close the game and extract the new platform archive into a **new folder**.
   Use all its files, including Linux's shared libraries.
2. Packs installed through F1 are already shared with the new installation. For
   manual installations, copy your `tenchu-hd.tar.zst` beside the new executable/launcher. It does not
   need downloading again unless the release notes announce a new artwork pack.
   When updating the pack, replace the archive; its changed contents get a new
   cache automatically. Do not edit the disposable cache.
3. Start the new executable. Saves, settings, controls and the remembered disc
   path live in your user profile, so moving the installation does not reset them.
   Explicit `TENCHU_*` path overrides still apply.
4. Check **F1 → Visual assets** again. Keep the old installation until the new one
   works; you can then delete the old game folder without deleting your profile.

Use [HEAD](https://github.com/Fuuzetsu/tenchu-native/releases/tag/head)
only if you want the latest successful development build. Versioned releases are
the normal download. [Changes between versions](../CHANGELOG.md).

## Tenchu Native rename

The project was previously called **Tenchu: Shinobi Gaisen PC**. GitHub redirects
old repository and release links to `Fuuzetsu/tenchu-native`. Existing releases
and their files remain unchanged. Builds through v0.37.1 use `tenchu-pc`; newer
builds use `tenchu-native` and include `tenchu-pc` as a compatibility launcher
(`.exe` on Windows). Archive names such as `tenchu-windows-x86_64.zip` stay the same.

Fresh desktop installs use `tenchu-native` under the usual configuration, data
and cache roots. If the corresponding new directory does not exist, the game
continues reading and writing the existing `tenchu-shinobi-gaisen-pc` directory.
The whole directory is selected together, so additional campaigns, their catalog,
quicksaves, controller bindings, downloaded artwork and settings stay together.
No files are automatically moved or overwritten by the rename. Explicit
`TENCHU_*` path overrides still take priority.

If you want to move existing data, close the game and rename each old application
directory to `tenchu-native`. Move the whole directory, including `.campaigns`
folders. If both names exist, the new directory wins; the game does not merge
profiles or use an older save to conceal a damaged newer one.

Android uses the new package `org.tenchu.nativeport`. It installs separately
from the old `org.tenchu.port` app and needs its discs/artwork imported again;
it cannot read the old app's private saves. Browser builds use a new
`tenchu-native/` storage namespace. Export a save from the old browser build and
import it into the new one if you want to carry it across.
