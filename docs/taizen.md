# Tenchu Shinobi Taizen

## Start a game

Open the Japanese PSP ISO or CHD **ULJS-00018 v1.02** in the launcher.
Keep the file in place. The desktop port remembers its location and reads
the game data directly from it. You can also drag the image onto the
executable, select the Taizen tile in RecompLauncher or switch from another
game in F1.

Japanese is the default. For English, French, German, Spanish or Italian,
open **F1 → Settings → Connect Time of the Assassins…** and choose the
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
| F3 / F4 | Pause or resume / advance one tick |
| F6 | Practice and local multiplayer |
| F8 / F9 | Scaling filter / game screenshot |
| F11 / F12 | Save state / load state |

Press Start at the title. On first launch the game opens the name and
options screens. Follow the button icons. Circle selects in Japanese
and in Options. Most other European menus use Cross. You can reverse
the pair in F1 and edit keyboard and controller bindings in **Controls**.

Use Story Mode from the title screen for campaign progress. The native
save picker stores a player profile and sixteen Mission Builder slots
each for solo, versus and co-op in `taizen.sav`. It asks before overwriting
or deleting occupied slots. Settings are in `taizen.json`. These files
are separate from the other games. To override their locations, set
`TENCHU_TAIZEN_SAVE` and `TENCHU_TAIZEN_SETTINGS`.

**F1 → Saves → Manage campaigns…** creates, copies and renames campaigns.
Selecting a campaign returns to the title. Each has its own profile and
Mission Builder stages. The Saves tab also selects one of five mid-mission
state slots per campaign. Press F11 to save during a solo mission and F12
to load. Press F3 to resume. Music restarts when you load a state. A
practice state stays in practice, even after a return to the title.
Fullscreen is available at the bottom of F1.

**F6 → Choose equipment** starts practice with a copy of the profile.
Press Start on the item screen to deploy. Use **F1 → Return to title**
to leave practice and restore the campaign. Practice saves are temporary.
The command below starts Rikimaru’s first story mission.

```sh
tenchu-native play-taizen --mission 16 --character rikimaru --language en
```

Mission numbers 0–39 select the eight story missions each for Rin, Ayame,
Rikimaru, Tesshu and Onikage in that order. 40–49 select assignments.
Omit `--character` for the story character or select an ID from 0 to 32.
Use `--quick` to open the F6 panel directly.

For two players choose **F6 → Open two linked lobbies**. Host on one
screen and join from the other. Use a keyboard and controller, or clear
the keyboard checkbox for two controllers. Player one keeps the save.
The two consoles communicate within the same process. Connections to
external PSPs and online rooms are unavailable.

## Swap resources

- In **F1 → Settings → Character appearance**, choose a Taizen model for
  the player or other actors. **Imported player** fits a connected game's
  costume to the player. Select **Taizen outfit** to undo the import.
  Model changes leave the character's moves alone. Joint positions and
  clothing can differ between games.
- On desktop, **Export originals…** writes the current frame's textures
  as PNGs and skips existing files. Put edited PNGs in a folder with the
  same filenames, choose **Use folder…**, then **Reload** after edits.
  Unmatched textures still come from the disc. **Reset** clears the folder.
- Open **Mission music from connected games** to select a looping cue
  from another connected game or import a local file. The music pickers
  in Kurenai and Return from Darkness also offer Taizen’s 30 tracks.
  Disc selections store only the source game and cue number.
- While music plays, **Replace…** selects a local audio file for that
  specific track and takes priority over the mission setting. Choose
  **Original** to clear the per-track override. Movies and music use FFmpeg.
  The development shell sets `TENCHU_FFMPEG`. Elsewhere put `ffmpeg` on
  PATH or set that variable to the executable. Effects use the native
  decoder. The stock Android build lacks FFmpeg.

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
decoding in all 72 movie and language combinations.

These checks do not establish an uninterrupted campaign playthrough or
frame parity with PSP hardware. PSP floating point and particle effects,
lighting, shadows, blending, text layout and media timing can differ.
The existing PlayStation retail replay tools have no PSP capture path.
See [source provenance](../SOURCES.md#shinobi-taizen-for-psp).
