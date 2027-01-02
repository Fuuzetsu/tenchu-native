# Tenchu Shinobi Taizen

## Start a game

Open the Japanese PSP ISO or CHD **ULJS-00018 v1.02** in the launcher.
Keep the file in place. The desktop port remembers its location and reads
the game data directly from it. You can also drag the image onto the
executable, select the Taizen tile in RecompLauncher or switch from another
game in F1. The Shinobi Gaisen F6 launcher also accepts both PSP discs.

On the Kurenai title screen, press **Right** to reach Shinobi Taizen.
From Shinobi Gaisen, press **Left**. Switching takes you straight to
**Press Start**. There, use **Left** for Kurenai or **Right** for Shinobi
Gaisen, or select another game by name. Start Taizen normally to watch the intro.

Japanese is the default. For English, French, German, Spanish or Italian,
open **F1 → General → Time of the Assassins → Connect…** and choose the
European **ULES-00277 v1.01** ISO or CHD. Pick the language and click
**Apply language and return to title**. This restarts the game, so save
first. Both images must stay available. The European disc supplies the
localized archives, fonts, menu artwork, dialogue and movies. The native
settings panel is in English.

The same setup from a terminal works as follows.

```sh
tenchu-native import-taizen '/games/Shinobi Taizen.chd'
tenchu-native import-assassins '/games/Time of the Assassins.chd'
tenchu-native play-taizen --language en
```

Use `--language ja|en|fr|de|es|it` and optionally `--europe PATH` to
select an image for this launch. `verify PATH` checks the executable
and key archives. `audit PATH` reads and checks every logical sector,
which takes longer. Both commands accept either disc.

## Controls and saving

| Key | Action |
| --- | --- |
| WASD / arrows | Analog stick / D-pad |
| Space / Shift | Cross / Circle |
| J / E | Square / Triangle |
| Q / K | L / R |
| P / M | Start / Select |
| Enter / Backspace | Confirm / Back in the game menus |
| F1 or right stick click | Settings, controls and game switching |
| F2 | Free camera |
| F3 / F4 | Pause or resume / advance one tick |
| F6 | Practice and local multiplayer |
| F7 | Randomize practice missions and characters |
| F8 / F9 | Retro comparison / game screenshot |
| F10 | Photo mode |
| Ctrl + F12 | Rewind |
| F11 / F12 | Save state / load state |

Press Start at the title. On first launch the game opens the name and
options screens. Circle selects and Cross goes back, including in Options
and save prompts. Use **PSP menu confirm** in F1 to choose Cross instead.
Upgrading keeps the button you used on the title screen. The **Menu buttons**
setting controls F1 itself. Edit keyboard and controller bindings in **Controls**.

Use Story Mode from the title screen for campaign progress. The native
save picker stores a player profile and sixteen Mission Builder slots
each for solo, versus and co-op in `taizen.sav`. It asks before overwriting
or deleting occupied slots. Language, audio mix, outfits, texture folder and
display scaling live in `taizen.json`. The F1 panel uses the common settings
file for shared preferences, including graphics presets and controls. To override their locations, set
`TENCHU_TAIZEN_SAVE` and `TENCHU_TAIZEN_SETTINGS`.

**F1 → Tools → Campaign saves** creates, copies and renames campaigns.
Selecting a campaign returns to the title. Each has its own profile and
Mission Builder stages. **F1 → Simulation** lets you select one of five
mid-mission state slots per campaign. Press F11 to save during a solo mission and F12
to load. Press F3 to resume. Music restarts when you load a state. A
practice state stays in practice, even after a return to the title.


**F6 → Choose equipment** starts practice with a copy of the profile.
Press Start on the item screen to deploy. Use **F1 → Tools → Back to title menu**
to leave practice and restore the campaign. Practice saves are temporary.
The command below starts Rikimaru’s first story mission.

```sh
tenchu-native play-taizen --mission 16 --character rikimaru --language en
```

Mission numbers 0–39 select the eight story missions each for Rin, Ayame,
Rikimaru, Tesshu and Onikage in that order. 40–49 select assignments.
Omit `--character` for the story character or select an ID from 0 to 32.
Use `--quick` to open the F6 panel directly.

**F7** shuffles a practice playlist. Use the same seed, round and options
to reproduce the order. Select a stage to start it. Choose story
characters, random leads or any of the 33 characters.

## In-game settings

Press **F1** and type a setting or tool into search. The star pins a
setting. **Changed** lists values that differ from their defaults. Reset
a value and it stays in the list until you leave. Select the setting's
name to jump to its original section.

- **Graphics** selects presets, filtering and the PSP drawing resolution.
  Choose **Native** under **Rendering resolution** to follow the window's
  physical pixels. Taizen keeps the 480 × 272 widescreen proportions
  and fits each view separately in split-screen. Fixed sizes from 1×
  through 8× keep the same rendering cost when you resize the window.
  A lower size can help on slower GPUs. Movies keep their source size.
  All presets support GPU rendering, including with imported models,
  custom sky, weather, surface detail and post-processing. The software
  renderer remains available for unsupported hardware or drawing commands.
  **FPS and tick counter** shows the active renderer and drawing resolution.
  **Tools → Benchmarks** compares presets on the current view. F9 saves the
  rendered image. F8 temporarily switches to the original 480 × 272 look.
- **Keep separate graphics for Shinobi Taizen** starts from your shared
  settings. Adjust the copy without changing other titles. Turning this
  off discards the separate copy and restores the shared settings.
  To keep a look for later, use **Graphics → Presets / save as**.
  **Clone current** copies the live settings. Select a saved preset to
  **Clone preset**, **Rename** or **Save changes** to that preset.
  **Swap with previous** toggles between the last two looks, including
  unsaved edits. The preset library is available to all games.
- **Graphics → Smooth model motion** draws poses, weapons, moving items
  and the game camera between the original 30 Hz updates. Modern presets
  enable it. On a 60 Hz display this gives two frames per tick if the
  renderer can keep up. Displayed motion can trail by up to one tick.
  Pause, frame step, Original and F8 show the exact pose. Game input,
  combat, menus, music and movies keep their original timing.
- Increase **Fog distance** to see more terrain. Turn **Black distance fog** off to see
  the map, scenery and water beyond the original black cutoff. Extended
  draw distance, free camera or turning fog off lets you see active enemies
  beyond the original camera cutoff. Enemy sight, sleep and scripted hiding
  still apply.
- **Weather** controls rain, snow, surface cover, tracks, lightning,
  thunder and wind. Use **Water** for surface reflections and ripples.
  **Time of day** includes the clock and sky backdrop. **Lighting** includes
  a movable light, fire lighting and shadows. Local light shadows use
  geometry visible to the camera.
- **Persistent effects** controls blood styles, amounts, duration, pools,
  stains and trails. The game's own blood setting still applies.
  **Contact effects** adjusts sparks, splashes and debris. **Bleeding**
  separately controls optional gameplay wounds and bandages.
- **Camera**, **Overlays** and **Teleport / actor** let you inspect the
  roster, collision and sight, fly through the current view, focus on an
  actor and move actors in solo missions. The PSP still decides which
  scenery and actors to draw for its game camera. Moving far from that
  view can reveal missing geometry.
- **Enemy behavior** controls guard profiles. **Experiment** includes
  visibility, protection and carried equipment. Use **Remember item counts**
  to apply edited quantities when carrying the same equipment in future
  solo missions. **Simulation** includes speed, stepping and rewind.
  Enable rewind history before playing. Resuming from an earlier point
  discards the later timeline. Use **Tools** to open an exported recording.

## Multiplayer

For two players choose **F6 → Open two linked lobbies**. Host on one
screen and join from the other. Use a keyboard and controller, or clear
the keyboard checkbox for two controllers. Player one keeps the save.
The two consoles communicate within the same process.

For separate computers, open **F1 → Tools → Network multiplayer**.
Use the same release and connect your own discs on both machines. Start a room online, on a LAN or through a separate relay. Share the
invite code privately. Pick Japanese as the room language if either
player lacks the European disc. Once the host launches, use Host and Join in the PSP
menus to select the game. Each computer runs the linked pair from scratch
and displays its own console. Each device reads its own game files. Room play leaves local campaign
saves unchanged.
There is no connection to physical PSPs.

## HD artwork

In Tenchu Native v0.95.1, open **F1 → Visual assets → Shinobi Taizen HD
artwork → Download and install** to install v2 or update v1. Enable
**Replacement artwork** and leave Retro comparison off. Use **Settings**
on a touch screen.

For manual installation on v0.94.0 or newer, download
[`tenchu-taizen-hd.tar.zst`](https://github.com/Fuuzetsu/tenchu-native/releases/tag/taizen-artwork-v2)
and put it beside the executable or Linux launcher. On Android select
**Import Shinobi Taizen HD artwork** in the launcher. If you previously
installed a pack in the game, choose **Use local pack** to switch to your
manual copy. Keep your Japanese PSP disc connected. The pack is optional.
The same textures work in all five European languages with Time of the
Assassins connected.

Version 2 covers 1,864 distinct textures across 13 stage archives and the
model and equipment tables. It blends 134 paintings with the original
colors, adds material detail to 1,262 scenery textures and uses bicubic
resizing alone on the other 468. On mixed surfaces such as the walls in
Mission 16, wood grain stays on the boards and the plaster stays smooth.
Every texture keeps the disc's alpha mask and has two or four times the
original dimensions. The pack leaves interface art, fonts, movies and
audio alone. See the [artwork inventory](../artwork/taizen/README.md) for details.

Toggle **Replacement artwork** to compare textures while keeping the
other graphics settings. **F8** restores the original presentation until
you press it again. Modern High and Ultra preserve your artwork choice.
The in-game benchmark uses the same artwork as the mission.

For a private catalog of texture IDs, PNGs and their uses, export to a
new directory. To compare a fixed frame, select an archive, unpacked pack
or loose PNG folder with `--artwork`.

```sh
tenchu-native export-taizen-artwork '/games/Shinobi Taizen.chd' my-catalog
tenchu-native render-taizen '/games/Shinobi Taizen.chd' hd.png \
  --mission 16 --character rikimaru --artwork tenchu-taizen-hd.tar.zst
```

To edit recipes, extract the pack to `assets/hd-taizen/` and choose
**Use local pack** if a download is installed. You can also set
`TENCHU_TAIZEN_ASSET_PACK` to the archive or the directory containing
`pack.json`. An empty value disables automatic selection. A pack chosen
with **Use folder…** or `--artwork` takes priority over that variable.
Use **Reload asset pack** after edits. Keep disc exports private.

## Swap resources

- In **F1 → Player model**, pick a connected disc and search for a
  character. Choose **Body**, **Moves** or **Both**, then select a portrait.
  Choose **Original** to restore that part of the player. Borrowed styles
  use compatible poses, movement and melee animations and strike power.
  Taizen keeps its hit timing, collision and special techniques. Clothing,
  weapon positions and proportions can differ between games. In local
  linked play the player selection applies to the first fighter on both
  screens. Other actors have a separate outfit selector.
- On desktop, **F1 → Visual assets → Texture replacements → Export originals…** writes the current frame's textures
  as PNGs and skips existing files. Put edited PNGs in a folder with the
  same filenames, choose **Use folder…**, then **Reload** after edits.
  A loose PNG overrides the same ID in the HD pack. Other textures use
  the pack when available, then the disc. **Reset** clears the folder.
- Open **F1 → Custom audio** to select a looping cue
  from another connected game or import a local file. The music pickers
  in Kurenai and Return from Darkness also offer **Taizen / ToTA**.
  Both PSP editions contain the same 30 tracks. Either disc works as
  a music source. Starting the PSP game still requires the Japanese disc.
  Disc selections store only the source game and cue number.
- While music plays, **Replace…** selects a local audio file for that
  specific track and takes priority over the mission setting. Choose
  **Original** to clear the per-track override. Movies and music use FFmpeg.
  Linux, Windows and Android downloads include a playback decoder. Keep
  the complete archive together. The development shell sets `TENCHU_FFMPEG`.
  Set that variable to your own FFmpeg executable to override the bundled
  player. Effects use the native decoder.

For a single frame without opening a window, use the following command.
Add `--artwork DIR` to check replacements or `--ticks N` to change the
capture time. Omit `--mission` for the title screen.

```sh
tenchu-native render-taizen '/games/Shinobi Taizen.chd' mission.png \
  --language en --mission 16 --export-artwork originals
```

## Verification scope

With the uncompressed Japanese and European images in `TAIZEN_ISO` and
`ASSASSINS_ISO`, run `./dev.sh cargo test -p tenchu-taizen --lib -- --ignored`.
The disc fixtures cover all seven title selections, initial profile setup,
the editor, local versus, all 33 character selections, and entry into
50 missions in six languages. Results tests set the finish state directly
and exercise the transition and save. Separate desktop checks cover
title switching, Kurenai costume exchange and initial audio and video
decoding in all 72 movie and language combinations. Optional desktop
fixtures also compare original and enhanced mission frames, save and
restore a rewind point, and run two clients through a local relay into
a versus mission. On a machine with a graphics adapter and
`TENCHU_TAIZEN_DISC` set, run `./dev.sh cargo test -p tenchu-pc --lib
hardware_frames_match_the_portable_rasterizer -- --ignored --nocapture`
to compare the title and a mission at higher resolutions.

These checks do not establish an uninterrupted campaign playthrough or
frame parity with PSP hardware. PSP floating point and particle effects,
lighting, shadows, blending, text layout and media timing can differ.
The existing PlayStation retail replay tools have no PSP capture path.
See [source provenance](../SOURCES.md#shinobi-taizen-for-psp).
