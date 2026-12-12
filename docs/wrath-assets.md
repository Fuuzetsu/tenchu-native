# Wrath of Heaven assets

The importer reads your **USA PS2 disc, SLUS-20397**. A supported T1 disc remains the base game;
the native T2 engine additionally needs the Japanese T2 disc. No PS2 emulator
or BIOS is needed, and no disc assets are bundled.

## Connect and choose an appearance

1. Open **F6 → Connect another disc…**, browse to the ISO and select **Connect**.
2. Open **F1 → Player model → Choose player model…** and select **Wrath of Heaven**.
3. Search the names and inspect the animated previews before choosing a model.

All 89 primary body packages are available, including Rikimaru, Ayame, Tesshu,
bosses, guards, civilians, alternate outfits, animals and special/scenery parts.
The latter are labelled as such; they keep their unusual proportions on the
host animation rig. Appearances work in ordinary T1/T2 stages as well as the
imported scenery. Choose the original model to return to the host appearance.
Separate face, hand, hair and accessory meshes are included. Facial expressions
and finger poses use their neutral source shape; WoH's expression controller
is not imported.

The ISO path is remembered. `TENCHU_WOH_DISC` can supply it for development,
and `TENCHU_WOH_CONFIG` can select a separate preferences file. Keep the ISO
available when starting new sessions or opening the catalogue.

## Combat styles

In **F1 → Player model**, enable **Override moveset** and choose **Rikimaru,
Ayame or Tesshu · Wrath of Heaven** as the moveset source. Each can also occupy
a combat-style slot. The body and independent weapon/voice choices remain
separate. With **Selected player body**, the nine Rikimaru/Ayame/Tesshu body
variants select their corresponding WoH style when the override is enabled.
Turn it off to restore the campaign moves.

These adapters provide WoH idle, walking, running, crouching, basic melee
chains and crouch attacks; Rikimaru and Ayame also have their forward lunge.
The source strike poses, damage, active frames and combo windows come from
your disc, adapted to the host's 30 Hz updates and collision order. Side/rear inputs reorient the basic strike for the host controller.
Tesshu's two-strike chain stays unarmed. His subsequent paired grapple,
WoH skill unlocks, multi-hit specials and paired executions are not imported.
Jumping, grappling hooks, items, guard behavior and stealth kills remain with
the host engine. The styles use host swords/fist contacts; PS2 weapon
attachments and physics are not imported. Voices can be assigned below.

## Explore the scenery

The **Wrath of Heaven stages** section in the F6 disc window offers 20 stage
archives and 114 selectable areas, including alternate layouts. Choose the
stage, area, T1/T2 engine, hero and guard count, then **Play this area**. Stage
numbers follow the disc archive IDs; an area is a source scenery section, not
an entire scripted mission.

T1 offers Rikimaru and Ayame; native T2 adds Tatsumaru. These choices select
controls and combat. The model gallery independently selects the appearance.
Up to 24 host-engine guards are placed on visible, clear standing surfaces;
small areas can fit fewer guards. Set the count to zero for exploration.

Terrain uses the disc's ground grids and building triangles. Bonus sections
without matching collision use their visible mesh triangles. Normal movement,
combat, grappling, camera tools, retry and savestates remain available. Open the
same engine and area before loading a file savestate. Sandbox play awards no
campaign progress.

These are scenery sandboxes. WoH mission objectives, enemy placements, AI,
scripted doors, interactive props, water rules, dynamic water reflections,
moving scenery and cutscenes are not imported. Areas do not stream into one
another; select another area from F6. Choose a combat style independently
from its appearance.

## Music, effects and voices

Choose one of the **63 disc tracks** in the stage launcher. Music is off until
selected; a selection loops the whole track and uses the normal music volume,
pause and save/restore controls. This is a soundtrack choice, not WoH's scripted
music schedule. Tracks are numbered and show their duration.

In **F1 → Custom audio**, expand **Wrath of Heaven · disc sounds**. Select shared
effects or one of 16 character banks, choose English or Japanese, and load the
recordings. Preview a recording, select a target game sound above, then choose
**Use for selected game sound**. The existing sound-library controls save the
replacement and allow it to be disabled or removed. Shared effects contain 77
recordings. Character actions are assigned explicitly; selecting a model alone
does not change its voice.

## Android and graphics

Use **Import Tenchu 2 / Wrath of Heaven disc… → ISO or ZIP/TAR archive** in the Android
launcher, or **Browse…** from the F6 disc window. The importer keeps a local
copy of the ISO alongside the other installed discs. Allow space for that
copy. Its Rust and Java paths are checked by cross-compilation; performance
and document-picker behavior still need a physical-phone check.

Imported models and scenery are explicit content choices. Original, Modern
High and Modern Ultra keep their existing settings; none selects an engine,
model or soundtrack automatically. A **Wrath of Heaven: Rikimaru** demo points
to the gallery and uses the connected disc. Browser disc connection is not
implemented; the asset parsers and terrain adapter remain portable.

Owned-disc checks cover every area spawn in both collision adapters, all five
host hero rigs, T1 stage captures, native T2 movement/retry/save restoration,
all music extents and both voice catalogues. These optional-mode fixtures do
not establish retail WoH gameplay or ordinary-play parity.
