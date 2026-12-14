# Return from Darkness and Wrath of Heaven assets

Connect your own **Return from Darkness** Xbox game-partition ISO (XISO,
title ID `41560026`) or **Wrath of Heaven** USA PS2 ISO (SLUS-20397).
Shinobi Gaisen supplies the base game. The native T2 engine also needs
the Japanese Tenchu 2 disc.

| Tested disc | Gallery models | Stage packages | Areas | Music tracks | Shared effects | Voice banks |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Return from Darkness | 98 | 22 | 121 | 65 | 79 | 18 |
| Wrath of Heaven | 89 | 20 | 114 | 63 | 77 | 16 |

## Connect a disc

- On desktop, open **F6 → Connect another disc… → Browse…** and select the
  ISO. You can also paste the path and choose **Connect**. Keep the file
  available for future sessions.
- On Android, choose **Import Tenchu 2 / Return from Darkness / Wrath of Heaven disc… → ISO or ZIP/TAR archive**.
  The launcher keeps a private copy. Allow about 2.2 GiB for Xbox or 3.7 GiB
  for PS2 and extra space for archives. The archive limit is 5 GiB before
  and after unpacking.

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

To use the matching hero's movements, enable **Override moveset**, set
**Moveset source** to **Selected player body** and leave **Use player
movement** off. You can also pick **Rikimaru**, **Ayame** or **Tesshu** from
the active disc’s styles independently of your body. Turn on **Use
player movement** to keep the host hero's movement with the imported attacks.

The styles include standing, turns, forward and backward steps, forward
dash, crouching, melee chains and crouching attacks. Rikimaru and Ayame
also have their forward lunge. Each walk repeats at a pace matched to the
hero's stride. The attack poses, damage, contact frames and combo windows
come from the selected disc. Side and rear attacks turn the basic strike.
Tesshu uses an unarmed two-hit chain. The host engine handles equipment,
contacts, jumping, grappling, items and stealth kills. Paired moves,
skill progression and special attacks are outside this import.

## Explore a stage

Open **F6 → Game** and select **Return from Darkness** or **Wrath of Heaven**.
Choose a stage, area, engine, hero and guard count, then **Play this area**.
Look for **ST29** and **ST30** for the Xbox-exclusive scenery.

T1 offers Rikimaru and Ayame. T2 adds Tatsumaru. Up to 24 host guards can
spawn where space permits. Set the count to zero to explore alone.
The game uses the disc's ground and building data for collision. Sections
without suitable collision use the visible mesh. To restore a file
savestate, open the same engine and area first.

These areas are individual sandboxes. Choose another area in F6 to move
between them. They carry no campaign progress. The host engine supplies the
guards and AI. Original mission objectives, scripted doors, moving props,
water rules, cutscenes and area transitions are outside the sandbox.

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
