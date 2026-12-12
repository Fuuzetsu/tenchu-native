# Return from Darkness assets

Connect your own **Tenchu: Return from Darkness** Xbox game-partition ISO
(XISO). The tested edition has Xbox title ID `41560026`. A supported Shinobi
Gaisen disc supplies the base game. To use the native T2 engine, also connect
the Japanese Tenchu 2 disc.

## Connect the disc

- On desktop, open **F6 → Connect another disc… → Browse…** and select the
  ISO. You can also paste the path and choose **Connect**.
- On Android, choose **Import Tenchu 2 / Return from Darkness disc… → ISO or
  ZIP/TAR archive**. The launcher keeps a private copy of the game partition.
  Allow about 2.2 GiB for the tested disc and extra working space for archives.
- The desktop launcher remembers the path. Keep the file available. Disc
  archives can be up to 3 GiB before and after unpacking. For development,
  `TENCHU_RFD_DISC` supplies the path and `TENCHU_RFD_CONFIG` selects a
  separate preferences file.

Return from Darkness replaces the Wrath of Heaven connection. Connect the
Xbox disc once and reselect your appearance and combat style. You can remove
the old PS2 entry through **Manage discs…** to free any installed copy.
Original files, other games and saves stay in place.

## Choose a body and moves

Open **F1 → Player model → Choose player model… → Return from Darkness**.
The gallery has 98 choices from 82 model packages and 16 alternate texture
sets. It includes heroes, bosses, guards, civilians, animals and scenery
parts. The unusual shapes use the host skeleton. Cloth, faces and hands use
their resting shapes. The gallery works in T1 and native T2 missions and in
the imported scenery.

To use the matching hero's movements, enable **Override moveset**, set
**Moveset source** to **Selected player body** and leave **Use player
movement** off. You can also pick **Rikimaru**, **Ayame** or **Tesshu** from
the Return from Darkness styles independently of your body. Turn on **Use
player movement** to keep the host hero's movement with the imported attacks.

The styles include standing, turns, forward and backward steps, forward
dash, crouching, melee chains and crouching attacks. Rikimaru and Ayame
also have their forward lunge. Each walk repeats at a pace matched to the
hero's stride. The attack poses, damage, contact frames and combo windows
come from the Xbox disc. Side and rear attacks turn the basic strike.
Tesshu uses an unarmed two-hit chain. The host engine handles equipment,
contacts, jumping, grappling, items and stealth kills. RFD's paired moves,
skill progression and special attacks are outside this import.

## Explore a stage

In **F6 → Connect another disc…**, scroll to **Return from Darkness stages**.
Choose a stage, area, engine, hero and guard count, then **Play this area**.
The 22 stage packages include 121 separately selectable areas and variants.
Look for **ST29** and **ST30** for the Xbox-exclusive scenery.

T1 offers Rikimaru and Ayame. T2 adds Tatsumaru. Up to 24 host guards can
spawn where space permits. Set the count to zero to explore alone.
The game uses the disc's ground and building data for collision. Sections
without suitable collision use the visible mesh. To restore a file
savestate, open the same engine and area first.

These areas are individual sandboxes. Choose another area in F6 to move
between them. They carry no campaign progress. RFD objectives, enemy
placements, AI, scripted doors, moving props, water rules, cutscenes and
transitions between areas are outside the sandbox.

## Music, effects and voices

The stage launcher offers 65 music tracks. Select a track for continuous
playback with the game's music volume, pause and save controls. The default
is off.

Open **F1 → Custom audio → Return from Darkness · disc sounds** to preview
79 shared effects and 18 character banks in English and Japanese. Select a
bank and language, load the recordings, then select a target sound and
choose **Use for selected game sound**. The sound library lets you disable
or remove each replacement. Choosing a model leaves voice choices alone.

## Other settings

Original, Modern High and Modern Ultra leave disc content choices alone.
The **Return from Darkness: Rikimaru** demo shows the imported body using
T1 animation. Browser disc connection is unavailable. No Xbox game assets,
executable or BIOS ship with the port.
