# Return from Darkness and Wrath of Heaven assets

To play the Xbox campaign, see [Return from Darkness](rfd.md). It runs
with the Xbox disc alone. This page covers using resources in other games.

Connect your own **Return from Darkness** Xbox ISO or XISO (title ID
`41560026`) or **Wrath of Heaven** USA PS2 ISO (SLUS-20397).
Shinobi Gaisen supplies the base game. The native T2 engine also needs
the Japanese Tenchu 2 disc.

| Tested disc | Gallery models | Stage packages | Areas | Music tracks | Shared effects | Voice banks |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Return from Darkness | 98 | 22 | 121 | 65 | 79 | 18 |
| Wrath of Heaven | 89 | 20 | 114 | 63 | 77 | 16 |

## Connect a disc

- On desktop, open **F6 → Connect another disc… → Browse…** and select the
  image. You can also paste the path and choose **Connect**. Keep the file
  available for future sessions.
- On Android, follow the [disc import instructions](android.md#return-from-darkness-and-wrath-of-heaven).
  The launcher keeps a private copy. Allow about 7.3 GiB for a full Xbox
  disc, 2.2 GiB for the trimmed Xbox game or 3.7 GiB for PS2. Archives need
  extra space. The limit is 8 GiB both before and after unpacking.

Choose **Back to launcher** after connecting. In **F6 → Game**, choose
**Return from Darkness** or **Wrath of Heaven** to open its stage controls.
If both are connected, choosing either also switches the gallery, combat
styles and audio to that disc. The port remembers both paths and the active
source for these assets. Removing one through **Manage discs…** leaves
the other available. Your original files and saves stay in place.

Modified PS2 images need the USA executable layout and compatible archives.
The gallery also reads additional aligned character models inside `ARC/CHARA.BIN`.
Unrecognized entries appear as **Model** followed by their hexadecimal
offset. Changes to the stock layout can affect names and automatic style
selection. Models in separate mod files and new playable movesets require
additional support.

For development, `TENCHU_RFD_DISC` and `TENCHU_WOH_DISC` override the
selection, with Xbox taking priority. `TENCHU_RFD_CONFIG` and `TENCHU_WOH_CONFIG`
select separate preference files.

## Choose a body and moves

Open **F1 → Player model → Choose player model…** and select the active
disc's tab. The Xbox gallery includes 82 model packages and 16 alternate
texture sets. Both galleries include heroes, bosses, guards, civilians,
animals and scenery parts. The unusual shapes use the host skeleton. Cloth, faces and hands use
their resting shapes. The gallery works in T1 and native T2 missions and in
the imported scenery.

If a saved custom model folder has moved, the disc tab still works.
To restore custom models, select their new folder and reload it.

To use the matching hero's movements, enable **Override moveset**, set
**Moveset source** to **Selected player body** and leave **Use player
movement** off. You can also pick **Rikimaru**, **Ayame** or **Tesshu** from
the active disc’s styles independently of your body. Turn on **Use
player movement** to keep the host hero's movement with the imported attacks.

The three hero styles include standing, turns, forward and backward steps, forward
dash, crouching, melee chains and crouching attacks. Rikimaru and Ayame
also have their forward lunge. Each walk repeats at a pace matched to the
hero's stride. The attack poses, damage, contact frames and combo windows
come from the selected disc. Side and rear attacks turn the basic strike.
Tesshu uses an unarmed two-hit chain. The host engine handles equipment,
contacts, jumping, grappling, items and stealth kills. Paired moves,
skill progression and special attacks are outside this import.

With the Xbox **Return from Darkness** disc connected, Gaisen and native
Tenchu 2 also offer **Tatsumaru**. The style uses the BS01 idle, steps,
turns, run, crouch and unarmed attack tracks. The host’s three-hit chain
plays the opening, second and third attacks. The lunge slot plays his
finishing blow. The boss’s scripted grapples, throws and AI branches
are outside this style. The PS2 disc supplies the three hero styles.

## Explore a stage

Open **F6 → Game** and select **Return from Darkness** or **Wrath of Heaven**.
Choose a stage and select **Play stage**. **ST29** and **ST30** are the
two Xbox-exclusive stages. **Gameplay rules** chooses the host engine.
T1 offers Rikimaru and Ayame. T2 adds Tatsumaru.

The original games stream scenery as you move. The sandbox loads neighboring
pieces together in their original positions, with one collision map for the
stage. Leave **Starting point** at **Stage start** for the normal entrance.
Some sections rely on scripted doors or a fade and relocation in the original
game. Where available, **Arrival 1**, **Arrival 2** and the other destinations
start you at those points in the same stage.

- **Stage route** chooses the original character's starting position and
  enemy placement tables independently of the hero you control. Available
  routes vary by stage.
- **Stage setup** appears on STG10 through STG15. These maps also serve
  ST20 through ST25. Select either setup to use its player and guard starts.
  STG10 and STG12 default to ST20 and ST22 because those setups have
  usable guard positions.
- **Guard layout** selects one of the three story layouts from the disc.
  **Difficulty** also affects which guards appear.
- **Guard limit** defaults to **All**. Lower it to use fewer guards, or set
  it to **Off** to explore alone. Guards keep their disc positions and
  facing. Starts without a nearby floor are skipped. Some extra maps have
  no usable guard starts.

To restore a file savestate, open the same engine and stage first. These
sandboxes carry no campaign progress. The host engine supplies guard models
and AI. Original patrol scripts, event spawns, mission objectives, moving
props, water rules, cutscenes and scripted transitions are outside the sandbox.

## Music, effects and voices

Select a track in the stage launcher for continuous playback. Music starts
off and uses the game’s volume, pause and save controls.

Open **F1 → Custom audio** and expand the active disc's **disc sounds** to
preview shared effects and character recordings in English and Japanese. Select a
bank and language, load the recordings, then select a target sound and
choose **Use for selected game sound**. The sound library lets you disable
or remove each replacement. Choosing a model leaves voice choices alone.

## Other settings

Original, Modern High and Modern Ultra leave disc content choices alone.
Each disc has a Rikimaru demo that shows its model using T1 animation.
Disc connection is unavailable in the browser. No Xbox or PS2 game assets,
executables or BIOS files ship with the port.
