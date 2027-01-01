# Tenchu Kurenai

This work in progress reads the Japanese PlayStation 2 release **SLPS-25384**.
The game logic, disc readers and renderer run in Rust. Bring your own ISO.
No BIOS or extracted game files are needed.

## Starting a session

On [Android](android.md#play-tenchu-kurenai), tap **Play Tenchu Kurenai** in
the launcher to import your ISO. Use **Settings** on the touchscreen for F1
and **Quick** for the episode launcher.

On desktop, choose **Tenchu Kurenai** on the Gaisen, Tenchu 2 or
Return from Darkness title screen. The first time, select the Japanese
PS2 ISO. From Return from Darkness you can also press **Right**.
From Shinobi Gaisen press **Left**. Cancelling leaves the current game open.

In Gaisen’s **F6** launcher, choose **Play Tenchu Kurenai…** to switch
games. You can also register the ISO using **Connect another disc…**
and choose **Tenchu Kurenai · PS2 Japan**. Press **F6** again once
Kurenai opens to pick a mission.

If two or more games are available, **F1 → General → Game at startup →
Ask every time** opens a chooser on launch. Choose **Connect Tenchu
Kurenai…** to select the ISO, or **Tenchu Kurenai** if it’s already
connected. The default startup setting is **Last played**.

You can also drop the ISO onto Tenchu Native or launch directly.

```sh
tenchu-native verify "Tenchu Kurenai.iso"
tenchu-native play-kurenai "Tenchu Kurenai.iso"
```

When building from a checkout, run the local version from the repository
root to open the episode launcher.

```sh
./dev.sh cargo run --release -p tenchu-pc -- play-kurenai "/path/to/Tenchu Kurenai.iso" --quick
```

After the first launch, `tenchu-native play-kurenai` reopens the saved ISO
even when another game was played last. If the path is missing, select
the ISO in the file picker.

Use **F6 → Mode** to choose Missions, Boss Practice, Survival or Training.
You can open the same launcher from the command line.

```sh
tenchu-native play-kurenai --quick
tenchu-native play-kurenai --quick --coop
```

Choose a stage, players and outfits. Use **Left** and **Right** on
**Stage** to change episodes, then press **Enter** or click **Launch
practice mission**. In the Japanese menus, use **P** for Start,
**Shift** for Circle and **Space** for Cross. Choose **English menus** on the
title screen or change **Menu language** in **F1 → General**.

Missions offer three layouts. Missions and Boss Practice let you change
difficulty. Quick launches use a temporary copy of the campaign. Return
to the title screen to resume the original save. For example, this starts
episode 3 with the first enemy layout.

```sh
tenchu-native play-kurenai "Tenchu Kurenai.iso" --episode 3 --layout 1
```

**F6**, the **F7** randomizer, online rooms and F1 audio use the same
episode numbers as `play-kurenai` and `render-kurenai`. Mission numbers
start at 1 and episodes start at 0. For example, episode 3 is Mission 3A
and episode 4 is Mission 3B. Quick launch can open an extra mode before you earn it
in Story. Only layout 1 is available in the extra modes.

| Episode | Mode |
| --- | --- |
| 0–17 | Story missions, including branches |
| 21–31 | Boss Practice |
| 32 | Training lesson selector |
| 33 | Boss Survival |
| 34–39 | Survival stages 1–6 |

For instance, use `--episode 33 --coop` for local Boss Survival.
The extra modes start with Rin unless you choose Ayame in F6.

The menus, voices and subtitles come from the Japanese disc.

To capture a PNG without starting the window, use `render-kurenai`.
It starts a temporary session with neutral controls, waits 120 game
ticks by default and saves one frame. For example, this captures
episode 3 with two players on the second layout.

```sh
tenchu-native render-kurenai "Tenchu Kurenai.iso" frame.png --episode 3 --layout 2 --coop --ticks 180
```

By default the image is 1024×768 for a shared view or 2048×768 for
two views. Set `TENCHU_SETTINGS` to the path of your F1 settings file
to include visual preferences such as widescreen, split arrangement,
player models and weather. Add `--size 1920x1080` to frame the shot
as it would appear on a particular display. Automatic split uses that
display size, or side by side if you omit it. Captures use no saved
campaign progress, practice changes or guard replacements.

In F6, **Play as** defaults to the Story hero. Choose Rin or Ayame
to keep that hero selected while changing episodes. Choosing the
other hero for a mission uses the scene skips from All Missions.
In co-op, the selected hero goes to player one.

**Rin outfit** and **Ayame outfit** start at **Campaign**. Choose
**Original**, an alternate costume or **Armor** to try it in practice.
Armor also changes damage as it does in the game. These choices stay
with the mission when you retry, save a state or rewind. Returning to
the title restores the campaign and its costume unlocks.

For a practice mission, select **Rin supplies** or **Ayame supplies**
in F6. In co-op both bags are available. Use Up and Down to select an
item, then Left and Right or **−** and **+** to adjust the count.
Return with Enter, the menu confirm or back button, or **Done**.
Each hero can bring up to seven items of five types plus the hook.

Changing the lead keeps the bags with their heroes. **Retry current
session** restores the starting supplies. Opening a network room from
practice copies those starting choices. Returning to the title discards
the practice stock. Training, Boss Practice and Survival provide their
own equipment.

## Language

On the desktop title screen, select **English menus** or **English subtitles**.
You can also change **Menu language** and **Subtitle language** in
**F1 → General** during play. On Android, open **Settings → General**.
Both preferences start in Japanese, save locally and work independently.

**English menus** replaces the choices on the title, setup, options,
character, supply, mission, gallery hub, media, training selection, Boss
Practice, Survival and pause
screens. It also covers common save prompts and pause objectives. The PS2
button assignments stay the same. Some art, subpages, tutorials and results
still contain Japanese. The separate menu guide can help with these.

**English subtitles** covers in-engine story scenes and gallery replays.
If no text appears, open the game's **Options → Display** and turn
**Subtitles** on. That setting controls both languages. With only Kurenai,
you get a new translation timed to the Japanese captions.

### Use the US subtitle script

On the desktop title screen open **Fatal Shadows → Import subtitles from
CHD or ISO** and choose your US **SLUS-21129** disc image. This enables
English subtitles and saves a local copy of the text and its timing for
Japanese voices. Switch languages at any time in **F1 → General**.
**Fatal Shadows → Remove imported subtitles** restores the built-in translation.

You can also import once from a terminal and then select **English subtitles**.

```sh
tenchu-native import-fatal-shadows "Tenchu - Fatal Shadows (USA).chd"
```

The importer accepts an ISO, a DVD CHD or a single-track MODE1 CHD. It checks
both files before writing `fatal-shadows-subtitles.bin` in the user data
directory. Set `TENCHU_FATAL_SHADOWS_SUBTITLES` to override that file path.
The US disc is an optional subtitle source. **SLPS-25384** is still required
for play. Menu labels use the port's translations in either case. Voices,
pre-rendered movies and uncaptioned sequences stay as on the Japanese disc.

## Stealth-kill black bars

The Japanese PS2 game frames stealth kills with a deeper bar at the bottom
than at the top. Choose **F1 → Graphics → Hide cinematic black bars** to
remove both, including the bars on the vertical sword effect. Some finishing
moves also use a full black background behind their artwork.

## English menu guide

Select **English menu guide** on the desktop title screen or turn it on
in **F1 → General**. The guide shows the current choice and its PS2
controls above the menus. When player one uses the keyboard
without a connected pad or touch controls, the prompts include the bound
keys. By default, **Space** confirms with Cross, **Shift** goes back with
Circle and **P** presses Start. On the first visit to Options, press **P** or
**Start** to finish setup.

The guide follows the title, options, card prompts, character and mission
selection, both players’ bags, the gallery and extra mode selectors.
It marks locked choices. On a retry prompt, the confirm button cancels
the operation and the back button tries again. The guide starts off and stays
local to your device. It works with either menu language.

On the supply screen, the first line gives the total packed. The next
line shows how many of the highlighted item you have packed, how many
remain in stock and how much room is left in this bag. The hook uses
its own slot. With unlimited carry enabled, the individual item limits
and five-type limit still apply.

Highlight an unlocked mission to read its objective. During play, press
Start to check the objective again. The pause guide counts the attackers
left in the village and the signs left to turn in the mountain pass. Both
players see the same progress in co-op.

In missions, the guide appears for pause and confirmation menus,
Continue, Game Over and results. It also follows the eight training
lessons. Each of the 61 instruction pages has a short English tip.
The guide follows action changes in Options and F1. When using a
keyboard, look for the bound keys beside the PS2 buttons. The first
two pages of Basic controls show the movement keys and walk modifier.
Camera page 3 lists the right stick keys in order of up, left, down
and right. The original diagram shows the PS2 defaults.
Press Start on any instruction page
to enter practice.

During practice, a short tip follows the scrolling instructions. Press
**Start** to finish a lesson. In Stealth kills, **Select** resets the six
guards. Player one uses these commands in co-op. Hiding the HUD hides
the practice tips. The guide stays out of regular gameplay, movies,
cutscenes and photo mode.

## Continuing Story

Choose the first title entry for Story. After loading your campaign,
Mission Select opens at the beginning. Use Left and Right to move
between mission numbers, or Up and Down to step through individual
episodes. If the first branch is locked, try Down to check the other
one. L1 and R1 change the difficulty. Story picks Ayame or Rin for
each mission.

In solo episode 3, losing sight of Juzo just as the pursuit camera starts
can leave a black screen after Game Over. This also happens in the
Japanese game. Use **F6 → Retry current session** to restart the mission.
In co-op, the return to the title or item selection waits for both
cameras to finish.

On Easy in solo play, dying just before a boss victory scene can leave
the mission stuck after Continue. Two places to watch are the rear
corner after the second boss in episodes 7 and 8, and the doorway after
the first boss in episodes 16 and 17. If the exit stops working or the
next boss never appears, press **Start → Down once → Confirm → Confirm**
to restart the mission from the beginning. On the default keyboard,
press **P**, **↓**, then **Space** twice.

At the end of the results screens, press Confirm to continue, Start to
choose items for another try, or Triangle for Mission Select (Circle if
you use Triangle for Back). After the final mission, the credits play before
results. Press Back at the last prompt to return to the title. Confirm the save prompt when it
appears. The credits can be replayed from the gallery’s Movies page
31 of 32.

A rank in all 12 missions unlocks the first alternate costume for
both characters and the final gallery picture. For Survival, earn a
rank in each mission on Normal or Hard. Either branch counts for
these rewards. Use the mission’s Story character and first layout
when earning ranks in All Missions.

When entering Training from the title or during first-time setup, hold
**L1** (default **Q**) through the transition to play as Ayame. Release
it to play as Rin. With two players, player one chooses. In F6, use
**Play as** instead.

In Story Training, **F6 → Retry** keeps completed lessons and the
reward for finishing all eight. Leave Training through its lesson
selector to reach the save prompt. Starting a separate Training session
with **F6 → Mode** uses a temporary copy and returns to the title.

## Controls

Use **F1 → General → Controls** to change bindings for Kurenai alone.
Under **General → Menu buttons**, choose **Cross / Circle** to confirm with
Cross and go back with Circle. **Circle / Cross** restores the Japanese
layout. With **Cross / Triangle**, Circle takes over Triangle’s menu actions.
The English guide and English command labels follow the selection. Japanese
menu images keep their printed symbols. Gameplay buttons stay the same.

The right stick drives the game camera,
aim and wall controls. You can assign these four directions separately
from movement and the D-pad.

| Action or PS2 button | Default keyboard |
| --- | --- |
| Left stick | W A S D |
| Right stick up, left, down, right | Home, Delete, End, Page Down |
| L3, R3 | G, H |
| Walk | Hold left Alt while moving |
| Directional buttons and inventory | Arrow keys |
| Circle, Cross | Shift, Space |
| Square, Triangle | J, E |
| L1, R1 | Q, K |
| L2, R2 | Z, C |
| Start, Select | P, M or Tab |

After unlocking the corresponding skill, crouch with R1 and tap L3
(**K** and **G** on the default keyboard). Rin can hide while stationary
and Ayame can use Hide and Run. Left Alt stays bound to walking. If you
already use G for another action, assign L3 in **F1 → General → Controls**.

With the returning spike skill unlocked, roll the left stick through
**Up → Right → Down → Left**, release it and press **Square** for a
turning attack. When the strike connects, quickly press **Triangle**
to throw the spikes. Waiting for the swing to finish misses the input
window. This follow-up keeps the no-item bonus.

Open **F1 → Vibration** to adjust the overall strength and ten types
of feedback. Set a level to 0% to mute that effect or 100% to keep its
original strength. The overall level applies across games. The ten
individual levels apply only to Kurenai on this device. The game's
Options menu must also have vibration turned on.

On a touchscreen, **F1 → General → Touch controls** opens the layout
editor. Select Automatic or Always to use the overlay for player one.
The D-pad can select items while you keep moving with the left stick.

Press Select (M or Tab) to toggle the mission map. The search skill
also opens it and shows nearby enemies. Each co-op player has a
separate map. Your arrow is red. A blue arrow shows your partner’s
position and facing when you’re on the same map page, even if they’ve
closed their map. You can hide the blue arrow under **F1 → Graphics →
Partner on map**. This setting works in local and network co-op.

Press Start during a mission for the in-game pause menu. Hold L1 when
entering training to use Ayame. In the gallery, hold L2 when opening a
scene to see the hero's armor after obtaining it.

With Tekagi equipped, hold Triangle in the air beside a wall to grip it.
Ayame can let go to drop or press Square to kick.

## Local co-op

For a campaign with saves, open **F6** or **Quick**, set **Players**, then
choose **Go to title with selected players**. Start Story or All Missions
from the game menu. This choice lasts for the session. **Launch practice
mission** starts the selected episode without writing progress. **Retry
current session** keeps the current players.

You can also set the players at startup.

| Option | Player one | Player two |
| --- | --- | --- |
| `--coop` | Keyboard or touch | First controller |
| `--two-pads` | First controller | Second controller |

Rin and Ayame play the same mission with separate cameras and HUDs.
In **F1 → Graphics → Local split screen**, choose **Side by side** (the
default) or **Stacked**. Player one is on the left or on top. **Auto fit**
chooses the larger picture for each player as you resize the window.
A tie keeps the two views side by side. Each view keeps the selected
aspect ratio. The layout is a local preference and stays selected across
graphic presets and F8. Shared scenes and online games use one view.

Both players share one sound mix. During split play, each nearby
sound uses the closer hero for distance and that hero’s camera for
left and right. This applies to character actions, impacts, items and
stage effects. If both are equally close, player one takes priority.
A shared scene uses its single camera.

Player one handles story progression. In Story and All Missions, choose
supplies for the lead and press Start, then use either controller to pack
the other hero’s bag. To return to the first bag, press Triangle on
the second page (Circle if you use Triangle for Back). Press Start again to launch. Retry restores both selections.
After a win, each hero keeps their unused supplies and pickups. The lead
receives the mission rewards.

Story scenes use one shared view. If player two is carrying a body
when a scene triggers, they put it down before the fade. Either player
can open sliding doors and turn revolving walls. Only the rider gets the
wall’s camera cuts. A scene or F1 move can interrupt the turn. In episodes
7 and 8, the alternate route opens if either player holds the required
item at the end. Other inventory stays separate. Either player can find
the Beniya spy in episode 16. The encounter waits until player one is
free to enter a story scene.

Each hero can crawl through a tunnel independently. In episodes 7 and 8,
the two heroes can also swim between pools in either direction. Either
hero can lead the party through two-way ground gates in episodes 0–2,
4–8 and 15–17 when both are free to travel and the story permits it.
Player one still leads story transitions and has priority when both
heroes try different exits at once.

When players reach different rooms, water and animated textures
keep moving in both. Animals, nearby guards and stage hazards respond
to either hero. Hiding one hero leaves the guards on alert if they can
still see the other. Fog, blur, rain and falling leaves follow each
camera. Each room’s lamps light the heroes, guards and their weapons.
Shared flames flicker in sync. Lightning strikes at the same time in both
views. This also applies in network co-op.

Both players share a defeat. On Easy, player one can press Confirm to
continue. Player two rejoins near player one, and the team incurs a
single continue penalty. On Normal and Hard, defeat opens Game Over.
Each hero can still use their own substitution item after a combat death.
Falling into a pit bypasses that item.

In solo and local co-op, turn on **F1 → General → Wait after death** to
hold the scene before Game Over. On Easy this takes effect only after
you decline Continue. Press Enter, Start or the menu confirm button
to proceed. **Keep world running after death** lets you watch guards
and effects while you wait. Saving a state or resuming the game
returns to the moment the wait began, preserving your retry.

In **Boss Practice** and **Survival**, select the lead hero as usual.
The other player joins with their own copy of the round’s supplies.
Both players share a clock, combo and result. Defeat for either hero
ends the round. Player one can press Start to retry or Confirm to return
to the selector. A retry restores both heroes. During Boss Survival,
you keep your remaining health and supplies between encounters.

Survival counts unused supplies from both bags. Co-op clears can unlock
Boss Survival and costumes. The game keeps best times and high scores
for solo play. The co-op window title shows **Unranked**.

In solo Survival, a lethal throw that finishes after time runs out
can leave the game waiting for the round to end. This matches the
Japanese game. Choose **F6 → Retry current session** to restart the
round. In co-op, losing either hero during this wait ends the round
as a defeat.

In **Training**, player one picks the lesson, turns the instruction
pages and presses Start to finish. Hold L1 on entry to lead with Ayame.
Both heroes join when the field opens. The crawl markers follow each
camera and disappear for the hero who crouches to crawl. The throwing
lesson gives each player a separate supply. In the fourth lesson,
player one can press Select to reset the opponents. If a hero is in a
paired move, wait for it to finish before leaving or resetting.

## Network co-op

Both players need matching builds and their own Japanese disc. Open
**F1 → General → Network multiplayer** to host or join a room. Either
player can choose a mission, Boss Practice, Survival, Boss Survival
or Training and select a lead hero. Choose an outfit for Rin and Ayame
in the room. Armor reduces damage, just as it does in F6. Extra modes
use the stage’s starting supplies. Player one controls the lesson selector and results.

For a mission, choose a layout and difficulty. Expand **Starting items**
and use **Add supply** to pack each hero’s bag. Each hero can carry seven
items of up to five types plus a grappling hook. The room offers 31
supplies across both heroes, with the same restrictions on items and
quantities as the Japanese item menu. Changing the lead keeps each bag
with its hero. Retry restores both bags.
Each player gets a full-screen camera and uses the local player-one bindings.
To share an F7 roll, [start the roll before hosting](network-multiplayer.md#randomized-co-op).

You can enable the [English menu guide](#english-menu-guide) before
entering a room. Each device keeps its own setting. Player one sees the
button choices. Player two sees the current selection and who controls
it. Leaving the mission or returning to stage selection takes both
players back to the lobby.

Player one controls the in-game pause menu and story decisions. F1 opens
the room panel during play. The game keeps running while the panel is
open, with your character receiving neutral input. Leave the room to
return to your offline game. Room progress stays in memory and does
not overwrite campaign saves.

## Desktop tools and saves

| Key | Function |
| --- | --- |
| F1 | Settings, bindings, campaign files and diagnostics |
| F2 | Toggle free camera. Drag to look, use WASD and E or Q to fly |
| F3, F4 | Pause or resume the simulation, advance one tick |
| F6 | Quick launch, retry or return to title |
| F7 | [Start or manage a seeded solo or co-op run](randomizer.md#kurenai-on-the-japanese-ps2-disc) |
| F8 | Compare original graphics |
| F9, F10 | Save a screenshot, toggle photo mode |
| F11, F12 | Save or load the selected state slot |
| Ctrl+F12 | Start or stop rewind preview |

Offline, **Cutscene speed** multiplies the simulation speed during story
scenes, movies and Playhouse performances. Hold **Backspace** during
playback for **Max**. **Unlimited** and **Max** run as many whole game ticks
as the host can fit between displays. F4 still advances exactly one tick.
Playback is silent away from normal speed. Menus keep their usual timing,
including Pause, Continue, the Training selector and round results.
Online rooms use their own synchronized clock.

To explore beyond the rooms loaded around the player, enable **F1 →
Camera → Always load all areas** and release the first camera with **F2**.
Animations and effects beyond both players’ areas stay frozen. Enemies, moving
props, collision and triggers still follow the players. Press **F8** to
compare the normal scenery or **F2** to return to the player. The
setting persists independently of visual presets and Return from Darkness.

With **Always load all areas** on, **F1 → Graphics → Distant scenery**
shows doors, revolving walls, lanterns, ships, breakable objects and
mission markers beyond the players’ current rooms. Moving objects stay
where they stopped. Broken objects stay broken and fallen floors stay
open. Turn this off to see only the props loaded for the players.

**F1 → General → Restore defaults** resets shared preferences for all
games and clears the active debug tools and rewind history. It also
resets those tools when you return from F7. Your campaigns, current
mission and both heroes’ equipment stay intact.

Open **F1 → General → Performance charts** for a rolling history of
300 frames. On supported adapters, GPU time includes shadows, effects
and HUD for all active views. In split-screen the chart adds both camera
times and excludes the gap between views. Use F1 to freeze or clear the
history. The diagnostic report includes a separate history of active play.

**F1 → General → Save diagnostic report…** includes both players’
positions, health and actions, mission progress and up to 600 recent
ticks of PS2 pad input. In a network game the report uses the pair of
inputs confirmed for each tick. Leaving a room restores the local
game’s input history. During review of an imported recording, the
report includes its original diagnostics under `recording_source`.
Review those details before sharing a file.

Choose **F1 → General → Benchmarks…** to [measure four Kurenai
scenes](performance.md#kurenai-on-the-japanese-ps2-disc). The offline
campaign or seeded run stays paused. Esc cancels a measurement.
**Auto-optimise graphics** can lower anisotropy or anti-aliasing and
turn off surface depth, character shadows, contact shading or image effects to reach
your frame-rate target.

In **F1 → Graphics**, set **Aspect ratio** to **16:9** for a wider view
during play. Each local co-op camera shows more scenery on the sides.
Menus, movies and story scenes keep their 4:3 framing. **HUD size**
adjusts both players’ gauges, inventory and targeting marks from 75%
to 125%. The F1 panel has its own scale. Selecting **Original** resets
both options to 4:3 and 100%. Use **F8** to toggle the comparison.

**Smooth model motion** under **F1 → Graphics** blends character poses,
weapons, items and gameplay cameras between 60 Hz ticks in both views.
Modern High and Ultra turn this on. It adds up to one tick of display
delay. Pause or step to see the current tick. F8 and Original turn it off.

Use **F1 → Secondary motion** to adjust how hair, sashes, ties and
accessories move during play and in-engine scenes. **Modern High**
and **Modern Ultra** set strength to 80% and breeze to 20%.
**Body motion** controls additional regions in a [local artwork
pack](kurenai-artwork.md#secondary-motion) during gameplay.
Set strength to zero or press **F8** to see the original motion.

**Cinematic stealth-kill camera** in **F1 → Graphics** pans between
gameplay and the Japanese disc’s stealth shots. Each hero has a separate
transition in co-op. Modern High and Ultra enable the effect. Original
and F8 use the disc’s cuts. Movement, detection and timing are unchanged.
During a stealth kill, the black bars sit behind the HUD. **Hide cinematic
black bars** hides the bars during these shots and in-engine story scenes.

Turn off **F1 → Graphics → Stealth-kill motion blur** to remove the zoom
trails during executions. The camera cuts, screen flashes and timing stay
the same. **F8** temporarily restores the original blur.

Turn off **F1 → Graphics → Stage blur** to keep nearby and distant objects
sharp while aiming or using abilities. This also removes motion trails
from stage filters. You can keep distance fog and weather mist on.
Modern presets turn Stage blur off. Original and **F8** restore the disc
effect. Story scenes and stealth-kill zoom keep their own effects.

Turn on **F1 → Water → Modern water** with textures and shading enabled
to use full-resolution water with surface ripples and sky highlights.
It replaces the randomized scanlines that can make the stream in Mission 00
shimmer. **Reflective water** also picks
up light from nearby lamps. Adjust **Ripple strength**, **Reflection
strength** and **Visual flow** independently. For waterfalls, choose
**Waterfall curves**, **Foam** and **Waterfall spray**. **F8** restores the
original water. These effects leave swimming, collision and the timing
of the disc’s animated textures unchanged.

Choose **F1 → Weather** to keep the disc weather, clear precipitation,
or try rain, snow, a storm, a blizzard or changing weather. Adjust
amount, direction, wind strength, distance and detail. Both views follow
the same weather clock. Buildings can block rain and snow.
**Weather mist** softens distant scenery in rain and blizzards. Each
camera accounts for the shelter between it and the scenery. This setting
works independently of distance fog.

Set **Surface wetness**, **Wet reflections**, **Puddle coverage** and **Pooling
speed** for wet surfaces. Reflections add sky highlights to exposed
ground. Use **Snow cover** and **Snow drift softness** for accumulating snow.
These effects follow fixed roofs. Moving objects do not provide shelter.
Changing these settings recalculates buildup for the current weather time.

Use **Preview weather elapsed time** to see up to an hour of buildup
without advancing the mission. Pick a time, then press **Apply**, or
choose **Dry** to start over. Both views and the optional weather sounds
follow the new time. A new preview clears earlier snow tracks and foot
splashes. The clock runs as you play and follows saves and rewind.

Turn on **Snow footprints** to see both heroes and patrolling guards leave
tracks in accumulated snow. **Fresh-snow burial** sets how long full snowfall
takes to cover them. Lighter snow takes longer. **Clear footprints** erases
the tracks in both views and leaves the snow in place. F8 hides the tracks
for the original view. Rewind and state slots keep the recorded contacts.

Enable **Roof runoff** and adjust **Roof drip amount** for rain that flows
down sloped roofs and drips from the eaves. Each camera uses the fixed,
opaque roof surfaces in its own rooms. Rain intensity and pooling speed
affect how soon drips form. Set rain streak visibility to zero to see
the drips by themselves.

Adjust the wind, rain and thunder volumes and choose a thunder sound. The lead
camera sets the sound level in split screen. Online, each machine
follows its own camera. Optional weather sounds stop during pause and
rewind. The original stage sounds, mission scripts, enemy detection
and movement stay intact. **F8** restores the disc weather and mix.

In **F1 → Persistent effects**, choose the look of hit spray, floor
marks and death pools separately. **Original HD** smooths enlarged
edges. **Modern** uses the selected color palette. Adjust **Blood
amount** for opacity and **Death pool size** for spread. **F8** shows
the originals. These options respect the game's content setting and
leave damage, enemy detection and the **Bleeding** rules unchanged.

**Death pools beneath heroes** is on by default. Turn it off to hide
both heroes’ pools, including retained pools and their spread in water.
Guards still leave pools. Spray and death gushes have their own controls.
Pools saved in older states stay visible because they lack an actor ID.

**Wound drips** adds droplets at the site of a hit. Choose square
Original, rounded Original HD or stretched Modern droplets. Set
**Wound bleeding** for duration and **Wound spurt strength** for
pulsing spray. **Death gush strength**, style and duration control
the upward bursts when a character dies. They require a death pool
style other than Off. The droplets stop on contact with the ground
or scenery. **Clear blood** also clears these extra effects.

**Stain wounded models** adds marks at the point of impact on both
heroes and guards. They move with the body and stay in place when
the camera switches detail levels. Loose cloth, separate equipment
and movie characters stay clean. The mark count and memory limits
apply separately to bodies and floors.

**Blood on weapons** leaves a coating after direct hits with 19 types
of blades and spear tips. **Weapon blood on metal only** keeps handles
and guards clean. Adjust **Weapon blood coverage** for the stained area
and **Wet weapon blood flow** for the speed of drips. Stowing a weapon
keeps its marks. Switching weapons clears them.

**Blood diffusion in water** lets fresh ground marks and death pools
spread in shallow water. Choose 1 to 30 seconds for them to dissolve.
**Blood drift with water** follows the current in scrolling waterways,
including the canals in episode 3. At 0% the cloud spreads in place.
Modern High and Ultra use four seconds and 100% drift.

**Blood runs down surfaces** adds trails where spray hits fixed walls
or marks land on a slope. Use retained or timed ground blood. Turning
this option off stops new trails. **Clear blood** also clears the ones
already flowing. Modern High and Ultra enable this effect.

Turn on **Retain original blood** to keep floor marks and pools after
the game reuses its effect slots. Modern High and Ultra keep them by
default. With retention off, **Temporary blood fade** gives Original and
Original HD marks a lifetime in seconds. At zero they use the disc timing.
Both views share the stain count and memory budget. A pool uses four
marks. **Clear blood** clears the history, including in the other view.
Rewind and save states restore the marks.

**Retained original blood follows surfaces** fits stored Original and
Original HD marks to the visible stage, including slopes and ledges.
Turn it off to keep the original flat patches. Modern marks always
follow the stage. Where there is no fixed surface, the game keeps
the original placement.

**Bloody footprints** lets both players and guards carry blood away on
their feet. Use it with retained ground marks. Each sole leaves up to
eight fading prints after stepping in a mark or pool. Water washes them
clean. Prints share the ground mark limit and fade time. Modern High and
Ultra enable the effect.

**Corpse blood smears** adds a short trail when a fallen body moves
through a retained mark or pool. The trail stops when the body lifts
clear of the floor. Smears share the ground mark limit and fade time.
Modern High and Ultra enable them.

In **F1 → Contact effects**, **Detailed rope / hook** draws a braided
rope along the grappling hook’s path in flight and during the pull.
It also rounds the hook using the disc model and its original textures.
Modern High and Ultra enable this setting. **Modern sparks** adds flashes and hot
trails to weapon blocks, deflections and clashes. **Spark amount** adjusts
the number of extra sparks. Zero keeps the PS2 effects alone. Modern
High and Ultra enable the extra sparks and **Modern gunfire**. The latter
adds directional flashes and smoke to the bamboo gun and cannon. When
shading is on, nearby characters catch the flash too.

**Water contact splashes** adds droplets and expanding rings to the
game’s water effects. In split-screen, both cameras see the same spray
on the same field. **Footstep / landing scatter** kicks up snow and
rain puddles under exposed steps, jumps and landings. Snow cover and
puddles need time to build up. You can turn footprints off and still
see the spray. Modern High and Ultra enable both settings. **F8**
restores the original effects.

Open **F1 → Image effects** to adjust bloom, contact shading, filmic
tone mapping, contrast, saturation, temperature, gamma, vignette and
sharpening. **Distance fog color** selects the original stage color
or a tint. **Atmospheric haze** increases the fog between near and far
surfaces. Both follow the fog switch under Graphics. Modern High and
Ultra use image effects on graphics
adapters with floating-point render targets. Each camera processes
the 3D scene separately, including cutscenes. The HUD and subtitles
keep their colors. Use **F8** or Original to compare with the disc.

**Surface depth** in **F1 → Graphics** uses fine contrast in opaque
stage textures to estimate grain and seams. Modern High uses **Bump**
for shading. Modern Ultra adds **Parallax**, which shifts nearby details
as you move. Adjust **Depth strength** to taste. Zero, Original and F8
keep the original surfaces. It requires textures and shading and leaves
collision, characters, HUD and water unchanged.

**Edge anti-aliasing** smooths 3D edges in both local views. Modern
High requests 2× and Modern Ultra requests 4×. Available sample counts
depend on your graphics adapter. F8 and Original use one sample.
Menus, movies and HUD text keep their own sampling.

**Texture filtering** applies to 3D scenery and models in both views.
**PS2** keeps the original sampling. Most surfaces already use bilinear
filtering, so **Bilinear** can look the same. Try **Trilinear** for less
shimmer in the distance or **2×** through **16×** anisotropy to retain
detail along floors and roofs. Adapters without anisotropy use trilinear
filtering.

With **Bilinear** or higher, **Close-up textures** offers Smooth,
Crisp, Cubic and Pixel. Modern High uses 8× anisotropy and Modern Ultra
uses 16×. Both use Crisp. The first change can briefly reload the stage
textures. **F8** returns to PS2 sampling. These options leave the HUD,
menus, movies, animated surfaces and screen effects unchanged.

**High-definition text** in the same panel sharpens the original
Japanese subtitles, pause objectives, training text, HUD numbers,
results and selected menu labels. The filter follows each glyph even
on pages shared with pictures. Modern Low through Modern Ultra and
Showcase enable it. Original and the F8 comparison use the disc’s
original sampling. Movie frames keep their embedded lettering.

Enable **F1 → General → Music while paused** to keep mission music
playing when you use F3, open settings or switch windows offline.
The game and sound effects stay paused. Loading or rewinding restores
the saved music position. The in-game pause menu works as before.

Under **F1 → General → Custom audio**, preview a local recording for
blocking, blade clashes or the mission, boss and finale music. You can also
choose a track from a connected disc for mission music. Changes affect
playback only. The game keeps its original audio cues and timing. Reset
a shortcut to hear the original again. In **Recent sounds**, turn on
**Show shared weather** to preview or replace rain, wind or thunder.
Those replacements apply to every game. Kurenai audio pack exports
leave them out.

Choose a **Gameplay preset** under **F1 → Simulation**. **Living world**
keeps distant enemies active. **Keen guards** also increases sight range
to 125%, while **Relaxed stealth** reduces it to 75%. **Practice**
enables God mode, Never noticed and click-to-teleport during a mission.
Use **Original** or **Reset simulation tweaks** to restore normal speed,
guard behavior and attacks. All presets keep both bags, outfits, skills
and graphics settings. They restore each outfit's armor protection.
In F7, presets last for the current attempt and leave cutscene speed alone.

Open **F1 → Experiment** for local practice. **God mode** prevents
ordinary damage to both players and keeps hit reactions. Item costs,
falls into the void and scripted deaths still apply. **Never noticed**
suppresses ordinary guard sight and noise checks. Guards can still
react to bodies, direct hits and story events. **F1 → Simulation** also
lets you scale sight distance or keep distant guards moving. These
options can change encounters and the sequence of random draws.

Use **F1 → Enemy behavior** to change how ordinary guards patrol
and fight in a local mission. Profiles start off. The starting roster
keeps its bosses, civilians, animals and scripted conversations.
Actors added later keep their original AI.

- **Seeded mix** assigns a combat style from the guard's placement,
  type and the assignment seed. **Later-mission progression** starts
  profiles in mission 6 on Easy, 4 on Normal or 2 on Hard.
- A **Watchman** reacts to incoming attacks and low health. Turn on
  **Watchman shuriken** for three extra throws per guard. Switching
  profiles does not replenish them.
- Choose **Stationary lookout** to stop a patrol or **Player-direction
  trace** to face the current player. **Follow patrol** follows the
  original route with optional quick turns for changes over 90 degrees.
- Use **Selected actor** to override one guard. Reset its combat or
  idle row to use the global style again. Retry clears overrides.
  Saves and rewind retain individual assignments and throw counts.

In **F1 → Simulation**, **Guards per reinforcement call** lets a
Coward call up to 32 guards once per alert. Each recruit needs clear
ground behind cover, over 16.5 metres from both players. Recruits
cannot call for help. A count of zero disables calls. **Random
reinforcement count** chooses a number from one to your maximum.
The population limit counts all occupied enemy slots, including fallen
guards. Unlimited allows up to 127.

Enable **Keep all enemies active** and **Call aid after witnessed kills**
to let the nearest patrol guard who sees a combat death seek help.
This works even when profiles are off. Both options start off.

Other guard options in **F1 → Simulation** include the following.

- **Quick shuriken evasion** gives eligible fighters the Hard difficulty
  sidestep when you aim a shuriken at them. It keeps their normal range
  and aim checks. Other items use the selected difficulty.
- **Strict corpse visibility** checks the animated body as well as its
  usual discovery point. A wall or terrain can hide a body until the
  guard moves to a clearer position.

Both settings start off, apply to either local player and stay out of
network rooms.

Under **F1 → Simulation**, set **Damage per repeat detection** to
make a guard’s next encounter more dangerous. The first time a guard
spots you, their attacks do normal damage. Once the stage calms down
and the guard returns to patrol, spotting either local player again
raises that guard’s damage. Hearing another guard’s alarm doesn’t count.
**Maximum detection damage bonus** caps the increase for direct hits
and weapons. A bonus of 100% doubles health loss.

Use **Inspect actor** to check a guard’s count and bonus. Switching
either value to zero clears all counts. The default is off. F7 changes
last for the current attempt. Network rooms use the original damage.

**F1 → Simulation → Forward melee assist** favors a visible opponent
straight ahead when you start a forward combo. It follows that opponent
during the wind-up and lets go if they leave range or move behind cover.
Attack reach, reverse moves and stealth attacks stay unchanged. The
setting is optional and applies to both players in local co-op.

**F1 → Simulation → Independent enemy attacks** lets additional guards
pursue you after the three pursuit slots fill. It also removes the
extra delay for chain and dart attacks when several guards engage.
Individual attack animations keep their original timing. This option
is off by default, temporary in F7 and unavailable in network rooms.

**F1 → Simulation → Multi-target player attacks** lets either local
player hit several characters with one melee swing. The first contact
still determines the attacker's reaction. Each target checks damage
separately. This option starts off and is saved separately for Kurenai.
Seeded runs use a temporary setting. Network rooms use the original rule.

**F1 → Movement → Shift / Circle action** uses your PS2 Options layout
by default. Choose **Crouch** to swap Circle with the crouch button.
**R1 guard / grab** then assigns guard and grab to R1, even with a
custom layout. Choose **Block / grab** to put those actions on Circle.
These changes apply to both players in local play. They leave your
saved PS2 layout and the menu buttons alone.

Enable **F1 → Movement → Draw / sheathe weapons** to switch weapons
in or out of each local hero’s hands with **H** or **R3**. The remote
bomb always gets the first use of R3. Attacking or using an item
restores the usual weapon display. To switch with the guard button,
turn on **Double guard draws / sheathes** and tap it twice without other buttons.

With **Unarmed attacks while sheathed** on, tap Square to chain
Rin’s three standing strikes with either hero. Draw to switch back to
the equipped moves. Stealth kills and aerial attacks keep their usual
moves. Turning the option off during a combo lets the combo finish.

With **Stay sheathed for unarmed kills**, Rin can keep her weapon
stowed during and after a front, overhead or uneven-ground single kill.
The animation that plays determines whether she draws. The setting
works independently of unarmed attacks. Ayame, armed kills, spear
attacks and double kills keep their usual weapon handling.

You can adjust movement speed, guard sight distance, damage and
blocking while weapons are stowed. Each hero’s stance is independent.
The switches start off, and network rooms keep the original controls.

**Back + attack special** lets Rin or Ayame use the spin attack with
their usual weapons. Tilt the left stick fully behind the hero and
press Square while standing or running. Stealth kills and attacks on
downed enemies still take priority.

**F1 → Movement → Repeat air jumps** turns on a practice option from
the Japanese game. Press Jump again during your second jump to jump
once more. Release and press again for each extra jump. This replaces
wall kicks and wall runs while enabled. It starts off and affects both
local players. F7 changes last for the current run. Network rooms use
the original jumps.

**F1 → Movement → Stealth-kill animation** normally follows your
approach. For a single kill on level ground, choose Front, Back,
Right, Left, From above or Uneven ground to play that hero’s paired
animation. Airborne and uneven-ground attacks and double kills still use
the game’s selection. The game checks for obstructions before switching
to a jump animation. Scoring follows the original approach. The setting
applies to both heroes offline. Changes in F7 last for that run.

In **F1 → Movement**, enable **Mouse camera** and drag with the right
mouse button to turn the camera or aim. Adjust **Mouse sensitivity**,
**Invert camera horizontal axis** and **Invert camera vertical axis** on
the same page. You can reverse each camera axis independently. The settings
also apply to the stick, including the left stick while aiming. Keyboard and
stick input take priority on the axes you’re using. The mouse controls the first
local camera in split-screen and your own player online.

In **F1 → Movement**, turn on **Start aiming toward camera** to face
your view when you press Look, ready the grappling hook or hold an item
to aim. It leaves quick throws and the starting pitch unchanged. Each
local player uses their own gameplay camera. The setting starts off.

**F1 → Movement → Analog / modifier walking** adjusts how far you
tilt the left stick to run. Hold Walk (Left Alt or left stick click)
to walk at any tilt. The threshold applies only to free movement.
Lock-on, attacks, grabs and swimming keep the PS2 stick levels.
Switch it off to restore the original threshold. F7 uses temporary
settings, and network rooms always use the original cutoff.

**F1 → Bleeding** optionally adds wounds from enemy attacks, shuriken
and darts. A red drop marks a wound. Enable **Detailed bleeding status**
to see seconds remaining. Set the duration to zero for wounds that last
until treated. Blood loss leaves at least 1 HP and pauses during scenes.

Each hero carries separate bandages outside the normal bag. Cycle past
the first or last item with the D-pad or **L2 / LT**. Holding the trigger
repeats with the regular inventory delay. Press Triangle to use a bandage
or use the **Bandage** binding (B by default). Stand, run or crouch on the ground
to apply one. Healing potions also treat wounds unless you disable that
option. **Carried bandages** edits the current practice player's count.
**Bandages per mission** applies on the next start. F7 uses temporary
rules. Network rooms keep bleeding disabled.

In local co-op, choose a **Practice player** on the Experiment,
Teleport / actor, Bleeding or Lighting page. These pages share the
selection. You can refill that hero's health, try techniques, change
armour protection or edit supplies. Each bag
holds seven types including the grappling hook. Use zero to remove a
supply or pack up to 25. Practice supplies stay out of the campaign
stock. Results return the displaced counts and ordinary loot. Technique
edits leave the saved unlocks alone.

**Remember item counts** restores edits on the next mission or retry.
Ayame and Rin each have a separate list. Turn **Reduce counts on use**
off to hold edited stacks at their saved counts. **F7** ignores these
preferences and starts each attempt with the roll’s own supplies. Practice
controls are unavailable in network rooms.

Use **F1 → Teleport / actor** during offline play. Set the destination
in centimetres or copy an actor or free camera position. Lower Y values
are higher. Floor snapping starts a metre above the destination.
**Copy player position**, resetting a coordinate and **Teleport player**
use the practice player. The selected actor is independent. If a jump skips
the trigger that loads scenery, the game loads the missing room files.
Wait for any active room transition to finish before moving there.

Open **Mission guard replacements** to change the ordinary patrols
in a local Story or All Missions episode, including Quick launch.
Choose a patrol by placement number. **View start** points the free
camera at its starting position. **Return camera** restores your view.
The list offers guard types already present on that layout and
difficulty. The selected guard brings its model, weapon, health and
combat behavior to the original route. Bosses, civilians, groups,
scripted patrols and item carriers keep their roles.

**Save and restart mission** clears rewind and saves this lineup
for the episode, layout and difficulty. It applies in solo and local
co-op. To remove it, choose **All original** and save again. Loading
a state or recording restores its patrols for the current attempt.
Retry uses your saved F1 lineup. F7 and network rooms keep their own
rules.

Open **Place / edit mission actors** and search the current mission by
model, role or placement number. Select a row, choose **Facing (degrees)**
and press **Place new actor**. The new actor has its own health and gear
and follows the original patrol route, so it can walk away from the
placement point. Placing actors can change the score and objectives.
Mid-mission saves keep them. Retry removes these extra actors.

**Move selected here** works for
either local player or an active enemy. Defeating a guard runs the game's
death sequence even outside the active room, so the mission can count
the defeat. Removing one retires the task. Both can change objectives.
If the mission or practice round needs an actor, use **Kill selected actor**
to defeat them. **Remove** becomes available when the game releases them.
Adding guards can also pause briefly while the game counts elimination
targets, saves the boss checkpoint or changes boss groups.
Use F6 to experiment without saving campaign progress.

In the free camera, click a body to select it. **Pick point on floor**
copies a destination and returns to the menu. **Pick teleport destination**
moves the practice player once. **Click to teleport** and **Click to kill** stay on
until you cancel with Esc. You can also tap a target on a touchscreen
outside the touch controls. Picks use the camera in that half of the screen.
For example, choose player two and click in player one's view to bring
player two to that spot.

Use **F1 → Camera → Follow selected actor** for a third-person orbit.
Choose an actor, then drag or use the right stick to orbit. Controls stay
active during play. Walls and terrain can shorten the follow distance.
Middle-click or press the right stick to recenter. The sensitivity,
deadzone and vertical inversion settings on this page apply to the orbit
camera and are shared with other games. The PS2 gameplay camera keeps
its own stick response. Press **F2** to return to it.

In **F1 → Persistent effects**, set **Metal weapon reflections** from
0 to 200% with textures and shading enabled. On 19 weapon models the
blade or tip catches light from the sky and nearby lamps. Each camera
sees its own highlights. Modern High uses 65% and Ultra uses 100%.
At zero the original moving shine remains.

In **F1 → Time of day**, enable **Sun / moon cycle** with shading on.
**Start time** sets the sky at mission start. Set **Time lapse** to zero
to hold that time, or choose how many minutes pass per second. Changing
the rate recalculates elapsed time from the start of the mission. Both
players share the same clock, including during pause and rewind. Modern
High and Ultra start at 22:00. Story cameras keep the disc sky.

The cycle lights outdoor scenery, characters, fog and water highlights.
**Keep indoor lighting** preserves room shading beneath fixed roofs.
Both views share one sky shadow map. Moving props and actors do not
cast shadows onto the stage from this light. Each model takes one
lighting sample. Water shows the horizon and highlights without a full
reflection of the moving sky.

For a fixed light, turn off the cycle, enable shading and dynamic
lighting and adjust **F1 → Sky lighting**. Both options leave guard
detection unchanged. **F8** restores the disc sky and lighting.

**F1 → Graphics → PS2 character shadows** controls the original projected
shadows for both players and other characters. **Sky shadows** in the sky
and time settings lets fixed scenery block the sun or moon independently.
Older profiles use their previous setting for both until you change one.
The benchmark can switch off PS2 character shadows while leaving sky
shadows in place.

Under **F1 → Lighting**, turn on **Dynamic lighting** with shading to
light opaque scenery from nearby lamps, torches and combat effects.
Choose **Lamp / lantern lights** or **Fire / explosion lights** separately.
Set **Lights per region** up to 16. Modern High and Ultra use eight.
At 12 m, lamps keep the range the game uses when lighting models.

**F1 → Graphics → Compact torch flames** limits the long, thin streaks
that can appear above braziers. The Modern presets turn this on. Original
and F8 keep the Japanese game’s independent flame widths and heights.
Light radius, flicker and shadow timing stay the same.

**Flame heat shimmer** distorts the air above visible torches, candles
and lanterns. Turn on shading, dynamic lighting and image finishing to
use it. Modern High uses 25% and Ultra uses 40%. Each view checks the
depth of nearby scenery and characters before applying the distortion.

Set **Shadowed scenery lights** to let up to eight nearby lights cast shadows
through doorways and around walls. Modern High uses six and Ultra uses eight.
The movable light takes priority. In split screen, the cameras take turns
choosing the remaining lights and share the result. **Shadow resolution**
sets the maximum detail. Increase **Emitter radius** for softer shadows
farther from a wall. Moving props and animated or translucent stage
surfaces do not block these lights. Lights beyond the limit can shine
through walls. F8 restores the original view.

Choose **Preview model shadows** to place a light above the practice player and
see how both heroes, nearby guards and their weapons cast shadows on
the scenery. The preview dims the ambient light and hides the original
projected shadows. Choose **End shadow preview** to restore your previous
light and graphics settings. The preview leaves your saved preset intact.

Turn on **Light source markers** to see where
stage and effect lights are and how far they reach. **Inspect nearest
light** aims the free camera at the source closest to the first camera.
Press **F2** to return. **Movable light** places a temporary light at
the camera. You can also place it above the practice player, move it in half-metre
steps or have it follow the camera. **Lamp / movable light radius** sets
its reach. The two closest eligible lights still illuminate
each character or object. With dynamic lighting and at least one shadow
slot, the movable light also casts character and weapon shadows. Regular
lamp and fire shadows use the stage alone. Guard detection stays
unchanged. F8 and network play hide the test light and markers.

Use **F1 → Overlays** to inspect hitboxes, terrain, object collision,
event regions and patrol paths. Cyan outlines show bodies and amber
outlines show active attacks. Enable X-ray to see through walls, or
enable Collision only to hide the stage and characters. Terrain and
object lines cover roughly 20 metres around the camera.

Turn on **Enemy sight bounds** to see horizontal and vertical sections
through each active guard's eyes. Terrain and objects shorten the rays.
Red means a clear view of the hero on that side of the screen. A blue
line ends at an obstruction. Yellow means the target is outside the
guard's current range or angle, and grey means the target is hidden.
The **Sight target stance** preview changes range while keeping the
hero's current pose. Inspect a guard for distance and visibility.
Guards check targets on their own schedule, so an alert can follow later.

**Player trail** shows the last 1,800 unpaused mission ticks, about
30 seconds at normal speed. Gold follows player one and violet follows
player two. Both views show both paths. Loading a state or rewinding
clears them. **Sound triggers** shows full and outer hearing ranges for
ambient sounds in cyan. Click or tap a marker to preview a sample from
the loaded stage bank, including while paused. Some locations have no
sample in the current bank. Orange rings mark noises the guards can
hear. A guard's reaction also depends on its state and noise group.

The Japanese startup check runs before the company logo. If loading
fails, retry after checking storage or continue without loading. Skipping
a damaged file leaves it protected from automatic writes. With auto-save
enabled, confirm the new file or overwrite prompt to keep your progress.
Quick launches, randomizer runs and network rooms skip these writes.
If you cancel a manual load or it fails, Tenchu Native keeps your
unsaved progress. On the Japanese PS2 release, cancelling a load with
auto-save off can revert your progress to the earlier save.

Each campaign has its own Kurenai save file and five mid-mission state
slots. Select a slot under **F1 → Simulation**. Loading pauses the game.
Press F3 to resume. Regular campaign saves and savestates are separate.
Older Kurenai development states and rewind clips from before
`kurenai-jp-19` are incompatible. Regular campaign saves still load.
A state captured during **Boss Practice → Pause → Retry** needs a build
that recognizes the separate retry step. Older states from this transition
still load but can resume with the earlier fog timing.
Likewise, a state with a projectile still in flight after its shooter
disappears can contain extra health bar data. Older builds cannot read
those new entries. Older captures without the data keep the earlier
behavior for shots already in flight.
States can now keep the focus distances for both the gameplay and
cutscene cameras. Older builds cannot load states with the extra
camera data. When loading an older state, the inactive camera starts
with the stage defaults. States with custom guard replacements also
require a build that supports those lineups. States without guard edits
retain the earlier mission format.
When players split up, the state records which rooms each camera can
still see. Older builds cannot read states with separate lamp lists
or different guard visibility timers. Older snapshots still load.
If they lack separate timers, both views start with the shared timer.

In co-op, a new state saved while the heroes use different room lights
needs a build that supports both sets of lamps. Older states load with
their original lighting until the next unpaused update.

Set a nonzero history length under **F1 → Simulation** before using rewind.
The timeline lets you seek, review either direction or export a clip.
Resuming at an earlier tick replaces the later history. Imported clips
resume in practice mode. Recordings contain game data and should be kept
private.

The viewer restores each recorded frame. Once you resume play, the current
build runs the game. For example, a shared boss camera in co-op now picks
its shot once for both players. Later random choices can differ if you
resume an older state before that shot. A projectile already underwater
when you saved keeps its recorded speed and remaining lifetime.

**Recorded graphics and camera** starts enabled when you open a clip.
It includes split layout, the partner map marker, free camera scenery,
text sharpness, widescreen, HUD size and character and weapon models.
Older clips without the newer choices use side by side, the partner
marker, ordinary room visibility and the equipped models. Turn the
option off to return to your own view. You can adjust that view and
switch back and forth to compare. Changing another preference during
playback keeps your own display choices on disk. Resuming play, starting
a benchmark or entering a network room returns to your own view.
The English guide, voices and local
replacement files stay on your device.

## Local artwork

In **F1 → Player model**, choose a look for Rin and Ayame separately.
Select the hero, open a game tab and search by name or ID. Click a
preview to wear that model or choose **Equipped outfit** to reset it.
Each hero can wear any of the Japanese disc’s eight player outfits.
Connect other discs through the launcher to add models from Shinobi
Gaisen, the first game’s demo, Tenchu 2, Wrath of Heaven and Return
from Darkness. Saving a choice stores its model ID. If its disc is
unavailable the hero falls back to the equipped outfit.

The eight Kurenai outfits also appear in the other games’ galleries.
Imported models follow the receiving game’s skeleton. Hair attachments
from Kurenai follow their mount when worn outside Kurenai.

The choice follows the hero if you swap the lead. It applies on this
device in solo play, local co-op and network rooms. **F8** shows the
equipped outfit. Story scenes and disguises keep their own models.

On the same page, **Rin weapon** and **Ayame weapons** let you hide
drawn blades or choose one of 13 sword and dagger models. Ayame uses
the selected blade in both hands. The stowed weapon stays with the
outfit. Special equipment such as the bow and spear keeps its own model.

The model choices change appearance only. A longer sword has the same
reach, damage and trail as the equipped blade. Moves and armor protection
stay the same. To try armor with its damage reduction, use **F6** or
equip it in the game. **F8** shows the original blades and outfit.

Use **Rin voice** and **Ayame voice** to choose either hero’s action
sounds independently. These choices stay on this device, including in
network rooms. Each cue uses the original timing, so a longer replacement
can end early. Individual sound replacements take priority. Dialogue,
narration and the gallery keep their own voices.

In **F1 → Model refinement**, enable **High-detail heroes** to smooth
nearby Rin and Ayame outfits. Choose **Character surfaces** for other
nearby characters. **Refined** subdivides the body once and **Fine** does
it twice. Modern High and Ultra enable high-detail heroes and select
Refined and Fine respectively.

With these options off, **F1 → Visual assets** also offers **Character
contours** and **Smooth model lighting**. All four options keep the game’s
poses and hitboxes. **F8** restores the original models.

In **Model refinement**, **Vegetation volume** adds depth to grasses,
flowers, shrubs and branches. **Varied tree shapes** changes their
silhouettes by position. Both cameras see the same plants. The original
collision and guard sight lines stay in place. Try the autumn valley in
episode 5 with Modern High or Ultra.

Use **F1 → Contact effects → Falling autumn leaves** to let leaves
drift from the red and gold canopies in episodes 5, 6, 15–17, 21, 23,
24 and 35. Set **Falling foliage amount** from 0 to 200%. The leaves
follow the wind and settle on fixed scenery. Rewinding a long way or
changing density can briefly pause the picture while the game rebuilds
their positions.

In **F1 → Visual assets**, set **Texture reconstruction** to **Scale2x**
or **Scale4x** to smooth stair-steps in scene textures. This works
without a texture pack. Larger scales use more video memory. Local
replacement images take priority. **F8** restores the disc textures.

On desktop, open **F1 → Visual assets** to load or reload a local
texture pack. The [Kurenai artwork guide](kurenai-artwork.md)
covers exporting a catalog from your Japanese disc, replacing a
texture and comparing it to the original with F8.

## Current verification limits

Disc fixtures exercise stage loading, combat, both protagonists, story
and gallery scenes, training, extra modes, progression and co-op.
The mission tests exercise exits in all 18 story episodes, with and
without skipping scenes. They use controlled setups. A complete run
with ordinary inputs still needs comparison against a PS2 recording.
The existing BizHawk capture tools here target PlayStation 1. Visual
effects, event timing and audio can still differ from the PS2. Host
timer samples cannot reproduce the exact hardware RNG sequence.
The native core also builds for WebAssembly. Desktop and Android have native frontends.
The Android preview has been cross-compiled for ARM64. On-device playback,
touch input, suspension and network play still need testing.
