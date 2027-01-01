# Return from Darkness

## Start the Xbox game

On Windows or Linux, open **tenchu-native** and select your own **Return
from Darkness** Xbox disc image (USA/Asia title ID `41560026`). You can
use a full Xbox DVD image (ISO) or just the game partition (XISO). The
launcher finds the game even when the disc starts with DVD video. Keep
the file available. You can play with this disc alone.
On [Android](android.md#play-return-from-darkness), choose **Play Return
from Darkness**, import the image and tap **Play Return from Darkness** again.

For an explicit desktop launch, run one of these commands from the game folder.

```sh
./tenchu-native play-rfd "/path/to/Return from Darkness.iso"
./tenchu-native play-rfd "/path/to/Return from Darkness.iso" --quick
```

The first command opens the game. The second opens the practice launcher.
At the title prompt, left and right switch between connected games.
**F6 → Title screen** returns to the Xbox title from the practice launcher.
[Using Xbox resources with Gaisen or Tenchu 2](darkness-assets.md) is a
separate mode. The PS2 edition of Wrath of Heaven works as a resource disc.

### If a connected disc will not start

On desktop, run `tenchu-native verify "path/to/game.iso"` to check that
specific image. The [Xbox title ID](https://mobcat.zip/XboxIDs/) for the
supported USA/Asia release is `41560026`. Europe/Australia (`41560036`)
and the Japanese release (`46530005`) have different IDs and are unsupported.

The reader checks the contents of `.iso`, `.xiso.iso` and `.xiso` files.
A rebuilt ISO-9660 image also works if it preserves `DEFAULT.XBE` at the
root and the required media at their original paths. If the launcher finds
only DVD video, check that your image includes the Xbox game partition.
Renaming the file cannot restore missing data.

The Rust game reads combat, mission and other tables from `DEFAULT.XBE`
on your disc. The SHA-256 check covers its section mappings and the two
data sections. Differences confined to Xbox instructions or unrelated
metadata are fine. A different table revision may still work for models
and stages. The F1 report lists the whole-file and game-data hashes
separately.

Start without arguments to try the most recent game, then the other saved
discs if the first fails. If none opens, choose a replacement. Cancelling
keeps the saved paths. From Gaisen, use **F6 → Connect another disc…** to
replace the Xbox image. On Android, return to the launcher and choose
**Import Tenchu 2, Xbox game or another disc…**.

Use the game's **Options** to choose the Xbox button layout. **F1 → Controls**
edits keyboard and controller bindings for RfD alone. WASD / arrows move using the
left stick. **[ / ]** select the previous / next item; numeric keypad **8 / 2 /
4 / 6** sends the D-pad directions. These D-pad keys can be rebound separately
from movement. Gamepads retain separate sticks and D-pads. Enter also sends A
and Escape sends B. To play local co-op or versus with a keyboard and one gamepad, reserve
port one for the keyboard and press a button on the pad. With two gamepads,
press a button on each in player order. The touch controls under **F1 → General**
include both sticks, stick clicks, triggers and the original Xbox buttons
**White** (default **LB / L1**) and **Black** (default **RB / R1**).
**Menu buttons** changes confirm and back in F1 and the practice launcher.
The default Xbox pair is A and B.

**To block on RB / R1 and keep B for menu cancel**, turn on **F1 → Movement →
RB / R1 block and grab**. Leave **Shift / Circle (Xbox B)** at **Xbox layout**
to keep crouch on the left trigger. With the standard layout, B now cycles
items in play. The swap uses the Xbox Black button and applies only during play.
To put crouch on B as well, choose **Crouch**. Selecting **Block / grab** for B
turns off the RB override.

**F1 → Controls** rebinds whole Xbox buttons, including menus. If you already
moved B there, restore **B** to the east face button (B / Circle) and **Black**
to RB / R1 before using the Movement option.

Use **F1 → Movement** to invert the horizontal and vertical camera axes
independently. This also works with the original Xbox right-stick camera.

Turn off **F1 → Graphics → Stealth-kill motion blur** to remove the trails
during executions. The camera, screen flashes and attack timing stay the
same. **F8** temporarily restores the original blur.

## Choose where progress goes

| Goal | How to start | What happens to progress |
| --- | --- | --- |
| Play the story | Start at the Xbox title and save at the game prompts. | The active RFD campaign keeps mission records, unlocks and inventory. Use F1 to duplicate or switch named campaigns. |
| Leave a story mission | Press **Start**, move down from **Resume** to **Return to Title Screen**, then press **A** to select and **A** again to confirm. | **B** cancels the confirmation. Leaving discards the current attempt and keeps your last save. |
| Try a mission | Press F6 and choose a hero, mission, layout and difficulty, then **Start practice**. | Practice ends the current run and leaves the campaign file alone. Rikimaru can also start the prologue, training and bonus mission. |
| Choose more fighters in Versus or Co-op | Press **Y** on the character screen. Use **Left / Right** to browse, **Up / Down** to jump five places and **A** to confirm. **Y** returns to the grid. | Each player can switch independently, locally or online. Co-op requires different profiles. The grid keeps its usual unlocks. |
| Retry or leave a Versus or Co-op match | Press **Start**, then move up from **Resume** for **Retry** or down for **Return to Title Screen**. Press **A** twice to confirm or **B** to cancel. | The player who paused controls the menu. This works solo, on split screen and in the two-player online mode. Leaving an online match returns both players to the lobby. |
| Play multiplayer stages solo | Turn on **F1 → Simulation → Unlock multiplayer stages**. Press **F6** and set **Mode** to **Co-op stages · Solo** or **Versus arenas · Solo**. You can also select **Multiplayer** at the Xbox title with one controller. | The setting is off by default and stays on across launches. It also unlocks every stage for local pairs. Solo play uses one full-screen view and leaves your campaign file alone. |
| [Play online](network-multiplayer.md#tenchu-2-and-return-from-darkness) | Open **F1 → General → Network multiplayer**. For the six original co-op missions, choose **Two-player Co-op / Versus** and pick a mission under **Start at**. Start together once both players join. | Each device gets a full-screen camera. Pick your characters, then confirm the mission. No offline unlock is needed. Leave the room to resume your offline game. |
| Play online with two to nine players | Host **Versus arena** or **Story co-op**, then start once everyone joins. | Arenas use last-survivor rounds. In story rooms, any living player can use keys, enter crawlspaces and trigger shared passages. Player 1 leads the mission. |
| Play a seed | Press F7 or open **Randomizer** in F1. | Ending the randomized run resumes the previous session. |
| Retry a moment | Choose a slot under **F1 → Simulation**. Press F11 to overwrite it and F12 to restore. | Each campaign has five slots. Loading pauses the game and keeps current graphics. Press F3 to resume. |

Each of the three heroes can play all six co-op objectives and all six versus
arenas. In the 240-point mission, a solo stealth kill earns the 30 points
normally awarded for a joint kill. A regular kill still costs 10 points.
In versus practice, defeat the guards. On maps without patrols, a guard starts
at the second player's spawn. On the results screen, press **A** to retry or
**B** to return to the title. With two controllers, **Multiplayer** still opens
the game's local two-player menu.

States capture missions and in-engine scenes, including both local players.
Keep a regular campaign save across upgrades. States and rewind files require
the same game build and disc. Development snapshots from the earlier runtime
are incompatible.

**F1 → Simulation → Rewind history** keeps up to 30 seconds at 60 ticks per
second. Older frames expire when the history reaches 512 MiB. **Ctrl+F12**
plays backward or pauses. You can seek both ways in the timeline. **F3**
resumes from the selected moment and discards later frames. **F4** steps a
single tick. Export a shorter selection if it exceeds the 128 MiB file limit.
Keep recordings private because they contain game data. Opening a recording
uses practice mode.

## Mission music

In **F1 → General → Custom audio…**, expand **Mission music**. On Android,
the gear button opens the same settings.

1. Choose **RFD**, **Kurenai**, **Tenchu 1** or **Tenchu 2** and pick a track
   from the dropdown. There are 66 RFD cues, 75 Kurenai cues, 19 Shinobi
   Gaisen cues and eight Tenchu 2 themes. Open the other game once to
   connect its disc.
   You can also choose **Import audio…** and pick a WAV, Ogg/Vorbis, MP3
   or FLAC file. Use mono or stereo audio at 8–96 kHz, up to 32 MiB per file
   and 64 MiB decoded. For longer tracks, reduce the sample rate.
2. Use **Preview** to listen, then **Done** and close settings to play.
   The choice takes effect as soon as the track loads. It applies to
   looping mission cues, including looping boss music. Menus, movies,
   one-shot cues, voices and effects retain their usual audio.
3. Choose **Original soundtrack** to return to normal cue changes and any
   [per-cue replacements](sound-packs.md) you set up earlier.

The selection is local to your device and persists across missions and
launches. Disc music needs the corresponding disc connected. Imported files
are stored locally in `rfd-music.json`. Set `TENCHU_RFD_MUSIC` on desktop
to override the file location. A missing disc falls back to normal playback.
Other players in an online room can choose their own music.

## Custom waves

Open **F6 → Custom waves** to build a mission in the Co-op 6 arena. This
works independently of the multiplayer unlock. The regular five-round
mission and your campaign save stay unchanged.

1. Give the mission a name. Edit the five-round template or select **New
   mission** for one wave with one samurai.
2. Pick a wave from the list. **+ Wave** adds a wave after it. You can
   duplicate, reorder or remove waves. Choose 1–60 waves and 1–6 opponents
   in each, up to 120 opponents in total.
3. Choose from 30 opponents. Point to a name in the dropdown to preview
   that opponent on the right. Click or tap the portrait to enlarge it
   or return it to normal size. **Duplicate** copies the opponent and its
   settings. Defeat every opponent, including duplicates, to advance.
4. Choose **Play solo** to use the hero and difficulty on the practice
   screen, **Local co-op** for two controllers or **Set up online** to host
   a [two-player room](network-multiplayer.md#tenchu-2-and-return-from-darkness).
   In co-op, pick your characters and confirm Co-op 6. Retry restarts from
   wave one.

The three Tenrai entries use different models. **Tenrai (first phase)**
is BS00, **Tenrai (alternate)** is BS16 and **Tenrai (transformed)** is
BS17. Existing missions keep the same opponents. Kagura and Spirit Fox
are separate picks, so you can put them in the same wave or fight them
individually.

### HP and damage

Leave a box unchecked for that enemy's native HP or attack damage. Tick
**HP** to set starting health from 1 to 9,999. Tick **Damage** to set a
fixed amount from 0 to 9,999 per damaging hit against a player. A combo
can hit several times. Normal hit detection, blocking and other gameplay
settings still apply.

Enemy, wave and mission percentages multiply. Each defaults to 100% and
can go up to 500%. HP rounds to a whole point with a minimum of 1. To
practice without taking damage from the wave, set mission damage to 0%.
For example, a 12-point hit at 50% enemy damage, 75% wave damage and 200%
mission damage takes 9 HP.

### Save and share

**Save draft** replaces the local draft. Use **Load draft** to reopen it.
**Copy mission code** puts an `RFD1-` code on the clipboard. Paste it in the
editor and select **Import code**. Desktop players can also keep multiple
missions using **Export JSON** and **Import JSON**. Only rules and enemy
IDs travel with the mission. Each player needs their own RFD disc and
the same game build. Guests can join without importing a code.

Try **Courtyard Trial** by pasting this code and choosing **Import code**.
The first wave has two samurai with 50 and 70 HP. A spear guard and an
archer follow with 120% HP. The final duel is against Onikage with 150 HP.
The mission sets enemy damage to 80% throughout.

```text
RFD1-AQ9Db3VydHlhcmQgVHJpYWxkUANkZAIuATIBBWRkLgFGAQVkZHhkAjABUAEKZGQvASgBBWRklgFkARsBZAEPZGQ
```

## Explore the settings

- **F1 → Simulation → Fast stage loading** speeds through the route map
  by default. Turn it off to watch the full animation. Offline loads
  still run every game tick. Mission introductions, cutscenes and online
  games keep their own pacing.
- **F1 → General → Benchmarks** runs Echigoya, Bamboo Forest, Limestone
  Caverns and Amagai Castle on your disc. Use the suggested graphics settings
  for 30, 60 or 120 FPS or keep your own. The game pauses for the benchmark.
- **F1 → Graphics → Aspect ratio** switches the 3D view from **4:3** to
  **16:9**. You see more on either side at the same vertical scale, including
  on split screen and in full-screen online play. Menus outside the mission,
  movies and the F8 comparison keep their original framing.
- Try Modern High or Ultra in Bamboo Forest to see snow tracks. **F8** switches
  to the original 640×480 presentation. Graphics comparisons leave gameplay
  settings alone. **F9** captures a screenshot and **F10** toggles the HUD.
- **Graphics → Recover hurt eye expression** reopens a living player's eyes
  after the hurt expression ends. The retail game
  can hold that pose indefinitely. Modern presets enable recovery; enable it in
  F1 for existing custom settings. Original/F8 retain the retail expression.
- **Player model** has separate choices for both local players. Pick the
  player, open a game tab and search by name or ID. Click a preview to
  wear that model. Connected Kurenai and Wrath of Heaven discs supply
  additional models. **Body** changes the
  appearance on the next game tick. **Moves** changes the fighting style
  on the next mission load. **Both** sets the two together. You can mix
  them across games, choose a different weapon model or voice, or restore
  the original body and moves independently. F8 hides cosmetic swaps
  while retaining the chosen moves.
- The **Return from Darkness** tab offers 40 fighting styles. The original
  20 Versus fighters are joined by the armoured swordsman, Chimera and 18
  campaign profiles. **Tenrai**, **Tenrai (alternate)** and **Tenrai
  (transformed)** each have their own moves. Search for **Onikage** to
  see all his movesets. The two numbered campaign entries share his
  usual body, and **Onikage (alternate)** has a different model.
  Choose **Moves** to keep an explicit body selection or **Original body**
  to use the fighter's own model. An extra fighter chosen with **Y** on
  the two-player screen takes priority over F1 moves for that match.
  Campaign starts and progress still belong to the story hero.
  Campaign profiles can have a limited set of attacks. All 37 guests use
  regular attacks near unaware guards, as in Versus. For stealth kills,
  choose **Original moves** or a hero moveset and reload. A different
  cosmetic body can stay equipped.
  The prologue and training keep their scripted moves.
- **F1 → Player model → Extra fighter and boss voices** is on by default
  (`rfd_extra_voices` in settings). Guest fighters and custom wave enemies
  can use voice clips from other stages on your disc in the current voice
  language. Turn it off to keep the stage's own voices. This setting is
  local even online. Weapon effects, including Chimera's volley, play
  either way. The two **Player voice** menus still let you replace
  recordings from the player voice banks.
- For **Clear without an alert**, hold crouch as the stage starts if you
  use Tenrai, Echigoya, Nasu, Mr. D CEO or Semimaru. Guards can spot
  these fighters standing still at the solo starting point.
- To add the PlayStation tabs, open Shinobi Gaisen or connect a Tenchu 2
  disc in the launcher. The Japanese and European T2 discs work independently.
  Only characters with a compatible melee attack offer imported moves.
  Matching movement and attack poses and melee power come from the selected
  game. RFD supplies the weapon, movement distances, hit windows, combo
  rules and any actions without a match. Online matches use standard RFD
  fighters.
  For the other direction, see [using RFD characters in T1 and T2](darkness-assets.md#choose-a-body-and-moves).
- **Lighting → Flame heat shimmer** softens the original heat cards and keeps
  their background samples aligned near the camera. Modern High/Ultra enable it.
  **Persistent effects** offers blade and body blood coatings; these follow
  smooth model motion and model refinement.
- Use **Movement** for sheathing, unarmed attacks and walking thresholds.
- **Experiment** changes supplies and protection. Use **Enemy behavior** for
  optional guard changes. **F2** opens the free camera. Try the collision,
  enemy sight, event and sound overlays with the actor inspector.
- Turn on **F1 → Camera → Always load all areas** to explore beyond the
  player’s room with **F2**. You can also pause with **F3**
  and toggle the checkbox without moving the camera.
  The renderer keeps the stage scenery in memory and gives the active room
  priority where surfaces overlap. Enemies, moving props, triggers and
  collision still follow the player. For long views, try turning fog off.
  The checkbox starts off, stays saved across presets and uses extra memory
  when enabled. **F8** temporarily restores normal room visibility.
- **Visual assets** controls sharp text and [HD artwork downloads and local packs](rfd-artwork.md).
  See [sound packs](sound-packs.md) for music, effects and voice overrides.
  The disc supplies the originals when no override is installed.

## Compatibility and verification

The Rust runtime reads game data from your disc. It uses a 60 Hz simulation
and a separate GPU renderer. The desktop and Android launchers support RFD.
The browser lacks an Xbox disc launcher. Story co-op and versus arenas support
two to nine network players. Each device has its own full-screen camera.
Local play retains the game's split screen. Xbox Live and dashboard services
are offline. Gaisen's arena modes and network recordings remain with Gaisen.

Disc-backed checks cover mission entry, local multiplayer, combat scenarios,
results, saves, endings and title transitions. The three story routes matched
the earlier source-based implementation across 52,774 ticks, comparing state,
actors, audio samples, save bytes and draw counts. These runs requested mission
completion directly and skipped movie decoding. They do not establish that
every mission can be finished through ordinary play. Separate checks place
Tesshu at the Cemetery and Caverns exits and at the Caverns key. All three
layouts reached the results screen through the game's objective checks.
At Samurai Mansion, fixtures moved each hero into the event regions and
defeated the boss. The game triggered its own ending. All nine hero and
layout combinations matched the reference result timing and random seed.

The movement and encounter checks cover every story mission and layout.
Across 96 movement cases and 92 close encounters, the Rust game matched
the earlier source-based implementation for 67,680 ticks. These compare
game and actor state, audio samples, animation timing and enemy sight.
Four scripted events prevented moving the hero close to an actor.
Retail Xbox inputs, timing and corresponding states have yet to be compared.

Android 15 emulator checks cover ISO import, startup, settings and Echigoya
practice on Vulkan and OpenGL ES. Phone hardware and controller vibration
still need device checks.

Some original routines read unset values. The port uses deterministic values
or observations from the portable reference in those cases, including a
pinwheel bounce direction, airborne animation blending, some co-op attack
positions and lighting or culling for particles. The Xbox behavior at these
edges remains unverified. Switching display modes can change the first frame
of effects that use prior depth or color.
