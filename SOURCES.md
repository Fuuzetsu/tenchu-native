# Source provenance

## Kurenai optional character refinement (2026-12-30)

Reused the Japanese body batches from 8ba3a03 and the SLPS-25384
character archives. A local pass over 43 distinct skins in episodes
0–17 inspected 83 base meshes, 202264 point records and 27902 points
using both bones. The sampled meshes use nonnegative weights totaling
4096 and draw with the normal-based material. Keep the original path
for a different weight sum, per-vertex color or fan clipping.
Use the same GS strip parity and skip flags as the original body pass.
Winding relative to authored normals varies within a single skin.

Only near body meshes use optional subdivision. Reuse the shared
visuals/refine Loop masks and visuals/smooth cubic PN contours on
bind positions. Carry authored normals through the interpolation,
with lighting smoothed only across matching weights and gentle angles.
Retain the two original influences at source corners and interpolate
up to four at new vertices. Evaluate against current pose matrices
and the live palette. The selected LOD, expressions, cutscene shape
channels, cloth, props, weapons, shadows and hitboxes stay on the
original paths. Use the shared Modern High and Ultra settings and
the existing model refinement and lighting demo controls.

## Kurenai ceiling grip after an item throw (2026-12-30)

Read-only `tenchu-kurenai-decomp` 8ba3a03 `include/game_character.h`,
`src/character/{player_ceiling_action,item_use_dispatch,item_use_throw,
item_use_throw_types,item_use_scatter}.c` and the JP item flags at
`0x3506b0`. The ceiling warning phase and item blend duration use the
same short. Selecting a throw clears the phase. On return to the ceiling
the previous countdown resumes with the first warning strength. The
stage 0 fixture checks all five permitted items during low stamina,
including the resumed camera quakes, grip release and landing.

## Kurenai optional mouse camera (2026-12-30)

Direct display checks against the JP follow and aim tables at
0x3521a0, 0x3521f0, 0x352250 and 0x3522a0 show the projected center
moving left with increasing X and down with increasing Y. Direct
camera modes 0x17 through 0x26 read the left stick. The follow camera
reads the right. Use the existing digital and analog packet path, with
movement and bound stick input taking precedence on active axes. Only
apply mouse motion to the local input before submitting an online pad,
using the assigned camera. No changes to PS2 acceleration or zoom.

## Kurenai battle transitions in co-op (2026-12-30)

Compared 8ba3a030 `src/game/{episode_control,episode_events,battle_control}.c`
at each call that tests the lead before entering an event. Preserve
the distinction between `Player_CutSceneShiftCheck`, the additional
warp restrictions in `CheckCutSceneShift`, and the separate crawling
test after elimination. In co-op perform each test for both active
heroes. SLPS-25384 fixtures exercise the opening battle's 30 HP
threshold and the stage 15 timeout in the middle of each hero's throw.

## Kurenai co-op shortcut requests (2026-12-30)

Compared the supplied 8ba3a030 `src/stage/warp_request.c`
`BackFullLoadStatusSet` checks against SLPS-25384 stage 0 route 90.
Only accept a route with a shared warp point when each active player
passes the original cutscene and shortcut tests. Preserve the
request-time check, single-rider gate loads and background prefetch.
Fixtures exercise a P2 grab, game over and substitution. A lead-only
request used to cancel the grab or revive P2 without the item.

## Kurenai optional aim alignment (2026-12-30)

Use the 8ba3a03 player camera requests from the Japanese disc.
The shared F1 option is a local gameplay edit. Apply the port's
between calculation, as for the aimed projectile turn, to the current
player's gameplay view. Turn once on L1 press before the eight-field
delay for ordinary look. For held items wait for the transition into
0x24, 0x25 or 0x26 so a quick shuriken throw keeps its direction.
Exclude special stances and side poses. Do not change initial pitch,
stick offsets, any PS2 camera table or the saved button layout.
Two opposite views at episode 0 exercise independent headings.

## Kurenai corner throw camera direction (2026-12-30)

Read-only `tenchu-kurenai-decomp` 8ba3a03
`src/character/{player_attachment,player_camera,player_camera_requests,
item_use_dispatch,item_use_scatter,item_use_throw,item_use_throw_types}.c`,
`src/items/player_use.c` and the JP item table at `0x3506b0`.
Player_Attache registers the wall facing against the item action ID as
soon as the corner throw starts. Both return paths register it again
for the wall action. The camera follows that facing through sides 1 and
2. The fixture supplies the corner stop after the slide starts and
exercises the five inventory entries allowed on a wall.

## Kurenai three-boss scene (2026-12-30)

Traced the supplied 8ba3a030 `src/game/{episode_events,battle_control}.c`
through the model 31 sleep and alternate warp. Apply `CheckCutSceneShift`
to each active co-op hero before disabling controls and fading. Keep
the separate `Player_CutSceneShiftCheck` on the case 10 warp. A
SLPS-25384 fixture sets the defeat flags on models 32 and 33 while
each player in turn grabs 31. The grab finishes before hiding 31
and the disc event releases the boss slots.

## Kurenai optional waterfall detail and spray (2026-12-30)

Checked SLPS-25384 strips, slopes, alpha and stage placement against
tenchu-kurenai-decomp 8ba3a03 src/model/background_display.c and
src/model/background_texture_animation.c. The 51water2, 61water2,
00xwater and 06x_water materials have 84 steep source triangles across
ten stage rows. The flat pools share some of these draw calls. Preserve
the upright zzwater light patterns on the walls in episodes 9 and 10.

Reuse the shared PC waterfall slope test, four or eight subdivisions,
250 mm curve limit, boundary pinning, animated foam and open-edge spray.
Additional vertices are appended to the static camera mesh. Visibility,
seam and slicing tests keep the original index ranges. Each eye tests
the spray against its own scene depth. Partially transparent surfaces
which leave the depth buffer untouched cannot occlude that spray.
Changing detail or disabling water replaces the temporary vertex pool.
Original, F8 and menu artwork remain unchanged. The Modern presets and
the existing waterfall demos retain their shared settings.

## Kurenai optional water reflections (2026-12-30)

Verified SLPS-25384 SMP textures, alpha equations, animation flags,
world geometry and UVs against tenchu-kurenai-decomp 8ba3a03
src/stage/background_stream.c and src/model/background_{animation,
display,texture_animation,water}.c. The 39 stage rows select 15
framebuffer-wave batches, nine scrolling cloud reflections over water
and 52 additional translucent liquid batches. The named surfaces
include the unflagged episode 3 and 4 variant of the framebuffer model
used in episodes 22, 33 and 34. Exclude the multiplicative caustic
sheets, nearby spray and flares, and the base underneath m0anime.
Matching uses the original material identity even with local artwork.
Episode 18 has no stage.

F1 Modern water uses the shared renderer’s ripple gradients and
Fresnel shading in millimetres. Apply the extra sky and key highlights
to the source color, then use the same PS2 additive or ordinary alpha
equation, cutoff and depth state. Keep the existing framebuffer water
mask, scanlines and final composite. Reflective water also samples
active point lights and the local debug lamp. These are highlights,
without an extra mirrored scene or new shadow passes. The additional
flow clock uses the saved stage weather field. Original, F8 and menus
keep their source appearance. Zero reflection strength disables the
sky and light highlights independently of waterfall effects. The
existing Modern presets retain their water settings. The shared water
and waterfalls demo clips remain on their original missions.

## Kurenai optional hook detail (2026-12-30)

SLPS-25384 WorldItem at base 0x2710 selects the hook resource (JP
slot 78, model 0). Local disc inspection found 92 lit triangles across
15 batches, no scissor replacement fans. Reuse the shared smooth::curve
cubic PN triangles on local coordinates with the open-edge rules from
visuals/smooth.rs. Limit displacement to 1.8 mm. Preserve texture UVs,
the material for each face, the item mount, per-view visibility and
original item lighting. Cache this visual mesh with the stage. Collision
and shadows still use the game model. Original and F8 skip refinement.

## Kurenai co-op pursuit event (2026-12-30)

Checked the supplied 8ba3a030 `src/game/episode_events.c` step 4
and `src/character/bs00_patrol_setup.c`. The event camera pauses
the player while the pursuit target continues to move. Apply the
original `Player_CutSceneShiftCheck` to each present player before
entering this event. A grab on the boundary now keeps both sides
of the throw active. Injuring the target still fails the mission.
SLPS-25384 checks exercise each owner and both game-over choices.

## Kurenai optional braided grapple line (2026-12-30)

Read the 8ba3a03 JP source in src/item/grappling_hook_draw.c and
grappling_hook.c. Use the same flight and pull points as the original
line strip, including the last emitted point in the taut branch.
The optional mesh uses the existing Return from Darkness braid sweep
in tenchu-rfd/src/gpu/rope.rs. Both games measure distance in cm.
Flip Y for the braid light, then restore the original axis for the
scene pass. Suppress only successfully built hook lines by item ID.
Character cords and returning weapons keep their own draws. The
shared Modern presets and rope demo select the same setting.

## Kurenai held grapple while aiming (2026-12-30)

Read-only `tenchu-kurenai-decomp` 8ba3a03
`src/character/item_use_grappling_hook.c`, `src/item/{held,
grappling_hook_hit,grappling_hook_launch,display_request}.c` and
`src/model/{legacy_control,legacy_object,legacy_matrix}.c`.
KaginawaHitCheck borrows the object's position for a ray from the camera
target. NinguShake's model translation stays five units along Y on bone 7,
and updatePositionGameOldMd resolves that local offset against the parent.
KaginawaSet detaches the model before writing the launch origin.

## Kurenai pursuit and paired room visibility (2026-12-30)

Compared 8ba3a030 `src/character/{enemy_activity,offset_selection,
bs00_patrol_normal}.c` with the SLPS-25384 episode 3 actor list.
In co-op the pursuit AI follows P1. During a pair its action callbacks
run with the participating hero, preserving the ten-field visibility
hold in `enemyIsActive` for that hero's room. A disc fixture starts
P2's grab of the pursuit target in block 2 while P1 runs east across
the rooftop into block 1, then checks the return to P1 pursuit.

## Kurenai optional rain and blizzard haze (2026-12-30)

Use the shared renderer’s six precipitation samples along the viewing
ray and its night sky opacity. Reconstruct the endpoint in millimetres
from the winning PS2 lens depth, including camera roll and off-centre
projection. The scene holds a single depth for overlapping translucent
layers, consistent with the existing scFogSet read. Reuse per-sample
masks when MSAA is enabled. This optional pass follows the source fog
and precedes framebuffer sprites, HUD and pause artwork. It keeps
working with the source fog disabled. The two directional shelter maps
are shared by both cameras. Each view computes its own exposure.

Original, Clear, ordinary Snow and F8 do not add haze. Modern presets
retain their shared settings. The shared weather demos keep their
existing controls.

## Kurenai recovery from boss throws (2026-12-30)

Compared ordinary and strike receivers in the supplied 8ba3a030
`src/character/boss_offset_receiver.c`. BS00 and BS04 check the
attacker's action during the throw. Subsequent local fall and
`enemyDownStandUp` steps, including BS05 recovery, can run after
the boss has left the stage. SLPS-25384 tests remove the attacker
when it resumes AI in episodes 3 and 14 and follow the victim to
neutral with motions 182, 63, 184 and 62.

## Kurenai gunfire in F1 (2026-12-30)

Reference Japanese decomp 8ba3a03, `src/item/bamboo_gun.c`,
`bamboo_gun_impact.c`, `cannon.c` and `src/particle/create_hit.c` types
120–122. The delayed smoke tasks 151 and 159 retain the muzzle point
and direction after the projectile has moved on. Recover the original
launch field from their initial delay and countdown. Count 155 as a
bamboo impact only when it has an owner. The mouse decoy also uses
155 with no owner. The PC renderer reuses the shared gunfire envelopes,
light and soft geometry on the 60 Hz task clock. Existing Modern High,
Ultra and gunfire demos select the shared control.

## Kurenai item requests during holds and pause (2026-12-30)

Read-only `tenchu-kurenai-decomp` 8ba3a03 `src/item/{held,manager,main,
initialize,lifecycle,delete,display_request,visibility,behavior_support,
grappling_hook,grappling_hook_launch,enemy_darts,blowgun,blowgun_flight,
kanasibari_kunai,spread_shuriken,shuriken,rope_projectile}.c` and the
supplied JP SLPS-25384 ELF. NinguShake's step 3 and 4 branches at
`0x234190` and `0x2341c8` skip the model request at `0x2343fc`, even when
interrupted. The initial hand mount and NinguPause may still request the
samurai shuriken while the shakuhachi dart stays hidden. A flying dart
uses FukiyaPause to bypass view culling. KaginawaPause calls only the
rope callback once the grapple launches.

## Kurenai caltrop launch headings (2026-12-30)

Read-only `tenchu-kurenai-decomp` 8ba3a03
`include/game_item.h`, `src/item/{caltrop_manager,create_child,create,
manager,initialize,held,caltrop}.c` and the supplied JP SLPS-25384 ELF.
MakibisiMasterRun samples one random heading and stores it in the child
at `0x2742f8`. NinguInit clears that same field (offset `0x5d8`) with
zero at `0x22c63c` on the held path. MakibisiMove reads it at
`0x273a28` for the normal throw. Mode 5 drops keep their caller's angle.

## Kurenai rescue from a rear hold (2026-12-30)

In `src/character/bs04_hold.c` (supplied 8ba3a030), victim steps
2 and 3 track the holder. Once the holder leaves 0x42 the victim
selects 0xad. Step 4 checks only the local motion end. Episode 14
disc tests exercise a rescue by each hero with either a lethal
strike or removal of the staggered holder via F1.

## Kurenai optional wet and snow-covered scenery (2026-12-30)

The PC surface pass uses the same two precipitation maps, weather shader
and 30 Hz accumulation as the shared renderer and Return from Darkness.
Kurenai’s camera and SMP coordinates are centimetres. Convert receivers
and cover to millimetres, including background fans whose projected
coordinates first need the inverse GS transform. Combine baked vertex
lighting and optional relief with the shared wet darkening, sky glints,
puddles, ripples and snow. The extra pass selects opaque SMP terrain.
Original, F8, actors, menus, translucent draws and the disc water effects
retain their existing paths. Added reflections use the shared night sky
response. No new lamp lighting or reflected scene copies are implied.
GLES samples a 24-bit copy of the shelter depth packed into RGB8 for
hardware without floating-point color attachments. It still tests
the regular full depth buffer when rendering the maps.

Checked the SLPS-25384 BOH and THIT records against 8ba3a03
src/stage/ground_cell.c. Cache fixed BOH projectile surfaces and, on
episodes 13 and 14, the raised cells in the dedicated precipitation
grid. The source samples the A, B, C plane across the cell and rejects
height spans of at least 100 cm. Moving props can hide the ground but
do not contribute to those static shelter maps.

Both co-op cameras supply the outer map bounds, including on a single
network display. Seek accumulation from the recorded field count, using
one forecast walk for skipped 30 Hz steps. A settings change evaluates
the new weather from stage start. Random dry spells use the original
shared drying and melting rates. The Modern presets keep their chosen
weather, detail level and buildup controls. Existing weather demos use
the same controls in other games.

## Kurenai attachments outside the hit list (2026-12-30)

Read-only `tenchu-kurenai-decomp` 8ba3a03
`src/character/{enemy_activity,enemy_death,enemy_death_loop,enemy_lifecycle,
hit_entry,player_carry_carrier,player_carry_corpse}.c` and
`src/item/{arrow,decoy_bell,haze_guruma_move,omen,koma_attachment,visibility}.c`.
Temporary inactivity and death remove the guard's collider while the
original task retains its model and continues to own attached items.
Arrow, bell, sticky bomb and mask checks inspect the host's flags,
including the 0x1000000 retirement flag. Koma reads its target's action
and drop flags. Keep the host record current on retirement even if the
hit task has already unregistered it.

## Kurenai removed bodies (2026-12-30)

Checked supplied 8ba3a030 `src/character/{enemy_lifecycle,hit_entry,
carry_entry,player_carry_carrier,player_carry_corpse}.c` and
`src/item/object_registry.c`. The carrier waits for the body callback
to advance past step 0. An F1 removal replaces that callback before
the enemy's next turn, so the command also deletes the body from
the pickup list before either player can claim it. The final
`enemy_reset` step releases the model and its last published pose.
Retired damage owners remain available for existing projectiles.
SLPS-25384 checks cover pickup on the removal tick and after retirement.

## Kurenai weapon impact rendering (2026-12-30)

Reference the supplied Japanese decomp at 8ba3a03, in
`src/character/{death_dispatch,damage_hit,enemy_clash_player}.c` and
`src/particle/create_hit.c`. Hit types 61 and 62 both start tasks 18
and 19. Sample the latter's pre-movement origin and remaining time
against the disc recipe. The optional PC layer reuses Tenchu Native's
contact bursts and flash geometry, with Kurenai terrain and group
traces. It does not alter original task state, hit tests or RNG.
The shared presets and WeaponSparks demo already select these controls.

The episode 5 pit fixture also reaches recovery with each hero while
`src/character/{abyss_check,enemy_abyss}.c` removes the falling
guard from contact checks. At the same edge an Ayame throw follows
`pl01_offset_attack.c` through the fall and `src/game/continue.c`
through recovery of both players with the guard's body registered once.

## Kurenai arrow contacts with destroyed props (2026-12-30)

Read-only `tenchu-kurenai-decomp` 8ba3a03
`src/collision/{hit_main,hit_lists}.c`,
`src/stage/{break_object_setup,break_object}.c` and
`src/item/{manager,arrow,arrow_attachment,arrow_flight}.c`.
The priority 7000 prop task may shatter and unregister its collider.
The arrow's attackHitObject persists through the priority 10000 item
callback. A Japanese stage 0 fixture places ordinary and fire arrow hit
spheres at an actual breakable and checks the stop and blast positions.

## Kurenai camera sampling for projectile launches (2026-12-30)

Read-only `tenchu-kurenai-decomp` 8ba3a03
`src/character/{item_use_aimed_throw,item_use_blowgun,item_use_fire_arrow}.c`
and `src/item/{initialize,target_move,target_limit,direction,shuriken_flight,
blowgun_flight,arrow_flight,cannon,bamboo_gun,decoy_bell,haze_guruma_move}.c`.
Mode 3 copies the eye when NinguInit completes. Shuriken, darts, cannon
shots and adhesive throws query the owner's active sight mode as the
movement callback starts. For a crawl shot this is one field after
initialization. Both player records retain their exact camera targets so
the grid walk can start from the focus point, including after a restore.

## Kurenai co-op bowgun warnings (2026-12-30)

In tenchu-kurenai-decomp 8ba3a03 src/item/bowgun.c sends message 6 at
the top of the bowgun volley. The tactical decision in src/character/
enemy_communication.c and the combo cancel in bs04_bowgun.c test
the current glbPlayer position against the same 250-unit horizontal
radius. The co-op message preserves that hero's identity for 20 fields,
independent of subsequent AI target selection. In episode 13 the second
boss was aborting motion 84 even when the five bolts were centred on
the other hero over 450 units away.

## Kurenai clash recovery (2026-12-30)

The supplied 8ba3a030 `src/character/enemy_clash_player.c` reads the
opponent through the press tally in step 3. Steps 4–6 use the player's
motion and inputs. In `enemy_clash_enemy.c` the opponent's position
is used at entry and its action flags when the contest is unresolved.
A third-party hit can end the clash with either hero in motion 39.
Once the two actors have separated, retiring the struck guard must
leave that motion free to finish. SLPS-25384 tests cover both controller
orders through step 6 and the return to neutral.

## Kurenai optional weather audio (2026-12-30)

Checked tenchu-kurenai-decomp 8ba3a03 src/sound/game_volume.c,
game_voice.c and the SLPS-25384 rain banks. The PC mixer takes the
applied sound effect master after timed IOP commands. The optional
sounds consume no PS2 voices, shared game RNG or stream requests.
Original and F8 keep the disc mix. Authored effects remain active in
other modes too. The optional loops and delayed thunder use this
project’s tenchu-audio ambience, thunder and local library, with the
same gain and exposure rules as the shared Weather settings.

A single directional THIT and BOH listener query uses the lead camera
in split screen and the displayed player’s camera in a network game.
The ray includes active moving groups. The forecast and visible strikes
both use the captured priority 23000 task count. Seek the strike delay
from that count across host frame batches. Stop optional sounds on
pause, mute and restore, leaving native pause cues and previews alone.
Resuming restarts the loops and only future thunder cues. The PC mixer
does not save individual ambience samples or resume thunder mid-roll.

The Kurenai custom audio editor can opt in to the same generated rain,
wind and thunder IDs as the other games. A shared row can use the same
original preview, variants and mute controls. The editor labels its
cross-game scope, hides the rows by default, and keeps shared assets
out of Kurenai pack exports even when those rows are visible.


## Kurenai co-op placement near scenery (2026-12-30)

The optional second hero uses the Japanese stage's BOH geometry and
THIT terrain. The existing Search::Nearest projection can report a wall
up to the full search length away, even on the opposite side of the
starting point. SLPS-25384 episode 13 returns a wall at 98.04 units
for all three probes. For travel away from that wall the partner
placement now also tests the destination with the original ball checks.
Source reference 8ba3a03 src/collision, BOH_CheckBallMove and the
terrain ball movement code. The source single-player path is unchanged.

## Kurenai actor edits during fatal throws (2026-12-30)

F1 removal is a host extension. In 8ba3a030
`src/character/pl00_offset_attack.c` and `pl01_offset_attack.c` the
paired actions continue to read the victim after applying damage.
`offset_life.c` can take all remaining HP during this interval. Wall
alignment may already have ended. Protect these callbacks from F1
removal through the paired action, then allow ordinary corpse removal.
The SLPS-25384 fixture holds a two-HP guard with either controller,
attempts removal on the fatal hit and retires the actor after both
characters finish their actions.

## Kurenai interrupted ammunition (2026-12-30)

Read-only `tenchu-kurenai-decomp` 8ba3a03
`src/character/{enemy_lifecycle,bs02_attacks,bs05_bowgun,em15_blowgun,
item_use_aimed_throw}.c` and `src/item/{definitions,initialize,main,held,
behavior_support,lifecycle,delete,display_request}.c`. The shakuhachi
dart shares held step 3 with the other launcher rounds. This step requests
deletion on an interrupted action. The hide flag controls the initial
model request when the round first mounts to the hand. The Japanese
fixtures distinguish an inactive shooter from a retiring one and check the
delay through NinguKill while the preceding machine gun shot keeps moving.

## Kurenai co-op overhead bowgun volley (2026-12-30)

At 8ba3a03, src/character/bs05_bowgun.c and src/item/bowgun.c
BowGunComesDown select the centre after a 60-field ascent using
glbPlayer stagePosition and the object's animated rotation. The four
children surround this fixed point. In co-op use the current player
selected by the shooter's AI at that instant. A missing partner or
an unrelated target retains the single-player branch. SLPS-25384
episode 13 exercises both selections and changes target after centring.

## Kurenai reflected projectile ownership (2026-12-30)

The Japanese 8ba3a030 `src/item/behavior_support.c` functions
`ChangeNinguHanekaesi` and `ChangeNinguTatakiotosi` update the owner
pointer before changing the item's callback. In `src/character/damage_hit.c`
guard 8 performs this write before calling `CmnJob_SetDamageWork`.
Consequently `damage_work.c` sees the defender as the owner, suppressing
the enemy gauge request for a reflected shot. Guards 11 and 14 use the
knockdown callback and return immediately after the guard effect.
The two SLPS-25384 reflection fixtures press Circle one tick before a
dart or bullet lands, then inspect the damage source, life, owner and
gauge events before the item task next runs.

## Kurenai item launch headings and enemy aim (2026-12-30)

Read-only `tenchu-kurenai-decomp` 8ba3a03 `src/motion/game.c`,
`src/item/{target_limit,direction,shuriken_flight,cannon,machine_gun,
bowgun,arrow_flight,spread_manager,spread_shuriken_flight,spread_bati,
spread_bowgun,bamboo_gun,blowgun_flight,enemy_darts,rope_projectile_move,
bomb_move,beehive_move,dango_move,incense_move,flash_move,firecracker_move,
smoke_move,medicine,target_move,placement,placement_floor,initialize,
behavior_support,pickup_control,mechanical_mouse,dog_bone,decoy_bell,
haze_guruma_move,caltrop,explosive_kunai_flight,kanasibari_kunai}.c`.
The priority 10000 item callbacks use post-animation object rotation
where specified, including the upper bolt's point over the first player.
Enemy shuriken and cannon shots with a target also use bone 20 and the
two-axis aim limiter. Blind shuriken still use model angles. The hook
caller in `src/character/item_use_grappling_hook.c` replaces the initial
`src/item/grappling_hook_launch.c` orientation with its saved camera yaw.

## Kurenai hits after a shooter leaves the room (2026-12-30)

On 8ba3a030 the Japanese `src/character/attack_ids.c` returns the item's
owner or the item itself. `damage_work.c` retains the owner and requests
its life gauge. The normal, uppercut, spin, heat and poison callbacks
in `enemy_damage_*.c` keep reading that object after a hit. In particular
`enemy_damage_normal.c` compares its height against the victim's height
minus 50. `human_death.c`, `damage_hit.c` and `life.c` also read item
owners directly for action selection and damage modifiers.

Preserve a departed owner's last character record alongside incapacitated
actors. Only off-list enemies with live poses can participate in carry or
other paired actions. Retain the original checkpoint field and map type.
SLPS-25384 fixtures fire a guard dart and a boss gunshot from 500 units,
then put the shooter to sleep or remove its task one tick after release.
They check hit direction, HP loss, the attacker's life gauge, recovery
and the returning actor's hit-list entry.

## Kurenai blood effects in F1 (2026-12-30)

Kurenai source 8ba3a03, src/particle/create_hit.c, kill_blood.c,
create_cutscene.c, ground_effect.c and animation_special.c identify
the hit, blade, kill and scripted bursts, stain 126 and pool 281.
The Japanese eff_param recipes supply the colors, four pool particles,
animation and blend passes. Particle slots and timing stay in the
simulation. The optional presentation follows Tenchu Native's shared
blood presets, palette and RFD's complementary subtractive tint in
tenchu-rfd/src/gpu/blood.rs. Both views use the existing Kurenai glyph
coverage filter for magnification. No artwork is included.

## Kurenai optional weather on the PC (2026-12-30)

This is an opt-in presentation effect. The PS2 environment tasks remain
the only weather renderer on Original or F8. Alternate modes reuse the
project’s settings/weather.rs forecast, particle budgets, heading and
velocity, visuals/weather.rs billboard and splash geometry, storm path
and tenchu-rfd/src/gpu/particles.wgsl soft coverage. An indexed field
uses the recorded 60 Hz task counter, half a shared weather step per
field. This makes each camera, redraw and direct seek independent of
other viewpoints without recording a particle pool. The shared graphics
record already includes these settings. Checked the Modern High and Ultra
quality budgets and the existing weather demos, which target other hosts.

For shelter, checked SLPS-25384 THIT and BOH and tenchu-kurenai-decomp
8ba3a03 src/stage/ground_cell.c and src/particle/animation_end.c. Scale
Kurenai centimetres to the shared millimetre space, use the rain-height
query including the dedicated bank on episodes 13 and 14, and intersect
the wind line with fixed BOH floor/wall faces (0x60000). Movable objects
can occlude the rendered particles through depth but do not enter that
static shelter query. No accumulation, runoff, tracks, weather audio
replacement or gameplay changes are implied.

## Kurenai blade effects on clash interruptions (2026-12-30)

Recipe 54 in the supplied 8ba3a030 `src/particle/create_hit.c` attaches
recipe 294 to Ayame's active blades on bones 5 and 7 for resources 5–9.
In co-op, use the pose of the attacking hero for a direct hit during
the other hero's clash. Keep the original player lookup when the
damage did not come directly from a hero. The JP test covers both
orders, with a single active blade on Ayame's strike.

## Kurenai interruptions by the other hero (2026-12-30)

The Japanese game has one player. In the supplied 8ba3a030
`src/character/human_death.c` the attacker loses disguise on ordinary
contact. `enemy_damage_normal.c` and `enemy_damage_helpers.c` address
the attacker for the hit pulse (0, 100, 18) and slow the source and
victim for four updates. In the co-op extension an enemy in a weapon
clash still runs against its original partner even as the other hero
hits it. Apply the writes to the source before running the next enemy
task, and translate relative player slots back to controller indices.
A directed SLPS-25384 clash plus a Square attack from either side
checks pair release, 35 to 31.5 HP, disguise expiry, motor destination
and the four ticks of 0.1, 0.2, 0.3, 0.4 motion advance.

## Kurenai paired and body contact headings (2026-12-30)

Read-only `tenchu-kurenai-decomp` 8ba3a03 `src/motion/game.c`,
`src/character/{collision,enemy_main,enemy_offset_start,boss_offset_start,
em05_stealth,em11_bite,em13_bite,bs01_strikes,bs04_hold,pl00_aerial_pair,
enemy_clash_player,player_carry_carrier,pl00_offset_attack,pl01_offset_attack,
player_stealth_single,weapon_clash}.c`. A pose now retains the post-animation
object heading separately from stage rotation. Throws, aerial victims, the
clash handoff, carrying and the enemy collision angle use the corresponding
source fields. The isolated paired callback test samples a real Japanese
squat turn at a field where those two headings differ.

## Kurenai co-op paralysis orbit (2026-12-30)

The supplied `src/particle/{create_hit,animation_special,control_flags}.c`
at 8ba3a030 issues the inner orbit, recipe 92, when the floor effect
consumes the bind signal. Use the hero identified by the live area
task at that instant. The spell can catch someone other than its
initial target. The outer rings still begin at the cast point. The
episode 15 regression triggers the original caster's 0x35 attack
with the heroes separated and checks field 60.

## Kurenai precipitation selection and time (2026-12-30)

Checked tenchu-kurenai-decomp 8ba3a03 src/particle/{create_environment,
task_set,task_update,animation_begin,animation_end,recipe_data}.c. The
Japanese disc starts 143 and 144 as falling lines, two instances of 145
as rain-ground splashes, 253 as lightning and seven instances of 268 as
bone droplets. The optional draw filter affects only those environmental
tasks, including the opposite co-op actor’s droplets. Leaf and haze
emitters and scripted calls using the same recipes retain their draws.
One presentation counter records priority 23000 weather updates for
both cameras so playback can seek an alternate field. It never supplies
a game timer or changes task sampling. Captured alongside the tasks,
it pauses with them and consumes no random values.

## Kurenai texture reconstruction (2026-12-30)

Reuse `tenchu-assets/src/texture.rs` through `pixels::Image::upscale`.
As in `tenchu-rfd/src/gpu/resources.rs`, local PNGs match against
the original pixels before reconstruction, with the adapter texture
limit checked at each scale. Kurenai scene aliases protect shared
GTEX UI pages. The original binding stays available to the F8 comparison.
The shared Reconstruction demo already cycles Scale2x and Scale4x.
As for RFD, the Modern presets leave the additional memory cost opt-in.

## Kurenai pitched camera attack directions (2026-12-30)

The supplied 8ba3a030 `src/system/frame.c` calls `camSetTarget` before
`camMakeMatrix`. Follow `src/camera/{aim,angles}.c` for the basis and
unrolled Euler Y, using the same sum and difference recovery as
`tenchu-rfd/src/camera/projection/matrix.rs`. Compare
`src/character/{player_initialize,input_checks,player_combo_branch,
player_rolling,player_crawl,item_use_grappling_hook}.c`. Movement
uses the horizontal sight line, while the branch check uses the
camera's Y angle. With the SLPS-25384 opening preset and facing 1.65,
Square followed by stick [224,208] branches to Rin's motion 89 or
Ayame's 91. The opposite-side [54,231] input selects motion 84.
The fixture checks both openings and their independent walk directions.

## Kurenai airborne counters (2026-12-30)

In the supplied 8ba3a030 decompilation, `src/character/guard_transition.c`
calls `ChangeDamageProcess` for an airborne attacker. In
`damage_transition.c` and `damage_work.c` that call writes 0x20c0 to the
defender's attack flags before the attacker copies them. Apply the same
sequence when dispatching a counter ahead of the next hit-list update.
The SLPS-25384 Cross then Square fixture uses both heroines at the same
spacing against BS04 and checks the airborne hit, the landed deflection
and recovery. A second airborne case seeds a stale poison bit to ensure
the prior contact cannot contaminate the counter.

## Kurenai ground departure timing (2026-12-30)

Read-only `tenchu-kurenai-decomp` 8ba3a03
`src/character/{movement_main,collision_floor_dispatch,collision_player_floor,
collision_enemy_floor,player_rolling,fall,collision_fall,attachment_hold}.c`.
Losing the ground during a fixed fall changes the next field's floor
dispatch. A Rin roll fixture on the Japanese disc crosses the edge of
BOH group 192 in stage 3. Two positions distinguish an early grab from
a later valid contact with the sloping lip of group 190.

## Kurenai split-area SMP animation clocks (2026-12-30)

In the supplied 8ba3a030 sources, `src/stage/{background_stream,background_display}.c`
loads the room's file into a slot and queues visible models. The
`src/model/background_{animation,display,texture_animation,water}.c`
packet builders advance that slot's texture or redraw a water surface.
Pausing stops UV motion while water still draws.

For co-op, resolve both directories from the player cells for simulation
and drawing. Advance each visible file and slot pair once in player
order. The regular streamer retains its own slots. While the heroes are
apart, keep a separate clock and water rows for any other visible file
that reuses a slot. The disc's STG00 files 0 and 3 use slot 9 for
different materials. Checkpoint both sets of clocks and water rows for
rewind and rollback. A free camera never requests extra simulation work.

## Kurenai interrupted revolving walls (2026-12-30)

Verified tenchu-kurenai-decomp 8ba3a03 src/stage/{rotating_wall,
rotating_wall_setup,event_stage03,warp_complete}.c and the SLPS-25384
wall, event and camera tables. The source wall normally releases control
after its second camera delay. It cannot advance outside its visibility
mask. Co-op and actor editing can relocate a rider there before the turn
finishes. End that rider’s wall when a partner is suspended for a scene
or rejoined at a warp, and after a successful F1 move. Those operations
replace the rider’s camera. Let any incoming scene or full stage load
complete its own control handoff. Uninterrupted turns keep the original
timing and camera events. JP checks cover episode 10 scene 2 interrupting
P2 at wall 42, both riders during the stage 3 bank read and the stage 4
turn, and edits which must leave the task intact.

## Kurenai co-op animal reactions (2026-12-30)

The supplied 8ba3a030 sources in `src/animal/{movement,sequence,steering,chicken}.c`
and `src/character/warp_checks.c` test one player for proximity, posture and
the destination of an escape. The co-op extension updates one task for
either visible area and selects the closer hero, with player one first
on ties. An idle cat tests both heroes against their individual ranges
before choosing. The mouse retests the area after its move. All three
keep one sequence, timer, random stream and set of sounds per task.

## Kurenai shared stage hazards and nearby props (2026-12-30)

Checked tenchu-kurenai-decomp 8ba3a03 src/stage/{display,light_search,
light_flicker,light_torch_entry,light_extra_hits,torch_hit,create_callbacks,
animated_props,drowned_body,drowned_body_drift,episode_gates}.c. The co-op
extension gives the original lead-view light candidates the first effect
slots and appends candidates from areas visible only to the second hero.
The two views share the existing capped emitter banks and rotating attack
cylinder. Keep the source’s separate stage 3 fixed hit positions. Stage
effects in newly active rooms can consume RNG in co-op. The light list
used for actor shading and its flicker loop stay local to the lead.

Use either hero’s stage position to turn the stage 6 waterwheel once and
either object visibility mask to keep a stage 3 body drifting. JP fixtures
compare the shared hit cycle and damage across pause and state restore,
16-slot saturation, the river exit, and the wheel with the lead away.
In episode 10 the lead’s H event selects scene 2. The gate, ceiling and
button swap alongside collision groups 4/6 and 5/7 after this scene.

## Kurenai twin boss holds after actor edits (2026-12-30)

`src/character/bs04_hold.c` at 8ba3a030 retains two independent pointers.
The victim follows the holder while taking damage from a second actor.
The holder turns toward the last BS05 in the roster. Episode 14/15,
survival and boss practice layouts all include both actors, as verified
against the corresponding `src/patrol/*.c` records. In the optional PC
editor, if the support slot disappears or changes role during the hold,
take the existing timeout branch and its original 172/173 release
motions. The co-op AI reads the victim pointer only during the hold.
The SLPS-25384 fixture spawns the episode 14 pair, removes the support
actor, checks both release motions and verifies the next target change.

## Kurenai co-op clashes and guard escapes (2026-12-30)

The supplied Japanese decompilation at 8ba3a030, in
`src/character/{weapon_clash,enemy_clash_player,enemy_clash_enemy,
offset_selection,offset_escape}.c`, stores one peer per actor. The clash
and grab selectors change the guard's action before the offset links
exist. In the native two-player extension, reserve that guard for the
first pair before the second selector can roll for a clash or change
the guard's 0x800000 escape bit. One-player selection and the original
lock writes on out-of-range candidates remain unchanged.

The SLPS-25384 two-controller state fixture exercises simultaneous
claims against a spawned guard, P2 alone, the Hard-mode escape and
both heroes' return to neutral.

## Kurenai partner alert and conversation tests (2026-12-30)

Use src/character/{enemy_master_main,enemy_talk_run,warp_checks}.c at
8ba3a03. Retain the single master and its two talk roles. A conversation
uses the same strict distance test for either active hero. Clear the
whole roster for invisibility only if all participating heroes meet
the original check. This is a co-op extension. The cutscene, whistle
and practice paths keep the original precedence.

## Kurenai shared sliding panels (2026-12-30)

Checked tenchu-kurenai-decomp 8ba3a03 src/stage/{door_setup,
door_trigger,door_motion,door,event_stage03}.c and the SLPS-25384
event grid, panel and BOH data. The original tests one hero per panel.
Evaluate that same trigger for each visible hero before advancing the
single shared panel motion. A story lock or cutscene lock has priority.
An open request takes precedence over peeking, and a hero holding a
peek can keep it open when the other leaves. Equal requests use P1’s
side. This arbitration is a co-op extension. Isolated JP tests cover
opposite 0x21 and 0x22 event cells at the first stage 3 door, Circle
during a shared peek from each pad, and the second door’s lock through
the close delay and two collision transitions in episodes 7 and 8.

## Kurenai surface depth (2026-12-30)

Optional host presentation. Reuse tenchu_assets::relief::mips and
the Return from Darkness GPU height intersection, with shader parameters
shared explicitly. Infer height from the active disc or replacement
texture on eligible opaque stage batches. Keep the baked SMP color.
Use the stage or debug light to shade local slopes. Vertices clipped by
the VU path recover eye-relative coordinates by inverting the XYW
projection. This affects neither visibility tests nor collision.

The F1 switch, strength, demonstration presets and tuning change come
from Tenchu Native. Record support in the benchmark report so older
trials retain their sequence.

## Kurenai grapple impact and roof probes (2026-12-30)

Read-only `tenchu-kurenai-decomp` 8ba3a03
`src/character/{collision_floor_dispatch,collision_head,attachment_rope,
attachment_rope_extra,attachment_hold,hold_roof,item_rope_move}.c`.
The airborne grapple retries a facing-relative roof probe from bone 4
after an upward collision and before the forced fall. The control check
is shared by the anchor, hand, head and ordinary hold probes. An isolated
episode 1 fixture starts a pull towards BOH group 132 on the Japanese
disc, covering the sloped roof grab and the blocked fall for both heroes.

## Kurenai performance charts (2026-12-30)

Use the existing desktop Performance history and renderer/timing.rs
asynchronous readback. Kurenai submits one interleaved GPU workload
per view. Timestamp each camera in its own command encoder. Sum both
intervals for split-screen without the host delay between submissions.
The combined GPU time goes in the shared world_effects column, just
as in the benchmark report. The interval covers the game HUD and
post-processing. The host overlay and presentation have their own CPU
measurements. The diagnostic report retains the last 300 active frames.

## Kurenai selector and results backdrop packets (2026-12-30)

Verified tenchu-kurenai-decomp 8ba3a03 src/menu/{player_select,
result_monzen}.c, src/model/background_display.c and src/vu/background.vsm.
Keep the original strip bounds and winding from PLSEL.BIN and RESULTS.BIN.
The two selector layers have 4 and 104 packets (112 and 4,833 triangles).
The two Monzen layers have 3 and 350 (128 and 14,049 triangles). All four
supply Q=1 before projection and use TEST 0x7000d.
PLSEL requests background 1 first, copying NowCamera->eye to its translation.
Apply this model matrix after each of the three camera products. The stars
therefore follow the camera, while the second backdrop stays in place.
Monzen requests background 0 with frame water, then 1 ahead of the cast.
Use the existing random rows exactly once. Cache static geometry separately
from moving cast, sprites and overlay panels. Isolated JP checks compare
the two selector layers during a lateral camera translation, the cast
over the moon and Monzen with and without water.

## Kurenai presentation between gameplay ticks (2026-12-30)

The F1 switch and affine transform blend come from Tenchu Native's
existing presentation code. As for Return from Darkness, retain the
before-tick pose, sample with the host clock and leave the simulation's
model matrices alone. Reuse the port's _modelDataDisplay, weapon
mounts, cloth, attachment and shadow transformations. Omit discontinuous
movement, scripted cameras, story playback and inactive models.
Both local and confirmed network ticks use the same presentation path.
The four benchmark scenes sample halfway through the display interval.
This optional visual setting has no PS2 equivalent.

## Kurenai distant loop gain (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/sound/{spatial_initialize,
spatial_update}.c. ProLogicLoopInit and ProLogicLoopMain retain signed
attenuation beyond ordinary audible range. The Japanese SLPS_253.84
instructions at 0x16a320, 0x16a374, 0x16a6f8 and 0x16a74c keep the low
16 bits after converting the absolute channel gains to integers.
A fixed camera and moving listener exercise that wrap with the Japanese
channel 1 item loop, comparing the initial cue and next field of PCM.

The co-op checkpoint uses P2's permanent costume archive throughout
the temporary model change from tenchu-kurenai-decomp 8ba3a03
src/character/{item_use_magic,item_disguise_models,status_time}.c. Restore the
current disguise from the player task. Validate older captures with
the equipped costume and loaded rig.

## Kurenai fog tint and atmospheric haze (2026-12-30)

Reuse the F1 Post palette, the linear-to-display exponent from
tenchu-rfd/src/gpu/data.rs and the distance curve in gpu/draw.wgsl.
Apply it after the Japanese depth eligibility test and rate floor for
each covered sample. The zero tint setting keeps the stage's current
fog color. No original draw distances or model requests change.

src/scene/{stage,character_tables,character_list}.c, src/model/skin_bind.c
and src/cutscene/create_character.c preload the supporting cast in
character slots 16 and 19. JP EpisodeReadTbl at 0x2b5890 includes every
story reference to these slots. The bosses in episodes 0, 7 and 8 use
the same costumes as their scene actors. Story and Preview apply the
saved gallery selection, while All Missions uses the default outfits.
Explicit F1 costume choices continue to override that selection.

## Kurenai explicit menu voices and pitch draw order (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/save/{load_menu,save_menu}.c,
src/sound/{game_queue,game_voice}.c and src/iop/{timed_play,timed_control}.c.
Card prompts key voice zero directly. The player switch and inventory
use GetVoice instead, as in src/menu/{player_select,item_select_main,
item_select_carry}.c. The original all-off mask covers voices 1 to 23.

src/process/startup.c and src/menu/{option_state,option_pages,option_main,
option_controls}.c supply SetSoundOption ordering. The preview sound
precedes the gain command. Surround alone only changes spatial panning.
The Japanese BIN/SP.BIN gives pitch variations of 20 and 100 for effects
3 and 30. Issue them before item strip and title animation, the priority
23000 petal task, and the four modelListDisplay draws from src/menu/
item_select_{background,title}.c, src/particle/{create_cutscene_simple,
task_create}.c, src/system/frame.c and src/model/list_display.c.

## Kurenai image effects and auto tuning (2026-12-30)

Reuse Tenchu Native renderer/post.rs, renderer/post.wgsl and bloom.wgsl.
The Kurenai color and depth adapter follows renderer/post/darkness.rs,
with the Japanese screen and optical effects completed before the new
pass. The stage clip has reversed depth, a 0.5 cm near plane and coordinates
in cm. Use the closest covered sample, convert to the shared forward Z and
scale to mm for the contact radius. Crop to each camera before filtering.
The source history remains ungraded. The tuner reuses ContactShading and
PostProcessing, with adapter support recorded for trial replay.

## Kurenai frame-water alpha at shorelines (2026-12-30)

Verified tenchu-kurenai-decomp 8ba3a03 src/model/background_water.c,
src/graphics/{framebuffer_write,framebuffer_texture,accumulation_texture}.c.
_make_framewater clears PSMCT32 to transparent black. Its unperturbed
sprite and jittered rows use TEST 0x3080b. Preserve their sampled alpha
and leave holes transparent in the reduced image. The final sprite uses
TEST 0x3c80b. Check filtered alpha against 128 and the framebuffer high
bit independently. Dry or partially filtered samples that fail the source
test keep the original model color. The display output stays opaque.

Read-only tenchu-kurenai-decomp 8ba3a03 src/character/{options,
enemy_initialize,player_initialize,semimaru_init}.c and src/game/
{control_task,starting_settings}.c apply actor part defaults at
creation, then remove Rin's mask in episodes 1 and 2. Apply the same
episode rule to the co-op partner. Enemy step 2 starts the eye and
mouth scripts through src/shape/control.c before selecting a pose.
src/cutscene/museum_player_create.c uses the bare skin's parts instead.

In the same source, src/cutscene/character_commands.c stores handles
for the new fixed or attached task, and src/task/lifecycle.c inserts
newer tasks before older ones of the same priority. Overwriting a
handle does not retire the first task. In episodes 7 and 8, scene 3,
track 4 replaces two fixed models on cut 9 and destroys only the
second pair on cut 10. Prop tasks continue even with their owner hidden.

## Kurenai cinematic camera handoff (2026-12-30)

The optional F1 control follows Tenchu Native's window/darkness/cinematic.rs
12-tick easing and visuals/stealth_camera.rs shortest orbit. Identify only
the technique task from the attacker's single and double stealth actions
0x4b through 0x59 (odd IDs in the supplied Japanese player action table).
Sample its original lens, quake and roll and use the same read-only stage
obstruction queries as the game camera. Only the rendering projection changes.

## Kurenai offline music during a host pause (2026-12-30)

Use the existing MusicWhilePaused option from tenchu-pc/src/window.rs
and window/darkness.rs with their music-only PCM output and independent
host clock. Kurenai accepts playing mission, boss and tutorial loops in
live play only. Source references in tenchu-kurenai-decomp 8ba3a03 are
src/sound/game_bgm.c and src/iop/stream.c. GameBGMCtrl waits for IOP
status, and BG_Thread services closes and fades at DMA boundaries.
Keep the game's stream position, effects and pending commands fixed
while the host is paused. A separate local playhead follows the same
buffer transfers and replacement rules. Resume keeps that audible
position until the track ends or a checkpoint is restored. Checkpoints
and network synchronization use the original game cursor.

Read-only tenchu-kurenai-decomp 8ba3a03 src/game/costume.c,
src/scene/{character_list,character_request,model_skin}.c and
src/model/{file_mapping,skin_bind}.c select each player's costume
archive for the rig and parts mask in the original character slot.
JP charctbl at 0x2b4a90 maps each hero's costumes to the same motion
and sequence offsets. Rin's armor adds detail parts at both near
levels. Ayame's armor changes nine translations. Co-op applies the
same resource selection independently for each player.

In the gallery, src/cutscene/{select_control,museum_read,
museum_player_create,museum_player,character_commands}.c in read-only
tenchu-kurenai-decomp 8ba3a03 select the costume, recreate the weapons
for track one and toggle them with 0x50/0x51. The museum loop runs the
same hand transforms as the player weapon task. JP scenes 1 and 13 in
the unlock list exercise both weapon layouts and the L2 armor override.

## Kurenai offline death hold (2026-12-30)

The Japanese GameCtrlContinueTask in src/game/continue.c and its caller
in src/game/control.c (tenchu-kurenai-decomp 8ba3a03) place the Normal
and Hard failure fade at step 100 and a declined Easy continue at 101.
The optional viewer follows Tenchu Native's RFD death controls. It retains
the existing world, controller and sound checkpoint for the original fade.

## Kurenai read-only variant selection during audio restores (2026-12-30)

The local F1 replacement library is native host functionality. Reuse
the last local variant of an active voice or music cue on restore. A
fresh library with no local choice uses the first clip. Selection state,
including the user's random generator, advances only on a new playback
request. The shared mixer keeps its existing selection path for other
titles. The JP checks exercise episode-specific music and repeated
restores of a live guard effect, with a clean source timeline for comparison.

## Kurenai profile gain and checkpoint audio choices (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/menu/option_controls.c,
src/sound/{game_volume,game_initialize,game_queue,resource_load}.c,
src/character/{enemy_clash_player,enemy_damage_helpers}.c and
src/game/direct.c. K2SE_SetVolume queues the configured gain, and
k2se_init discards pending EE commands on a stage bank change. Direct
PC entry can bypass the first transfer at the title. After the initial
bank read, queue the profile gain if the mixer still has a different
master. In-game stage and scene changes retain the EE queue reset.

The local replacement choices use the playing mission's episode and
the clash mask for voices sharing sound 38 with guard contact. Preserve
these two selectors in checkpoints so a fresh mixer can reapply local
rules before the next sample. Music and effect data, paths, preferences
and library state stay outside the snapshot.

## Kurenai movement layouts and spin shortcut (2026-12-30)

Tenchu Native `tenchu-rfd/src/input.rs` supplies the Circle and guard
preference behavior. Use the PS2 button permutation from the save card
for both players. Apply swaps before the game's lock toggle and masks,
including early and late stealth input, without changing saved mappings.
The optional ground shortcut requests the 0x35 attack used by commands
1 and 2 in the supplied `tenchu-kurenai-decomp` 8ba3a03
`src/character/command.c`. The Japanese attack command table at 0x3477e0
specifies the two rotations. Preserve their movement facing rule and
leave the original command history and attack sequence unchanged.

## Kurenai SMP frustum tests and sliced fans (2026-12-30)

Read tenchu-kurenai-decomp 8ba3a03 src/camera/{projection,view}.c,
src/model/background_display.c and src/vu/background.vsm. The Japanese
SMP packets carry two GIF tags, STQ/control, color, signed positions and
eight bounding corners. The packet tags select a fan and strip with the
same ABE setting. Keep the original corner order for replacement fans.
The decoded 33,893 bounding boxes match the positions of the 1,274,493
triangles in the supplied SMP files.

Use SetClipMatrix's 512 by 452 frustum with near 16 for packet rejection
and the 4,000 by 4,000 frustum for triangle slicing. Expand crossing faces
about their centroid by 1.001, clip in homogeneous Z, Y, X order and
truncate interpolated color components. Follow the fan back through
clipToView using src/math/inverse.c (AGE_InvMatPS2) and the current
viewProjection. Preserve the homogeneous W until the final division,
then apply FTOI4 and carry Q into rasterization. Keep the cached indices
only while both frusta, the screen projection including shake, the
ordered visible rooms and preview mode stay unchanged. No projection
feeds back into the movement camera, residency or collision.

Each camera uploads its own accepted indices and the new fan vertices
after a shared pool of SMP vertices. Fans precede each strip. Ordinary
strips use the raw view-projection matrix in VU order. Truncate absolute
GS XYZ after the reciprocal multiply and before viewport mapping. Fans
already carry the packed coordinates. Actors keep the separate host clip
matrix. Rasterization and interpolation use native GPU precision. Optional
widescreen widens the two horizontal clip extents. The episode 0 fixture
compares stage pixels before and after VU slicing at the live mission
camera, changes aspect and checks repeatability on return.

## Kurenai co-op pickups (2026-12-30)

The optional co-op extension uses the hero variants and exclusions in
`tenchu-kurenai-decomp` 8ba3a03 `src/item/map_remap.c` for the second
player at reservation and receipt. The single shared item stays in the
lead hero's form through an interruption. The generic equipment copy
also adapts the two armor IDs from the disc item menu. Campaign players
keep separate item choices. In `src/character/{action_tables,damage_hit,
pl00_cord_attack,pl00_cord_victim}.c` the rope owner's table supplies
both handlers. The Japanese executable has 0x46 and 0x47 only for Rin
among the heroes. Episode 2 layout 2 places a wrapped rope at
(10178.94, -1600, -5567.52). Ayame previously picked it up and lacked
a receiver callback on contact. JP fixtures exercise both directions
of pickup, handoff, copied equipment, menu and practice eligibility.
During a cord hold the victim checks damageOwner for the attacker's
action. damageSource remains the item and is passed to the life update
at motion index 280. The guard follows the owner through that update
even if the other co-op hero steps closer.

## Kurenai co-op entry into story scenes (2026-12-30)

Read-only `tenchu-kurenai-decomp` 8ba3a03,
`src/cutscene/player_status.c`, `src/character/player_carry_corpse.c`.
In local and network co-op the original pending cutscene path (0x200)
waits for either player's blocking action. Only the lead selects the
scene. Include the partner's initial carry action before the offset
link becomes available. The drop animation and corpse registration
finish while the two actors are still in the same area.

## Kurenai ambient measurements at story and room resume (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/sound/{events_lifecycle,
events_measure,events_update}.c, src/cutscene/{read_stage_sound,
character_playback}.c and src/stage/{background_stream,warp_complete}.c.
ResumeSeEvent calls InitMeasCycle immediately. After a scene, the
player track can still move the listener before SeEventMain runs at
priority 31000. Room loads instead resume after the direct area warp.
Both callbacks reset the channel and delay state at the point of the
request. Only a later audible test updates panning and playback.

In the Japanese disc episode 7 and 8 opening skip fixtures, stage 3
emitter 23 (sample 3150) is 796 units from the listener at resume and
402 after the player warp. Its 700-unit radius and 20-unit NTSC step
exclude four measurements before the first audible field.

## Kurenai flat colors and full-range additive sprites (2026-12-30)

Used tenchu-kurenai-decomp 8ba3a03 src/graphics/{primitives,quads}.c,
src/particle/{draw_basic,task_render,recipe_data}.c,
src/character/player_clash_effect.c and src/tutorial/display.c.
Untextured lines, triangles and boxes use the actual RGBAQ RGB bytes.
Textured packets use 128 as the neutral vertex multiplier. The Japanese
ELF's eff_param at 0x357b70 includes 31 additive and two subtractive
recipes whose endpoint alpha exceeds 128.

For ALPHA 0x48 and 0x42, form the signed color increment using the full
alpha byte and a seven-bit arithmetic shift. WGPU adds or subtracts this
magnitude from each covered sample. This avoids saturating the multiplier
at unity. Sampler filtering and the uploaded alpha convention remain
unchanged. Checked the real T-FADE packet over both mission views and
read back clipped, textured and untextured color cases.

For ALPHA 0x44, 26 Japanese particle recipes using blend selector 1
have endpoints above 128. For example, recipe 255 on GTEX page 4 can
reach 191 after texture modulation. Above 128 the destination term of
(Cs - Cd) * As / 128 + Cd is negative. For these projected sprites,
lines and triangles, subtract Cd * (As / 128 - 1) from the portion of
Cs * As / 128 that fits the attachment. Add the remaining source term
before the next primitive. The passes share sample coverage and the same
captured framebuffer when the recipe uses one. The host attachment still
rounds to normalized bytes between passes. The ordinary alpha range and
other material families retain their existing hardware blend factors.

## Kurenai optional reinforcement calls (2026-12-30)

Adapted Tenchu Native's `tenchu-rfd/src/enemy/reinforcements.rs` and
`tenchu-core` Recruitment and ReinforcementCall to the Kurenai roster.
This is an optional local F1 rule. Eligible original patrol members
use the port's enemy escape, alert, eye ray and placement paths from
the supplied Japanese decompilation. In split-screen both heroes must
be beyond the distance threshold and unable to see the spawn. The
population cap is the dynamic slot bound in Roster::vacancy. Only
successful placement consumes the caller's allowance for the alert.

## Kurenai optional guard behavior (2026-12-30)

Reused tenchu-core ai/profiles assignments and the PC behavior UI
from b483a3ee. Combat choices follow tenchu-rfd enemy/fight/profile
within the PS2 task decisions. The opt-in rules keep the Japanese
enemy_battle_input, enemy_behavior_normal, enemy_patrol_control,
enemy_escape, enemy_attack_weights, enemy_move_select and
enemy_item_check paths in tenchu-kurenai-decomp 8ba3a03 src/character.
Limit profiles to guards on the starting roster in modes 17 through
39 below category 5100, excluding scripts for conversations, sleep
and story actions. Both sight and the route cursor survive a temporary
lookout override. Only committed Watchman throws spend one of three
extra shots. Check the 120 field cooldown, normal item count, direct
combat decisions, seeded assignment, individual overrides, preset
reset and restoring between assignment changes. Checkpoint jp-13 adds
the guard state to the unreleased jp-12 item display records.

## Kurenai item model distances for competing loop requests (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/item/{loop_sound,main,
mechanical_mouse,omen,koma_attachment,bee,bee_house,display_request,
visibility,lifecycle,task_pool}.c and src/model/{legacy_initialize,
legacy_request,legacy_matrix,legacy_display,legacy_control}.c. On the
Japanese disc the seven loop sources in ARC/CHARA.BIN slot 78 all use
KMDv flags 0 and lighting mode 0. Their legacy model records distance
before clipping and again on display. A mounted model uses its parent's
root at request time and the constant 10000 on display.

Preserve the recorded distance when the area check fails. Compare the
cache values at the two item callbacks with strict less-than ordering.
The JP fixtures release two firecrackers and move one of two mechanical
mice out of range and back. The loop position follows the previous
winner until the next Loop_SE_Run. Checkpoints use kurenai-jp-12 for
the additional model distance, including seeded and co-op sessions.

## Kurenai depth-buffer fog (2026-12-30)

Used tenchu-kurenai-decomp 8ba3a03 src/system/frame.c,
src/dma/terminate.c, src/camera/view.c and src/graphics/{depth_to_alpha,
fog_draw,fog_setup,fog_presets,depth_state}.c. scFogSet submits the
first priority 0 GIF packet. Compute the eight-bit opacity from the
last model Z and the current camera's fog depth. The rectangles at
fogRate << 8, 2 and 0x8000 supply the minimum, preserve the clear plane
and restrict the color blend. Framebuffer-only surfaces receive the
underlying depth. Shadows, camouflage and water complete before fog.
Ordinary effects and the HUD come later.

The separate pass reads Depth32Float through an unfilterable float
binding, as permitted in wgpu-core 24.0.5 src/device/resource.rs.
The optional MSAA path keeps distinct depth bands at silhouette edges.
The direct texture reads replace the GS memory swizzle. The RGB blend
uses the host attachment's rounding. Tests check adjacent depth values,
the rate clamp, disabled fog, RGB without a depth write, post-fog
sprites and a mixed-depth pixel at the supported sample counts.

## Kurenai cockpit and cutscene draw order (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/system/frame.c,
src/display/effects.c, src/dma/terminate.c, src/graphics/{blur,negate,
fade_draw,screen_cover,depth_state}.c, src/cutscene/{create,playback,
screen_draw,curtain,focus_draw}.c. The system track's black board and
the scripted curtains use GEQUAL and write Z at 0xfffff0 in priority 0.
The independent scEffectTrim draws two boxes at priority 1 when status
bit 0 is set and both 0x40 and 0x80 are clear. A cutscene fade queues
after blur in priority 0. The narration sheet, trim, screen hide and
subtitles follow. Gameplay queues the fade in priority 1.

The priority 1 gameplay list includes src/hud/{cockpit,player_life_draw,
enemy_life_task,lockon_draw,sensor_task,sensor_numbers,sensor_fire_task}.c,
src/items/{list_draw,pickup_draw,cursor_task}.c, src/minimap/draw.c and
src/character/{item_reticle,player_clash_effect}.c. Draw this after
screen effects so the cockpit, cursors and map retain their authored
colors. Checks use gallery entry zero at cut 2 frame 118, including
the seven glyphs beginning at y=184.5, and a split cockpit over a
black blur replacement. F1's existing cinematic-bars switch also governs
the fixed trim. The classification of scripted curtains stays unchanged.

## Kurenai borrowed co-op animation tables (2026-12-30)

The supplied tenchu-kurenai-decomp 8ba3a03 src/character/
{motion_control,pl00_offset_victim,pl01_offset_victim,player_carry_corpse}.c
select sequence, clip and sole from the initiator's targetMotions. A
released corpse can keep motion 214 through enemyDeadLoop. The native
two-player extension shares immutable banks, with each hero's base table
and Semimaru available to the same roster. JP episode 3 lacks bank 70
without Rin and episode 1 lacks bank 71 without Ayame. Direct throw tests
alternate callback resources, checking each hero's clip and sole, normal
recovery and the carried victim through step 6. Both cameras skin the
resulting pose from the shared display archive.

## Kurenai item loop timing and sound inspection (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/item/{loop_sound,bee_setup,
bee_house,manager,mechanical_mouse}.c, src/task/dispatch.c and
src/sound/{spatial_requests,spatial_control,spatial_initialize,spatial_update}.c.
BeeHouse runs at priority 9150, Loop_SE_Run at 9990 and the item manager
at 10000. Capture the initial position at the request and update it at
9990 on subsequent ticks, including the two idle fields before a mouse
motor stops. The loop callback remains installed as its own pause handler.
ProLogicLoopMain consumes the stop flag after a system pause.

The Japanese disc fixtures use the moving 0x2736 mouse, a paired bee
and motor request across both pause gates and an independent preview
from the resident SOUND/SE_CM.KVB. F1 Sound triggers expose each active
item loop's channel, common sample number, voice and copied position.

## Kurenai framebuffer sampling order (2026-12-30)

Used tenchu-kurenai-decomp 8ba3a03 src/system/frame.c,
src/dma/{execute,priority,terminate}.c, src/graphics/{display_list,
display_list_wrappers}.c, src/model/{list_display,background_water}.c,
src/stage/moon_draw.c and src/particle/task_render.c. The end of
the DMA1 chain enables the GIF path after all VIF models. Submit
group 4 actors including camouflage before the late-stage models,
then issue the moon and particle sprites after those models and any
water redraws. Distortion and screen samples now see the completed
water surface. A GPU test uses a red displaced scanline and an
alpha-rejected hole to distinguish captures before and after the
late background on one side of a split target.

## Kurenai co-op partner selection (2026-12-30)

Read tenchu-kurenai-decomp 8ba3a03 src/character/{carry_entry,
player_carry_carrier,player_carry_corpse,pl00_aerial_pair,
enemy_offset_receiver,enemy_clash_enemy,enemy_assassinate,
pl00_paralysis}.c. These tasks retain the original damageSource,
damageTarget and targetMotions. The optional second player uses the
same tasks. Select that player's context before the first receiver
tick, even when a different player was the last AI target. The first
carry claim writes action 0x41 and step zero immediately. The corpse
list is updated by a later task and becomes available again at step
six. Do not let a second player replace this pending claim or a
practice edit remove the partner during pickup. The two-input JP
fixture exercises pickup, return to the corpse list, simultaneous
claims and a second drop.

## Kurenai whistle calls and enemy alert (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/character/{pl00_whistle,
player_attachment,item_use_dispatch,enemy_master_main}.c and
src/item/{manager,manager_services}.c. All three Whistle_Is_Played
callers use delay group 4. If the group is idle, k2_randi(3) selects
common sound 70, 71 or 72 for a 40, 60 or 100 tick delay. The enemy
master sees the high bit before the item manager clears it. Inventory
code 0x2739 returns zero and leaves further input handling enabled.

Japanese disc fixtures check Rin’s crouch and wall poses, the reusable
item with both players, duplicate buffered requests and the alert reset
on the same tick. The selector uses the existing shared item manager,
including its checkpointed timers and whistle number.

## Kurenai enemy attack and recovery selections (2026-12-30)

The supplied tenchu-kurenai-decomp 8ba3a03 src/character/
{enemy_damage_stand_up,action_tables,enemy_selector_data,boss_motion_tables,
enemy_motion_tables,motion_control}.c and the Japanese executable provide
the attack callbacks and recovery rates. Tutorial lesson 3 creates guards
with mode 54. The unchecked g_EneStandUpRate lookup at 0x34b710 extends
into alignment bytes for modes 53 and 54. Both bytes are zero on the disc.
Preserve the random draw before returning to patrol. An isolated tutorial
knockdown reads mode 54 on tick 159 and resumes patrol on tick 214.

Disc fixtures check the 12 selector aliases, all 158 enemy combo entries
and the selected clips in the 215 populated attack slots from 0x32 through
0x41 across canonical enemy definitions. These are direct action fixtures
with fixed timer samples. They do not exercise every combat choice.

## Kurenai airborne strike pair (2026-12-30)

The supplied tenchu-kurenai-decomp 8ba3a03 src/character/
{pl00_aerial_attack,pl00_aerial_pair,motion_control,damage_hit,
enemy_offset_release,offset_partner}.c connects Rin’s jumping finisher
to the paired 0x44 and 0x45 callbacks. Keep both non-anchored motion
selections while airborne, opposite speeds and per-actor landing tests.
The receiver borrows the attacker’s table until returning to its own
knockdown. A Japanese disc contact fixture exercises the air-only hit
in bank 70 clip 84, release mode 7, sequence damage on the receiver,
camera 31 on the attacker and both stand-up and lethal recovery.

In the same source, src/character/{offset_selection,boss_offset_start}.c
borrow the receiving model 0x11's action table for OFFSET_SPECIAL.
The Japanese boss with definition 9 uses 186/187 on a ground grab. A
simultaneous air strike against that boss still borrows Rin's table via
damage_hit.c and uses 141/142 then 143/144. Record the table choice at
grab selection, since both paths have action IDs 0x44 and 0x45. Paired
disc fixtures check the boss's scripted hold and the jumping collision.
The ground callback also takes precedence after Ayame's Last Arcana.
In src/character/{pl01_arcana_victim,offset_selection}.c a surviving
target keeps the previous targetMotions but gets a new action pointer.
The disc fixture takes the boss through five hits and recovery before
grabbing again, selecting bank 17 clip 10 for the receiver.

## Kurenai optional free movement threshold (2026-12-30)

The supplied tenchu-kurenai-decomp 8ba3a03 src/pad/update.c
computes the largest deflection from 127, with strict thresholds 40 and
75. Only the optional gait comparison in src/character/player_run.c
uses a replacement cutoff over the remaining 88 units. Leave the
analog level and pad bits available to all attack, grab, lock-on and
swimming code. Use the existing shared Walking slider, with a separate
Kurenai preference. The normal motion change, speed and slowdown fields
are unchanged on both sides of the threshold.

## Kurenai gameplay voice allocation and pitch timing (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/system/frame.c,
src/model/list_display.c, src/character/{status_time,stealth_presentation,
stealth_cut,ranbu,xray_motion}.c and src/sound/{game_queue,game_voice,
spatial_requests,spatial_initialize,events_lifecycle}.c. K2SE_GObjSeOn
allocates at the actor callback and starts playback on priority 32000.
K2SE_On_Vol claims its channel and applies pitch immediately, including
during the priority 23002 portrait effects. Dispatch the remaining
SeEvent and ProLogic work before the four weapon tint draws.

The Japanese SLPS-25384 fixtures use the supplied BIN/SP.BIN and
SOUND/SE_CM.KVB. One pairs concealment expiry with the assassination
cue to check their voice lifetimes. Another checks the display samples
on either side of a positional pitch draw. These are isolated state
checks. They do not establish retail device or ordinary-play parity.

## Kurenai sky accumulation (2026-12-30)

Used tenchu-kurenai-decomp 8ba3a03 src/stage/sky_{parameters,patterns,
control,texture,render}.c, src/graphics/{framebuffer_write,
accumulation_texture,quads,registers}.c and src/dma/packets.c.
SkyDomePause builds a 256 by 256 texture from GTEX slot 0 (page 17).
Clear alpha 1 survives transparent texels. Scrolling stages use ST
coordinates and the static sprite uses UV endpoints 0 and 0xff0.
Episodes 3, 4, 22, 33 and 34 add the half-height shifted layer with
ALPHA=4. Do the signed difference and incoming alpha write on that
texture, then apply the vertex tint and dome blend once. Both camera
views can reuse a finished page with matching scroll and artwork.
The 33 Japanese dome selections checked from the user's disc need
neither mirrored second-layer coordinates nor the line or star passes.
GPU fixtures check signed arithmetic, transparent holes, wrap and cache
reuse. Hardware subtexel rounding remains unverified.

## Kurenai optional scene anti-aliasing (2026-12-30)

The shared F1 sample setting, Modern High and Ultra presets and F8 are
desktop features. tenchu-rfd/src/gpu/options.rs supplied the adapter
checks. RFD still checks RGBA8 and Depth24PlusStencil8, while Kurenai
checks the display format, R8 mask and Depth32Float together. Only
gameplay and in-engine scene draws use the optional sample planes.
Original, the HUD, menus, movies, texture copies, reduced captures and
the final history and presentation targets retain single sampling.
The Kurenai water, camouflage and shadow tests described below still
use their own order and source comparisons. Multisampled composites
use the count or destination bit of each covered sample. The water
downsample reads the resolved plane. This is an optional desktop
presentation choice. No emulated gameplay or save data is changed.

## Kurenai optional player bleeding (2026-12-30)

Reuse tenchu-core game/bleeding.rs State for isolated probability,
refresh, treatment and damage, with the RFD wounds.rs approach to
fractional HP and an extra selection between real items. The JP
extension runs the common clock every second active player field.
Kurenai contact categories and life awards are those used by the
existing mission/life.rs, items/manager/projectile.rs and player/item.rs
ports. No retail timer or RNG reads, stock entries, save-card fields or
network controls were added. The HUD uses new solid shapes and the
disc-backed number path. This rule is disabled in Original gameplay.

## Kurenai clipped legacy fans (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/vu/legacy.vsm VCTGS_S_LOOP,
SCISSOR, CLIP_INTER_ZP, INTERPOLATE and DrawScissorPolygon define the
suppression bits and replacement fan sequence. Homogeneous Z is cut
first. The projected X and Y cuts interpolate STQ and the untruncated
colors loaded from SSP and CMDL. src/model/{vu1_fog,vu1_packets,
vu1_environment}.c supplies the slot-50 depth range, one-pixel inset
and 0x25d tag. Carry world position times reciprocal W through the
screen cuts so the resulting vertices use the regular host projection.

## Kurenai action-bound hand shapes (2026-12-30)

The supplied tenchu-kurenai-decomp 8ba3a03 src/character/
{sequence_events,options,action_control,effect_lifetime}.c distinguishes
command 52 from ordinary shape changes. Record which hand has a nonzero
target only for the controlled character. CmnJob_ChangeProcess releases
these channels with a single-field blend. Apply the reset in order before
the next clip and again for late movement and paired reactions. On the JP
disc Rin’s 0x64 ledge catch sets both hands to 1. Ayame’s sets both to
0. The two hero paths run through the same ledge fixture.

## Kurenai stream transfer volume and state version (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/menu/option_controls.c,
src/sound/{game_volume,background_control}.c and src/iop/stream.c.
BG_SetVolume updates the logical volume. BG_Thread applies it to
the streaming output on the next transfer after the draining check.
BG_Start and BG_Restart set the output volume directly. Retain both
volumes in the audio cursor so a checkpoint between the command and
interrupt resumes with the same samples.

The Kurenai state and recording version is kurenai-jp-10. Check the
version and existing F7 run identifier before decoding the remaining
payload. Reuse the shared file checks and trailing data validation.
The regular campaign save format is unchanged. JP fixtures compare
the options track on each side of a transfer, cancellation of a pending
pause and the rejection of old slots and recordings.

## Kurenai legacy winding (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/vu/legacy.vsm uses the MAC
sign of the screen-space cross product and strip parity for ADC in
TLGS_LOOP, coloredStrip and VCTGS_S_LOOP. The native projection inverts
screen Y. Reverse the host index order for these culled batches. Checked
against the Japanese CHARA vertex normals and episode 0 SSP model 10.

## Kurenai contact expressions (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/character/damage_work.c
starts eye and mouth clips 3 and 5 and relaxes both hands. The block
and paired response paths also apply this operation. npc_normal.c
triggers mouth animation 0 on the pause after a turn. The initial
stealth and paralysis poses from player_stealth_check.c,
enemy_assassinate.c and player_paralysis_check.c use a one-field
hand blend and disable the animation option on the target. Write these
when the contact is processed so the next character task cannot clear
them from the command queue before they reach the model.

## Kurenai vertex colors and primitive suppression (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/vu/{skin,legacy,initialize}.vsm
and src/lighting/{vu_model3,vu_point}.c provide the VU color ranges, tint
order, FTOI0 conversion and STQ/packed RGBA output. GS Gouraud colors
interpolate linearly on the screen. Texture coordinates keep perspective.
The final FCAND 0x3ffff suppresses an ordinary triangle if any of the
three CLIP masks is set. Skin compares XYZ after FTOI4/ITOF4. Legacy modes
5 and 6 use the raw divide and the scale/inverse pair from
src/model/{vu1_packets,vu1_fog}.c. src/camera/{view,projection}.c sets
projection depth from the stage fog. The original VIF mode distinguishes
the separate scissor path in mode 9.

## Kurenai movie return callbacks and narration unlock (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/system/frame.c, src/process/
{movie,movie_data,narration,interludes,transition,title,selection,result}.c,
src/menu/{extras_movie,next_time,item_select_create,item_select_main,
result_create}.c, src/title/request.c, src/episode/staff_roll.c and
src/sound/game_volume.c. Store the narration unlock on the glbMPEGReq
field. Resume the current task on the field that returns from MPEG.
Follow the Japanese logo table terminator, volume reset, credits
scene read, interlude stop and exit callbacks. The destination process
sets up its screen one field before creating the menu task.

The common sound bank stays resident. A read polled on the submission
field can complete immediately. Explicit callbacks still occupy
separate fields, including the Gallery movie delay before loop 9.
JP fixtures cover a delayed narration request, skipped movies, both
Story endings and the co-op item selector's first music request.
Optical latencies and ordinary gameplay timings remain unverified.

## Kurenai network starting gear (2026-12-30)

The network room is a native extension. Reuse the fresh stock from the
supplied tenchu-kurenai-decomp 8ba3a03 game and save initializers and the
withdrawals from src/menu/item_select_carry.c and src/items/rack.c.
Both JP grids at EE 0x3e1310 allow 1, 3, 4 and 8 in the starting stock.
The ordinary limits at 0x3e1050 reduce the six rice markers to five.
Each device repeats the same item screen withdrawals with its own disc
tables. The alternate lead follows the existing All Missions branch.

## Kurenai title perspective and sprite sampling (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/title/{control,background}.c
and src/math/vu_projection.c give the camera, fixed-point screen positions,
strip Q, logo sampling, scroll flags and curtain. src/title/{petal_draw,
blood_draw,menu_draw}.c and src/dma/{priority,terminate}.c put particles on
the first list and labels on the second. src/menu/{result_text,result_normal,
result_rank_draw,ability_background,ability_mist,ability_results_draw}.c
specify CLAMP=5 for score and ability sprites and repeat for moving mist.
Only presentation uses the additional vertex Q and sampler choice. A JP
title fixture checks the projected strips using a temporary gradient and
checks the 0x4a / 0x54 destination alpha ramp on both halves of the screen.

## Kurenai model groups and GS tests (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/model/{list_display,pass_packets,
shadow_display,skin_pass_packets,skin_draw,legacy_request,cloth_draw}.c
identify the group-4 boundary, effect cloth and shadow order and GS depth,
alpha and color-write rules. Groups 0 and 5 use GREATER. Actor ZbuffNormal
and AlphaIsZero use GEQUAL. AFAIL RGB_ONLY on a non-blended divide packet
includes zero-alpha texels and preserves both Z and destination alpha.
src/model/vu1_matrix_initialize.c emits skin and cloth PRIM 0x25c. Legacy
primitive and divide flags come from SLPS-25384 CHARA, SSP and CMDL packets.

## Kurenai score overlay and destination alpha (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/menu/result_text.c sets the
0x80 box, 0x01 strip, TEST=0x3c01b and FBA=1 for the score sheets.
src/graphics/{depth_state,display_list,display_list_wrappers}.c and
src/dma/{priority,terminate}.c show that the two GIF lists run in priority
order. In src/menu/result_normal.c the banner, shadow and reveal are on
list zero with the bars. They precede the mask and text on list one.
The desktop pass reuses the completed preview depth buffer for the single
destination bit. The passing text keeps that bit set. No later results
draw uses the low alpha bits. The mask therefore writes depth alone.
The PS2 display reads RGB. Desktop presentation sets alpha to opaque
after all GS feedback, history and sprites. This preserves the alpha
used by ALPHA=0x54 while keeping it out of the window and F9 PNG.
A Japanese rank-two fixture verifies the
diagonal at all pixels on five transitions with both text filters.

## Kurenai pause requests and queued music (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/system/frame.c,
src/sound/{background_control,game_bgm}.c and src/iop/stream.c.
SCP_BGMPause marks the sound server reply as pending. While that
flag is set, SCP_BGMGetStat returns -1. Leave BGM_CHECK_STREAM
pending until the transfer interrupt acknowledges the pause or the
restart command cancels it. This keeps the track number needed for
restart. A Japanese disc fixture queues a track replacement at the
pause edge and checks both release paths.

## Kurenai local and network F7 co-op (2026-12-30)

Native extension to the earlier randomizer, room protocol and Kurenai
challenge setup. Use the same version-one roll and original protagonist
choice. Each bag uses the same random domains and per-hero compatibility
filter from randomizer/generate.rs. Both players get the roll's health,
their own costume selection, independent bags and the same stage and
patrol decisions. Local parties retain the F6 controls. Network play
builds a new volatile pair, checks the initial world through the existing
room checksum and uses the same retry and next-roll messages as T2.

## Kurenai room loading, pause audio and preview banks (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/system/frame.c,
src/stage/dynamic_loading.c, src/task/dispatch.c, src/pause/selection.c,
src/iop/{voice_commands,stream}.c and src/sound/{background_control,
game_bgm}.c. The controller pause toggle sends the pause cue and
conditionally pauses the current track before task dispatch. Room
loading only sets the task flags. Sample the switch before dispatch
for the spatial sound task and again after dispatch for the start of
a newly opened track.

src/menu/{extras_main,extras_cutscene}.c, src/cutscene/{select_control,
select_display,museum_control,read_sound,read_stage_sound,system_commands}.c
and src/sound/resource_load.c supply the Gallery switch order. Keep
the Gallery player bank until CUTMAN loads the scene bank. The selector
issues the stop at acceptance and starts its loop again after release.
The playhouse host has no extra stop or gameplay sound initialization.

JP state fixtures exercise both edges of the load switch with a playing
track, a pending start and deferred pitch draws. Five Gallery entries
check the bank and command state on entry and release. Optical and sound
server transfer delays remain outside these checks.

## Kurenai model light slots (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/system/frame.c,
src/model/{list_display,shadow_control,shadow_display,shadow_request,
skin_initialize,legacy_initialize,legacy_lighting,legacy_matrix}.c and
src/character/{options,enemy_initialize,weapon_modelled,weapon_pause}.c
place the priority-9300 weapon copy before the shadow-list search.
Store both pairs of IDs on the model and resolve them against the current
light bank. src/lighting/{nearest_model,setup,matrix,vu_point,vu_model3}.c
and src/stage/light_resources.c give slot ranges and attenuation.
src/cutscene/{character_playback,character_commands}.c update the initial
pair. src/animal/{chicken,lifecycle,sequence}.c and src/stage/beniya_spy.c
distinguish ordinary skin submissions from mode-3 shadow requests.
src/item/{bee_setup,knuckle_initialize}.c give the respective fourth indices
of 30 and 0. All prop packets in the Japanese SSP and CMDL directories
provide vertex colors. They bypass the point-light matrix.

## Kurenai guard visibility and shuriken options (2026-12-30)

Read tenchu-kurenai-decomp 8ba3a03 src/character/{enemy_item_evasion,
enemy_target_select,enemy_detect_bodies,enemy_look_range_checks}.c.
Optional native F1 switches follow the earlier games. For an aimed
shuriken choose the Hard sidestep branch on eligible fighters. Keep
the source angle, distance, target, action, definition whitelist and
random draw. The additional body visibility check uses the same
object and terrain ray from the eye bone (9) to the current body
bone (1). The original check still gates discovery. Neither extension
affects default gameplay or network rooms.

## Kurenai repeat detection damage (2026-12-30)

Optional native setting shared with the prior games via
tenchu-core::ai::escalation::{Settings, Encounters}. See also RFD's
enemy/encounters.rs for delayed confirmation and actors/damage.rs for
floating damage scaling. The SLPS-25384 target selection runs every
sixteen fields. Only a successful line check against a player can
supply the remembered target. Patrol state 1 with stage precaution
at most 1 rearms the guard. Combat state 17 or a level 17 alert
confirms the same target. Clear on slot reuse and on disabling the
option. Mission::lose_life uses the credited source of direct and item
damage after the original difficulty, armor and random calculations.
No extra draws or movement commands are issued.

## Kurenai rigid requests (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 include/model_legacy.h and
src/model/{legacy_initialize,legacy_select,legacy_matrix,legacy_request,
legacy_display,legacy_control,list_insert,list_display}.c supply the
TgKP header fields, two transformed box corners, request groups, resource
keys, clip and distance checks. The runtime reads those fields from
SLPS-25384 CHARA.BIN, CMDL.BIN and each SSP. src/stage/background_props.c,
src/cutscene/prop_transform.c, src/item/{manager,display_request,knuckle,
held}.c and src/character/{weapon_create,weapon_modelled,player_initialize}.c
select the request path, attachment handling and equal-priority insertion.
Camera margins for wider presentation affect the displayed view alone.

## Kurenai local co-op equipment (2026-12-30)

SLPS-25384 item select, character stock, equipment and result storage
use one hero in the original. The second selection is a native co-op
extension. The same grid, stock limits, armor check and return rules
apply to each hero’s own rack. Only the lead receives rewards and rank.
The two choices travel with the host mission request through loading,
retry and checkpoints.

## Kurenai local replacement artwork (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/scene/character_list.c,
src/game/costume.c and src/cutscene/create_character.c resolve the
player model archives. src/model/{character_archive,texture_mapping,
skin_initialize}.c give the CHARA.BIN layout and K2Tx palette and
alpha preparation. Use the resolved archive number and original RGBA
data after the existing JP skin and SMP decoders. In SLPS-25384 the
17 backgrounds contain 3,390 static and 66 animated texture slots.
Eight playable costume archives have 32 pages. The other skins supply
188 pages, including separately decoded alternate palettes. Menu previews
reuse CHARA.BIN skins while interface pages remain unchanged.

Read src/model/{legacy_initialize,legacy_mapping,background_texture_animation,
list_display}.c, src/stage/{ground_read,cloth_task}.c, src/cutscene/object_archive.c
and src/character/weapon_texture.c at the same revision. Read the TEXx table
once per TgKP directory, including 8 pages in CHARA.BIN archives 77–79,
24 in the unique SSP directories and 14 in ARC/CMDL.BIN. The SSP also
contains 16 cloth images. Substitute only the source of the blade sweep
or animated GS copy and preserve the dimensions and timing of its
destination. Rebuild those copies on artwork switches, including
during pause.

For ARC/GTEX.BIN, src/scene/episode.c supplies the common and episode
tables. src/stage/{sky_texture,sky_landscape,moon_draw}.c select slot
zero for clouds, the LandscopeTexID arrays for panoramas and the resident
moon pages. src/particle/{recipe_data,task_render}.c select resident
pages and use upload slot 3 in episode 33 or slot 5 elsewhere for the
dust effects. Particle 300 uses slot 9. Keep the original binding available
when a HUD and a particle share a page. The local catalog has 33 dome,
20 panorama, 29 moon and 246 effect references, bringing the total to
4,066 names for 1,981 distinct decoded IDs in the Japanese release.
Movies, HUD, portraits, text and live framebuffer captures stay separate.

The desktop exporter shares visuals/export.rs with the RFD command.
Use tenchu-assets pixels::image_id, the version-one pack.json texture
mapping, checked local folder and archive paths, PNG decoder and pixel
limits already in visuals/pack. Discovery is local only. Keep the last
successful pack on a reload error. Source GPU bindings stay available
for the F8 comparison and unmatched textures. The draw pass selects the
bindings independently of animation, gameplay, networking and snapshots.
The export, screenshots and any local substitutions remain private.

## Kurenai character requests (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/system/frame.c, src/camera/view.c,
src/model/{view_matrix,skin_request,visibility,skin_visibility_parameters}.c
and src/math/vu_clip.s specify which field supplies the clip matrix, integer
comparisons, negative W and the common-plane flags. The eight-corner test
uses the submitted world bounds. Gallery and scene actors enter with group
0x802 per src/cutscene/{character_playback,museum_player}.c. The stable group
and resource order follows src/task/lifecycle.c and src/model/{list_insert,
list_display}.c with chrIDSortTbl read at 0x2b1620 from SLPS-25384.
src/model/{shadow_control,shadow_request,shadow_display}.c preserve a
separate unsorted request list with room for three eligible shadows.
src/character/{player_initialize,enemy_initialize,player_main,player_crawl,
player_substitution,enemy_main,semimaru_main}.c and src/model/attachment_packet.c
distinguish initialization and movement from a submitted pose. The co-op
extension admits either gameplay camera and advances each accepted model once.

## Kurenai optional forward assist (2026-12-30)

Uses the center-biased distance from this repo's tenchu-rfd/src/actors/
target/melee/assist.rs. Read-only tenchu-kurenai-decomp 8ba3a03
src/character/{player_attack,attack_target_checks,pl00_combo,pl01_combo,
target_checks}.c supply the original turns, branches and target limits.
Optional host mode uses the game's target and collision tests, including
the line from the player's mid-height to the opponent's body cylinder.
Reconsider candidates on each new forward swing. Track through the wind-up
only. Both JP heroes were checked at the stage 0 start, where the wall
blocks the farther candidate despite being in range.

## Kurenai gameplay presets (2026-12-30)

Reuse Tenchu Native settings/gameplay.rs for activation, sight, scene
speed, practice and the reset command. Local host preferences only.
Reset both players to their equipped armor, retain both item bags and
skills, and cancel pointer tools. Seeded attempts keep separate combat
rules and do not change the user's cutscene setting or remembered edits.
The network campaign has no gameplay preset controls.

## Kurenai pause callbacks and item controls (2026-12-30)

Reference tenchu-kurenai-decomp 8ba3a03 src/task/{dispatch,lifecycle}.c,
src/hud/{cockpit,sensor_task,sensor_numbers,sensor_fire_draw,
player_life_task,lockon_draw,enemy_life_task}.c, src/items/{select_task,
select_control,cursor_task,list_draw,pickup_draw}.c and src/character/
{player_pause,item_reticle,input_checks,player_main,player_crawl}.c.
Pause callbacks can read changed life and inventory even when their
timers and input handlers are suspended. The sensor number fade checks
SYS_PAUSED separately from the player pause count. Event groups suppress
the ordinary HUD. The priority 11 cursor follows the newer gauges and
the aiming mark belongs to the player callback.

src/tutorial/control.c, src/boss_practice/control.c and
src/survival/{stage_control,boss_control}.c clear the lock toggle when
returning to a lesson or round. Reset both the action bit and the pad
latch that feeds the next actor update. JP fixtures exercise co-op
direction repeat versus L2, suspended pickups, the full inventory
message, the life number and lock release across mode transitions.

## Kurenai texture sampling (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/dma/packets.c sets
GS TEX1 to 0x61. src/engine/texture_pixels.c diagnoses unsupported
mip levels and src/model/background_water.c samples the screen at
level zero. Read the SLPS-25384 STAGE/*.SMP model DMA DIRECT writes
to register 0x14 in the private disc scan. Across 245 models, 3,390
packets use 0xf6000000120 and 66 use 0x60. Both use linear magnification
and linear minification within a level, with MXL=0. Keep that sampling
and the original GS clamp or repeat, alpha test and RGB-only passes for
PS2 and F8.

The optional PC filters reuse the sampling choices and closeup shader
from tenchu-rfd/src/gpu/{resources.rs,magnify.wgsl,draw.wgsl}. Moved
the straight-alpha mip reducer from gpu/mips.rs to tenchu-assets pixels.
Opaque AFAIL=RGB_ONLY pages instead use the existing per-channel area
filter because color still writes at zero alpha. Only static 3D textures
receive enhanced sampling. Authored animation copies, water, feedback,
GS masks, HUD, text, menus and movies retain their separate samplers.
The Gaisen demo catalog already covers distance filtering. Kurenai
exposes it in F1 and the shared Modern presets.

## Kurenai independent attacks (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/character/enemy_chase.c
tracks three combatTargets by placement and distance. Local opt-in
allows a rejected contender to pursue and returns zero from the
additional shot delay calculation. Update the original three slots
even when the limit is relaxed, including removal of stale targets,
so the original checks resume when the preference is turned off.
The Story, F7 and network paths all default to the source rule.

## Kurenai practice armor and equipment (2026-12-30)

The original outfit sets status bit 0 independently of the host's
practice options in the Japanese game. Use the initial status captured
after equip_loadout as the reset value for each local hero. A saved
practice toggle may add protection. A naturally equipped outfit must
not teach that toggle to the next mission or to the other games.

## Kurenai local multi-target melee (2026-12-30)

The original pass in tenchu-kurenai-decomp 8ba3a03 src/collision/{hit_task,
hit_main}.c takes the first player strike contact in sorted order. Keep
that outgoing contact. As an opt-in host extension, propagate matching
weapon volumes to additional character targets during actions 0x32
through 0x37. Each goes through its own incoming-hit and strike-ID checks.
The ordinary pass, breakable loop, item attacks and network sessions keep
the original rule. Checked the first Square strike of both JP players
against two coincident target bodies on the user-supplied disc.

## Kurenai sky tasks (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/stage/{create_callbacks,create_data,
moon,moon_draw,task,display}.c supply the Japanese SLPS-25384 resident positions,
area checks, page numbers, fixed-point sprite extents and priority before map
visibility. src/task/lifecycle.c and src/graphics/display_list.c describe equal
priority insertion and GIF ordering after the VIF pass.
src/cutscene/select_loading.c and src/stage/sky_control.c switch both backdrop
tables for the early Beniya gallery cuts. GTEX image data and placement vectors
are read from the user's disc.

## Kurenai sensor ranges and opening HUD (2026-12-30)

Compared tenchu-kurenai-decomp 8ba3a03 src/game/{create,direct,system,
starting_settings}.c, src/task/{dispatch,lifecycle}.c, src/hud/{cockpit,
player_life_task,player_life_control,sensor_control,sensor_numbers}.c,
src/character/{player_lifecycle,player_initialize,enemy_master_main,
enemy_main}.c, src/items/select_task.c and src/cutscene/read_sound.c.
The new priority 10 through 13 tasks run in the field that releases
player_init step 6. The first visible HP sample is zero and the gauge
fills from there. Silent scene openings suppress the initial fill.

For optional native co-op, compare each eligible enemy against both
players before movement. Use each camera's preceding nearest distance
with the shared alarm state. Keep the AI's pursuit distance on its
chosen target. Scene bank changes clear both sets of bars. Added one
distance to the partner snapshot. The activation and remote-room tests
use isolated Japanese disc fixtures.

## Kurenai practice cast and equipment (2026-12-30)

The F6 hero override runs the existing All Missions setup, including
scene skipping when the selected hero differs from the Story assignment.
See tenchu-kurenai-decomp 8ba3a03 src/game/{direct,selection,costume}.c,
src/cutscene/character_commands.c and the gallery costume entries in
src/menu/extras_costume_draw.c. These choices are a native practice
feature. Store active outfit indices on the quick launch loadout and
translate to gallery indices for supporting cast members. The regular
campaign, its unlock flags and the other games' settings are unchanged.

## Kurenai stage cloth and model requests (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/stage/{task,display,cloth_task}.c,
src/cutscene/{select_loading,select_control}.c and include/stage_cloth.h
locate the eight SSP directory rows and the area mask used by BGCLTH.
src/cloth/{data,background_initialize,background_step,packet}.c and
include/ps2_cloth.h specify BCLo anchor offsets, fixed UVs, eight-point
columns, order of integration and independent wind samples. The original
clears only right-column velocities. The port starts both at rest and
does not emulate prior heap contents. src/model/{cloth_request,cloth_draw,
vu1_matrix_initialize,list_insert,list_display}.c and src/stage/light_resources.c
give the page 16 upload, primitive, eye-relative lights and request order.
The Japanese disc contains 16 entries across six SSP files. No SMP texture
matches their decoded pages, and no panel has all four corners within a
world unit of SMP vertices.

src/system/frame.c runs the model list before src/display/effects.c calls
src/graphics/fade_draw.c. Background, cloth and skin requests and
src/character/enemy_visibility.c therefore read the previously submitted
opacity. Hiding the image in the screen effects pass still allows model
updates and advances the shared RNG.

## Kurenai co-op weather (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/particle/create_environment.c
defines the repeating episode emitters and seven bone attachments.
src/particle/{animation_begin,animation_end,task_render,task_update}.c
place particles ahead of the active camera, test player regions and
ground attributes, sample the rain height field, then integrate movement
and wind. src/particle/draw_thunder.c seeds the bolt shape from the
world X of each strike. src/stage/{regional_wind,wind_task,wind_query}.c
choose a horizontal limit by player position and add blast vectors
at the point of use.

The JP game has one camera. The optional second camera shares each fresh
weather sample and its lifetime, then places it in its own field. Both
actors' bone splashes are visible from either camera. Extra draws for
partner leaf motion and surviving bone emitters use a per-tick copy of
the weather RNG with the latest lead weather timer value, or zero until
the first such draw. They consume no gameplay samples. The regional wind
uses the original gust rolls and blast slots, with local speed and
acceleration for the other region. The checkpoint saves both particle
fields and the regional motion. Each draw reads the completed tick.

## Kurenai voice bank checks and scene release (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/sound/{resource_load,
game_initialize}.c, src/cutscene/{read_sound,read_stage_sound,final_setup,
system_commands,lifecycle,select_display}.c, src/menu/{extras_main,
extras_ability,ability_results_control}.c and src/survival/boss_control.c.
Preserve each return from the Japanese player, scene and stage bank
checks. A player bank needs one more callback after submission. Scene
banks stop effects before reading and need two. Stage banks add a
separate exchange table transfer and need four. Keep ambient channels
paused until the last stage callback. Reuse the preceding voice bank
when a gallery transition carries command 0x72.

These are logical dispatch boundaries with resident data. Bank bytes
load synchronously in the first callback. Optical and RPC delays remain
unmodeled, and initial World loading starts after the setup bank checks.
All 66 scene headers on the supplied Japanese disc have a zero file-level
reuse byte. Scene waits and voice interruptions, the Gallery explanation,
result voices and Boss Survival bank switches have isolated disc fixtures.

## Kurenai spatial sound task order and source positions (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/sound/{spatial_requests,
spatial_initialize,spatial_update,spatial_control,events_lifecycle,
events_update,game_voice,game_queue}.c, src/task/{lifecycle,dispatch}.c
and src/system/frame.c. Allocate voices in request order and run the
ProLogic tasks newest first within priority 32000. Each task keeps its
starting point through Init, then follows a live object. Use the field's
incoming view matrix, the updated player height and the five-degree pan
limit. Defer loop stop to Main. System pauses and event dispatch suppress
group 3 updates. A player-only pause leaves those updates active.

Followed src/character/{enemy_sound,sequence_events}.c,
src/animal/{sequence,chicken}.c, src/item/{manager_services,loop_sound}.c,
src/stage/{beniya_spy,break_object,pitfall,rotating_wall,door_motion}.c and
src/survival/enemies.c for object versus fixed sources. Pitch, move,
pause and voice tests exercise the EE queue and the IOP mixer described
in src/iop/{voice,timed_play,effect_timer}.c. Direct game requests still
precede the spatial batch. Competing item loops use camera distances to
body positions, which can differ from the legacy model's cached display
distances. Bank reads remain synchronous. Checkpoints use kurenai-jp-9
for the new event and listener state.

## Kurenai menu music gates and movie audio clocks (2026-12-30)

Compared tenchu-kurenai-decomp 8ba3a03 src/system/frame.c,
src/task/{lifecycle,dispatch}.c, src/title/control.c, src/menu/
{extras_movie,next_time}.c, src/process/{initialize,movie,narration,
interludes}.c, src/episode/{staff_roll,staff_roll_create}.c,
src/sound/{game_bgm,background_control}.c and src/iop/effect_timer.c.
Use the current stream status for the title, Extras and movie transitions,
including the company logo counter. Process the request field before
entering MPEG on the next field. Credits and NextTime create their
priority 15000 tasks after the process and stop the stream in the same
field. Narration issues its own stop before the 17-field wait.

The IOP voice timers continue during MPEG. Suspend game-side queue
transfers and voice polls until control returns from the movie player.
Keep the existing movie PCM output and synchronous bank re-entry. The
fixtures cover incoming fades, stopping loops for credits and previews,
menu input gates and a menu cue ending before a skipped movie returns.

## Kurenai queued HP and lock-on display (2026-12-30)

Compared tenchu-kurenai-decomp 8ba3a03 src/character/{damage_work,
enemy_damage_helpers,target,target_checks}.c, src/hud/{enemy_life_queue,
enemy_life_control,lockon_task,lockon_draw}.c, src/camera/player_lifecycle.c
and src/math/vu_projection.c. Damage callbacks capture HP and poison
before the next actor runs. When the player takes a hit, DamageWork also
copies the attacker's life into previousLife. The placement index and
maximum are stable for the lifetime of the enemy slot.

The priority 11 lock gauge samples the previous root bone, poison
and view-projection matrix before either enemy movement or the priority
12000 camera. Store the resulting fixed-point anchor. Both players use
the same timing, and display scaling leaves the anchor in place. Added
the sampled values to delayed hit events and lock-gauge checkpoints.
The Japanese counter and lock fixtures check same-field updates, target
release, the 32-field decay and widened display placement.

## Kurenai gallery room reads and cut visibility (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/cutscene/{select_data,
select_display,playback,initialize_playback}.c and
src/stage/{background_stream,beniya_spy}.c. SLPS-25384
Episode08Sel01_2Tbl and STG03 route 2 have identical file, block,
bank, eviction and offset records in episodes 7 and 8. Send museum
event 0x80 through the same resident model setup, without the
gameplay shift check, and keep the scene clock stopped until the
second bank is installed. During the wait the board callback runs
before the actor cursor advances, leaving glbEventCtrl.cutIndex
unchanged until the next system update. Use that cursor for the final stage
room switch in Story and gallery, and retain the task's own cut
number for curtain tasks.

## Kurenai stage 4 spear trap (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/game/selection.c maps
episodes 9 and 10 to stage 4. src/item/{manager,create,initialize,main,
trap_lance,trap_lance_move,hit_registration,lifecycle}.c specify the
slot, attack sequence, hit registration, pause, reset and shadow.
Use SLPS-25384 at 0x3776a0 for the six vectors and distances, and the
item table and WeaponTable for the legacy mesh and bounding corners.
src/model/{legacy_initialize,legacy_matrix}.c and src/math/orientation.c
supply the transformed corners and embedded shaft direction.

In co-op either hero in the narrow region can fire the one shared trap.
Both must leave the wider region for it to arm. Each view uses its own
player position for the model request and flat shadow test.

## Kurenai cutscene narration and black boards (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/cutscene/{startup,
museum_read,narration_resources}.c loads the ending narration card
from ARC/GTEX.BIN for episodes 16 and 17. Use its original palette
with k2tex2GsP3 and page 27. src/cutscene/{initialize_playback,
system_commands,playback,screen_draw}.c submit the card for status
0x80 and the solid board before advancing the final cut, then once
more at release. The portable display list uses a black matte under
the opaque 512 by 448 image to cover wider viewports. The JP disc
fixture checks both scene 2 timelines from cut 7 frame 516 through
cut 8 frame 49 and each board callback. No extracted art is stored.

## Kurenai All Missions cutscene equipment (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/game/{selection,
starting_settings}.c, src/cutscene/{character_commands,
character_playback}.c. SetPlayerAllMissionOption runs within
character command 0x40, before any later same-frame part masks.
For player ID 0 taking an episode assigned to ID 1 it sets both
bits of 0x81. The SLPS-25384 actor tracks for episode 0 cut 26
and episode 9 cut 13 clear bits on opposite sides of this call.
Test both and the other substitution in episode 1 cut 20 after
the automatic All Missions skip, before the priority 101 actors.

## Kurenai lighting inspection (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/lighting/{nearest_model,
matrix,vu_model3}.c supply the enabled point-light predicate, nearest
pair and per-model falloff already in tenchu-assets. The F1 marker and
free camera use these candidate lights, including effect sources.
The optional warm light uses Tenchu Native's shared debug light color
and controls, scaled to 100 Kurenai units per metre. Its position and
strength enter the draw list only. The selectable source distance for
inspection is unrestricted so a camera can find a distant stage light.

## Kurenai weapon trails and blade texture (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/character/{weapon_create,
weapon_modelled,weapon_pause,weapon_texture,weapon_trail,
weapon_trail_crossed,weapon_trail_layered,weapon_trail_strip,
weapon_trail_pause,weapon_trail_quad}.c and src/math/effect_spline.c
specify the two transformed endpoints, signed history counts, spline
sampling, projected clipping and layers using GTEX.BIN page 4.
src/model/{list_display,vu1_texture}.c and src/item/knuckle_initialize.c
distinguish the page 20 blade override from item attachments. The disc
supplies CHARA.BIN entry 77, texture 1. src/graphics/{framebuffer_write,
textured_primitives,quads}.c supply the UV increments and GS blend 0x49,
whose destination-only color equation still consumes the four random
corner shades from the display callback.

## Kurenai partner camera fog (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/game/direct.c calls
scEffectSetBlurColorGame for the active camera. src/stage/shade_query.c
chooses the background color at the camera eye or the cutscene override.
src/graphics/{fog_game,fog_blend}.c select an episode preset and blend
its fog, blur and defocus values over 60 ticks, ignoring new regions
while the timer runs.

Local and network co-op reuse that logic for the second camera. The
shared story camera supplies the same blend to both players during a
scene. Partner checkpoints include the timer and interpolation channels.
GPU rendering samples the selected state without driving it.

## Kurenai cutscene and background read interlock (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/cutscene/{resources,
read_sound,read_stage_sound}.c and src/stage/background_stream.c
control two independent read flags. The cutscene sets its flag in
case 0 of the read task. Scheduling a task at the end of a fade
leaves time for BackMdlCtrlProc case 3 to start an already queued
prefetch. When the archive is resident, CutReadBinTask also clears
the flag within its invocation. Preserve the flag on a direct chain
and the separate music and stage waits on release. A SLPS-25384 test
queues STG00 event 1 for both entry modes and verifies that neither
reader remains blocked.

## Kurenai scene music timing and museum voice banks (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/system/frame.c calls
GameBGMCtrl after the tasks. src/sound/game_bgm.c tracks command
completion separately from the playing state of the stream. The host
samples the queued command on the next field, including when the
music output is muted. src/cutscene/{read_sound,resources,play_start}.c
distinguish the voice-bank read, title setup, pending command and stream
start. src/cutscene/{read_stage_sound,final_setup}.c stop the scene voices
once, then wait for that same controller. src/survival/{stage_control,
boss_control}.c wait on round restart. src/game/control_task.c and
src/survival/boss_task.c request the stop after the shutdown flag.

The JP CSelEpisodeTbl entry for gallery unlock 13 selects episode 7,
scene 2, then scene 6. src/cutscene/{system_commands,read_stage_sound,
select_display,museum_control}.c carry the bank reuse bit across the
museum reset. A SLPS-25384 fixture checks both music requests and the
single bank load. No host device or wall clock governs these waits.
The scene archives are already resident, so physical optical read
latencies are outside the comparison.

## Kurenai distant co-op scenery (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/stage/display.c selects
stageVisibility and backgroundVisibility from the player's map cell.
src/stage/background_display.c applies the latter to loaded model slots.
src/stage/{background_stream,dynamic_loading}.c install a file's SMP
directory in order and reuse slots across distant blocks. The JP disc
has 115 nonzero cell IDs across the eight distinct story maps.

The original game has one camera. For separated co-op cameras only,
use the first mask to resolve missing files by their logical block IDs,
including each file's late models. Keep the original slot mask and
STG07 variant choice. The extra slots are temporary draw inputs. The
single map event stream, actor updates, animation and water clocks are
unchanged. Disc fixtures compare the STG00 split and network views to
the same rooms with each episode's native files resident.

## Kurenai F1 actor placement (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/character/{enemy_creation,
enemy_initialize,enemy_master_lifecycle,enemy_checks,enemy_patrol_setup}.c
and src/patrol. Native editor extension following the Return from Darkness
actor picker. Place a new task in the first vacant slot using an enabled
JP placement, the loaded definition, its patrol program and the current
challenge health override. Apply the chosen coordinates and facing before
initializing its motion, weapon, collision and pose. Perform the already
resident setup immediately for the paused editor. Ordinary scripted adds
keep their existing load and activation ticks. Preserve the immutable
placement index so restoring a checkpoint only needs the original disc.

## Kurenai split-screen effect timing (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/particle/{task_render,
task_update,task_set,animation_special}.c. Extend the visibility checks
for shared stage and framebuffer particles and firework lighting to both
live game cameras. The first view that sees a sprite enables its single
random draw. Paused particles use the same test without consuming their
motion or duration. No extra view is used for Playhouse or shared scenes.

## Kurenai controller feedback controls (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/pad/{vibration,update}.c,
src/menu/option_config.c, src/character/{sequence_events,offset_life,
player_ceiling_action,player_fall,item_use_claws,enemy_damage_helpers}.c,
src/{hud/sensor_control,stage/pitfall}.c and
src/cutscene/{system_commands,read_stage_sound}.c. Associate each original
request with the caller and distinguish the player and enemy tasks that
run sequence events. Keep the source motor values, per-port overwrite
order and pad-read delay. Only the hardware adapter multiplies the
latched strength by the two local levels. This also covers the controller
selected for the local participant in a network room.

## Kurenai optical camouflage (2026-12-30)

tenchu-kurenai-decomp 8ba3a03 src/model/{skin_draw,skin_pass_packets,
optical_camouflage}.c set the alpha-only skin pass, depth test, the
cropped 256 by 256 accumulation image, and the destination-alpha test
that limits its projection to the model. src/graphics/{sprite_strips,
framebuffer_write,framebuffer_texture,accumulation_texture}.c give the
integer screen and texture increments, channel gains and offsets.
The native renderer reuses the shadow count target for the alpha mask
before shadows. Separate weapon requests retain their own materials.

## Kurenai framebuffer particles (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/particle/{create_hit,
create_stage,task_render,task_update,draw_framebuffer,framebuffer_geometry,
draw_distortion_mesh}.c and src/task/dispatch.c specify the draw order,
visibility test, Timer 0 reads and 6 by 6 corner grid. The projected
corners retain the original STQ source even when the radial displacement
changes their screen position. src/graphics/{framebuffer_texture,
framebuffer_write,accumulation_texture,textured_primitives}.c supply the
two texture sizes, TEXA and accumulation blend. The PC backend copies
from the current camera at the point of each request. The active grid
recipes contain one particle each. None of the Japanese SSP groups 12–14
sets the flag for task 317, so a focused emitter fixture checks its inset
rolls and frozen counters.

## Kurenai co-op scroll projectiles and claymores (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/character/{near_target,
attachment_mine_sight,effect_hit_projectile_create}.c, src/item/claymore.c,
src/particle/{task_render,task_update,create_hit,create_hit_simple}.c.
Check both registered players before the existing enemy scan with bone 1,
the original angle and visibility checks and a single hit-phase advance.
Use the scroll caster in place of glbPlayer for both projectile 174 and
the detached impact hit 270. Keep 270's visual task unattached. A live
second game camera can pass the animation visibility gate. Count each
particle once, independent of rendered views and diagnostic cameras.

## Kurenai optional mode exit timing (2026-12-30)

tenchu-kurenai-decomp 8ba3a03 src/tutorial/menu.c, src/pause/actions.c
and src/{boss_practice/control,survival/stage_control,survival/boss_control}.c
send the tutorial, practice and survival selector requests to
gameDirectGame. The product at priority 7000 reports its choice to the next
priority-150 controller update. Boss survival retires the remaining roster
and restores the carry flag from src/character/{options,carry_entry}.c
before leaving. src/process/{tutorial,boss_practice,survival}.c reads
the completed session and checks each mode's pending record flag.

Direct state fixtures exercise both tutorial destinations, the pause and
loss paths, boss retirement and a timed survival record. In-place round
retry remains independent of the full selector exit.

## Kurenai all-areas preview (2026-12-30)

The F1 camera option follows the desktop RFD control. Kurenai already
uploads each stage’s complete SMP file. The optional preview reuses
those GPU buffers with separate model and triangle ranges. The Japanese
directories in 17 files hold 245 models. BackMdlCtrlProc in read-only
tenchu-kurenai-decomp 8ba3a03 src/stage/background_stream.c installs
each entry in order, writing slot 12 twice in STG01 file 3.
src/stage/{event_stage07,event_data,map07}.c selects STG07 file 13 for
episode ID 17 at event 93 and file 12 in episode ID 16. Both install
the same slots and block IDs. Current residents take priority over
the preview. Coincident triangles spanning multiple files in seven
maps are drawn once, retaining same-file overlays.

## Kurenai game exit timing (2026-12-30)

tenchu-kurenai-decomp 8ba3a03 src/game/{create,direct,control,system}.c,
src/system/{frame,hsync}.c and src/process/{initialize,game}.c establish
the priorities of the exit request, the directgame steps and the next
process. src/score/timing.c closes the running disclosure interval at
the start of the exit. src/game/continue.c and src/cutscene/final_setup.c
suppress the second fade, while src/pause/actions.c requests a regular
exit for item select and restart. src/character/pause.c resets game-task
holds. src/camera/{event_create,tech_create}.c distinguish the camera
kinds used by the stage, event, fade and camera wait in step 200.

The port keeps the loaded world until process handoff. After step 201
only the display tail runs, retaining the four model highlight samples
from src/model/list_display.c. The contribution from an in-progress
Story inventory is returned exactly once. Local co-op shares the stage
timer and rack and checks both active cameras. The score boundary and
network restore tests use direct state fixtures on SLPS-25384.

## Kurenai boss area attacks in co-op (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03
src/character/{effect_hit_quake,effect_hit_paralysis,effect_hit_paralysis_create}.c.
EarthQuake_HitSet visits the player slot before the enemy list. Co-op
extends that check to both registered heroes with the same action mask,
height and distance tests. KanasibariHit_Run saves its first successful
player contact through the hold and release, even when attackHitObject
changes or the attack has already left the collision list. Two additional
co-op hold states retain the second victim without changing solo states.

## Kurenai co-op defeat and continuation (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03 src/game/{control,continue}.c and
src/character/{warp_checks,warp,item_use_magic,item_use_substitution}.c.
The disc checks one character. The native cooperative mode applies
Player_AliveCheck to both active characters before episode control and
retains the original single decision, controller zero, penalty and set
of boss checkpoints. A successful continue runs the poison and warp logic
for each hero. The second spawn uses the existing co-op placement next
to the lead even if the lead's coordinates are unchanged.

## Kurenai frame water (2026-12-30)

Read-only tenchu-kurenai-decomp 8ba3a03
src/model/{background_display,background_initialize,background_water,
background_water_parameters,skin_pass_packets,list_insert}.c,
src/graphics/{framebuffer_texture,accumulation_texture,framebuffer_write,
textured_primitives}.c and src/menu/{result_monzen,result_monzen_data}.c.
AlphaIsZero and FBA mark the visible water geometry. The initial sprite
and randomized scanlines test sampled framebuffer alpha before the final
sprite tests destination alpha. The PC renderer stores that alpha in the
shadow-count plane after shadow compositing. It samples only the current
viewport, preserving the stage’s 128 × 112 and Monzen’s 256 × 224
accumulation dimensions. Both use the portable frame_water packet rows.
Monzen requests the two backdrops at sort key zero before the skins.
Its first backdrop consumes random samples once per visible game tick.

## Kurenai Story re-entry and gallery timing (2026-12-30)

tenchu-kurenai-decomp 8ba3a03 src/process/{selection,narration}.c
issues the narration unlock when requesting the movie. The JP
nmovie_cnv table at 0x2b35c0 selects one flag per mission number.
src/game/battle_control.c and src/cutscene/playback.c update live
progress before results. src/pause/actions.c and src/process/transition.c
keep that progress on restart and title return. src/title/transitions.c
sets title_flag on entry to Story and src/process/movie.c resets it for
the title movie.

The branch fixtures set the conditions from src/episode/progression.c
on two paths covering all 18 episode IDs. src/process/{game,result}.c,
src/episode/staff_roll.c, src/menu/result_main.c and
src/menu/{extras_unlock,extras_movie}.c govern credits, rewards,
autosave and gallery re-entry.
The JP movie_code_tbl at 0x36d6e0 maps gallery page 31 to stream 55.
Scenes 3 and 4 in episodes 16 and 17 award the shared gallery scene
38 and then 39 or 40 before the staff roll. These are direct state
checks of the transitions, without an ordinary gameplay replay.

## Kurenai menu particles and light (2026-12-30)

tenchu-kurenai-decomp 8ba3a03 src/menu/{player_select,option_back,
option_state,option_main,result_monzen}.c supply the selector wind,
switch burst, options petals and Monzen torches. src/particle/{create_stage,
create_hit,create_cutscene_simple,task_create,task_initialize,task_set,
task_update,task_render,animation_begin,animation_delay,animation_end,
animation_special,draw_normal_rotated,lens_flare,lens_flare_draw}.c supply
task order, phase and delay rules, normal updates, shading and projection.
The Japanese main executable supplies the lens definitions at 0x353d00,
UV rectangles at 0x353d10, alpha scales at 0x3dd518 and both shared effect
recipe tables. src/system/frame.c and src/model/list_display.c place the
four weapon highlight draws after the task callbacks on menu frames too.
The runtime reads selector, options, results and common menu sheets from
the disc.

## Kurenai Beniya contact in co-op (2026-12-30)

Kurenai-decomp 8ba3a03 src/stage/{beniya_spy,beniya_spy_setup}.c
and src/collision/hit_queries.c. Stg07BeniyaSpyDisp checks area visibility,
body intersection and the lead player’s cutscene state. Co-op extends
the first two checks to the second visible hero. The first encounter sets
one placement-specific flag and removes the target from collision. The
host still handles the scene and its readiness check.

## Kurenai alternate route pickup (2026-12-30)

tenchu-kurenai-decomp 8ba3a03 src/episode/progression.c checks item
10110 before src/game/direct.c returns remaining stock. The unchecked
short write in src/items/{rack_return,rack}.c uses glbPlayerItemRack
at 0x65ee00 plus 2 × 110. On SLPS-25384 it reaches glbPlayerGetItem
at 0x65eed0 plus 12, the blink counters for the third pickup in
include/item_inventory.h. Model that word separately from the 100
persistent rack entries. The six layouts of episodes 7 and 8 in
ARC/IHAITI.BIN use five wrapped pickups and one direct pickup.

## Kurenai debug teleport and prefetch (2026-12-30)

Kurenai-decomp 8ba3a03 src/stage/{display,dynamic_loading,background_stream}.c.
MapManDispTask supplies event zero during a pause. AgeDynLoadingCompCheck
can only release a completion wait on events 100 and above. F1 can bypass
the grid cells that would have requested those blocks during movement.
For primary actor teleports only, apply the target cell’s completion pair
through the existing SMP bank loader and reset its model animations before
the next map tick. Preserve normal movement, including the source pause
logic. Verified Japanese grid 1 placements across the four affected maps.

## Kurenai SMP accumulation textures (2026-12-30)

Uses the _make_bgtexanim packet endpoints ported from
tenchu-kurenai-decomp 8ba3a03 src/model/background_texture_animation.c,
the TEX1 selection there and the two FRAME formats selected in
src/graphics/framebuffer_write.c. The second layer keeps the existing
alpha in the 24-bit target and adds color using the GS fixed-point
scale. Reversing waves begin with a black, full-alpha clear. The PC
renderer uses one destination per animated material so a retained
draw can reuse the game tick’s frame and phase.

## Kurenai Android session (2026-12-30)

The Android launcher uses the same SLPS-25384 title art, pad and save
table checks as the desktop picker. Launch, Back, the startup watchdog
and the suspend policy follow Tenchu Native’s existing Return from
Darkness activity and winit integration. Audio and rewind imports reuse
the existing Android document picker and local file handlers.

## Kurenai background material tests (2026-12-30)

Read the TEST_1 register in the GIF A+D packet of each DIRECT block of
the supplied Japanese SMP files. Reuse the PS2 VIF walk in
tenchu-assets/src/darkness/stages.rs. Across 3,456 texture assignments,
123 use AFAIL=FB_ONLY with reference 255 and 290 use AFAIL=RGB_ONLY
with reference 96. The others discard failed pixels at references 0,
8, 16, 64 or 80. PRIM.ABE stays independent. Kurenai-decomp 8ba3a03
src/model/{background_initialize,background_animation}.c sets CLAMP
for both axes except on scrolling materials. src/stage/background_stream.c
selects ALPHA_1. src/vu/background.vsm uses 128 as the strip alpha.

## Kurenai episode soundtrack selections (2026-12-30)

The shared connected-disc picker can assign a track to any of the
18 story episodes. Local `kurenai-music.episode-NN.json` preferences
store the source game and cue number only. A selection affects regular
mission loops and takes priority over general music shortcuts. Recent
sound and episode replacement rules still apply. The host releases
inactive track buffers and never copies connected disc cues into
sound packs, saves or recordings.

## Kurenai recent sounds and personal packs (2026-12-30)

The F1 Kurenai editor uses tenchu-pc's shared local library, ZIP
manifest, user file importer and audio preview output. Original effects
come from the retained ADPCM sample. Music previews use an asynchronous
read of the selected cue from the connected disc, without adding the
recording to preferences or the export. The Kurenai export uses only
personal replacement entries and imported block, clash, mission, boss
and final shortcuts. It excludes other games, installed packs, linked
directories, original samples and connected-disc music selections.

## Kurenai boss hand and paralysis effects (2026-12-30)

tenchu-kurenai-decomp 8ba3a03 src/character/{enemy_body_effect,
effect_lifetime,bs03_paralysis,effect_hit_paralysis}.c supply the spark
owner and the signals for the paralysis rings. Followed src/particle/
{create_hit,create_hit_task,create_bone_task,animation_delay,
animation_position,animation_end,animation_special,task_update}.c
for the delayed hand flash, floor placement, hit-triggered orbit and
cancellation. src/task/{lifecycle,dispatch}.c place the inner ring's
first callback later in the same update, at priority 23000.

## Kurenai sound library playback (2026-12-30)

The native library follows tenchu-audio's local variant and preview
model. Cue numbers and the physical sample selected by each Kurenai
voice come from `src/sound/{game_bgm,background_control}.c` and the
resident bank tables in tenchu-kurenai-decomp 8ba3a03. The library
records voice starts after exchange-table remapping, distinguishes
the two player banks and retains only a shared sample reference or
music cue ID for preview. Personal episode rules apply to the normal
loops for story stages 0 through 17. Voice allocation, source phase,
DMA transitions, game RNG and checkpoint data stay on the disc
timeline regardless of the chosen variant, volume or mute setting.

## Kurenai item branch in co-op (2026-12-30)

tenchu-kurenai-decomp 8ba3a03 src/episode/progression.c and SLPS-25384
ARC/IHAITI.BIN layouts 0–2 for episodes 7 and 8 select the story item
0x277e. It is a container payload in five layouts and a loose item in one.
The co-op extension checks each player's inventory at the original exit
decision, with no change to the owner or the saved supply rack.

## Kurenai lettering (2026-12-30)

The optional high-definition text filter reuses Tenchu Native’s
tenchu-rfd/src/gpu/magnify.wgsl and follows the glyph coverage ramp
in draw.wgsl. Kurenai’s original glyph calls, sprite tables and GTEX
font pages select the lettering in each atlas. The filter runs before
the source vertex color, opacity and GS blending.

## Kurenai Tekagi (2026-12-30)

tenchu-kurenai-decomp 8ba3a03 src/character/player_{jump,fall,
jump_wall,jump_tekagi,tekagi_target}.c and item_use_{dispatch,claws}.c
select Ayame's claw action directly from an airborne wall probe.
Preserved the stamina and delayed release counter shared on re-gripping,
the first eligible kick target from target_{checks,angle}.c and the
post-normalization vertical clamp in item_use_claws.c. Followed
src/item/{held,behavior_support}.c and src/particle/create_bone.c
for the held attachment on bone 7 and the sparks on bone 19.

## Kurenai co-op revolving walls (2026-12-30)

tenchu-kurenai-decomp 8ba3a03 src/stage/rotating_wall.c, event_stage03.c
and src/character/player_attachment.c control the contact flags, stage gate
and turn. The second controller is a native extension. The player holding
the wall owns the attachment input, rotation and two camera cuts until
release. Both players share one stage load. Player one wins simultaneous
contact with the same wall.

## Kurenai desktop framing (2026-12-30)

The optional 16:9 camera follows Tenchu Native’s RFD widescreen framing
and the existing Kurenai GS projection. The horizontal extension, HUD
scale and placement are PC display choices. They reuse the Kurenai
cockpit, panorama and projected indicator coordinates without changing
the native camera, visibility tests or combat.

## Kurenai desktop audio preferences (2026-12-30)

The F1 editor extends tenchu-pc's existing combat shortcuts, RFD mission
music picker, local audio importer and PCM preview controls. Kurenai's
cue labels follow `_GameBgmPlayCtrl` in tenchu-kurenai-decomp 8ba3a03
`src/title/control.c`, `src/menu/*.c`, `src/game/continue.c`,
`src/tutorial/control.c`, `src/{survival,boss_practice}/menu.c` and
the sources described below. Local shortcut assets live in
`kurenai-sounds.json`. The default mission selection in
`kurenai-music.json` holds an imported asset or a connected disc and
cue number. Each music shortcut takes priority over that selection,
and the original Kurenai stream plays when neither is available. The
editor and preferences stay outside save, replay and network data.

## Kurenai event lighting (2026-12-30)

tenchu-kurenai-decomp 8ba3a03 src/stage/{light_control,light_resources}.c
and src/cutscene/{read_sound,system_commands,lighting,prop_transform}.c
determine the active lamp indices, the separate particle banks and the
moving light on a model bone. Followed character_commands.c,
src/model/{light_settings,shadow_request,skin_draw,skin_lighting}.c and
src/lighting/nearest_model.c for per-actor ambient and directional slots
and the two model-space point lights. The Japanese gallery streams use
ambient slot 1 for their RGB command. The opening gameplay scene checks
emitter placement independently of gallery playback.

## Kurenai path and sound inspection (2026-12-30)

The F1 overlay reuses Tenchu Native’s debug/trail and the RFD scaled
sound markers. Emitters are the resident SeEvent channels already
parsed by audio/ambient. The marker preview reads one copy of the sample
after the stage exchange table at nominal effect pitch. The orange rings
read the live enemy master’s four horizontal noise tests including
frame zero. The overlay is local to desktop and outside simulation state.

## Kurenai local combat and music shortcuts (2026-12-30)

Source cue assignments come from tenchu-kurenai-decomp 8ba3a03
`src/character/{enemy_damage_helpers,enemy_damage_guard,guard_transition,
enemy_clash_player,enemy_clash_enemy}.c`, `src/game/episode_{control,events}.c`,
`src/boss_practice/control.c`, `src/survival/{stage_control,boss_control}.c`
and the Japanese executable's `BsTRANING_TBL`. The native shortcut
extension follows the source-clock substitution approach in
`tenchu-rfd/src/audio/custom.rs`. The disc voices and streams continue
to run independently of the user's clips. Guard contact and the clash
finish share sound 38, distinguished by action 0x4a. The 75 stream
entries in `BG_POS_TBL` and `BG_SIZE_TBL` use the existing Ps2Pcm loader.

## Kurenai cutscene particle cues (2026-12-30)

tenchu-kurenai-decomp 8ba3a03 src/cutscene/{character_commands,
stage_effects}.c map each stage and actor slot to the corresponding
src/particle/create_cutscene.c call. Followed create_bone_task.c,
create_hit_task.c, task_{create,set,update,render}.c and
animation_{delay,position,end,special,setup}.c for attachment, delay,
drift and expiry. Reused the screen particle projection for the three
priority-15011 layers. Exercised the 42 Japanese gallery selections and
checked live player and cast bone attachments, spark teardown, delayed
smoke and the layered screen effect in episodes 1, 13 and 16.

## Kurenai episode loading (2026-12-30)

tenchu-kurenai-decomp 8ba3a03 src/scene/episode.c, episode_tables.c,
src/game/direct.c, loading_layout.c and src/graphics/sprite_texture.c
supply the per-episode texture references, loading_demo geometry,
animation counters and fade arithmetic. The native host advances the
loading page while preparing the mission on a worker. Readiness follows
the local disc and existing setup ticks. No PS2 drive latency is assumed.

## Kurenai benchmarks (2026-12-30)

The desktop benchmark reuses Tenchu Native’s Gaisen, T2 and RFD benchmark
controls, reports and measured selection logic. Each workload uses the
existing Kurenai direct mission, mixer and GPU renderer with Japanese
disc data. The four camera paths and fixed timer input are reproducible
host profiling choices. They do not represent captured player inputs or
original console performance.

## Kurenai weather (2026-12-30)

tenchu-kurenai-decomp 8ba3a03 src/game/direct.c step 100 and
src/cutscene/museum_player_create.c invoke CreateEffect. The lists
and priority come from src/particle/{create_environment,task_create,
create_bone_task}.c. Followed task_{initialize,set,render,update}.c and
animation_{begin,position,end,special}.c for region gates, camera-relative
origins, the seven player anchors, Khaos samples, rain floor lookup,
wandering normals, wind and fade timers. draw_thunder.c constructs the
bolt, glow and horizon flash with WidthLine. Its local seed depends
on each strike's X coordinate. The disc tests also track the resulting
shared random draws during episode 12 combat.

## Kurenai between-screen save confirmations (2026-12-30)

`src/process/{save,game,result,option,boss_practice,survival,tutorial}.c`
in tenchu-kurenai-decomp 8ba3a03 gate automatic saves on the option,
progress flags and gallery release check. The argument passed to
`MemCardGameSave(1)` does not bypass the new-file or overwrite choice
in `src/save/save_menu.c`. The portable menu pauses the destination
screen while the user accepts, cancels or retries. Only the gallery
retains the five-tick fade per `src/process/initialize.c` and
`src/graphics/fade_control.c`. The host also delays the next movie.
Direct runs, temporary rooms and practice seeds keep their isolated
profiles without prompting for a campaign write.

## Kurenai protagonist names (2026-12-30)

The Japanese selector's left and right name quads identify player 0 as
凛 (Rin) and player 1 as 彩女 (Ayame). Checked both rendered menu choices
against tenchu-kurenai-decomp 8ba3a03 src/character/player_create.c,
Pl00_param at 0x34fda0 (model 0, weapon 1) and Pl01_param at 0x347110
(model 5, weapon 2) in the supplied SLPS-25384. The descriptive names
in include/game_player.h are transposed. Keep the original numeric
indices for saves, costumes, attacks, audio and scripted episode casts.

## Kurenai knuckle equipment (2026-12-30)

tenchu-kurenai-decomp 8ba3a03 src/character/{player_initialize,
player_item_pickup,item_use_dispatch,attack}.c and src/item/
{knuckle,knuckle_initialize}.c. The three equip paths set status bit
0x100. At weapon update the resident pack supplies table entry 3,
model archive 77, parent mode 0 on bones 5 and 7. The second attachment
rotates by pi on Y, independent of the current main weapon.
The first update mounts the pair. Display follows the owner outside
cutscenes and stops when the owner retires.

## Kurenai startup card check (2026-12-30)

`src/process/startup.c`, `src/save/{load_menu,menu_requests,message_display}.c`
and `include/memory_card_menu.h` in tenchu-kurenai-decomp 8ba3a03 govern
the scene 10 check, card status polling and messages before the company
logo. Japanese SLPS-25384 supplies the nine MEMCARDJ.BIN sheets. PC
campaigns use a named native file. A missing file is an empty slot, an
inaccessible path is unavailable and data damage is reported on load.
Continuing after a skipped slot suspends automatic writes until an
explicit successful operation. PS2 card formatting, cluster allocation
and physical card I/O timing have no direct native counterpart.

## Kurenai sight inspection (2026-12-30)

tenchu-kurenai-decomp 8ba3a03 src/character/{enemy_visibility,
attachment_eyes,warp_checks}.c and src/math/{direction,vu_vector}.c
define the target pose, posture, angular limits, range, body overlap
and visibility tests. The native co-op check queries both players
without touching flags or distances. The F1 preview samples eye-level
and vertical arcs and uses the nearest blocking BOH face for display.
Gameplay retains the original BOH_EyesCheck search and target schedule.

## Kurenai framebuffer effects (2026-12-30)

tenchu-kurenai-decomp 8ba3a03 src/display/effects.c, src/system/frame.c,
src/graphics/{blur,blur_zoom,framebuffer_texture,sprite_strips}.c and
src/cutscene/system_commands.c set the buffer choice, blend terms and
order. Track the previous image per layout before desktop overlays,
using consecutive simulation ticks. A missing frame, changed view,
resize or scene load uses the current scene as the first input.
PS2 interlaced field persistence and framebuffer reads of previous UI
are outside this presentation model. The supplied system tracks use
77 blur and 66 stage reset commands, with no 0x60 commands.

## Kurenai local co-op sound banks (2026-12-30)

The local co-op extension keeps both player sample banks active using
the IOP’s `glbAcTbl1P` and `glbAcTbl2P` address ranges from
`include/iop/effect_play.h` and `src/iop/{effect_timer,timed_play}.c`.
Both actors use their own 30-entry volume and pitch parameter slice
following `src/sound/game_voice.c`. The original Japanese game chooses
one active hero. The partner's voice routing and checkpoint support are
native extensions. Disc fixtures compare the rendered waveform for the
same actor in either slot and restore both queued and playing samples.

The same sequence callback and src/particle/{create_bone,create_bone_task,
animation_end,animation_special}.c control opcodes 31, 35, 36 and 45.
Opcode 31 takes the life of both effects from the sequence and refreshes
the spline every tick and the sparks at material rollover. Opcode 45
spawns a single flash and eight streaks at the captured bone. The disc
fixture checks motion 83 for selector 0 and 87 for selector 6.

## Kurenai concealment particles, object loops and flashes (2026-12-30)

Used `src/character/{pl00_concealment,player_clash_effect,enemy_clash_player,
enemy_damage_crash,item_use_substitution,item_use_magic}.c`, and the
`src/particle/{create_hit,create_hit_task,animation_delay,animation_end,
animation_position,animation_special,task_update,task_reset}.c` callbacks.
All six visible cyclone layers update a shared position and velocity.
Sound 18 follows `src/sound/{spatial_requests,spatial_initialize,
spatial_update,spatial_control,game_voice}.c`, reserving one voice for
the lifetime of the first 254 layer. The additive plates retain original
creation, hold and fade ordering across multiple concurrent tasks.

## Kurenai gameplay depth blur (2026-12-30)

tenchu-kurenai-decomp 8ba3a03 src/camera/{depth,view}.c computes the
near and far thresholds with the stage depth scale and gameplay lens.
src/display/effects.c and src/graphics/{defocus,sprite_strips}.c specify
band order, offsets and alpha. The GPU draws a snapshot for each shifted
sprite, clipped to its viewport. Reads within the same sprite do not
emulate GS framebuffer feedback.

## Kurenai game-over effects (2026-12-30)

tenchu-kurenai-decomp 8ba3a03 src/game/{continue,continue_draw}.c
create stage effect 39 at step 102 and stop it on exit. src/particle/
{create_stage,animation_delay,animation_end,animation_special,
draw_billboard_rotated,draw_normal_rotated,task_render}.c define the
paired 130 and 102 recipes, 26-frame stagger, local Khaos stream and
the fixed lens for both quads. src/camera/{setup,clip}.c replace the
initial clip rectangle used by these effects. The particles use display
list 0, before the slot 100 game-over sheet on display list 1.

## Kurenai practice options (2026-12-30)

These optional rules build on Tenchu Native's Experiment controls. Kurenai
applies them to its existing native damage, guard sight and activation,
inventory and results code. The item list uses Japanese SLPS-25384 menu
and inventory tables, as for F7. Compared tenchu-kurenai-decomp
8ba3a03 src/character/{enemy_initialize,item_use_dispatch}.c,
src/menu/item_select_carry.c and src/item/map_remap.c. Keeping edited
stacks separate from the campaign rack is specific to the native port.

## Kurenai stealth cloth (2026-12-30)

Ayame's wall ability follows `src/character/{player_attachment,status_time,
sequence_events}.c`, `src/particle/{stealth_cloth,stealth_cloth_calc,
stealth_cloth_task,stealth_cloth_draw}.c`, `src/animal/movement.c`,
`src/math/{interpolation,vu_projection}.c` and `src/model/list_display.c`.
The owner slots, 9×9 cloth, post-release timer and four-slot clip test
stay on the portable side. The PC host emits the subtractive strip triangles
immediately before the model group's shadow pass.

## Kurenai cutscene focus (2026-12-30)

The original layer order, depth tests and reduced image dimensions follow
tenchu-kurenai-decomp 8ba3a03 src/cutscene/{focus,focus_draw,system_commands,
time_scale}.c, src/graphics/depth_state.c, src/display/effects.c and
RotTransPersfw1w in src/math/vu_projection.c. Use two depth comparisons
instead of overwriting the scene alpha channel. Both layers use level 0
on the supplied disc. No 0x84 motion was found in the story tracks, so
a synthetic command fixture covers linear and sine movement and teardown.

## Kurenai character sequence particles (2026-12-30)

Followed `src/character/{sequence_events,pl01_hide_run}.c`,
`src/game/selection.c` and `src/particle/{create_hit,create_bone_task,
create_bone_burst,animation_position,animation_end,animation_special,
animation_delay}.c` from the Japanese Kurenai source. The six directional
blood layers use CreateBoneEffect2, separate from flash effect 59. Dash
trails and body particles retain their actor's equipped costume on co-op
characters. Japanese motion fixtures check the texture tint and alpha on
both protagonists' sidesteps and the paired strike sound and burst layers.

## Kurenai practice seeds (2026-12-30)

The optional mode reuses Tenchu Native's seeded documents, independent
random streams, tour shuffle, F7 editor and RFD practice pattern. Its
restrictions are native port choices. Checked the Japanese SLPS-25384
character, placement, route, item map and menu tables through the existing
asset readers. Compared tenchu-kurenai-decomp 8ba3a03
src/character/{enemy_initialize,enemy_patrol_setup,item_use_dispatch}.c,
src/game/{costume,battle_control,episode_events}.c,
src/menu/item_select_carry.c and src/item/{create_map,map_remap}.c.
The normal mission task code consumes the selected profiles, loadout and
pickup records. No disc assets are included.

## Kurenai sequence masks and controller vibration (2026-12-30)

Used `src/character/{sequence_events,enemy_option_task,effect_lifetime,
player_ceiling_action,player_fall,enemy_damage_helpers}.c`, the signed
fields of `include/enemy_utilities.h` and `src/task/{lifecycle,dispatch}.c`
for temporary model parts, player checks and feedback. Motor timing and
the menu preview follow `src/pad/{vibration,update}.c` and
`src/menu/option_config.c`. The cutscene system track and return to play
follow `src/cutscene/{system_commands,read_stage_sound}.c`. The native
co-op extension routes the second actor's requests to its own controller.
Fixtures cover signed part masks, superseded motor values and the warning
ticks in Ayame's ceiling motion.

## Kurenai pointer tools (2026-12-30)

Follow the shared F1 picking flow. Derive a ray from the active projector
and letterboxed viewport for each camera. Terrain and BOH use the camera
line test without reporting a grid exit as a hit. Character picks use
the signed, offset cylinders from Character::write_contact and the
current pose. Model height is a negative Y displacement from the base.

## Kurenai actor tools (2026-12-30)

The port’s optional offline tools reuse Player::warp, Enemy::warp and
the original enemy reset request. Repositioning follows the checkpoint,
cutscene and cooperative placement code cited below. Ground snap uses
the player-hit-point floor mask (0x20000) with the loaded height bank.
Defeat enters action 0x20, as in the source grab release. Actor death,
enemy counters and objective checks still run in the game tasks. No
runtime input injection or changes to the original action dispatcher.

## Kurenai follow camera (2026-12-30)

The optional F1 view reuses Tenchu Native’s navigation::Orbit and
debug::inspection::Scene. It scales the Kurenai stage to millimetres and
casts the existing camera::follow::line probes, including the BOH masks
and ground grid exit. Actor orientation follows the same negative-Z
convention as math::between. The game camera continues to tick normally.

## Kurenai X-ray callbacks (2026-12-30)

The eight layouts reachable from `createXrayDisp` follow
`src/character/{xray,xray_base,xray_draw,xray_layers,xray_layers_draw,
xray_motion,xray_motion_second}.c` including mask order, atlas transforms,
per-phase motion and cue timing. Call sites follow
`src/character/{em06_top,player_stealth_bonus,sequence_events}.c`. Host
rendering uses slot 7 of the active disc GTEX bank. Isolated tests cover
the legacy type fallback, all eight lifetimes, sound cues, delayed layer,
mask and release. Disc tests exercise the pause through actual motion data.

## Kurenai stage emitters (2026-12-30)

tenchu-kurenai-decomp 8ba3a03 include/{stage_resources,stage_effects}.h
and src/stage/{effect_resources,effect_types}.c locate effect groups in
the SSP lights section. Map the authoring IDs using STGEffectTypeIDTbl
at 0x344e60 in the Japanese executable, retaining group flags and block
visibility. Read the positions directly from the supplied disc.

src/stage/{task,create_callbacks,light_callbacks,light_flicker,
light_torch_entry}.c, src/tutorial/create.c and src/cutscene/select_display.c
create the light banks after SSP setup, refresh anchors in candidate order
and hide whole bundles outside the stage visibility mask. Preserve the
stage 01 lamp bank's 64-entry capacity and the overlapping light IDs in
its final vectors. The two load-time initializers take their timer samples
before the first active player task in the native resident-resource path.

src/particle/{create_stage,create_stage_task,task_initialize,task_set,
task_update,task_render,animation_position,animation_end,animation_special,
visibility_cycle,direction_data}.c define layer duplication, dynamic slot
indices, ripple origins, per-recipe wind, visibility, cycle timers and
renewal. Maps 00 through 07 have independent setup draw counts, including
the hidden slots. Changes to these draws affect the shared camera and
combat RNG. The disc fixtures check those interactions and the stage 01
light ID overlap.

## Kurenai foot contacts and water splashes (2026-12-30)

tenchu-kurenai-decomp 8ba3a03 src/character/{sequence_events,sequence_foot,
ground_attribute}.c dispatch motion command 12 against the previous model
distance from src/model/skin_{request,draw}.c. src/particle/{ground_effect,
create_hit,create_hit_task,create_bone_task}.c select regional dust, fixed
water planes, splash and owner-relative bone effects. The random-picture
exclusions and drifting surface normals come from task_initialize.c and
animation_{position,end,special}.c. The focused disc test reuses Ayame's
movement clip with controlled ground attributes and camera distances.

## Kurenai Ranbu and stealth particles (2026-12-30)

The SLPS-25384 reader obtains layer IDs, timers, atlas variants, enemy groups
and X-ray base records from the original executable. Ported
`src/character/{ranbu,ranbu_setup,ranbu_motion,ranbu_draw,xray,stealth_cut,
player_stealth_bonus,sequence_events}.c` and the throw callback for
Rin’s throw-receiver cut. Rendering uses the source NTSC scale from
`src/camera/setup.c`, angle normalization and polar rotation.
Indicator, flash and Ranbu particles follow `src/particle/{create_environment,
create_cutscene_simple,task_create,task_initialize,task_update,task_render,
animation_delay,animation_end,animation_special,draw_billboard_rotated}.c`
with the shared 2D projection and particle sampler. Tests cover source
double-kill sequences, the 30-tick portrait, UV swaps and cue timing.

## Kurenai F1 inspection overlays (2026-12-30)

Reused Tenchu Native’s debug::inspection scene and debug::overlay line
builder, converting the renderer’s reversed GS depth for line clipping.
Live shapes come from combat::Hit and Strike, including active slots.
Stage faces are read from the runtime BOH groups. Height-map triangle
edges use the active GroundBank selected by Ground::quad, following
tenchu-kurenai-decomp 8ba3a03 src/stage/event_blocks.c and the ground,
collision and patrol sources cited below. Route lines connect commands 5
and 11 from each guard’s active route, with height from the stage grid.
These are optional diagnostic views and do not alter the simulation.

## Kurenai ambient animals (2026-12-30)

The Japanese executable supplies animal_tbl, animal_set_tbl, np12_mot,
np04_mot and np07_mot. The game reads placements, escape positions and
routes through these symbols, with rigs, skins and extra motions from
ARC/CHARA.BIN. The task logic follows the read-only tenchu-kurenai-decomp
8ba3a03 src/animal, include/animal_motion.h and src/game/system.c.
Task creation order and pause handling follow src/task/lifecycle.c and
dispatch.c. The height probe and model requests use src/collision/
background_contact_query.inl, src/stage/shade_query.c, src/motion/game.c
and src/model/skin_{bind,initialize,request}.c. Cat calls enter the guard
noise list and the moving sounds follow src/sound/spatial_requests.c.
These animals are separate from combat enemies. Tests use direct mission
state fixtures.

## Kurenai corpse drops and weapon pickups (2026-12-30)

tenchu-kurenai-decomp 8ba3a03 src/character/{item_drop,enemy_death_loop,
item_acquire,player_item_pickup}.c allocate successive inventory drops
and a separate pickup body for the corpse weapon. src/item/{create,
initialize,definitions,drop_move,drop_rest,drop_weapon,scroll}.c supply
the stored-category redirects, mode-five handoff, scroll effect and
expiry. The weapon task keeps its source through the player's pickup
animation. Its hit cylinder and the ordinary item tasks share the
ItemHitChange phase from src/item/manager_services.c.

## Kurenai screen effects (2026-12-30)

Based on tenchu-kurenai-decomp 8ba3a03 src/display/effects.c and
src/graphics/{negate,blur_zoom}.c. Mode 1 samples a 3 by 1.5 pixel
inset after the negative, before the screen trim and fade. WGPU uses a
temporary color target for the active view to avoid reading a render
attachment being written. This does not model GS feedback within the
sprite. Negative/zoom RGB, split-view isolation and late overlay order
are checked through readback.

## Kurenai stealth pauses and sword effects (2026-12-30)

The priority order and active groups follow `src/task/{dispatch,lifecycle}.c`
and task creation in `src/{game,stage,hud,camera,character,item,survival}`.
Used `src/character/{pause,stealth_pause,stealth_presentation,player_negate,
player_stealth_bonus,player_stealth_event,sequence_events,stealth_cut,
stealth_plate,stealth_cut_sprite}.c`, `src/math/rotation.c` and
`src/menu/sprite.c` for the death cue, pause acquisition and release,
negative and zoom blur controls, command dispatch, RNG, timed cues, sprite
coordinates and held-button skip. The negative and blur framebuffer
operations remain at the host boundary. A Japanese disc fixture snapshots
a hit-induced pause, then compares timeout and held-button release.

## Kurenai kaiden HUD (2026-12-30)

Compared tenchu-kurenai-decomp 8ba3a03 src/character/player_item_pickup.c,
src/minimap/draw.c, src/tutorial/{control,game}.c and src/particle/
{create_cutscene_simple,task_create,task_initialize,task_set,task_update,
task_render,animation_setup,animation_position,animation_repeat,
animation_special,animation_delay,draw_billboard,draw_normal_velocity,
draw_value}.c. Reused the verified executable’s eff_param and eff_tex_param
recipes 297–300, existing tick RNG and sound dispatch. The counter and
its parallel flashes use the fixed 450-unit lens and 512 by 224 output.
Co-op maintains the displayed count and lifetime separately for each player.

## Kurenai food impacts (2026-12-30)

tenchu-kurenai-decomp 8ba3a03 src/item/{definitions,held,egg,target_move,
drop_rest}.c and src/model/{legacy_select,legacy_object}.c map both egg
codes to EggStay on bounce, drop, deflection, knockdown and landing.
The broken model in bank 78 waits on the same availability flag as the
hive. Food retains its separate held orientation and ordinary movement.

## Kurenai status effects (2026-12-30)

tenchu-kurenai-decomp 8ba3a03 src/particle/{create_hit,create_hit_task,
task_data,task_set,task_update,task_render}.c and animation_{delay,
position,end,special}.c define seven delayed pulse pairs, plus five
bone pairs for the three power-up combinations and Hitoha. The position
offset rotates by bone zero while its origin follows the selected bone.
src/character/{options,poison}.c supply the end predicates. Poison smoke
restarts on bone eleven. A repeating recipe with a sampled life of zero
still draws once before register three decrements and reinitializes.

## Kurenai map, objectives and search (2026-12-30)

Ported the priority 25000 task in tenchu-kurenai-decomp 8ba3a03
src/minimap/{task,control,create,draw,area_alpha,enemy_search,item_search,
position,goal,background}.c and src/stage/{minimap_callbacks,player_queries}.c.
The event block, height and mission step choose a background and goals.
The cursor and radar use the preceding transform, as in the source.
Marker distances use GetDistance2 in src/math/vu_vector.c, cursor yaw
uses src/math/rotation.c and ring motion uses the shared k2sinf table.
The source has a single player. Native co-op runs a separate task per
local view, sharing the stage and roster. Both tasks are checkpointed.

## Kurenai technique names and player textures (2026-12-30)

Used the same Kurenai decomp revision and disc as the save work below.
The hero and episode page directories follow `src/scene/episode{,_tables}.c`
and the indexed K2Tx reader. The registered upload slot and GS page can
have the same number. Split screen retains a second plaque and Ranbu atlas.
Ported sequence command 30, segmented reveal, skipped rows, signed alpha
thresholds, held-button skip and 12.4 vertex and UV coordinates from
`src/character/{sequence_events,pad_mapping}.c` and
`src/menu/work_name{,_sprite}.c`. Trim, completion flash and HSync writes
follow `src/character/{player_stealth_check,player_stealth_event,player_clash_effect}.c`
and `src/graphics/screen_cover.c`. The host owns framebuffer effects.

## Kurenai fireworks (2026-12-30)

tenchu-kurenai-decomp 8ba3a03 src/item/fireworks.c and
src/particle/fireworks{,_tasks,_display,_streak}.c set the rising flare,
smoke delays, two bursts capped at 100 sparks each, crossing textured
strips and flat cap. The ten-frame tails retain different first-half
color interpolation from their heads. src/math/{vu_projection,vu_vector,
interpolation}.c supply the projection and packed-color conventions.
When the launch flare is clipped, the EE reads uninitialized light color
from the stack. This case omits the light pending a retail capture.

## Kurenai map layout reader (2026-12-30)

Read the verified executable’s minimap_tbl at 0x3d0780, pointed-to
14-byte piece arrays and pcursor at 0x3d0a40. Field types and fixed UVs
come from tenchu-kurenai-decomp 8ba3a03 include/minimap.h and
src/minimap/{layout_data,create,background,position}.c. Texture slots
are resolved against each episode’s GTEX.BIN upload list.

## Kurenai burning actors and ambient interpolation (2026-12-30)

tenchu-kurenai-decomp 8ba3a03 src/particle/{create_hit,burning_call,
burning_create,burning_manager,burning_update,burning_pause,burning_draw}.c
sets a ten-body limit and refreshes the same actor on repeated ignition.
Eleven bones each carry six flames. Only the first bright flame consumes
a bone displacement. The root tests the episode planes from
src/particle/ground_effect.c to shorten the remaining lifetime in water.
src/model/{skin_initialize,skin_draw}.c and src/math/interpolation.c
apply the burn tint to ambient color only, with a 0.2 blend during play
and direct assignment during scenes. The model retains this color across
display ticks. Weapons continue using their separate material.

## Kurenai two-player rooms (2026-12-30)

This optional mode reuses Tenchu Native’s confirmed-input sessions, relay
and local co-op. Each participant opens a temporary campaign at the same
story episode, layout and difficulty. Player one controls pause and story
choices. The guest applies the lead device’s live timer reads in order
at the same game calls. See read-only tenchu-kurenai-decomp 8ba3a03
src/math/random.c and src/system/{ee_initialize,frame}.c for the COUNT
register reads, HSync mode and frame reset. The host uses native elapsed
time, which does not reproduce EE instruction timing. Only pending ticks
survive for retransmission. Both clients compare checkpoint hashes with
common graphics metadata and keep their own visual settings. Tests use
local WebSocket peers, including loss, jitter, a restart and returning
to two distinct offline games.

## Kurenai manual save and load dialogs (2026-12-29)

Used tenchu-kurenai-decomp 8ba3a03 src/menu/{option_state,option_pages}.c,
src/save/{menu_requests,save_menu,load_menu,message_requests,message_display,
message_positions}.c, include/memory_card_menu.h and scene/menu_loaders.c.
Read the 41 message records at SLPS-25384 address 0x2c1300 and the nine
MEMCARDJ.BIN texture entries at 0x2b7d10. Portable options wait on the card
task for the choice, retry and result displays. The host answers directory
checks, reads and writes for the active native campaign. Damaged files are
preserved. Native slots do not emulate formatting, physical card removal
or sector transfer delays. Network sessions use separate in-memory slots
which neither read the local campaign nor stamp local time.

## Kurenai bomb explosion (2026-12-29)

tenchu-kurenai-decomp 8ba3a03 src/item/bomb.c, src/particle/create_hit.c
and src/particle/explosion_{call,create}.c keep the item position live
for four launch ticks. include/explosion_effects.h and the remaining
src/particle/explosion_*.c routines define nine tasks, fixed lifetime
slots, light flash, spark-shadow copies and alternating smoke and flame
draws. The flare-line vectors use both the initial translation and the
transformed input of src/math/rotation.c. A bomb from episode 0 consumes
698 timer reads in explosion callbacks, including the final zero-count
shadow callback, independent of presentation cadence.

## Kurenai desktop state slots and timeline (2026-12-29)

The PC host wraps each portable world and audio checkpoint in a campaign
record, including both PS2 pad histories, the current save, loadout, pause
state, timed result and visual settings. Uses the existing Tenchu Native
savestate envelope and history recorder. The desktop timeline, file
dialogs and restore/branch controls are shared with Return from Darkness.
The history retains up to 60 updates per second for the Japanese Kurenai
executable. Import always enters an isolated practice session. Timer 0
samples on future live ticks remain host measurements.

## Kurenai active world and mixer snapshots (2026-12-29)

The native checkpoint format uses tenchu-assets::checkpoint::Capture
and the existing PC recorder, following tenchu-rfd::checkpoint. Restore
reuses a World loaded from the same SLPS-25384 stage and layout, including
static motion banks, cutscene program, model directories and placement
tables. Store the collision changes to group bit 0x10 and door face bit
0x1000000, then bind partial item loads, object fragments and active
sound voices to their original data. The mixer reopens stream offsets
and voice banks on the user's disc. The ISO fixtures compare six native
sessions after rewind and resumed ticks and compare mixed PCM. These
are local state consistency checks. No retail timing trace was used.

## Kurenai live score and elapsed time (2026-12-29)

Used tenchu-kurenai-decomp 8ba3a03 src/pad/{read,state,cheats,cheat_data}.c,
src/score/timing.c, src/game/{control,direct,continue}.c and
src/font/debug_{initialize,text,glyph}.c. The second pad toggles the
display in the pause menu. PadRead samples total and HSync counter 2
before the game tasks. Recalculating the score includes an active
detection. The two 8-pixel lines use the ASCII cells of the first Japanese
font page and draw even when the regular HUD is hidden.

## Kurenai timed round control and in-place retries (2026-12-29)

Ported the priority-150 callbacks in tenchu-kurenai-decomp 8ba3a03
src/boss_practice/control.c and src/survival/{stage_control,boss_control,
state,enemies,boss_models,items}.c. The separate priority-7000 title and
loss task follows src/survival/{product_task,product_title,result}.c.
Target attachment, recovery, lock, warp, items and battle checkpoints use
src/character/{enemy_body_effect,item_use_support,options,input_checks,
start_warp}.c, src/item/manager.c and src/game/battle_control.c.
Retries retain the world, camera, scenery and random streams, retire the
old roster and recreate the appropriate placements. Sound and model
resources are resident, so disc transfer and BGM device waits do not
consume emulated ticks. Player and enemy readiness, title presentation,
event camera and death waits run through the ordinary world scheduler.

## Kurenai particle lights (2026-12-29)

tenchu-kurenai-decomp 8ba3a03 src/system/frame.c and src/lighting/{setup,
nearest_model}.c reset the transient lights before task execution and
include up to 18 effect lights after the static candidates, preserving the
extra accepted request beyond 17. src/particle/{animation_end,task_update,
animation_special}.c sets light colors and radii during initialization,
before the play delay, or after the first active particle moves. Keep the
per-tick order for both camera views and omit these lights during pause.

## Kurenai shadow buffer (2026-12-29)

tenchu-kurenai-decomp 8ba3a03 src/model/{list_display,shadow_display}.c
inserts shadowListDiaplay after cloth at group 4. The host draws projected
triangles against the preceding scene depth with GEQUAL (TEST 0x5001b).
src/graphics/{accumulation_texture,framebuffer_write,triangles}.c supplies
the accumulation target and primitive formats. An R8Unorm target tracks
the signed intensity changes with ALPHA 0x48 and 0x42. Clearing the PSMCT16S
alpha bit and sampling with TEXA 0x8030 yields transparent black at zero or
48/128 black elsewhere. Composite before late scenery and overlays.

## Kurenai session and audio checkpoints (2026-12-29)

Use Tenchu Native's tenchu-assets::checkpoint::Capture interface, the
record order in tenchu-rfd/src/checkpoint.rs and the PC rewind recorder.
Keep game options, inventory, pause state, pad history, score counters
and RNG as portable serde values. Reconstruct music and effect data from
SLPS-25384 using the bank and block rules credited under Kurenai voice
and music tasks. Each DMA half records its own origin because resuming
after a pause can reset playback within a partially consumed buffer.
The audio fixture compares output after loading a fresh mixer and after
rewinding an existing mixer while voices, fades and music are active.

## Kurenai character shadow geometry (2026-12-29)

tenchu-kurenai-decomp 8ba3a03 include/{model_file,model_shadow,
model_shadow_helpers}.h and src/model/shadow_{control,request,volume,
front,faces}.c describe the shadow meshes in CHARA.BIN, the three group
3 requests and the order of their signed caps and edges. The fallback
fan uses 17 of 18 rim samples. src/math/{shadow_matrix,vu_projection}.c
and SHADOW_CALC in src/vu/resident.vsm define the directional projection,
Y limit and screen rounding. Request gates and height come from
src/character/player_main.c and src/cutscene/character_playback.c.

## Kurenai Playhouse (2026-12-29)

The gallery's in-engine scenes follow tenchu-kurenai-decomp 8ba3a03
src/cutscene/{select_control,select_loading,select_display,museum_read,
museum_control,read_sound,read_stage_sound,character_commands,system_commands}.c.
Use the first row with the requested unlock in SLPS-25384 CSelEpisodeTbl
at 0x34d7d0. CSelEpiPlayer at 0x34e030 agrees with Hero::for_episode for
episodes 0–17. Read gallery scenery sets through their bank lists. Use
the episode 7/8 scene 6 list for Episode08Sel01_2Tbl and the special
episode 16/17 visibility masks during the fourth indexed scene. Museum
playback shares the director, actors and display updates. Loading is
synchronous and the release counter does not model disc or BGM latency.

## Kurenai Extras, gallery and rankings (2026-12-29)

Used tenchu-kurenai-decomp 8ba3a03 src/menu/extras_*.c,
src/scene/{menu_loaders,menu_texture_tables}.c, src/graphics/
{sprite_texture,sprite_offset}.c and src/game/menu.c. Read SLPS-25384
sprite records at 0x36cf50..0x36d6b4 and the EXTRA.BIN directories at
0x2b89c0, 0x2b8b00, 0x2b8d10, 0x2b8f20 and 0x2b92c0. The two ability
index tables also supply the RESULTS.BIN explanation and voice number.
The portable task handles menu transitions, timed fades and scrolls,
scores across all layouts, costume changes and the per-page unlock and
view flags. Page sets are resident while viewing a category. The host
receives movie, cutscene and save requests and resumes the same menu
after each.

## Kurenai hit, muzzle and throwable effects (2026-12-29)

tenchu-kurenai-decomp 8ba3a03 src/particle/{create_hit,animation_delay,
animation_position,animation_end,animation_special,task_update}.c supplies
the gunshot layers, initial velocity, smoke spacing, flash, incense and
weapon sparks. The three firecracker groups start at the call site in
src/item/firecracker.c with signed arithmetic from src/math/random.c and
independent src/math/effect_random.c states. Disguise callbacks use the
two actor smoke requests. Framebuffer distortion and burning use separate
display routines and are outside these particle primitives.

## Kurenai tutorial process (2026-12-29)

The desktop campaign dispatch, return paths and save flag follow
tenchu-kurenai-decomp 8ba3a03 src/process/tutorial.c and hero selection
in src/game/direct.c. Clear hit effects at the lesson transitions in
src/tutorial/{control,game,lesson_combat}.c with the same pool operation
as Boss Practice. The desktop host checks the held L1 flag on dispatch,
without waiting for PS2 setup and I/O frames.

## Kurenai training stage (2026-12-29)

Translated tenchu-kurenai-decomp 8ba3a03 src/tutorial/{create,resources,
control,menu,display,explanation,game,line_task,lesson_*,area_data}.c,
src/survival/enemies.c, src/particle/{momiji,momiji_draw}.c,
src/character/{options,input_checks,enemy_noise_tutorial}.c,
src/hud/cockpit.c and src/item/manager.c. The SLPS-25384 TUTORIAL_TEX
directory selects seven common graphics and eight lesson directories in
ARC/EXTRA.BIN. Read these textures from the player's disc when entering
episode 32. Keep one submission tick and one completion tick per lesson
texture during the explanation, without modelling optical drive delays.
The stage controller uses the same residency, player warp, hit lists,
inventory, enemy tasks, sound and save data as regular play. Disc fixtures
exercise selector navigation, replacement enemies, projectile contacts,
noise duration, completion rewards and repeat visits. Retail frame timing,
visual matching remain to be checked.

## Kurenai hit spray and ground marks (2026-12-29)

tenchu-kurenai-decomp 8ba3a03 src/particle/{create_hit,kill_blood,wall_blood,
ground_effect}.c gates blood at system restriction four and reserves the
next eight wall slots and rolling pool indices. Droplets use bone 20,
the floor or BOH surface normal and the random picture from
src/particle/animation_{position,delay,end,special}.c. Enemy streak selection
precedes damage sounds per src/character/effect_lifetime.c and the character
damage callbacks. These effects update independently of the PC redraw rate.

## Kurenai menu preview compositing (2026-12-29)

The renderer reads Preview and menu backdrop batches from the PC-independent
game and asset crates. In the supplied tenchu-kurenai-decomp 8ba3a03,
menu/player_select.c submits the sky centered on the eye, then the roof,
character and projected light at (10, -4200, 5000). graphics/depth_state.c
and graphics/textured_primitives.c show that make_ZZset(1,0) tests without
writing Z, and the sprite inherits the first corner's Z. Drawing that
sprite in the ordinary 2D layer obscured the selected actor. The depth-tested
effect path and an occlusion regression cover this case.

## Kurenai three-dimensional menu scenes (2026-12-29)

Used tenchu-kurenai-decomp 8ba3a03 src/menu/{player_select,
result_kaiden,result_kaiden_data,result_monzen,result_monzen_data}.c,
src/scene/{character_menus,character_tables}.c, src/game/direct.c,
src/model/{skin_initialize,skin_request,skin_draw,skin_lighting}.c,
src/motion/select.c, src/camera/clip.c and src/lighting/vu_model3.c.
Load the PLSEL.BIN and RESULTS.BIN backgrounds with the same PS2 MDL
reader as stage scenery. Use the original character slots, held result
motions, camera FOV conversion, fixed three-light assignments and
ambient interpolation. Skin attachments advance during updates, including
their random draws. The host composites the backdrop batches, posed
models and overlays. GS blur feedback and additional lens flare and torch
sprites remain separate.

## Kurenai projectile particles (2026-12-29)

tenchu-kurenai-decomp 8ba3a03 src/particle/create_{item,item_task,hit_simple,
hit_task}.c connects item and ground contacts to particle recipes. Attachment
3 mirrors the item in the display handler and checks src/item/lifecycle.c
Item_AttacheEffectKillCheck during init and playback. Special restarts,
trails and damping follow src/particle/animation_{end,repeat,special}.c and
task_{initialize,set,update}.c. The sixteen slots cap counts above sixteen.

## Kurenai round transitions, pause and prompts (2026-12-29)

The supplied tenchu-kurenai-decomp 8ba3a03 files boss_practice/control.c,
survival/{product_task,product_title,product_material,stage_control,
boss_control,result}.c and process/{boss_practice,survival}.c are the
references for the title and defeat animations, control handoff, event
camera choice, ranking and save boundary. The host draws the disc's two
extra texture pages over the round and reuses the native stage for the
result. Retry currently reloads the world and retains the random stream.
The original clears specific tasks in place. Its intermediate resource
loading delays and exact retry state are still under review.

The PC window routes Start, lost-controller events, Japanese glyph pages,
loading and game-over sheets through the native pause and message tasks.
Desktop frame stepping and defocus are separate host controls.

## Kurenai pause, mission text and subtitles (2026-12-29)

Used tenchu-kurenai-decomp 8ba3a03 src/system/{frame,pause,loading_*}.c,
src/pause/{actions,control,display,episode_text,menu_data,selection,texture}.c,
src/game/{continue,continue_draw,enemy_count,episode_events}.c,
src/graphics/{fade_control,fade_draw,sprite_texture}.c and
src/sound/effect_control.c. The Japanese controls retain the one-tick
resume request, menu repeat and first-port disconnect behavior. The
soft-reset test counts nominal updates and uses the available story and
stage read flags. EE-specific audio queue failures and hardware timer
differences need capture comparison. The loading indicator observes stage
read flags at the start of each update.

Used src/scene/{episode,episode_tables}.c, src/texture/{info,mapping}.c,
src/font/{debug_initialize,kanji_*,mission_text,wrappers}.c and
src/cutscene/{initialize_playback,playback,screen_draw,system_commands}.c.
The 22 JSTR font pages for SLPS-25384 use 4-bit linear indices in separate
GS nibble lanes. Pause and loading sprites are permanent K2Tx buffers at
0x313ef0 and 0x2c36f0. Text uses the Japanese glyph indices directly with
NTSC coordinate truncation. The subtitle list updates only on display
ticks of the scene system task, including a skip that clears both lines.

## Kurenai movie process transitions (2026-12-29)

The company logos, opening, next-episode previews, narration and staff
roll use the supplied tenchu-kurenai-decomp 8ba3a03 process/movie.c,
movie_data.c, narration.c, interludes.c, game.c and result.c plus
menu/next_time.c and episode/staff_roll.c. Movie rectangles use
movie/display.c and movie/playback.c. The host suspends other processes
and mixes the decoded stream in place of ordinary game sound. Device
read and GS delays remain unmodeled. F6 and the game switcher can enter
the title directly.

## Kurenai animated particle draws (2026-12-29)

tenchu-kurenai-decomp 8ba3a03 src/particle/task_{render,update}.c draws
active particles before motion on each logic tick. The pose is retained
for redraws and split views. Geometry and blend rules use include/effect_render.h,
src/particle/draw_{billboard*,normal*,line,ground*,basic,triangle}.c
and src/math/{line_width,effect_spline,spline_sampling}.c. The strips
repeat their endpoint controls and sample before incrementing the parameter.
Framebuffer, distortion and special overlays are separate effects.

## Kurenai rope, moving shadows and arrow explosion (2026-12-29)

Projected items follow tenchu-kurenai-decomp 8ba3a03
src/item/{grappling_hook_draw,rope_packets,rope_projectile,
rope_projectile_draw,rope_projectile_move,kumihimo_draw,shadow_manager,
shadow_position,shadow_draw}.c and include/item_rope_draw.h.
Flares use src/particle/arrow_{pause,fire_draw,smoke_draw,spark_draw}.c.
The PC renderer passes the projected 12.4 coordinates and GS depth to
line-list and textured quad draws. GTEX pages 3 to 5 are supplied by
the scene loader. The arrow spark uses crossed endpoint widths and the
item shadow keeps the slope adjustments across the 24-entry queue.

## Kurenai desktop tools (2026-12-29)

The F1 pages, campaign file selection, keyboard and gamepad bindings,
diagnostic export, visual comparison, screenshots and camera controls
reuse the PC implementations in settings, controls, debug/inspection and
window/darkness. They are native port features. Camera conversion uses the
PS2 field height and vertical scale in tenchu-kurenai/src/projection.rs.
The free view is a drawing override. It leaves the original view used by
movement, AI and scene visibility alone.

Item detachment and stuck-projectile position updates use mode zero of
src/motion/bone_queries.c as in src/item/{detach_position,arrow_attachment,
haze_guruma_attachment,koma_attachment}.c. SLPS-25384 stores motRotMatrix
at 0x2b1770. Bones outside 0, 1 and 4 through 7 apply this extra rotation
before multiplying by the item's offset.

## Kurenai movie streams (2026-12-29)

Used tenchu-kurenai-decomp 8ba3a03 src/movie/{catalog,playback,lifecycle,
stream,display,audio}.c, include/{movie,movie_stream}.h and
src/process/{movie,narration}.c. The SLPS-25384 movie_n table at 0x2c1820
selects 50 files across 56 entries. PCM uses the same 256-sample channel
stripes as the game streams. Decode program packs from the supplied disc,
buffer two pictures and prime the 0x6000-byte audio transfer before display.
Each picture takes two nominal 60 Hz fields. Decode and read-ahead run
synchronously, so DMA timing, threading and skip latency can differ on EE.

The portable video decoder follows [ITU-T H.262 (02/2000)](https://www.itu.int/rec/dologin_pub.asp?id=T-REC-H.262-200002-S%21%21PDF-E&lang=e&type=items)
clauses 6 and 7 and Annex B. It reuses the MDEC scan and AC data in
tenchu-assets, credited under data/mdec, for the shared run-level codes.
The supported subset is the frame-coded 4:2:0 video on this disc.
Validation used the flake's FFmpeg offline on sampled pictures. IDCT
rounding and color conversion still need comparison to IPU output.
Images retain both fields at encoded resolution for host presentation.

## Kurenai optional mode selectors (2026-12-29)

Used tenchu-kurenai-decomp 8ba3a03 src/{boss_practice,survival}/
menu{,_draw,_numbers,_mist}.c, src/scene/{menu_loaders,
menu_texture_tables}.c, src/game/menu.c, src/graphics/{sprite_texture,
sprite_offset}.c and src/process/title.c. Load the Japanese EXTRA.BIN
pages and SLPS-25384 sprite tables for costumes, opponents, labels and
records. Reopen at the retained player, level and opponent while
preserving the survival selector's difficulty reset, unlock checks,
blink order, input priority and two distinct stamp distances.

## Kurenai item models (2026-12-29)

The item submissions follow tenchu-kurenai-decomp 8ba3a03
src/item/{initialize,display_request,visibility,held,shuriken,arrow,
haze_guruma,haze_guruma_fan,beehive,bee,bee_setup,colored_rice}.c,
src/character/player_swim_neutral.c and src/model/legacy_matrix.c.
SLPS-25384 maps item categories through 0x357540 and the weapon table
at 0x34ff80. Three categories use 0x2774 as a weapon index past the
38 definitions, so the decoder reads the corresponding executable word.
TgKP slot 78 model 102 is absent even though the item table names it.
Colors use the 128-unit modulation scale of mcoldef at 0x2b1030.

## Kurenai round scheduling (2026-12-29)

Used tenchu-kurenai-decomp 8ba3a03 src/game/{direct,battle_control}.c,
src/boss_practice/control.c, src/survival/{stage_control,boss_control,
boss_models}.c, src/stage/player_control.c and src/character/start_warp.c.
For the two optional modes, start the round with resident data and
dispatch active play at game control priority. Hold map control until
actors are ready, save the ordered boss checkpoints and warp the player
between encounters. Preserve the third boss's restore check targeting
the second weapon.

## Kurenai timed round scoring (2026-12-29)

Used tenchu-kurenai-decomp 8ba3a03 src/boss_practice/control.c,
src/survival/{state,score,items,enemies,stage_control,boss_control,
boss_models,result,result_draw,product_material,digits,hud}.c,
src/character/{enemy_lifecycle,hit_entry,enemy_death}.c,
src/game/battle_control.c and src/scene/{episode,episode_tables}.c.
Read the wave limits, boss groups, score tables, HUD and ranking
sprites from SLPS-25384 and ARC/EXTRA.BIN. Preserve hit consumption,
death and retirement ordering, spawn RNG draws, the secret boss time
threshold, six-frame practice records and score caps through ranking
and retry selection. Round control here covers active play. Intro
and finish transitions, loss prompts and streamed boss changes are
separate.

## Kurenai split-screen host (2026-12-29)

Split-screen is a Tenchu Native extension. SLPS-25384 has one story
player. The PC adapter uses Tenchu Native's existing physical port
assignment and bindings to send independent PS2 samples to the two
actors. Each 4:3 viewport uses that player's sector, camera, visible
chunks and cockpit against the shared world. Story scenes use the
lead camera and a single viewport. Menu audio and the World mixer use
the same sound dispatch for live play and the fixed-count render probe.

## Optional Kurenai two-player missions (2026-12-29)

SLPS-25384 has a single call to CreatePlayer (0x182ba0) in gameDirectGame
and a single call site for PlayerHitEntry (0x1c00e0), using slot zero.
See tenchu-kurenai-decomp 8ba3a03 include/game_flow.h,
src/game/direct.c and src/character/hit_entry.c. Two playable characters
are a native extension. The player selection and shared-world approach
follows tenchu-core/src/game/coop.rs, tenchu-core/src/tenchu2/world/coop.rs
and the separated-player cases in tenchu-rfd/src/runtime/coop/.
The campaign lead owns the story, warps and continue decisions. The
other hero has a separate camera, HUD, inventory, contacts and motion.
Both use the same enemy slots, item manager, stage geometry, score and
random stream. The co-op disc fixtures exercise separate rooms with
one enemy update order, shared door collision, scene handoff and pause.

## Kurenai ambient, positional and scene sounds (2026-12-29)

Translated tenchu-kurenai-decomp 8ba3a03 src/sound/events_* and spatial_*,
src/math/{scalar,distance}.c, src/game/{system,direct,starting_settings}.c,
src/item/{manager,loop_sound}.c, src/items/select_control.c,
src/stage/{background_stream,warp_complete}.c and
src/cutscene/{read_sound,read_stage_sound,system_commands,character_commands,
final_setup}.c. The four SeEvent channels use the executable's original
candidate order, including the early terminator before emitter 42 in stage
zero. System and cast requests preserve the source order. The later spatial
sound update records the request order and position before an object can
move or leave the world. CUTMAN follows the bank checks and music
controller state. Disc reads remain synchronous.

## Kurenai campaign host (2026-12-29)

The PC process sequence follows tenchu-kurenai-decomp 8ba3a03
src/process/{game,result,selection,narration,interludes,save}.c,
src/game/selection.c, src/menu/player_select.c and src/pad/read.c.
Menus and result pages own PS2 scene textures, use the same fixed field
coordinates and GS blending as the HUD, and switch art after updates.
Host storage stands in for the active memory card, with writes disabled
for direct mission starts. The shared 48 kHz output consumes a block per
logic tick. The standalone movies, staff roll, tutorial, gallery, practice
and the selector and rank backgrounds need additional tasks.

## Kurenai results UI (2026-12-29)

Used tenchu-kurenai-decomp 8ba3a03 src/menu/result_{sprite,text,text_data,
font,font_data,buttons,arrows,kaiden,monzen,normal,letters,rank_draw,
item_data,item_draw,item_sprites}.c, ability_{background,explanation,
mist,numbers,results_control,results_draw,sprite_data}.c,
src/graphics/sprite_offset.c and src/particle/momiji{,_draw}.c. Resolve
the sprite sheets, glyphs, labels and item artwork from SLPS-25384 and
ARC/{GTEX,RESULTS}.BIN. The score summary, scrolling detail, rank,
item awards and ability pages use portable screen quads. The slanted
text wipe clips the corners on the CPU. Character and stage geometry
for the highest and lowest ranks, framebuffer feedback and per-pixel
GS destination-alpha tests remain outside this pass.

## Kurenai stage actor and flame hits (2026-12-29)

The episode 16 informant, moving flame and canal tasks follow
tenchu-kurenai-decomp 8ba3a03 src/stage/{beniya_spy,beniya_spy_setup,
hit_setup,torch_hit,light_flicker,light_extra_hits,light_torch_entry,
drowned_body,drowned_body_drift}.c and src/character/simple_warp.c.
SLPS-25384 provides four starts at 0x3551c0 and three extra flame
positions at 0x346040. The informant uses model 40 motion 12 and repeats
motion 13 of bank 68 twice after a hit. Only one cylinder visits the
positions from the current frame's active torch lights.

## Kurenai initial setup and selectors (2026-12-29)

Ported tenchu-kurenai-decomp 8ba3a03 src/process/{title,option,
selection,narration}.c, src/menu/option_*.c, mission_select_*.c,
player_select*.c, item_select_{data,main,draw,title,pause,background,
wave,sprites,create}.c, sprite{,_scroll}.c, src/graphics/sprite.c and
src/texture/animation.c. Read sprite descriptors, cursor grids, mission
map positions, item coordinates and texture addresses from SLPS-25384.
Player select reads the clips and camera from ARC/PLSEL.BIN and uses the
character rigs. Draw stock with the item-select camera and previous-frame
cursor position. Artwork and sound banks are assumed resident at each
screen handoff. Scrolling strip parity uses the selector's local tick.
Player-select background scenery, cutscene effect rendering in the
selectors and hardware memory-card dialogs remain separate.

## Kurenai voice and music tasks (2026-12-29)

Translated tenchu-kurenai-decomp 8ba3a03 src/system/frame.c,
src/sound/{game_bgm,background_control,game_voice,game_queue,game_volume,
voice_status,game_initialize,resource_load}.c and src/iop/{effect_lifecycle,
effect_timer,effect_control,timed_control,timed_play,voice_commands,voice,
stream}.c. Reused the approach from tenchu-audio voice.rs and envelope.rs
for fractional sample interpolation and the fixed 000f/1fc0 ADSR. The host
mix uses linear interpolation, immediate key-off and no SPU2 reverb. It
does not model bus contention, lost RPCs or disc retries. Initial effect
parameters follow the zero-initialized glbStreoFlag. Timed volume changes
can still pan these voices. The IOP ring runs on nominal DMA completion
times independently of how the host submits audio buffers.

## Kurenai sound data (2026-12-29)

Translated tenchu-kurenai-decomp 8ba3a03 src/process/startup.c,
src/sound/{resource_load,game_state}.c, src/iop/{files_threads,stream}.c
and include/iop/stream.h. The Japanese executable supplies KVB and
exchange table selectors plus the embedded IOP archive offsets and
lengths. The native SPU ADPCM decoder in tenchu-assets preserves the
loop markers. Stereo block transfers read 256 signed samples per
channel in alternating left and right stripes, checked against channel
continuity on the supplied disc. No samples or stream data are bundled.

## Kurenai object and character task order (2026-12-29)

The combined nominal update follows tenchu-kurenai-decomp 8ba3a03
src/stage/display.c, src/model/{list_display,skin_request}.c and
src/scene/character_list.c. Wind samples, lanterns, water clocks and
clothing advance with the game tasks independently of frame submission.
The PC prop pass uses the resulting stage poses and drawing flags.
Animation clocks alone do not yet render the accumulated surfaces.

## Kurenai stage wind (2026-12-29)

The stage wind task uses tenchu-kurenai-decomp 8ba3a03
src/stage/{wind_create,wind_data,wind_parameters,wind_task,wind_blast,
wind_query,regional_wind,display}.c. The three SLPS-25384 wind tables at
0x351230, 0x3513b0 and 0x351490 have 19, 11 and 7 identical rows.
Selector 39 reads the following data. Its zero interval and negative
horizontal limit can affect the initial gust before the stage 7 region
callback. Map procedure slot 5 selects the two regional callbacks at
0x17b940 and 0x231330. The eight blast slots share the existing item
explosion events.

## Kurenai moving stage objects (2026-12-29)

Kurenai's independent prop tasks use tenchu-kurenai-decomp 8ba3a03
src/stage/{create_callbacks,display,background_prop_setup,background_props,
animated_prop_setup,animated_props,door_setup,door,door_trigger,door_motion,
rotating_wall_setup,rotating_wall,pitfall_setup,pitfall,episode_marker_setup,
episode_marker,break_object_setup,break_object,break_fragment}.c and
src/character/rotate.c. The moving groups and cylinder checks follow
src/collision/{background_archive_control,hit_queries}.c. Door tests use the
SLPS-25384 BOH faces and event grid at the first stage 3 sliding door.
They check that collision remains solid while peeking and returns before
the panels finish closing. Other disc fixtures exercise the wall camera,
pitfall, marker and shared fragment fade countdown.

## Kurenai animated backgrounds (2026-12-29)

Used tenchu-kurenai-decomp 8ba3a03 src/stage/background_stream.c,
src/model/background_{animation,initialize,display,texture_animation,
water,water_parameters}.c and src/menu/result_monzen.c. Visibility
drives the two scroll modes, pattern tile updates and randomized
frame-water lines. The water pass still draws random samples while
paused. All 66 animated models on the Japanese disc have a single
texture. The output preserves GS pixel endpoints for offscreen
accumulation. Hosts supply the framebuffer copy, alpha mask and
composition passes independently of the simulation clock.

## Kurenai desktop gameplay and cockpit (2026-12-29)

Host the portable mission in tenchu-pc using the GameClock, input and
wgpu conventions of window/darkness.rs, its view and controls.rs from
Tenchu Native b483a3ee. Use 60 Hz game ticks. See tenchu-kurenai-decomp
8ba3a03 src/system/{ee_initialize,frame}.c for Timer 0 mode 0x83 and
the count reset. On the PC the callback samples elapsed host scanline
periods within each tick. Actual EE counts need a source trace.
Use the HUD, sky projection, display and scene texture references below
for the overlay passes. See the later sky accumulation and presentation
alpha changes above.
Quick launch reads the campaign profile and uses its controls
without writing new progress back to the profile.

## Kurenai cockpit and carried items (2026-12-29)

Used tenchu-kurenai-decomp 8ba3a03 src/hud/{cockpit,numbers,number_data,
player_life_*,enemy_life_*,sensor_*,lockon_*}.c, src/items/{display_data,
list_draw,pickup_draw,full_message,select_*,cursor_*}.c and
src/character/{item_reticle,enemy_damage_helpers,damage_work}.c. Read
SLPS-25384 digit and item UVs and the lock-on bone offset. Common GTEX
pages supply the HUD images, with page zero restored from slot 9.

Preserve priority 12 fire seeing the preceding sensor status, Japanese
alert glyphs, per-hit life trails, score timing while hidden and item
cursor delay. The shrinking-item comparison uses a six-bit index against
a full item ID, and pickup X accumulates across sprites. The original
full inventory message leaves Z and flags uninitialized. The overlay
uses ordinary alpha blending for it. A retired slot can no longer
supply a placement number for that field's queue. PS2 clipping and
blended output need comparison against gameplay captures.

## Kurenai secondary skeletons and cloth (2026-12-29)

Source tenchu-kurenai-decomp 8ba3a03 src/model/{skin_bind,skin_draw,
attachment_type,attachment_parameters,attachment_lifecycle,
attachment_initialize,attachment_matrices,attachment_physics,
attachment_packet}.c, src/motion/{initialize,update_requests,
select_offset}.c, src/math/{axis_rotation,interpolation,vu_vector}.c
and src/cloth/{data,initialize,step,reset,packet,display}.c. Read the
attachment coefficients from the executable and the KCLo strips from
TgMD. Reuse motion hierarchy resolution, including the root translation
quirk. Host ticks supply the wind and Timer 0 samples. Repeated drawing
does not consume RNG. Camera clipping and submission order are decided
by the caller.

## Kurenai expression and hand animation (2026-12-29)

Port tenchu-kurenai-decomp 8ba3a03 src/shape/{resources,control,
animation,prepare,blend_packet,scripts}.c, src/character/{options,
sequence_events}.c, src/cutscene/{character_commands,voice_mouth}.c and
src/model/{skin_draw,list_display}.c. Read the executable eye and mouth
script arrays. On nominal game ticks preserve the post-decrement waits
and count the second pass for special materials. Only the closest LOD
mixes the XYZ components of both streams. The second LOD chooses the
target strictly above one half. The renderer leaves the clocks untouched.

## Kurenai sky and landscape (2026-12-29)

Used tenchu-kurenai-decomp 8ba3a03 src/stage/sky_{patterns,parameters,
grid,canopy,vectors,color,control,texture,render,landscape}.c,
src/math/{rotation,trig_fraction,vu_projection}.c and include/ps2_hud.h.
Read the Japanese settings and two ST04 ranges. Recreate the subdivided
canopy and the nine-ring dome, including color rounding, the separate
trig implementations and per-strip direction and ClipAll tests. Sky
geometry includes the rotation and height before projection. Host
matrix rounding and the original preliminary dome volume check have
no GS comparison yet. Scroll layers reference GTEX slot 0. The setting
for episode 38 selects a panorama despite lacking a slot 1 upload.

## Kurenai menu textures and title (2026-12-29)

Used tenchu-kurenai-decomp 8ba3a03 src/scene/{menu_loaders,texture_stream,
texture_memory,menu_texture_tables,character_menus,result,paths}.c and
src/title/{request,control,menu,menu_draw,menu_art,background,
background_art,petals,blood,particle_motion,petal_draw,blood_draw}.c.
Resolve the K2Tx directories from SLPS-25384 and load GTEX, OPTION,
PLSEL, MISSSEL, ISEL and RESULTS from the mounted disc. Retain individual
images for the extra texture slots. Read title placement data and strip
speeds from the executable. The portable menu advances strip movement,
blends, five-row alpha interpolation, Start behavior and timeout
independently of drawing. Sound requests assume resident banks and a
playing title track on the tick after its start request. Screen-space
overlay quads retain the projected corners of the perspective strips.

## Kurenai post-mission results (2026-12-29)

Ported tenchu-kurenai-decomp 8ba3a03 src/game/direct.c,
src/menu/result_{main,kaiden,monzen,normal,contents,letters,rank_draw,
item_rewards,item_draw,record}.c and src/menu/ability_results_control.c.
Read the reward lists, stage bonuses, scroll values, threshold and voice
tables from SLPS-25384 and the three camera sequences from ARC/RESULTS.BIN.
Unlock abilities during counting. Commit stock after the reward fade and
points after the destination fade. Stage records use the chosen route and
the displayed time. The task order follows src/task/{dispatch,lifecycle}.c.

Shared random draws come from the mist, 64 letter tasks, Monzen sun
and torches, the item lottery and 60 leaves. Used src/particle/{momiji,
momiji_draw,create_stage,create_stage_task,task_initialize,task_set,
task_update,animation_setup,animation_position,animation_size,
animation_special}.c with the existing effect recipes and particle sampler.
A diagnostic timer that never permits a new slot returns an error after
65536 rejected draws. Timing assumes resident scenes and sound banks.
Model, sprite and sound output and particle visibility culling are separate.

## Kurenai scene rendering and offscreen capture (2026-12-29)

Use tenchu-kurenai-decomp 8ba3a03 src/stage/display.c for visibility and
light timing, src/game/direct.c and src/graphics/{fog_game,fade_draw}.c
for the screen state, and the VU model, GS material and geometry references
below. The PC renderer converts the signed 512 by 224 field about (2048,
2048) to reversed depth, reuses tenchu-pc capture readback, and draws
resident scene batches and animated skins with wgpu. Alpha-failed character
texels can write RGB with depth writes disabled. This first pass shades
per vertex and computes fog from interpolated depth. Separate post-effects,
stage material animation and per-actor cutscene lighting are incomplete.
The render command uses a fixed Timer 0 sample of 7 for repeatable stills.

## Kurenai overlay records and texture alpha (2026-12-29)

Used tenchu-kurenai-decomp 8ba3a03 include/{draw_primitives,scene}.h,
src/scene/texture_memory.c and src/texture/alpha.c. Reuse the PS2
K2Tx PSMT8 reader and apply the five Japanese scene palette modes.
Extra2 uses the scene loader's black tint after integer averaging.
UI records retain GS modulation, blend registers and strip ordering.

## Kurenai stage and scene models (2026-12-29)

Read the SSP model directory and episode CMDL archives with layouts from
tenchu-kurenai-decomp 8ba3a03 include/{cutscene_prop,model_legacy}.h,
src/stage/ground_read.c, src/scene/{episode,episode_tables}.c,
src/cutscene/{object_archive,prop_lifecycle,prop_transform}.c,
src/motion/bone_queries.c, src/model/{legacy_initialize,legacy_matrix,
legacy_mapping,legacy_draw}.c and src/vu/legacy.vsm. VU programs 6 and 9
use baked floating point RGB, 72 and 63 input slots respectively. Trust
the VIF stream and object count for KMDv. Episode 19/20 object zero has
300 at offset eight but submits 1,200 triangles.

## Kurenai SSP lighting, shades and fog (2026-12-29)

Used tenchu-kurenai-decomp 8ba3a03 src/stage/{material_maps,shade_query,
shade_regions,shade_side,shade_height,light_resources,light_search,
light_flicker}.c, src/lighting/{state,presets,stage,setup,darkness,nearest,
nearest_model,vu_model3}.c, src/graphics/fog_*.c and depth_to_alpha.c.
Read the two SSP materials, light groups, shade cells, per-episode camera
color indices and the SLPS-25384 preset tables. Preserve the overlapping
shade count at the first region's flags, including adjacent 0xffffffff
sentinels. Their arithmetic on a host FPU has no VU comparison yet.
Area filtering retains the displaced candidate's distance. Flicker is
per slot with caller-supplied random draws, and fog changes use 60 ticks
of repeated addition. All ten lightSetTable records have empty darkness
lists. The gameplay darkness query is independent of shade and carries
its quadrant match between volumes. The renderer is responsible for
ambient interpolation and mapping scene, effect and moving lights.

## Kurenai stage object placement (2026-12-29)

Use tenchu-kurenai-decomp 8ba3a03 include/stage_{objects,door,break}.h
and src/stage/{create_callbacks,prop_placements,animated_prop_setup,
background_prop_setup,door_setup,rotating_wall_setup,pitfall_setup,
hit_setup,episode_marker,break_object_setup}.c to select the executable
tables. Preserve callback order, branches by episode and the distinction
between movement groups and breakable object IDs. The caller owns game
mode exclusions, collision binding and task state.

## Kurenai story scenes in the game task list (2026-12-29)

Schedule the player and resident cast around CUTMAN, game control, the
map manager and camera tasks using tenchu-kurenai-decomp 8ba3a03.
See the references below for the individual scene and game routines.
Story and All Missions load the episode program and apply the saved
costumes. Use the camera projection selected by the current scene for
effects. Disc loads are synchronous and sound requests are still cues.

## Kurenai item selection (2026-12-29)

Ported the menu controls and supply changes from tenchu-kurenai-decomp
8ba3a03 src/menu/item_select_{create,main,cursor,carry,background,pause,
title}.c. The cursor starts on cell 31 and reads both six-frame histories
when the five-count delay expires. Preserve the two wrap searches, carry
limits, ordering of directional input and Start, and Timer 0 draws for
the title and 16 strips regardless of rendering. The menu accepts the
source's command flags directly. PadRead returns none of these flags to
the menu in this revision, so entry of cheat codes remains separate.
Scene loads assume resident data. Sprite and model rendering are separate.

## Kurenai streaming and story warps (2026-12-29)

Translated tenchu-kurenai-decomp 8ba3a03 src/stage/{display,basic,
background_stream,dynamic_loading,load_queue,warp_request,warp_complete,
event_callbacks,event_stage03,event_stage07,rotating_wall}.c and
src/character/player_crawl_helpers.c. Resident file reads have no device
latency. Directory entries still initialize one at a time and a redundant
read takes the original skip branch. The paused display callback supplies
event zero as in SLPS-25384 at 0x173130. Dynamic-load pause recovery in
ordinary play requires verification. Stage gimmicks, door locks and
landscape changes are exposed separately from the model loader.

## Kurenai campaign and rack (2026-12-29)

Used tenchu-kurenai-decomp 8ba3a03 src/title/menu.c, src/process/
{narration,movie_data,selection,save}.c, src/game/{selection,costume}.c,
src/episode/staff_roll.c, src/tutorial/{control,game}.c, src/menu/
{mission_select_init,mission_select_main,extras_create,extras_unlock,
extras_gallery,extras_movie,extras_selectors,extras_cutscene,extras_costume,
option_completion,result_record,result_main,item_select_create,
item_select_carry,item_select_main,item_select_data}.c and src/items/rack.c.
The 12 story missions group alternate episodes and use the assigned hero
on layout 0. Survival requires difficulty 1 or 2. The bonus movie checks
every hero and layout of all 18 episodes at any difficulty. Completion
uses 429 checks. Time records use displayed tenths converted back to ticks.
The menu borrows from a working copy of the active character's rack.

Read the verified executable's completion items at 0x36ce90, 0x36cec0
and 0x36cee0, boss gallery at 0x36d6c0, movie and cutscene codes at
0x36d6e0 and 0x36d720, and item limits, movement and cells at
0x3e1050, 0x3e1130, 0x3e11d0, 0x3e1270 and 0x3e1310. No game data
is added to the source tree.

## Kurenai skinned meshes and legacy models (2026-12-29)

Ported tenchu-kurenai-decomp 8ba3a03 src/model/{file_mapping,data_mapping,
texture_mapping,legacy_mapping,legacy_draw,skin_draw,skin_request,
skin_visibility_parameters,skin_lod,vu1_program,vu1_matrix_initialize,
attachment_matrices,attachment_packet,skin_pass_packets}.c, src/texture/
{alpha,tex0_palette,upload_auto}.c, src/character/weapon_modelled.c and
src/vu/{skin,legacy}.vsm. Read the Japanese ARC/CHARA.BIN directly. Reuse
the existing RFD K2Tx decoder for each mapped CLUT. In episodes 16 and
17, src/cutscene/character_commands.c opcode 0x62 selects the second
CLUT in slot 12 at scene 2, cut 2, frame 1114. Only the first CLUT
undergoes alpha preparation. The transfer reads both. Slot 61's third
palette reads into adjacent file data. Six weighted batches upload an
extra unused pair. Preserve both weights for positions, including the
twelve nonunit sums, and use the first bone alone for normals.

The draw interface exports source-world geometry, normals, UVs and
material state. Legacy objects take the owning task's matrix. At this
point the shape packets use target zero and the attached skeletons use
their initialized local transforms. Shape clocks, cloth, attachment
dynamics, the weapon highlight and the host lighting pass are separate.

## Kurenai scenery and stage textures (2026-12-29)

Used tenchu-kurenai-decomp 8ba3a03 src/stage/{display,background_display,
background_stream,beniya_spy}.c, src/model/{list_insert,background_initialize,
background_display}.c and src/vu/background.vsm. The supplied SMP models
use the same DMA, VIF, GIF and indexed texture layout as the existing
tenchu-assets darkness::stages::area decoder. An independent disc walk
verified Q=1 and ADC control 0 or 2048, all strip and texture counts,
and both PRIM modes. Keep consecutive triangle order and the GS blend
equation separate from the model sort group. The host Image alpha
conversion saturates above 128, including 27 source textures that use
such values.

The shared and episode GTEX.BIN tables follow src/scene/{episode,
episode_tables,texture_memory,menu_texture_tables}.c and src/texture/alpha.c.
Use the existing K2Tx 8-bit decoder and preserve the Normal and Keep
alpha modes. Loading screens, player equipment and EXTRA.BIN are separate.

## Kurenai background residency (2026-12-29)

Used tenchu-kurenai-decomp 8ba3a03 include/stage.h and
src/stage/{initialize,background_read,background_stream,background_memory,
dynamic_loading}.c. Read each SMP directory from the supplied Japanese
disc. A load skips the entire operation if its bank already holds the
requested block. Otherwise it clears explicit model slots and installs
all entries in file order. Preserve file identity for the two variants
of stage 07 block 12. The logical load is synchronous and independent
of geometry and texture decoding.

## Kurenai background load tables (2026-12-29)

Translated stage initialization and model streaming data from
tenchu-kurenai-decomp 8ba3a03 include/stage{,_events}.h,
src/stage/{initialize,event_data,background_stream,dynamic_loading}.c
and src/tutorial/area_data.c. Uses the verified SLPS-25384 program's
first LOAD segment size (0x364200 bytes at 0x100000, memory size
0x576f00), including zero-fill for four STGxxDlCHECK_TBL objects beyond
the initialized data. Reads load lists and evictions by symbol size.
The arena selectors with firstDynamic 255 retain references to unused
story lists with files absent in the arena archive.

## Kurenai scene cast and actor commands (2026-12-29)

Adapted tenchu-kurenai-decomp 8ba3a03 src/cutscene/{startup,
create_character,character_lifecycle,character_playback,character_commands,
player_init,player,prop_definitions,prop_lifecycle,prop_transform}.c,
src/character/player_main.c, src/game/{checkpoints,starting_settings}.c and
src/motion/{select,select_offset}.c. StgCutMdlIDGetTbl (0x34a9c0) and
StgItemDefProcTbl (0x34a970) are read from SLPS-25384. Only the character
tasks requested in each cast are run. The fixed and attached props use
owned state, so the duplicate clear of slot zero after marking both props
dead leaves no dereferenceable retired handle. Motion selection and hold
run on skeletal data, independent of skin display. Shape, stage effect
and voice commands are queued, not yet presented.

## Kurenai story scene playback (2026-12-29)

Ported the Japanese system track, skip and chaining decisions, camera,
captions, lighting and screen state, curtain motion, resume and judgment
from tenchu-kurenai-decomp 8ba3a03 src/cutscene/{initialize_playback,
playback,system_commands,camera_playback,camera_frame,lighting,curtain,
read_stage_sound,final_setup}.c. Fade modes use src/graphics/fade_control.c
and fade_wrappers.c. Stage clear timing follows src/game/{direct,
starting_settings}.c and src/system/hsync.c with nominal ticks. The PC
disc test covers the ordinary clock and both skip mechanisms, using
explicit stage-ready signals at the four reachable wait sites per pass.
Streaming latency, rendering and actual audio playback are separate.

## Kurenai cutscene tracks (2026-12-29)

Used tenchu-kurenai-decomp 8ba3a03 src/cutscene/{initial_pointer,
system_commands,character_commands,camera_playback,character_playback}.c.
Read the 0x98 waits as absolute frames. Decode inline CAMv samples and
KMTv clips with the existing motion reader. The final-cut 0x88 path
does not consume the color word. In story indices 16 and 17, scene 3
cut 0, track 9 wakes at 202 during a 580-tick cut. The interpreter
skips three 0xffffffff words and consumes adjacent track 10's hide and
ambient commands before its wait at 582. Bound this read to the cut.

## Kurenai scene selectors and launch checks (2026-12-29)

Used tenchu-kurenai-decomp 8ba3a03 src/stage/{episode_gates,
create_callbacks,event_blocks}.c, src/game/starting_settings.c and
src/cutscene/{create,startup,resources,play_start,player_status,lifecycle,
read_sound}.c. Initial mode keeps the preloaded scene index. Later
mode 1 stores the selected index before testing the player's readiness.
Preserve the block-specific default cases, event mask priorities,
precaution reset, wait flags, map controls and fade. Resource transitions
currently assume resident data and report music IDs.

## Kurenai story archive and subtitles (2026-12-29)

Used tenchu-kurenai-decomp 8ba3a03 include/cutscene.h, src/cutscene/
{resource_tables,resources,title_resources,startup,initialize_playback,
initial_pointer}.c and the matching disc. Use the executable's
StgCutDefTbl at 0x34a590 and CutLangTitleTbl at 0x349c60. Read the
Japanese C00SNE.BIN and T00TD.TCD ranges by episode, preserving model
order, the per-cut base after the 32-byte EVDv header, sixteen relative
track pointers and unsigned glyph indices through the 0xffff sentinel.
The six variant scenes without caption groups are valid.

## Kurenai pursuit event (2026-12-29)

Used tenchu-kurenai-decomp 8ba3a03 src/game/{episode_events,continue_draw}.c,
src/task/{dispatch,lifecycle,system}.c, src/camera/event_*.c and the
task creation sites for the player, enemy master, enemies, hit manager,
weapons and items. Episode 4 can suspend ordinary tasks in the middle
of a tick. The pursuit target and camera use event group 0x80 with
event number 1. The target stays in that group through its warp, then
returns to the ordinary schedule. Retain the warning pulse and the
literal post-fight step 10 versus cleanup case 19.

## Kurenai elimination and three-boss episodes (2026-12-29)

Used tenchu-kurenai-decomp 8ba3a03 src/game/{episode_events,enemy_count}.c,
src/hud/cockpit.c and src/character/{start_warp,enemy_master_flags}.c.
The enemy count uses the initial difficulty mask and waits separately for
zero health and completed death actions. Retain the indicator countdown,
including its pause differences. Episode 13 suspends every guard after the
first three slots. Both endings release those guards and deactivate boss
checkpoints. Preserve case 6's fallthrough after writing step 100.

## Kurenai story battles and mode timer (2026-12-29)

Used tenchu-kurenai-decomp 8ba3a03 src/game/{control,control_task,
battle_control,checkpoints,episode_data,episode_control,episode_events}.c,
src/character/{cutscene_control,warp_checks,enemy_body_effect,
enemy_checks}.c and src/survival/state.c. Search model resources in slot
order. Preserve setup fallthrough, checkpoint masks, first activation
effects and the saved battle step. Episode 16 tests life before timeout
on the last tick. The optional second encounter and the final two
routes use their own judgment values. Music and effect requests are
outputs for presentation. Boss status is mission state pending save I/O.

## Kurenai branching routes and boss checkpoints (2026-12-29)

Used tenchu-kurenai-decomp 8ba3a03 src/episode/progression.c,
src/score/counters.c, src/game/{control,battle_control,continue}.c and
src/character/{warp,enemy_checks,enemy_utility_state}.c. Results latch
the next episode from the live roster, detection record, inventory and
death flags. Apply pending enemy checkpoint restores before master and
enemy updates. Battle restores set life to 0.1 first so the warp uses the
actor definition's starting life. The nonbattle branch leaves live enemy
health alone.

## Kurenai technique and event camera tasks (2026-12-29)

Adapted tenchu-kurenai-decomp 8ba3a03 src/camera/{tech,event}_*.c,
include/{tech,event}_camera.h, src/character/{player_camera,
player_camera_requests,bs04_event,player_stealth_event}.c and
src/math/trig_fraction.c. Read TC.BIN and EC.BIN on the user's disc.
A single priority 11000 script can be replaced by either kind of shot.
Preserve the shared random draw even for a single candidate, the retry
order after a blocked start or end, the deferred position on fallback,
the fourth orbit lane, the last-frame wait and the separate action
watch and fade in the player controller. The camera reads live models
after character and weapon updates. Missing actor references are checked.

## Kurenai lock-on selection and gauge (2026-12-29)

Used tenchu-kurenai-decomp 8ba3a03 src/character/{player_main,target,
target_checks,target_angle,target_turn,player_run,player_swim_lock}.c
and src/hud/lockon_task.c. Scan the ordered hit list after commands.
A target at 600 units passes the distance check but cannot replace the
sector minimum. An acquired lock is valid through 900. Priority 11
samples the previous tick's published target and holds the last health
through the 32-step fade. The gauge draw pass remains separate.

## Kurenai camera quakes (2026-12-29)

Used tenchu-kurenai-decomp 8ba3a03 src/camera/{player_quake,view}.c,
src/math/axis_rotation.c, src/character/sequence_events.c cases 18 and
50, src/item/{arrow,bomb,mechanical_mouse}.c and src/particle/create_hit.c.
A nearby request overwrites the existing shake at the point of creation.
The fourth argument after the position is horizontal chance. Retain
negative amplitudes near the cutoff, the calls with a random limit of one,
the roll countdown and the priority 12000 update before the player view.
World supplies the camera eye. Standalone missions without an active
camera omit the task.

## Kurenai player camera (2026-12-29)

Adapted tenchu-kurenai-decomp 8ba3a03 src/character/player_camera*.c,
src/camera/player_{initialize,lifecycle,main,collision,vectors,spider_shake}.c,
include/player_view_camera.h, src/math/rotation.c and
src/stage/ground_line.c. Resolve both heroes' presets, 39 mode entries,
13 direct aim limits, stick curves and anchors from SLPS-25384
0x351520 through 0x352337, checked against player_presets.c and the ELF
symbol sizes. The 10900 controller uses remapped buttons. The 12000 view
uses the raw axis levels. Preserve the distinct stored and clipped eye,
the extra 0x23 mask in direct mode and zoom-dependent sensitivity.
A failed ground query leaves an attribute byte unspecified and shake
direction can be read before initialization. Both start at zero here.
Script and quake cameras and indoor area selection remain separate.

## Kurenai gameplay task order (2026-12-29)

World starts at gameDirectGame step 12 with resident resources. Used
tenchu-kurenai-decomp 8ba3a03 src/game/{direct,system,starting_settings,
control_task}.c, src/character/{player_initialize,enemy_creation,
enemy_initialize,semimaru_task,weapon_create,item_use_arrow}.c,
src/task/{dispatch,lifecycle}.c, src/collision/hit_task.c,
src/stage/display.c, src/item/{bee_setup,manager,kumihimo}.c and
src/system/frame.c. Priority ties use reverse creation order for the
9100 tasks including actors in their two initialization phases.
Weapons sample models after the actors, the 9101 bow check and 9150
bee houses. The frame counter advances once per tick, including pause.
This integrates the implemented gameplay tasks. The caller still supplies
view, projection and Timer 0 samples. Stage scripts, other modes and
transition loading are separate work.

## Kurenai enemy floor and wall probes (2026-12-29)

Used tenchu-kurenai-decomp 8ba3a03 src/character/{movement_main,
collision_normal,collision_floor_dispatch,collision_enemy_floor,
ground_wall_dispatch,ground_enemy_move,ground_deep_water,offset_partner}.c,
include/enemy_character.h and src/stage/ground_vertex_query.c.
Stationary floor refresh uses the placement number and total count.
The enemy line query can see 50 units past the collision radius. Only
the nearer hits adjust movement. The two water probes share a stack
attribute. A failed second lookup retains the first result. An initial
miss uses Character.edge_attribute_fallback (zero until verified).

## Kurenai arrow explosions (2026-12-29)

Adapted tenchu-kurenai-decomp 8ba3a03 include/arrow_explosion.h,
src/particle/{create_hit,create_hit_simple,arrow_create,arrow_fire,
arrow_smoke,arrow_spark}.c and src/task/lifecycle.c. Fire arrow impacts
and BS04's command 38 slot 4 share the four tasks. Smoke runs after
sparks and both fire layers. The timer reads happen independently of
visibility. Particle drawing remains separate.

## Kurenai BS04 ground fire (2026-12-29)

Adapted effect 167 from tenchu-kurenai-decomp 8ba3a03
src/particle/{create_hit,create_bone_task,animation_position,
animation_delay,animation_special,animation_repeat,animation_end,
task_set,task_render,task_update,register}.c. Each 239 or 240 task
owns a separate category 10126 cylinder. Use the first particle's
visibility to gate the random choice from the full recipe count,
after updating particle zero and before advancing the others.

## Kurenai boss sequence particles and sand hit (2026-12-29)

Used tenchu-kurenai-decomp 8ba3a03 src/character/sequence_events.c,
effect_hit_projectile*.c, src/motion/bone_queries.c, include/effect_task.h
and src/particle/{create_hit,create_bone_task,task_set,task_update,
task_render,animation_delay,animation_position,animation_end,
animation_repeat,animation_special}.c. Command 38 selects boss effects
157, 164 and 166 here. The second 227 task owns category 10125.
The countdown aliases the bone number, so delayed particle setup
resolves the root for an index above 29. The floor layers at priority
20000 initialize before tasks at 23000. Visibility uses game projection.

## Kurenai shared action routing (2026-12-29)

Checked the SLPS-25384 nonzero action pointers for 44 distinct
non-player definitions against tenchu-kurenai-decomp 8ba3a03
src/character/{action_tables,bs07_charge,player_jump_select,
player_jump_wall,player_swim_normal,enemy_damage_swim}.c. Slot 59
hex uses Bs07_Ikaku for definition 9. The common water jump slots
use the player parameter rows, even on a non-player table. Pointer
presence alone does not show an AI route to the action or guarantee
a clip on each model.

## Kurenai BS05 bowgun (2026-12-29)

Used tenchu-kurenai-decomp 8ba3a03 src/character/{action_tables,
boss_attacks,boss_special,bs05_bowgun}.c, src/item/{bowgun,
spread_bowgun,spread_projectiles,held,enemy_weapons,definitions,
target_move}.c and include/spread_flight.h. The back step latches
the next attack from the second boss's life. Straight and aimed
bolts check that threshold again when registered. Falling bolts
target the primary player after the upward timer expires. Children
enter the ordinary task list one per tick and keep separate IDs.

## Kurenai BS02 attacks (2026-12-29)

Used the user's tenchu-kurenai-decomp 8ba3a03 src/character/{action_tables,
bs02_attacks,bs02_gun_direction,boss_attacks,enemy_look_target,weapon}.c,
src/item/{machine_gun,machine_gun_flight,target_limit,held,definitions,
spread_projectiles,spread_bati,spread_shuriken,hit_registration}.c and
include/{machine_gun,spread_flight,game_item}.h. Use the previous
weapon task's segment for fixed bursts, and bone 20 for limited
tracking. Bati spin is independent of heading. The sweep origin
shares work570 with the retained surface normal. Machine gun
and explosive kunai shot directions occupy work560 instead.

## Kurenai BS04 jump and explosive kunai (2026-12-29)

The dedicated jump row is the SLPS-25384 Bs04_AttackJparam at
0036d8a0. Used tenchu-kurenai-decomp 8ba3a03 src/character/{bs04_jump,
player_jump_attack}.c, src/item/{spread_projectiles,spread_manager,
held,explosive_kunai,explosive_kunai_flight,definitions,bomb_water}.c
and include/projectile_flight.h. The five blades retain the same
attack ID through impact. Impact with geometry defers the blast
through the stay callback. A damage response starts burning directly.

## Kurenai rival chains and rolling throws (2026-12-29)

Adapted tenchu-kurenai-decomp 8ba3a03 src/character/{action_tables,
pl00_combo,pl01_combo,bs09_rolling,enemy_utility_items}.c and
src/items/carry_counts.c. The rival definitions use the same Rin
or Ayame rows as the corresponding player actions. BS09's direct
spread uses no inventory slot. The roll probes the requested item
before spending the secret slot and resolving its actual item ID.

## Kurenai BS04 paired and solo combos (2026-12-29)

Use SLPS-25384 g_Bs04_0Combo_F at 0036d7c0 and g_Bs04_1Combo_F at
0036d820. Action routing, two sets of chained attacks, warning turns,
signal lengths and the three solo plans follow the supplied
tenchu-kurenai-decomp 8ba3a03 src/character/{bs04_combo,
bs04_combo_second,bs04_bowgun,bs04_decision,enemy_master_flags,
enemy_decision_data,player_combo_main}.c. Preserve the two distinct
motion rows that report variant 13 and the first-plan reroll.

## Kurenai BS00 and BS03 combo chains (2026-12-29)

The SLPS-25384 combo rows at 0036ffe0 and 00370090 are identified by
the user's ELF symbols g_Bs00_Combo_F and g_Bs03_Combo_F. Adapted
tenchu-kurenai-decomp 8ba3a03 src/character/{bs00_combo,bs03_combo,
bs00_decision,bs03_decision,enemy_utility_checks,enemy_decision_data,
player_combo_main,player_combo_parameters}.c and include/{boss_combo,
boss_decision}.h. Retain the discarded reach roll, impossible masked
branch, overwritten step choices and variant changes. Directional
motion substitutions are stored on the actor's queued transition.

## Kurenai special guard and evasive steps (2026-12-29)

The native entries for BS00's dash, strike variants, throw and guard
phases, BS01's sand and strikes, and BS04's three bowgun avoidance
motions follow tenchu-kurenai-decomp 8ba3a03 src/character/{bs00_combo,
bs00_guard,bs01_strikes,bs04_step,player_attack,action_tables}.c. Tests
use the body motions on the supplied SLPS-25384 disc, including the
communication-dependent crouch and both guard entry times.

## Kurenai area strikes (2026-12-29)

From tenchu-kurenai-decomp 8ba3a03 src/character/{effect_hit_quake,
effect_hit_konoha,effect_hit_paralysis,effect_hit_paralysis_create,
pl00_concealment,sequence_events,bs03_paralysis,attachment_ground}.c,
src/collision/{object,object_initialize,hit_lists}.c and src/particle/
{create_hit,control_flags}.c. The quake walk uses the primary player
and ordered character entries. The EE function also casts non-character
objects to characters and may sample memory past the object. The port
does not invent stage positions or action flags for those entries.
The paralysis effect exposes the control flag separately from rendering.

## Kurenai boss attacks and counters (2026-12-29)

Adapted the action routing and attack steps from tenchu-kurenai-decomp
8ba3a03 src/character/{action_tables,boss_attacks,boss_counter,boss_special,
bs07_charge,enemy_hit_branch,enemy_look_target,player_attack,
player_turn_attack}.c. The disc fixtures exercise motion changes and
contact-dependent branches. Shock commands and effect tasks are separate
from the motion handlers.

## Kurenai paralysis technique and kunai (2026-12-29)

Adapted from tenchu-kurenai-decomp 8ba3a03 src/character/{input_checks,
player_paralysis_check,enemy_stealth_category,attachment_assassination,
pl00_paralysis,action_tables}.c and src/item/{spread_projectiles,
spread_manager,held,kanasibari_kunai,definitions}.c. Preserve the guard
fallback, victim-first wait, paired motion source, 3-child spread on
bone 5, changed projectile owner, flight time and noise/alert exits.
Motions and commands come from the user's disc.

## Kurenai Last Arcana reactions (2026-12-29)

The paired motion selection, alternating hits, attacker check and
surviving and lethal exits follow the user-supplied tenchu-kurenai-decomp
8ba3a03 src/character/{pl01_arcana,pl01_arcana_victim,pl01_arcana_end,
damage_hit,action_tables}.c. Use the shared character damage target for
the attacker's wait check and preserve the separate current target on
retarget. The timing checks use the user's SLPS-25384 data at test time.

## Kurenai weapon clashes (2026-12-29)

Reference tenchu-kurenai-decomp 8ba3a03 src/character/player_main.c,
weapon_clash.c, attachment_assassination.c, enemy_clash_dispatch.c,
enemy_clash_player.c, enemy_clash_enemy.c, warp_checks.c and
player_clash_effect.c. Rust uses ordered combat-list snapshots, a paired
action response and explicit priority 23000 flash ticks. Tests cover the
three-unit height threshold, rejected roll, pause, independent press and
buffer checks, both outcomes and follow-up timing.

## Kurenai ambush and mask counter (2026-12-29)

Reference tenchu-kurenai-decomp 8ba3a03 src/character/enemy_stealth_check.c,
em05_stealth.c, em05_mask.c, enemy_paired_variants.c, action_tables.c,
motion_control.c, sequence_events.c, src/item/omen.c, visibility.c,
src/motion/select.c, execute.c, game.c, src/math/inverse.c, src/model/
load_request.c and src/system/heap.c. Guard 23 wires action 0x4e to a
strike receiver using motion 189, which SLPS-25384 marks 0xffff. Use
the anchored bind pose selection including the original matrix reduction.
SequenceCodeSet uses index -1 here. The high half of the preceding heap
tag is zero and the low half is uninitialized. Assume a zero low half
and verify the terminator at byte 32 of sequence bank 28. The resulting
stalled victim in this fixture needs verification with retail state.

## Kurenai dog and bear bites (2026-12-29)

Reference tenchu-kurenai-decomp 8ba3a03 src/character/em11_bite.c,
em13_bite.c, offset_partner.c, offset_life.c and movement.c. Dog escape
rolls use the original unclamped cycle index. SLPS-25384 symbol
glbDogReleaseTbl at 0x37a400 has seven rows. The port reads signed
halfwords from the disc through index 256, where even the last remaining
effort column guarantees release. This keeps the out-of-table behavior
without unchecked host memory access. Fixtures include forced rolls through
the ninth row index, bear holds and a strike-triggered bite.

## Kurenai paired BS04 hold (2026-12-29)

Reference tenchu-kurenai-decomp 8ba3a03, src/character/bs04_hold.c,
boss_offsets.c, enemy_look_angle.c, enemy_master_flags.c,
enemy_damage_helpers.c, damage_hit.c, src/math/distance.c,
src/motion/game.c, src/pad/update.c and include/game_character.h.
Rust uses the fresh analog-inclusive pad bits before command remapping,
follows the last BS05 slot, preserves the full camera action field and
propagates hit animation changes between actors. Tests exercise timed and
shortened release and damage by the second boss.

## Kurenai boss throws and strike counters (2026-12-29)

Reference tenchu-kurenai-decomp 8ba3a03 src/character/boss_offset_start.c,
boss_offset_receiver.c, boss_offsets.c, bs01_strikes.c, offset_life.c,
offset_selection.c, enemy_damage_helpers.c, damage_hit.c and fall.c.
Rust receives paired strikes via the hit handler and uses the alternate
motion owner on the BS07 special grab. Disc fixtures cover forced
reversals, classified strike contacts, interruption and recovery.

## Kurenai guard throws and reversals (2026-12-29)

Reference tenchu-kurenai-decomp 8ba3a03, src/character/
enemy_offset_start.c, enemy_offset_receiver.c, enemy_paired_variants.c,
boss_offsets.c, em01_throw.c, em05_mask.c, em15_blowgun.c, bs01_strikes.c,
player_camera_requests.c, action_tables.c, enemy_normal_run.c,
enemy_lock_run.c, damage_hit.c, offset_selection.c and fall.c. Scalar Rust
ports of common paired action handlers, with attacker and receiver dispatch
from the SLPS-25384 tables. Disc fixtures force reversals and follow both
characters through release, knockdown, escape or neutral recovery.

## Kurenai hero grabs and escape (2026-12-29)

Reference tenchu-kurenai-decomp 8ba3a03, src/character/pl00_offset_{attack,victim}.c,
pl01_offset_{attack,victim}.c, pl00_pair_range.c, offset_escape.c,
enemy_offset_{start,release}.c, enemy_damage_guard.c, damage_transition.c,
enemy_item_check.c and action_tables.c. Included the two recovery callbacks,
the angle comparison with an unreachable upper bound, Ayame's extra phase
increment and Rin's two command gates. The sequence and action can both
deal damage during one grab.

## Kurenai grab selection and paired sequence events (2026-12-29)

Reference tenchu-kurenai-decomp 8ba3a03, src/character/input_checks.c,
offset_{checks,selection,entry,life}.c, player_neutral.c, player_run_input.c,
player_step.c, attachment_assassination.c, damage_categories.c and
sequence_events.c commands 8, 11 and 49. Player and enemy selection share
the geometry, restrictions and assignments. Retained early candidate flag
writes. The unusual survival reversal branch leaves two C locals unassigned
for player-controlled enemy categories. Rust reports that condition explicitly.
It does not occur in the regular hero fixtures.

## Kurenai body carrying (2026-12-29)

Reference tenchu-kurenai-decomp 8ba3a03, src/character/player_create.c,
options.c, carry_entry.c, player_carry_{carrier,corpse,checks}.c,
player_squat_{move,neutral}.c, attachment_assassination.c and status.c.
Stored noncombat positions and skeletons for dead actors, separately from
hit targets. Ported carry permission, pickup, memory invalidation, fixed
turn and walking, release, interruption and return to the death loop.

## Kurenai stealth controls (2026-12-29)

Reference tenchu-kurenai-decomp 8ba3a03, src/character/stealth_checks.c,
player_{neutral,run_input,squat_move,squat_neutral,step,rolling,jump_attack}.c,
pl01_hide_run.c and enemy_damage_stand_up.c. Player input now checks the
ordered stealth targets before a down attack. The airborne check can start a
kill while returning false to the movement routine. Direct tests use the
existing pad and character tasks with and without alert and the save option.

## Kurenai double stealth actions (2026-12-29)

Reference tenchu-kurenai-decomp 8ba3a03, src/character/pl00_stealth.c,
pl01_stealth.c, player_stealth_multiple.c, player_stealth_bonus.c,
enemy_stealth_multiple.c and src/motion/translation.c. Ported the second
victim's wait, turns, frame-zero vertical offset, both reward windows,
cancellation and the character-specific follow-up motions. Ranbu requests
carry the victim definition and phase-specific index. The uninitialized
wait argument in later C phases is only consulted in step zero.

## Kurenai single stealth actions (2026-12-29)

Reference tenchu-kurenai-decomp 8ba3a03, src/character/action_tables.c,
pl00_stealth.c, pl01_stealth.c, player_stealth_{single,bonus,cancel,cancel_set}.c,
enemy_stealth_{extra,jump}.c, include/enemy_stealth_damage.h, attachment_ground.c,
player_main.c, offset_partner.c and src/motion/game.c. Ported the six action
pairs per player, victim table switches, fall timing, cancellation and bonus
input phases. Camera, X-ray and negative image requests remain events. Disc
tests exercise the action states directly on a map with one guard.

## Kurenai paired movement (2026-12-29)

Reference tenchu-kurenai-decomp 8ba3a03, src/character/movement_main.c,
movement_offset.c, movement_pair_collision.c, offset_partner.c,
ground_direct_check.c, ground_round.c and effect_lifetime.c. Rust reuses
the terrain and BOH probes and sends the second actor its translation or
release before the next task. The two sweeps use different origins and
different thresholds. The first direct-face correction depends on actor
separation. Near faces depend on the swept radius.

## Kurenai stealth entry and event (2026-12-29)

Adapted tenchu-kurenai-decomp 8ba3a03 src/character/player_stealth_{check,
select_data,event}.c, enemy_assassinate.c, cutscene_control.c and
src/score/counters.c. Victims are removed from further targeting before
their character tasks receive the paired action. The priority 9 event
records blur, trim, flash and camera requests. Entry fixtures cover
bonus eligibility, points, prior score flags and interrupted cleanup.
Action triggers and animation are separate work.

## Kurenai stealth kill search (2026-12-29)

Ported tenchu-kurenai-decomp 8ba3a03 src/character/player_stealth_search.c,
the second search in player_stealth_check.c, attachment_assassination.c,
enemy_stealth_category.c and src/particle/{create_environment,
animation_special,create_cutscene_simple}.c for the indicator and bonus
timer. Uses ordered live poses and BOH queries. Disc tests include both
heroes and a synthetic wall isolating the retained aerial landing flag.
The indicator updates separately so hiding the HUD does not pause timing.

## Kurenai tailing mission (2026-12-29)

Added the three separate mission patrol tables at g_pBs00PT_Root
(0x36ffc8) in SLPS-25384. Ported route handling, normal movement,
sight, noises and failure responses from tenchu-kurenai-decomp 8ba3a03
src/character/bs00_patrol.c and bs00_patrol_{setup,normal,status,field,
responses,routes}.c. Reused the ordinary patrol geometry and turn checks.
Disc fixtures exercise the three nearest searches, separate cursors,
immediate branches and detection. Mission scripting is separate.

## Kurenai civilian AI (2026-12-29)

Adapted tenchu-kurenai-decomp 8ba3a03 src/character/npc_{normal,alarm,
reactions,escape}.c, enemy_look_{away,range_checks}.c, movement.c and
enemy_decision_data.c to guard modes 40–43. Retained the overwritten
pause roll, absolute-heading clamp, squared distance thresholds and
opposite close-range decisions for wounded civilians. The invalid
escape-step debug print and model tint are outside the supported paths.

## Kurenai partner loss and play stop (2026-12-29)

Ported the BS04 crouch and partner loss event from tenchu-kurenai-decomp
8ba3a03 src/character/bs04_event.c, action_tables.c, enemy_master_flags.c
and enemy_master_main.c. The disc test exercises life loss, the lock,
animation and camera/effect requests, normal release and early action
replacement. A missing play-stop owner reports an error in place of the
original invalid dereference. Camera rendering and audio remain separate.

## Kurenai Semimaru task (2026-12-29)

Ported the separate companion lifecycle and shared character update from
tenchu-kurenai-decomp 8ba3a03 src/character/player_{initialize,create}.c,
semimaru_{task,init,main}.c, enemy_semimaru_call.c and command.c. The
priority 100 task participates in collision but does not occupy an enemy
slot. Disc fixtures use Ayame's bone item, full timer expiry, repeated call,
sleep and offscreen removal. No emulated play trace was available.

## Kurenai companion decisions (2026-12-29)

Ported follow, rest, wake, wall turns, combat entry and lost-target waits
from tenchu-kurenai-decomp 8ba3a03 src/character/friend_{chase,status}.c,
enemy_decision_{data,table_change}.c and src/math/vu_vector.c. Exercised
the decisions with the 49/44 character and existing Em11 actions in
isolated roster slots before connecting the separate summon task.

## Kurenai alert changes (2026-12-29)

Ported the state dispatch and search transitions from tenchu-kurenai-decomp
8ba3a03 src/character/enemy_decision_{data,table_change,kill_range}.c,
enemy_behavior_{alert,precaution,sound,touch}.c, boss_behavior.c,
bs04_event.c, enemy_look_target_range_check.c and enemy_combo.c. The
shared pursuit path distinguishes a boss's search from losing a target
during combat. Disc fixtures cover alert expiry, noise, contact, injury,
reacquisition and the BS04 event request. The event itself remains separate.

## Kurenai pursuit around hazards and patrol limits (2026-12-29)

Read-only `tenchu-kurenai-decomp` 8ba3a03,
`src/character/enemy_think_precaution.c`, `enemy_decision_kill_range.c`,
`enemy_think_kill.c`, `enemy_wall_action.c`, `enemy_escape_wall.c`,
`enemy_utility_checks.c` and `include/enemy_character.h`. Port the
shared caution movement routine and call it from combat outside
attack range. Reuse existing ledge, hazard, line-of-sight, wall,
jump, turning, and wait logic. Keep the patrol anchor angle exception,
distinct search timers, early returns and overlapping wall registers.

## Kurenai enemy masks and spinning tops (2026-12-29)

Read-only `tenchu-kurenai-decomp` 8ba3a03, `src/character/{em05_mask,em06_top,offset_life,damage_modifiers,damage_hit,player_death}.c`,
`src/item/{enemy_darts,held,initialize,delete,hit_registration,manager_services,definitions,omen,koma,koma_attachment}.c`
and `include/game_character.h`. Preserve the active mask bit, timed mask
detachment and attack ID changes, top release paths, paired damage,
escape input weights and enemy escape draw. Rumble and X-ray requests
are events. The action-bound mask used during the paired grab remains
part of the pending grab work.

## Kurenai enemy bows and blowguns (2026-12-29)

Read-only `tenchu-kurenai-decomp` 8ba3a03, `src/character/enemy_arrow.c`,
`em15_blowgun.c`, `src/item/{target_limit,target_move,arrow_flight,enemy_darts,blowgun_flight,blowgun,bamboo_gun_impact,definitions}.c`,
`src/math/{direction,rotation}.c` and `include/{game_character,enemy_character}.h`.
Preserve variant-specific action dispatch, shot delays, motion event vs
fractional release, separate yaw rotations, bone 20 for direction and
bones 26 or 9 for arrow distance, including the zero-limit random draw.
Use the most recently stored character bone matrices.

## Kurenai poisoned rice pickup and consumption (2026-12-29)

Read-only `tenchu-kurenai-decomp` 8ba3a03, `src/character/{enemy_main,item_acquire,item_acquire_checks,enemy_eat,item_use_support,poison,enemy_damage_dango}.c`,
`include/game_character.h` and `src/item/{pickup_control,held,behavior_support,direction,physics,dango}.c`.
Resolve live character owners during the item task. Preserve the original
owner before reserving a rice ball, the different kick timing before and
after an interrupted pickup and the two eating thresholds. In
`src/character/{action_tables,enemy_damage_poison}.c` Em11 (selector 32)
assigns enemyPoisonDamage to both 0x26 and 0x2b. It keeps the attacker
and applies base damage 3. The other eaters use enemyDangoSibire,
ownerless base damage 5 and the longer recovery. A disc pickup fixture
checks both reactions with selectors 32 and 33 sharing the same clips.

## Kurenai guard attacks, kicks and dog actions (2026-12-29)

Read-only `tenchu-kurenai-decomp` 8ba3a03, `src/character/action_tables.c`,
`enemy_{combo,special_attacks,step,step_wrappers,look_target}.c`,
`offset_{enemy_check,selection}.c`, `player_{attack,hit_cancel,turn_attack,rolling,rolling_select}.c`,
`em11_dog.c`, `em14_kicks.c` and `include/game_character.h`. Match
step wrappers by executable callback. Factor the shared fixed-fall
attack, keep distinct hit-branch and hit-cancel state, unconditional
side-step draws, the roll into action 0x36, the extra movement on the
kick braking tick and the dog leap's quadratic vertical displacement.

## Kurenai enemy combo decisions and motion branches (2026-12-29)

Read-only `tenchu-kurenai-decomp` 8ba3a03, `src/character/` files
`enemy_{combo,combo_data,combo_chains,hit_branch,think_combo,think_actions,think_dispatch,decision_data}.c`,
`em{04,06,09,14}_combo.c`, `bs08_combo.c`, `player_{combo_parameters,combo_main,attack_search,dash_attack}.c`,
`attack_target_checks.c`, `effect_lifetime.c` and `include/enemy_character.h`.
Match definitions to the action symbols and read g_Em*_Combo_F motion
tables and the Bs08 chain from SLPS-25384. Reuse the fixed-fall combo
routine. Keep the enemy-only target, contact delay, variant, repeated
input, hit and guard branches, shared patrol words and cancel windows.
Custom boss and friend decision callbacks remain separate work.

## Kurenai combat movement and attack selection (2026-12-29)

Read-only `tenchu-kurenai-decomp` 8ba3a03, `src/character/enemy_think_kill.c`,
`enemy_random_select.c`, `enemy_turn_move.c`, `enemy_move_select.c`,
`enemy_utility_checks.c`, `enemy_boss_attack_select.c`, `enemy_escape_think.c`,
`enemy_escape.c`, `enemy_attack_weights.c`, `bs02_run.c`,
`include/enemy_decision.h` and `src/item/{initialize,delete}.c`. Resolve
the guard mode weight tables and the character's separate action indices
on the disc. Preserve failed selections, phase comparisons, danger checks
and Timer 0 draw order. The check for kind 0x2769 currently uses the live
item list pending its enemy projectile task and active-kind latch.

## Kurenai combat pursuit slots and evasion (2026-12-29)

Read-only `tenchu-kurenai-decomp` 8ba3a03, `src/character/enemy_chase.c`,
`enemy_think_kill.c`, `enemy_decision_kill_range.c`, `enemy_item_evasion.c`,
`enemy_target_select.c`, `enemy_communication.c`, `enemy_master_flags.c`,
`warp_checks.c` and `bs04_event.c`. Keep slot insertion order, placement
identity, stale distance replacement, shot delay, the LOS memory reset,
and the inclusive chance comparisons. Camera flags are explicit inputs
pending the camera task. Only the first part of combat decisions through
entering attack range is included here.

## Kurenai combat steps and airborne actions (2026-12-29)

Read-only `tenchu-kurenai-decomp` 8ba3a03, `src/character/enemy_step.c`,
`bs00_combo.c`, `enemy_jump_select.c`, `enemy_jump_data.c`,
`enemy_main.c`, `enemy_think_actions.c`, `jump_orbit.c`,
`player_initialize.c`, `player_jump.c`, `player_jump_cancel.c`,
`player_jump_attack.c`, `player_fall.c`, `player_hanging.c`,
`collision_hang_clearance.c` and `target_turn.c`. Read glb_enemyJparam at
0x3499c0. Verified dispatch by definition ID against the ELF symbols.
Use the shared jump orbit with separate launch flags, voice, attack
trigger and landing checks. The special Bs04 kunai attack still needs
its projectile task.

## Kurenai battle commands and grab entry (2026-12-29)

Read-only `tenchu-kurenai-decomp` 8ba3a03, `src/character/action_tables.c`,
`enemy_battle_neutral.c`, `bs00_combo.c`, `enemy_battle_input.c`,
`enemy_action_input.c`, `enemy_active.c`, `enemy_attack_input.c`,
`enemy_battle_turn.c`, `enemy_lock_run.c`, `enemy_normal_run.c`,
`offset_enemy_check.c`, `offset_selection.c`, `offset_entry.c`,
`damage_categories.c` and `attachment_assassination.c`. Checked the
SLPS-25384 function symbols for neutral selection by definition ID.
The battle turn changes clips without recomputing the signed speed.
Guard grabs select target motion banks and can override action routines
without changing IDs. This covers entry against the primary player.

## Kurenai investigations and sight confirmation (2026-12-29)

Read-only `tenchu-kurenai-decomp` 8ba3a03, `src/character/enemy_think_chase.c`,
`enemy_decision_wall_angle.c`, `enemy_behavior_bait.c`,
`enemy_behavior_incense.c`, `enemy_behavior_noise.c`, `enemy_behavior_sign.c`,
`enemy_behavior_field.c`, `enemy_decision_data.c` and `include/enemy_timing.h`.
Preserve the pursuit radius restrictions, different turn origins for
maze and patrol probes, bait abandonment and the two separate field
timers. Confirmation decrements on all levels, while the initial wait
only decrements above easy. Confirmation issues the battle input and
detection event. Combat decisions follow in a separate state.

## Kurenai guard perception and wandering (2026-12-29)

Read-only `tenchu-kurenai-decomp` 8ba3a03, `src/character/enemy_decision_data.c`,
`enemy_patrol_control.c`, `enemy_behavior_status.c`, `enemy_behavior_normal.c`,
`enemy_wall_face.c`, `enemy_behavior_distractions.c`, `enemy_behavior_fireworks.c`,
`enemy_detect_bodies.c`, `enemy_detect_items.c`, `enemy_look_range_checks.c`,
`enemy_noise.c`, `enemy_look_target.c`, `enemy_sight_line.c`,
`damage_categories.c` and `bs00_patrol_status.c`. Keep the distinction
between patrol and free movement for the order of evidence checks, the
32-bit corpse memory keyed by placement, the unwrapped angular difference
and the overwritten random duration. _WallFaceCheck with no output
position discards BOH hits. Reacting to a sighting and chasing a target
are subsequent decision states.

## Kurenai patrol execution and conversation (2026-12-29)

Read-only `tenchu-kurenai-decomp` 8ba3a03, `include/enemy_character.h`,
`include/enemy_talk.h`, `src/character/enemy_main.c`, `enemy_think_dispatch.c`,
`enemy_decision_table_change.c`, `enemy_patrol_control.c`, `enemy_utility_items.c`,
`enemy_look_angle.c`, `movement.c`, `enemy_master_lifecycle.c`,
`enemy_master_main.c`, `enemy_talk_setup.c`, `enemy_talk_run.c`,
`src/math/distance.c` and `vu_vector.c`. Guard commands run before the
action and motion update. SLPS-25384 g_TalkEventData at 0x34c6b0 contains
40 definitions, with separate streams per participant. Use the Japanese
60 Hz duration conversion and emit sound IDs and stops. The patrol
execution tests exercise the master, two 9100 tasks and interruption.
Other behavior dispatch and alert decisions are separate work.

## Kurenai guard navigation (2026-12-29)

Read-only `tenchu-kurenai-decomp` 8ba3a03, `src/character/enemy_patrol_control.c`,
`enemy_patrol_steps.c`, `enemy_danger_zone.c`, `enemy_jump_wall.c`,
`enemy_ground_probe.c`, `enemy_escape_wall.c`, `enemy_wall_action.c`,
`enemy_look_angle.c` and `src/stage/pitfall_regions.c`. Keep the delta
returned by a missed ground-height ray, horizontal displacement of the
second jump ray and the two turns during the wall probe. If terrain
leaves the hazard attribute unwritten, the local byte is an explicit
input on the guard state, initialized to zero pending runtime traces.

## Kurenai patrol script setup (2026-12-29)

Read-only `tenchu-kurenai-decomp` 8ba3a03, `include/enemy_patrol.h`,
`src/character/enemy_decision_table_change.c`, `enemy_patrol_setup.c`,
`enemy_patrol_control.c` and `enemy_look_angle.c`. Route sizes remain
the ELF symbol lengths. PatrolPosNearCheck scans to flag 2, so seven
unterminated symbols also read subsequent records up to that flag from
the verified executable. Preserve strict height tests, random samples
for each immediate jump, and X halfwords used as counters keyed by
executable address. The counters currently live for one mission.

## Kurenai guard idle, walking and turning (2026-12-29)

Read-only `tenchu-kurenai-decomp` 8ba3a03, `src/character/enemy_active.c`,
`enemy_action_input.c`, `enemy_idle_input.c`, `enemy_patrol.c`,
`enemy_patrol_neutral.c`, `enemy_stealth_check.c`, `offset_partner.c`,
`attachment_assassination.c` and `action_control.c`. Preserve enemy
command priority, walk versus run flags, the movement tick before a
stop, distraction and idle animation states, and secret item remapping.
The stealth initiation sets paired actions 0x4d/0x4e. Those actions and
the jump and attack follow-ups still need their respective handlers.
Use the shared status-time halfword for the tailing timeout.

## Kurenai target perception (2026-12-29)

Read-only `tenchu-kurenai-decomp` 8ba3a03, `src/character/enemy_main.c`,
`enemy_target_select.c`, `enemy_visibility.c`, `enemy_near_target.c`,
`enemy_look_face.c`, `enemy_look_target_range_check.c`, `bs00_patrol_setup.c`,
`warp_checks.c`, `src/graphics/fade_draw.c`, and
`src/math/{direction,orientation,vu_vector}.c`. Keep the staggered
16-tick phase, prior lock, horizontal and vertical angle comparisons,
posture and disguise masks, terrain and BOH eye check and the ally
search's linear distance versus squared range. The guard-mode 45
distance and injury check raises the special-end flag. Scripted
judgment transitions and actual mission ending remain separate.

## Kurenai cord attack and victim (2026-12-29)

Read-only `tenchu-kurenai-decomp` 8ba3a03, `src/character/damage_hit.c`
case 13, `pl00_cord_attack.c`, `pl00_cord_victim.c`, `motion_control.c`,
`enemy_main.c`, `enemy_activity.c`, `player_camera_requests.c`,
`enemy_damage_stand_up.c`, `damage_modifiers.c`, `src/item/task_pool.c`,
`kumihimo.c` and `kumihimo_draw.c`. The victim uses the attacker's motion
and sole tables. Resolve late damage from the item slot even after unlink,
and shorten the two display cords from opposite ends. Enemy reaction ticks
share the player motion, status, reaction and collision code. Only modeled
actions can run. Neutral patrol, sensing and autonomous combat are separate.

## Kurenai enemy manager and map activity (2026-12-29)

Read-only `tenchu-kurenai-decomp` 8ba3a03, `include/enemy_control.h`,
`src/character/enemy_master_{main,message,flags}.c`, `enemy_utility_state.c`,
`enemy_activity.c`, `enemy_noise.c`, `stealth_checks.c`, `sequence_events.c`,
`player_fall.c`, `src/stage/{display,shade_query}.c` and
`src/item/object_registry.c`. Read the three timing rows at 0x34d340.
Gameplay uses map block visibility and a ten-tick hold, independent
of render submission. Preserve the final-slot registry shift, ordered
four-slot noise search, group masks, alert expiry and score gates.
Talk events and the play-stop owner still need to join the manager tick.

## Kurenai enemy creation (2026-12-29)

Read-only `tenchu-kurenai-decomp` 8ba3a03, `src/character/enemy_creation.c`,
`enemy_initialize.c`, `enemy_master_lifecycle.c`, `enemy_checks.c`,
`enemy_utility_items.c`, `hit_entry.c`, `weapon.c`, `options.c`,
`src/items/carry_counts.c` and `src/task/lifecycle.c`. The verified
executable supplies secret item counts at 0x34caa0. Preserve random
draws before filtering, later additions, the explicit model-ready gate,
the extra tick before contact, and zero-count inventory entries. Actor
IDs use a separate slot range from item tasks. Face shapes, lights,
shadows, and real model streaming still require presentation integration.

## Kurenai actor placements and patrols (2026-12-29)

Read-only `tenchu-kurenai-decomp` 8ba3a03, `include/enemy_lifecycle.h`,
`enemy_patrol.h`, `patrol_data.h`, `src/character/enemy_selector_data.c`,
`enemy_creation.c`, `enemy_initialize.c` and `src/patrol/`.
Read initial counts at 0x3cffe0 and pointers at 0x3d00e0. The verified
executable retains ELF object sizes in its symbol table at file offset
0x38a720. Use those sizes for late spawns, null and duplicate route entries
and scripts without an end flag. Preserve row 19's null pointer and task
count, row 18's full test layout and the actors added after survival begins.

## Kurenai character definitions (2026-12-29)

Read-only `tenchu-kurenai-decomp` 8ba3a03, `include/game_character.h`,
`include/enemy_decision.h`, `src/character/character_definitions.c`,
`enemy_selector_data.c`, `enemy_attack_weights.c` and the motion and
action tables. Read 58 pointers at 0x34aaf0 and 53 guard-mode pointers
at 0x34b630 from the verified executable. Preserve aliases, signed counts
and 263/264 motion table lengths. The archive audit identifies five actual
out-of-range references, (5,148..149) and (11/13/14,131), without indexing
a missing clip. `src/motion/select.c`, `select_blend.c` and
`src/character/sequence.c` treat those indices differently.

The dispatch audit of 2026-12-30 followed `src/character/item_rope_move.c`,
`item_use_grappling_hook.c`, `enemy_patrol_neutral.c`,
`enemy_patrol_control.c`, `enemy_behavior_incense.c` and `enemy_idle_input.c`.
Slot 131 is a player grappling-hook transition. No enemy item choice uses
the hook. Slots 148 and 149 are sleep and wake. Actor 5 uses guard mode 4
without a patrol in episode IDs 15, 29 and 33, bypassing the normal guard
incense test. Its unused test layout 18 reserve has a patrol and can
request slot 148 if deliberately spawned on incense. That unsupported
selection still fails explicitly. No replacement clip is assigned.

## Kurenai returning spikes and snare (2026-12-29)

Read-only `tenchu-kurenai-decomp` 8ba3a03, `src/character/player_turn_attack.c`,
`item_use_iron_caltrops.c`, `item_use_rope_snare.c`, `rope_snare_hit.c`,
`damage_item.c`, `src/item/target_limit.c`, `rope_projectile*.c`,
`grappling_hook.c`, `task_pool.c`, `held.c`, `include/game_item.h` and
`include/rope_projectile.h`. Shared outward curve, signed return timing
and obstruction distance including the grid remainder. The return on a
first-tick hit can read a prior slot's target height. Preserve the work
vector across reuse for the implemented rope, sweep and direction writes.
The initial vector defaults to zero since the task allocation does not clear it.
Fixtures stop at paired attack dispatch. Pause-only rope drawing is pending.

## Kurenai cannon and bamboo gun (2026-12-29)

Read-only `tenchu-kurenai-decomp` 8ba3a03, `src/character/item_use_cannon.c`,
`item_use_bamboo_gun.c`, `src/item/cannon.c`, `cannon_explosion.c`,
`bamboo_gun.c`, `bamboo_gun_impact.c`, `held.c`, `definitions.c` and
`include/projectile_flight.h`. Japanese task timings include the cannon
body's staggered contact checks and shared bomb damage timer. The bamboo
projectile travels on its own attack volume. The tests also force equipment
normally excluded from Ayame's stage placements.

## Kurenai arrows (2026-12-29)

Read-only `tenchu-kurenai-decomp` 8ba3a03, `src/character/item_use_arrow.c`,
`item_use_fire_arrow.c`, `src/item/arrow.c`, `arrow_flight.c`,
`arrow_attachment.c`, `held.c`, `initialize.c`, `delete.c` and
`include/projectile_flight.h`. The temporary bow restores at priority 9101
before weapon updates. Arrow impacts use the outgoing attack contact and
negative nearest-bone offset. The model follows the target beginning on the
next update. The fire arrow's blast clears owner immunity. The isolated disc
fixtures exercise player-owned launches. Enemy aiming still needs live actors.

## Kurenai melee equipment (2026-12-29)

Read-only `tenchu-kurenai-decomp` 8ba3a03, `src/character/item_use_weapons.c`,
`player_motion_tables.c`, `motion_control.c`, `weapon.c` and `action_control.c`.
Resolve the current animation and sequence once on selection. Sole indexing
uses the live table even during an equipment change. Read both lance tables
from the verified executable at 0x34f490 and 0x346990, with the shared
0x34fb00 transition blends also selected by Ayame on changing back to swords.
The isolated two-swing fixtures use the player's original disc resources.

## Kurenai fire scroll hit effects (2026-12-29)

Read-only tenchu-kurenai-decomp 8ba3a03, src/particle/{create_hit,
create_hit_simple,create_hit_task,task_initialize,task_set,task_render,
task_update,task_reset,animation_setup,animation_position,animation_size,
animation_material,animation_end,animation_repeat,animation_special,
register,move}.c, src/{math/vector_animation,texture/animation,
texture/material_animation}.c, src/character/effect_hit_projectile*.c,
effect_lifetime.c and src/task/{lifecycle,dispatch}.c. Follow the newer
first ordering within one priority for spawned particles and swarms. At
23000 run types 174, 176, 177, 179, 180 and 269 through 272 for the fire
scroll. Run the 23001 hits even when the camera rejects animation. The
second attack ends after nine active updates or parent deletion. The
caller supplies original camera projection and wind. Fixtures use no
wind, full-screen centered 450 focal length and COUNT zero. Global
weather, blasts, effect pool pressure and other recipes remain separate.

## Kurenai particle definitions and projection (2026-12-29)

Read-only tenchu-kurenai-decomp 8ba3a03, include/{effect_parameters,
texture_animation}.h, src/camera/{aim,setup,view,projection,clip}.c,
src/vu/resident.vsm projectPosition, src/math/vu_projection.c RPSCA1 and
src/particle/{task_render,draw_billboard,draw_billboard_rotated}.c.
Read the two 355-row arrays at SLPS_253.84 0x357b70 and 0x3ddf90.
Project against the nominal Japanese viewport using supplied eye and
target. RPSCA1 compares the pre-divide W after vftoi0, leaves Z out of
the mask, and truncates XY at four fractional bits. The signed rotated
extent tests can accept a billboard after a half turn. SDK camera
matrix rounding, zoom, shake, roll and split views need later checks.

## Kurenai disguise and magic item actions (2026-12-29)

Read-only tenchu-kurenai-decomp 8ba3a03, src/character/{item_disguise_models,
item_use_magic,status_time}.c, src/model/skin_bind.c and src/item/{held,
definitions}.c. Read 41 four-way model choices at SLPS_253.84 0x34fc50,
including unused zero slots. Keep the separate activation, smoke, model
switch and restoration ticks. In src/model/{skin_reinitialize,skin_draw}.c
the in-place swap retains accumulated ambient light and sets level of
detail zero for the switch tick. src/character/player_main.c returns to
distance-based selection on the next tick. Continue to assume the
selected character skins are already resident. The Karyu release emits
effect 126 for a separate particle task.

## Kurenai beehives (2026-12-29)

Read-only tenchu-kurenai-decomp 8ba3a03, include/beehive.h, src/item/
{beehive,beehive_move,bee_setup,bee_house,bee,bee_flight,delete}.c and
src/character/{near_target,item_use_throw_types}.c. Run separate swarm
tasks at priority 9150 before the item list. Four children share a
1200-tick timer, but the decrement precedes collision registration and
only 1199 attacking ticks occur. Retain the reversed fourth child sway,
ordered player-first target search, fade patterns, and the global latch
cleared by deletion of any hive. The isolated two-throw fixtures use a
placed living target and Timer 0 COUNT of zero.

## Kurenai firecrackers and incense (2026-12-29)

Read-only tenchu-kurenai-decomp 8ba3a03, src/item/{firecracker,
firecracker_move,incense,incense_move,manager_services,dango_move}.c and
src/character/{item_use_throw_types,enemy_detect_items}.c. Preserve the
eight-slot incense list's first-shortest eviction, strict <300-unit
distance and DangoMove on broken support. The firecracker keeps its loop
request through expiry. An active attack can survive the final step if
the delete request preempts ItemHitChange. Both tick alignments occur
in the two hero fixtures.

## Kurenai support probes (2026-12-29)

Read-only tenchu-kurenai-decomp 8ba3a03, src/item/{breakable_support,
manager,physics,target_move}.c and Item_OnBreakObjectHitCheck callers
in the individual item tasks. The first 21st check in list order owns
the pass. Retain the 40-unit sweep position even without a ground hit.
The generic fall starts at +1 vertically. Bell support loss specifically
selects HazeGurumaBaund. The paired loose shuriken fixture removes the
support by setting up empty space above the stage. Destructible stage
object scheduling remains separate.

## Kurenai sticky explosives (2026-12-29)

Read-only tenchu-kurenai-decomp 8ba3a03, src/character/item_use_aimed_throw.c,
src/item/{haze_guruma,haze_guruma_move,haze_guruma_fan,haze_guruma_attachment,
initialize,drop_move,display_request,visibility}.c, src/model/legacy_{object,
matrix}.c, include/stage.h and src/stage/{shade_query,display,event_blocks,
event_query}.c. Resolve object visibility with the first event grid and the
mask pointer at StageInit + 48 from SLPS_253.84. Use the current primary
character block pending map task scheduling. A visible attached model
writes its parent-transformed position back before the remote callback,
even with no PC frame. Retain the local offset for subsequent requests.
The fan runs its own RNG and lifetime. Fixtures use a controlled R3 edge,
a distant camera, a moving host, and a surface offset after a rebound.

## Kurenai decoy bell (2026-12-29)

Read-only tenchu-kurenai-decomp 8ba3a03, src/character/item_use_bell.c,
src/item/{decoy_bell,decoy_bell_bounce,held,haze_guruma_attachment,direction,
blowgun_flight,manager_services}.c, src/model/skin_initialize.c and
src/math/{direction,vu_vector}.c. Retain the earliest of equal squared
distances across bones 8 through 26. Reuse the current collision pose for
claymore checks too. A floor bell leaves the hit list but still advances
its phase. A host changes the single noise origin. Destructible supports
await the object tasks. Both disc rigs exercised against a placed target
and against the stage in isolated fixtures.

## Kurenai blowgun and samurai projectiles (2026-12-29)

Reference: user-provided tenchu-kurenai-decomp 8ba3a03, src/character/
item_use_{aimed_throw,blowgun}.c, src/item/{held,blowgun,blowgun_collision,
blowgun_flight,enemy_darts,definitions,target_move}.c and
include/projectile_flight.h. Darts delay speed decay until after the
first half-wave. The samurai check preserves NaN for a horizontal shot.
The tube and dart have distinct task and interruption states. Standing,
crawl, cancel and level-shot tests use the supplied SLPS-25384 data.
Nonplayer targeting and sight camera control are pending.

## Kurenai caltrops (2026-12-29)

Reference: user-provided tenchu-kurenai-decomp 8ba3a03, src/character/
item_use_scatter.c and src/item/{caltrop,caltrop_manager,delete,held,
create,hit_registration}.c. Four separately identified spikes spawn on
alternate ticks. Their enclosing attack cylinder is recalculated when
membership changes. The combat pass already looks up each individual
spike after that test. Both player rigs exercise a miss inside the bounds,
one hit and removal, recalculation and full task-list cleanup.

## Kurenai spread shuriken (2026-12-29)

Reference: user-provided tenchu-kurenai-decomp 8ba3a03, src/character/
item_use_scatter.c, src/item/{spread_manager,spread_shuriken,
spread_shuriken_flight,blowgun_collision,blowgun_flight,held,task_pool}.c,
include/{spread_flight,projectile_flight}.h and src/system/frame.c.
The task creates one blade per update and shares its attack ID across
all eight. The original frame parity test delays some impact effects.
Mission total_count currently advances with the item pass and starts at
zero, pending integration with the global frame loop. A missing terrain
attribute defaults to zero. Pool exhaustion retries child creation instead
of dereferencing an absent allocation.

## Kurenai aimed throws and shuriken (2026-12-29)

Reference: user-provided tenchu-kurenai-decomp 8ba3a03, src/character/
{item_use_aimed_throw,item_use_support,player_crawl_helpers,damage_hit}.c,
src/item/{initialize,target_limit,target_move,shuriken,shuriken_flight,
shuriken_impact,grappling_hook,definitions}.c and src/math/orientation.c.
Aim advances by grid cells from the view target before testing BOH. The
first shuriken sweep skips vertical drift, reflection retains arc phase,
knockdown resets horizontal speed and the grounded pickup has a distinct
body radius. Player-view input is supplied explicitly. Tests use both
heroes, a crawl passage and isolated damage/guard fixtures.

## Kurenai wind-up mouse steering and fuse (2026-12-29)

Reference: user-provided tenchu-kurenai-decomp 8ba3a03, src/character/
item_use_placed.c and src/item/{placement,placement_floor,mechanical_mouse,
mechanical_mouse_water,mouse_collision,ground_round,object_hit,delete}.c.
The terrain round query shares character wall projection and extrema. The
mouse uses its own BOH probes, steering, twice-decremented ground fuse,
airborne pause and burning attack. The unassigned terrain attribute on
a missed grid probe defaults to zero. Disc fixtures exercise steering
over a drop, release, failed placement and ignition beside the owner.

## Kurenai planted items and fireworks (2026-12-29)

Reference: user-provided tenchu-kurenai-decomp 8ba3a03, src/character/
{item_use_placed,player_item_pickup,attachment_mine_sight,near_target,
ground_altitude}.c, src/item/{placement,placement_floor,placement_wall,
colored_rice,colored_rice_stay,mine,claymore,fireworks,manager_services,
bomb,initialize,caltrop,definitions}.c. The player action and item callbacks
share the inventory refund path. Claymore sensing uses the character's
bone 1, height limits, sector edge distance and BOH occlusion. Fireworks
preserve the reversed phase gate and distinct shock and obstruction origins.
Launch and burst events await visual effects. Off-grid placement defaults
the untouched terrain attribute to zero.

## Kurenai poisoned rice and dog bone (2026-12-29)

Reference: user-provided tenchu-kurenai-decomp 8ba3a03, src/item/{dango,
dango_hit,dango_move,dango_water,dog_bone,object_registry,hit_registration,
pickup_control,delete,drop_move}.c, src/character/{item_use_throw_types,
enemy_detect_items,enemy_look_range_checks,enemy_sight_line,enemy_semimaru_call}.c
and src/math/{distance,vu_vector}.c. Rice registration bypasses attack ID
allocation and preserves the source's removal mask and final-slot shift.
Invalid negative list indices are bounded. Dog bones use the owner object
position on release. A registered Semimaru slot sets the flags and timer
and queues the summon for the character task. Motion, AI and rendering for
the summoned actor remain pending.

## Kurenai thrown explosives, flash and smoke (2026-12-29)

Reference: user-provided tenchu-kurenai-decomp 8ba3a03, src/character/
item_use_{throw,throw_types,support}.c and src/item/{initialize,held,
behavior_support,direction,physics,definitions,manager_services,drop_move,
drop_rest,object_hit,hit_registration,bomb,bomb_fuse,bomb_move,bomb_water,
flash,flash_move,smoke,smoke_move}.c. The Rust item manager runs the
post-movement fuse and smoke callbacks even with no presentation. Includes
the explosive's overwritten initial vertical speed, rotating flash cylinder
and original hit phase counter. Wind, quake, sounds, effects and messages
are requests. Tests run individual actions on both SLPS-25384 hero rigs
with controlled Timer 0 samples and a contact fixture.

## Kurenai grappling hook (2026-12-29)

Adapted from `tenchu-kurenai-decomp` at `8ba3a03`,
`src/character/{item_use_grappling_hook,item_use_support,item_reticle,
item_rope_move,target_angle,ground_probe,attachment_rope,attachment_rope_extra}.c`,
`src/item/{grappling_hook,grappling_hook_hit,grappling_hook_launch,
grappling_hook_draw,held,lifecycle}.c`, and `src/math/{direction,orientation}.c`.
The aim and launch rays share the grid and object probe but have different
origins. Preserve the curved head's previous-position test, settling delay,
and the pull's extra ledge checks. The strip uses the source's point
order and is sampled without advancing the simulation. Disc fixtures
supply a fixed camera, exercise release, cancellation and a water miss
and take both heroes onto an episode 0 roof. Camera control and rendering
of the reticle, hook, line and effects are still pending.

## Kurenai item layout and pickup (2026-12-29)

Reference `tenchu-kurenai-decomp` at `8ba3a03`, `include/item_map.h`,
`src/item/{map_loader,map_remap,create_map,manager,task_pool,initialize,
behavior_support,drop_rest,pickup_control,drop_weapon_lock}.c`,
`src/character/{player_episode,player_main,player_crawl,player_crawl_helpers,
item_acquire,item_acquire_checks,damage_categories,player_item_actions,
player_item_pickup}.c` and `src/items/acquired.c`. Read ARC/IHAITI.BIN
from the user disc. The placement task draws for random contents and
exclusive stack limits before filtering by hero and initial stock.
Use the ordinary contact list and the source category gate, even when
it excludes categories with cases in the pickup handler. Tests cover all
150 selectors, 54 populated lists, 287 records, the first seven spawns
for both heroes, full inventory, interruption and a relocated crawl pickup.
Breakable floors, enemy pickups, dropped weapon tasks, knuckle meshes and
the visual message and effect consumers are separate work.

## Kurenai item selection and recovery (2026-12-29)

Adapted from `tenchu-kurenai-decomp` at `8ba3a03`,
`src/character/{item_use_dispatch,item_use_recovery,item_use_recovery_types,
item_use_support,player_neutral,player_run_input,player_squat_neutral,
player_squat_move,player_attachment,player_ceiling_action,player_crawl_action,
player_swim_neutral}.c`, `src/items/player_use.c` and
`src/item/{create,initialize,held,behavior_support,detach_position,direction,
medicine,medicine_water,physics,drop_move,drop_rest,drop_collision}.c`.
Process selection and the first action step during the same update.
Held bottles use the owner's bone matrix. Retain first-flight offset
differences on interruption, both sine terms in the bounce velocity, and
the distinct water and empty bottle timers. Disc tests cover six usable
items, simultaneous motion bits on Ayame, and interruptions. Other item
families still need their action handlers. The owner passed to the item
task is currently the player. Stage overrides, attachment cameras,
breakable floors, knuckle models and rendering are pending.

## Kurenai swimming and drowning (2026-12-29)

Reference tree `tenchu-kurenai-decomp` at `8ba3a03`,
`src/character/{water_checks,ground_attribute,player_main,player_jump_select,
player_swim_helpers,player_swim_neutral,player_swim_normal,player_swim_lock,
collision_normal,collision_swim_wall,enemy_damage_swim,enemy_death_drowning,
enemy_damage_poison}.c` and `src/item/{initialize,definitions,held}.c`.
The swim callbacks are separate from the action number. Preserve both
floor material queries, slow-stroke lookahead, the fast exit, and the
opposite death voice test for swim damage. When neither lookahead surface
writes the attribute byte, its original stack value is unknown. The
explicit input `swim_attribute_fallback` defaults to zero. The snorkel
task follows the dive motion. Its mesh and attachment still need drawing.
Disc fixtures exercise the first map's bank and deep water with both
heroes, the two jump types, damage recovery, fatal hits and drowning.

## Kurenai pitfalls, checkpoint warps and story continue task (2026-12-29)

Ported from the supplied `tenchu-kurenai-decomp` at `8ba3a03`,
`src/stage/{player_queries,pitfall_regions,rebirth,display,player_control}.c`,
`src/character/{abyss_check,enemy_abyss,attachment_ground,warp,warp_checks,
player_main,player_crawl,action_control}.c`,
`src/game/{control_task,control,checkpoints,continue}.c`,
`include/{stage,game_control}.h` and `src/graphics/fade_{control,draw}.c`.
The stage 06 aliases use separate limit and rebirth indices. All reads
are bounded to the verified executable, including the three rebirth
indices outside the ordinary ten points. Advance fades in simulation.
The story task exposes menu state, audio and effect requests, boss
checkpoint requests and exits. Episode scripts, extra modes, boss
actors, the outer process, drawing and audio are separate work.
Episode 5 fixtures exercise both heroes from the strict pit threshold
to the next controllable frame. Other fixtures cover both exit choices.

## Kurenai heavy hits and wall impacts (2026-12-29)

Based on the supplied `tenchu-kurenai-decomp` at `8ba3a03`,
`src/character/enemy_damage_{upper,upper_landing,super_upper,pull,
crash,crash_move,movement,init}.c`, `src/character/motion_control.c`,
`src/math/{distance,vu_vector}.c`, `src/motion/translation.c`,
`src/model/skin_initialize.c` and `include/motion_data.h`. Preserve
whole-radian heading truncation, two moves in one successive uppercut
tick, the pull height divisor and the 26-key stride plus one key in
the rebound test for the 27-bone rig. Disc cases include both wall
impact orientations and both heroes at the initial stage position.

## Kurenai status effects (2026-12-29)

Adapted from the user's `tenchu-kurenai-decomp` at `8ba3a03`,
`src/character/{status,status_time,poison,damage_modifiers,
damage_sight,player_main,motion_control}.c`, the `enemy_damage_`
routines for poison, dango, burn, heat, freeze, blind, kurami
and konoha and `include/enemy_damage_status.h`. At EE 0x1da610
the airborne dango case passes an uninitialized blend register.
The anchored path in CmnJob_ChangeMotion ignores this argument.
The freeze counter is a signed byte, including its negative wrap.
Skin changes follow `src/model/{skin_bind,skin_reinitialize}.c`
and `src/motion/initialize.c` for bone parent and translation changes.
Assume the player skin and textures are resident. Skin rendering,
cloth release and attachment and shape work remain pending.
Timer and strike fixtures exercise both protagonists, including
the two stages of disguise expiry and the delayed death in water.

## Kurenai launches, knockdowns and standing up (2026-12-29)

The user's `tenchu-kurenai-decomp` at `8ba3a03`,
`src/character/enemy_damage_{init,helpers,blowoff,blowoff_landing,
spin,ceiling,movement,down,stand_up}.c`, `enemy_look_{target,range}.c`,
`motion_control.c`, `movement.c`, `action_tables.c` and
`src/math/{distance,direction}.c` supply the state transitions,
frame comparisons, orbit and angle rules. The guard mode table is read
from the disc at EE 0x34b710. In particular spin keeps the old command
angle, rise is applied before terminal speed clamping, and reaching
the held motion's last frame starts the down timer. Disc fixtures on
both player rigs cover standing and rolling, a spin, a ceiling fall and
a fatal follow-up. The target search still needs the stealth kill path.
Enemy scheduling and real capture comparisons remain open.

## Kurenai substitution and item tasks (2026-12-29)

Adapted from the supplied `tenchu-kurenai-decomp` at `8ba3a03`,
`src/character/{item_use_substitution,item_use_warp_search,
attachment_substitution_warp,item_acquire_checks,player_substitution,
world_position,ground_round,ground_wall_line,target_angle}.c`,
`src/item/{manager,manager_services,create,initialize,main,delete,
lifecycle,definitions,hit_registration,wooden_dummy,wooden_dummy_move,
physics,caltrop}.c`, `include/wooden_dummy.h` and the model initializers.
The dummy's draw callback changes attack scheduling and expiry and
therefore runs at item task priority even without drawing. A missed
background query leaves a contact count unassigned in the original.
The corrections are zero in that case, so the rejection test is false
for every count. Model readiness is a task input. Only the dummy runs
in the pool so far. Map, sound and trap tasks and other item procedures
remain open.

## Kurenai item sweeps and surface sounds (2026-12-29)

Based on the user's `tenchu-kurenai-decomp` at `8ba3a03`,
`src/item/{cave,collision,terrain,direction,physics,definitions}.c`,
`include/item_physics.h` and `src/character/{player_initialize,
player_initialize_data,ground_attribute,enemy_sound,sequence_events}.c`.
Use the 114 world item records, stage attribute and foot sound tables
from the original disc. Ground calls for thrown items index attributes
with the full byte, so the table view includes the next bytes of the
verified image. Kept the X then Z sweep order, the side contact ground
bit on Z, the ceiling response and early exit on leaving the grid.
Material noises and sound IDs are queued for later AI and audio work.
The disc test supplies a vertical trajectory at the episode 0 start,
separate from any player throw action.

## Kurenai death, drops and victory checks (2026-12-29)

Reference: supplied `tenchu-kurenai-decomp` at `8ba3a03`,
`src/character/{enemy_death,enemy_death_loop,enemy_item_check,
enemy_master_win,item_use_magic,item_drop}.c`,
`src/game/starting_settings.c` and the player technique camera request.
Ported actions 0x20 and 0x21, motion and hit-list timing, enemy counts,
death effects, corpse and drop requests, the delayed substitution check
and win pose selection. The fixture uses both player rigs, including
a nonprimary actor for drop checks, without simulating a live enemy.
The substitution action, physical drops, corpse handling, technique
camera playback and mission result transitions are separate work.

## Kurenai carried items and racks (2026-12-29)

Source: supplied `tenchu-kurenai-decomp` at `8ba3a03`,
`include/{game_flow,carried_items,item_inventory,save}.h`,
`src/items/{acquired,carry_counts,carry_initialize,carry_presets,carry_remove,
player_use,enemy_use,rack,rack_return}.c`, `src/game/costume.c`,
`src/character/player_initialize.c`, `src/survival/items.c`,
`src/tutorial/lesson_data.c` and `src/boss_practice/control.c`.
Load the 111 item definitions and starting selections from SLPS-25384.
Preserve byte arithmetic, slot shifting including the stale tail, double
armor selection, first matching restriction, deferred stage actions and
the omission of slot zero on rack return. The invalid missing-item enemy
search stops with an error at the end of the seven slots, as does returning
an empty list to the rack. No out-of-bounds reads into unrelated state.
Stock conversion is separate from persistent files. The menu, in-game
cursor, item actors and attachment of knuckle models remain to be wired.

## Kurenai guard and light damage actions (2026-12-29)

Ported from the supplied `tenchu-kurenai-decomp` at `8ba3a03`,
`src/character/{action_tables,player_main,player_item_deflection,enemy_damage_guard,
enemy_damage_normal,enemy_damage_init,enemy_damage_helpers,enemy_status_entry,
enemy_damage_effects,enemy_sound,enemy_selector_data,sequence_events}.c`.
The player task now receives mission state and samples the gameplay timer
at the random draws, including voice variants and cut sounds. The
Japanese disc supplies both voice tables and the 23 sound groups.
Uninitialized vectors reused by the original effect code are recorded as
absent until a trace can establish their values. Effects, audio and other
tasks' reactions are requests. The direct fixtures for both heroes check
seven reactions through their return to neutral, including movement,
motion end, life loss and the number of RNG calls. Heavy damage, death,
other status actions and game-wide task scheduling remain separate work.

## Kurenai contact damage dispatch (2026-12-29)

Adapted from the user's `tenchu-kurenai-decomp` at `8ba3a03`,
`src/character/{damage_hit,damage_work,damage_item,damage_sight,damage_transition,
guard_transition,death_dispatch,player_death,human_death,dog_death,bear_death,
attachment_eyes,attachment_assassination,attack_ids,damage_modifiers,poison,
enemy_damage_helpers}.c`, `src/math/{direction,distance}.c` and
`src/collision/background_results.c`. The damage check selects the action and
records its source, owner and target. Paired writes and item, sound, gauge,
shape and effect requests use object IDs. The bear sound request retains the
source ID because the retail caller supplies a pointer in the bone register.
Only mode 1 of the assassination obstruction test is used here. The stationary
target fixture uses a player rig and an explicit Timer 0 sample of zero.
Live task scheduling, reaction playback, item tasks and presentation remain
separate work.

## Kurenai guard decisions (2026-12-29)

Reference: supplied `tenchu-kurenai-decomp` at `8ba3a03`,
`include/game_character.h`, `include/character_enemy_rates.h` and
`src/character/{player_main,player_crawl,guard_window,status,status_time,guard,damage_categories,enemy_think_guard,player_episode,enemy_rate_data}.c`.
Player guard and cling limits and the 40 episode and three difficulty
reaction triples come from the verified Japanese executable at load.
Scalar logic covers durability, receive window, front arc, special checks,
survival override, boosts, and conditional Timer 0 draws. Motion 0x75
breaks out of the special switch without enabling a guard. The decision
alone does not dispatch a contact, reflect an item or play a reaction.

## Kurenai life, kill attribution and mission score (2026-12-29)

Based on tenchu-kurenai-decomp `8ba3a03` from the user's workspace
(unchanged since `7ad678e` for these files),
`src/character/{attack,attack_ids,damage_hit,damage_categories,
damage_modifiers,enemy_stealth_category,life,kaiden_reward}.c`,
`src/score/{counters,result,timing}.c` and
`include/{game_character,enemy_character,score,player_evaluation}.h`.
The three-entry attack ID history precedes guard and damage checks.
Damage and Kaiden reward consume individual Timer 0 samples. There
are separate counters for result points and player evaluation.
The sixth scroll increments a halfword over two flags. Live totals
charge active detection time before that interval reaches the display.

In the high shuriken stealth test, the retail code stores X and Z
at 0x1e775c and 0x1e776c, then clears W and X. No write to Y was
found. The simulation exposes the previous stack value as
`shuriken_facing_y`, initially zero pending a runtime trace. Tests
cover kill ownership, the two RNG calls for an eligible stealth kill,
damage suppression, ID reuse, rank arithmetic and timer boundaries.
Reaction dispatch, live mission timing and result presentation remain
separate from these calculations.

## Kurenai hit tests and contact order (2026-12-29)

Adapted from the supplied tenchu-kurenai-decomp at `7ad678e`,
`src/collision/{hit_dispatch,hit_shapes,hit_segments,hit_lists,
hit_queries,hit_task,hit_prepare,hit_main,hit_caltrops,object}.c`,
`src/math/{line_geometry,vu_vector,distance,direction}.c`,
`src/character/{hit_entry,collision,collision_priority,
collision_response,player_main,player_crawl}.c` and
`include/{game_object,game_character,hit_shape_ops,ps2_vector}.h`.
The hit task precedes player logic. Registered records hold the
preceding attack shapes and body. Only player slot zero participates
in this pass. Enemy lists retain the original one-pass or heap order,
including the unusual child index. The attack gates for enemy pairs
inspect the first slot twice. Reversed endpoint tests, vector/box
argument alias, one-way and owner filtering, four caltrop children
and the definition 49 priority exception are intentional.

Tests include the partially sorted early-out, overlapping breakables,
slot asymmetry, grazing, signed projection and effects of pushing.
The disc fixture uses a stationary target and real motion commands,
with contact on four consecutive ticks for Rin and one for Ayame.
It checks the contact records only. Damage, spawning and the live
task loop are pending. The math uses the portable scalar operations
also used for stage queries and awaits hardware comparison.

## Kurenai ground attacks and specials (2026-12-29)

The user's tenchu-kurenai-decomp `7ad678e` provides
`src/character/{action_tables,pl00_combo,pl01_combo,player_combo_branch,
player_combo_main,player_combo_parameters,player_attack,player_turn_attack,
player_dash_attack,player_down_attack,player_squat_attack,player_hit_cancel,
player_attack_search,player_attack_search_sub,player_target_search,
attack_target_checks,target_checks,damage_angle,damage_categories,
player_neutral,player_run_input,player_step,player_squat_neutral,
player_squat_move,pl01_hide_run,pl00_aerial_attack,pl01_arcana,
pl01_arcana_search}.c` and `src/math/direction.c`. Combo motion IDs,
cancel frames, end frames and blends come from the SLPS-25384 tables at
0x351020, 0x350fd0 and 0x351050. The combo state remembers an early
request, lets later inputs replace it and checks the current frame
after any chain transition. Targeting distinguishes stage and object
positions and tests a downed target's facing only after choosing it.

Isolated tests use both heroes' motion data and cover attack branching,
step cancellation, spear timing, special moves, target order, aiming
and the first Last Arcana input window. These tests provide opponent
state and the chain hit flag explicitly. Attack contact, damage,
stealth priority, equipment motion overrides and follow-up item use
are pending. No ordinary-play comparison yet.

## Kurenai weapon tasks and attack registration (2026-12-29)

Adapted from the user's tenchu-kurenai-decomp `7ad678e`,
`src/character/{attack,attack_ids,effect_lifetime,sequence_events,
player_initialize,player_main,weapon,weapon_create,weapon_lifecycle,
weapon_modelled,weapon_unmodelled,weapon_hit}.c`,
`src/{collision/object,math/interpolation,model/legacy_matrix,
motion/bone_queries,motion/orientation_parameter,motion/matrices}.c`.
WeaponTable is read from SLPS-25384 at 0x34ff80. Each actor owns two
hit slots sharing the most recently activated damage, flags and ID.
The player task registers hits before the later weapon tasks advance
their transforms. Weapon effects end on action change.

Checked the retail MIPS instructions in the supplied executable. The
unprototyped calls in weaponHitParamSet pass a promoted weight in a3
(0x1cef08) but MimeTrans uses f12 (0x12d710). On the ordinary player
path motionUpdateBone loads the model scale into f12 at 0x14403c.
A radius argument replaces it after each vector, sphere or cylinder.
At normal scale this samples the tip. A reduced-scale fixture checks
slot ordering. This is static analysis, pending runtime comparison.

Additional tests exercise dual activation, attack counter wrap, the
difference between the two heroes' late jump attacks, landing across
a motion change, trail state, and restoration. Hit registration does
not yet resolve inter-actor contact or damage. Model-resource task
waits, weapon drawing and spline rendering are pending.

## Kurenai crouch abilities (2026-12-29)

Reference is the user's tenchu-kurenai-decomp at `7ad678e` in
`src/character/{super_stealth,player_special_checks,player_squat_move,
player_squat_neutral,pl00_whistle,pl00_concealment,pl01_search,
pl01_hide_run,status_time,player_main,player_crawl}.c` and
`include/{game_character,save}.h`. Player state accepts the per-hero
save mask, including the four slots with different meanings by hero.
The Japanese dash uses 30 frames before braking and the shared
air steering counter. Rin's status starts on a motion command,
blocks attack input and expires after passing through zero.

Tests on the Japanese start cover the crouching whistle request,
Ayame's search state and release, dash, braking and roll transition,
Rin's concealment effects, input and expiry. Save file I/O, whistle
audio, decoy hit task, map and effect output and interactions with
other actors remain separate work.

## Kurenai ceiling hold (2026-12-29)

Adapted from tenchu-kurenai-decomp `7ad678e` in the user's workspace,
`src/character/{collision_ceiling_attach,collision_ceiling_wall,
collision_normal,collision_floor_dispatch,player_ceiling_action,
player_initialize,status,player_main,motion_control}.c` and
`include/application.h`. The ceiling action uses unanchored motion
selection, terrain and object correction at the model's overhead
height, separate edge probes and Japanese stamina timing. The two
warning phases can request camera shake twice during one update.

A fixture using Ayame and a stage 0 ceiling compares the ability and
precaution gates, manual drop, stamina exhaustion and recharging on
landing. Rumble and camera requests await output integration. Item use
while hanging and hardware comparison remain to be done.

## Kurenai attachment to walls (2026-12-29)

Reference is tenchu-kurenai-decomp `7ad678e` from the user's workspace,
`src/character/{attachment_dispatch,attachment_check,attachment_move,
attachment_direct_easy,attachment_direct_extra,attachment_direct_ground,
ground_wall_line,ground_round,ground_probe,collision_normal,
player_attachment,player_attachment_helpers,player_special_checks,
player_neutral,player_run_input,player_guard_pose,player_squat_move,
player_rolling}.c`, `src/stage/ground_line_adaptive.c` and
`include/{game_character,player_hanging}.h`. Entry selects a normal then
checks each shoulder. The second terrain clearance starts at the actor.
Movement reuses the old wall plane on an open trailing shoulder and
tracks corner state, turn cooldown, camera heading, stage gimmick holds,
whistle and stealth cloth motion states. The item manager must consume
whistle requests and handle sound delay and RNG. Item use and camera
presentation are pending.

Tests exercise both hero rigs in isolation at the east entrance of
the episode 0 tunnel. A standing approach selects the adjacent wall
first. The traversal test therefore starts crouched. The wall fixtures
cover both lateral directions, blocked travel, letting go, rolling
off and Rin's whistle request. No hardware comparison or complete
corner and special ability coverage is claimed.

## Kurenai crawl regions and movement (2026-12-29)

Reference is the supplied tenchu-kurenai-decomp `7ad678e`, in
`src/stage/{map00,map03,map04,map07,map50,region_data,crawl_regions,
event_blocks,event_query,player_queries}.c` and
`src/character/{player_squat_move,player_crawl,player_crawl_checks,
player_crawl_helpers,player_crawl_action,player_main}.c`. The loader
uses the verified SLPS-25384 stage procedure slot at offset 28 and
reads each 28-byte region record from the player's disc. The stage 3
procedure also serves selector 25. Event grid 1 uses the same floor
and inclusive edge indexing as the existing Area reader.

The scalar player retains the shared ledge and crawl anchor, four-frame
entry count after initial detection, unsnapped stage position during
entry, separate control path inside the corridor, and action 12 during
exit. The voice target helper always returns null in the reference.
Fixtures cover both directions in episode 0, the episode 2 judgment
gate and differing stage 7 entrances by episode. Stage load, cutscene,
judgment and primary player state are caller inputs. Item use and
other actor interactions are pending.

## Kurenai evasive actions (2026-12-29)

Based on the supplied tenchu-kurenai-decomp `7ad678e`,
`src/character/{player_squat_neutral,player_squat_move,player_squat_turn,
player_step,player_rolling,player_rolling_select,fall,collision_normal,
collision_squat_wall,collision_cave,ground_round,movement,player_main,
status,status_time,target_turn,player_jump_attack,sequence_events}.c`
and `include/game_character.h`. The port uses shared step and run speed,
sequence and roll damping, and the same fall state for leaving the floor
mid-motion. Crouch movement uses separate X and Z clearance tests. Step
and roll choose different sides at the four diagonal boundaries.

Both heroes use disc motions in the episode 0 isolated fixtures. Tested
crouched movement, the turn, all four steps and rolls, crouch cancellation
and return to standing. No actor, attack or environmental interaction
is inferred. Crawl and wall attachment, item, stealth and ability checks
are pending. Offset status tracks the prohibition timer only.

## Kurenai ledge movement (2026-12-29)

Based on the supplied tenchu-kurenai-decomp `7ad678e`,
`include/{game_character,player_hang_probes}.h`,
`src/character/{attachment_hold,hold_roof,hold_normal,hold_optional,
hold_square,hang_ground,hang_ground_x,hang_ground_z,hang_ground_wall,
hang_space,ground_flags,target_angle,player_hanging,player_hanging_angle,
player_hanging_turn,attachment_hanging_floor,attachment_hanging_move,
collision_hang_floor,collision_hang_clearance,hanging_height,
collision_floor_dispatch,ground_wall_dispatch,world_position}.c` and
`src/collision/{background_results,background_copy}.c`. The Rust probes
preserve direct versus near hit priority, signed axis ordering with a
shared terrain probe, interpolated edge heights and the wider stage 3
side probe. The Japanese hanging height offset returns zero.

Isolated tests cover slope and climb clearance, plus catches, pull-ups,
two side directions, release and loss of support on episode 0 terrain
using both player rigs. They do not exercise a retail replay, all roof
types or a grapple. The camera task still needs to consume the height.

## Kurenai airborne player updates (2026-12-29)

Based on the supplied tenchu-kurenai-decomp `7ad678e`, specifically
`include/game_character.h` and `src/character/{player_jump_select,
player_jump,player_jump_wall,attachment_triangle_jump,player_jump_attack,
player_jump_cancel,jump_orbit,player_fall,movement_main,collision_normal,
ground_wall_dispatch,collision_sky_wall,collision_floor_dispatch,
collision_fall,collision_head,collision_ceiling_attach,world_position,
motion_control,action_tables}.c`. Rust uses the disc jump profiles and
the speed and angle shared with sequence commands. The sky wall pass
keeps the repeated lower contact contribution, upper and lower probe
order, ceiling correction and aerial push limit. Ground and object
contacts preserve the distinct landing and steep face paths.

Isolated tests cover both player rigs in episode 0, including standing,
running and second jumps, attack animation and two fall heights. The
fixtures record native timing. They do not validate retail play or combat
outcomes. Hooks for holding ledges, rope movement, ceiling actions after
selection, actor contact, stealth and effects still need integration.

## Kurenai grounded locomotion (2026-12-29)

Uses the user-supplied tenchu-kurenai-decomp `7ad678e`. The original
selection and action branches are in `src/character/{action_tables,
player_initialize,player_main,input_checks,command,action_control,
player_neutral,player_guard_pose,player_run,player_run_input,target_turn,
movement,motion_control,sequence_events,world_position}.c`. See also
`src/motion/{sole_height,sole_offset}.c` and `src/collision/object.c`.
The direction table, capped initial turn, run-mode delay, independent
lock-on and camera headings, idle timer and guard release are Japanese
timing. Motion events apply movement, damping, part masks, guard bits
and cloth flags, with other effects queued for consumers. The initial
base rig is the first present detail entry. The original default pose
fallback and special survival and enemy sole-offset exceptions remain
to be integrated when those actors and modes load.

The isolated player task covers standing, guard, walking, running and
lock-on movement. The caller supplies camera and target state. The fixtures
use the original pad reader, episode 0 floor and two hero definitions.
They exclude other actors, interactive stage objects, items, attachment,
damage and the higher-priority stealth and offset checks. No unsupported
action is advanced by substituting a grounded animation.

## Kurenai gameplay motion (2026-12-29)

Reference is the supplied tenchu-kurenai-decomp `7ad678e`, specifically
`src/motion/{initialize,select,select_blend,execute,game,blend,
blend_initialize,bone_queries,matrices,update_requests,speed_parameters}.c`,
`src/model/{skin_initialize,skin_request,bounds}.c`,
`src/math/{direction,interpolation,quaternion,vu_matrix}.c`,
`src/math/rotation.cpp`, `src/vu/resident.vsm` and
`src/character/{sequence,sequence_events}.c`. Compared the earlier
`tenchu-rfd/src/model/motion` implementation for clock behavior.
The Rust state keeps the Kurenai key layout, VU0 product ordering,
27 bones and two extra joints, partial pose updates, blend delays, root
motion, slow frames, action sequence cursor and loop/hold distinction.
The clock runs with Japanese game timing. The simulation performs the
bounds updates at the original model request step.

The initializer reads a second row even on the 45 single-sample entries.
The next header or padding is read within the validated motion bank. The
per-tick path uses the zero frame. The disc fixture checks playback duration
and finite matrices for all 1,841 entries, including motion-only banks
exercised on the first rig, and footstep timing across two loops on the
two player rigs. It does not compare a hardware pose trace. Host sin, cos,
acos, atan2 and float arithmetic may differ from EE and VU results.
Parented props, undriven bind poses, cross-rig sole correction and the
rendering of skin packets require additional work.

## Kurenai character parts (2026-12-29)

TgMD presence bits and their initial values use tenchu-kurenai-decomp
8ba3a03 include/model_file.h and src/model/{file_mapping,skin_bind}.c.
The count for each shape channel precedes the missing-detail fallback.
Both initial binding and model changes restore that slot's parts mask.

## Kurenai character banks (2026-12-29)

The supplied tenchu-kurenai-decomp `7ad678e` provides `charctbl`
at 0x2b4a90, `include/{model_loading,model_file,model_data,model_bones,
motion_data,motion_sequence,game_character}.h`, the model load task and
skin initializer, `src/motion/{directory,select,execute}.c`, and
`src/character/{sequence,sequence_events}.c`. The Rust loader reads the
81 resource slots in ARC/CHARA.BIN. Slots can share byte ranges. Across
the slots the user image contains 129 KMDs skeletons, 1,841 clip entries,
1,808 present sequences and 9,289 commands. Each TgMT index includes
both directory words. Single-sample KMTv records encode -1 and 1 in
the length fields. The 27-key rows use a different layout from the
earlier games in `darkness/motions/ps2.rs`. The table contains 64-bit
sequence masks. Opcode 51 inherits the preceding command length within
a call. All four occurrences on the Japanese disc advance by eight bytes.

Audit counts skeletons and timed records and resolves both player motion
lists. Optional meshes, model packets, textures, skin deformation, TgKP
accessories and execution of the decoded commands remain separate work.

## Kurenai standing player collision (2026-12-29)

The reference is tenchu-kurenai-decomp `7ad678e`, supplied by the user.
The new `tenchu-kurenai/src/character` modules use the physical fields
from `include/{game_character,player_ground_vector}.h`, the position,
body cylinder and life setup in `src/character/player_initialize.c`
and `src/collision/object_initialize.c`, and the action counters from
`src/character/action_control.c`. The source update order comes from
`src/character/{movement_main,collision_normal,ground_push,
ground_wall_dispatch,ground_player_move,ground_extra,ground_wall,
ground_wall_hit,ground_wall_out,ground_round,collision_floor_dispatch,
collision_player_floor,ground_flags,ground_attribute}.c`.

The current path covers unpaired standing movement on the Japanese disc.
Wall queries use the wider margin even for the player. The floor probe
uses the player margin. Ground contact position can differ from the height
used for correction. The C caller can read an unwritten material byte
outside the grid. The port retains the previous type there. Action 0x19
is selected on walking off an edge. Airborne, attached, crouched, paired
and swimming motion use other paths. Animation and actor interactions
still have to provide the inputs to this step.

## Kurenai background object collision and player ground (2026-12-29)

The user-supplied tenchu-kurenai-decomp at `7ad678e` provides
`src/game/{selection,direct}.c`, the BOH layouts in
`include/background_collision*.h`, and the archive control, data and load
code in `src/collision/background_archive_*.c`. The loader shares the
checked RFD group directory reader, then decodes the Kurenai face
coefficients and bounding spheres. The selected archives have flat
directories. The port rejects a nonzero spatial tree root. Episode 19 has
a background entry but no stage selection. Episode 20 selects BOH bank 8.
The original archives have 28 repeated-vertex triangles with a specific
NaN coefficient pattern (2 in bank 2, 10 in bank 5, 16 in bank 7). Keep
the bits and directory indices intact. Host float comparisons reject
their projections. PS2 behavior on those faces remains unverified.

The queries follow `src/collision/background_{bounds,group_search,
query_eye,query_nearest,query_wrappers,face,copy,results,plane,ball}.c`,
`background_{intersections,contact_query}.inl`,
`include/{background_intersection_helpers,ps2_normalize}.h` and the
VU0 BOH routines in `src/vu/resident.vsm`. Rust preserves packed plane
coefficients, the one-normal offset, separate line and perpendicular
contacts, query-specific edge margins, directory ordering and the
recomputed result normal. Rounding near thresholds still needs comparison
on PS2. Group movement and destruction depend on the stage object updates.

Player floor height, ground sight steps and the overhead hit probe follow
`src/character/{ground_altitude,ground_probe}.c`, using the final loaded
grid spacing from `src/stage/ground_read.c`. The player uses a different
steep-cell test and material corner from the general height query.

## Kurenai player data, input and random streams (2026-12-29)

Reference is the user-supplied tenchu-kurenai-decomp `924c6d4`. The Rust
loaders in `tenchu-assets/src/kurenai/{input,player}.rs` use the verified
ELF data at `cmd_tbl`, `glb_BasicCommandList`, `Pl00_param`, `Pl01_param` and
`glb_playerJparam`. Action addresses indicate availability only. The
layouts and indexing follow `include/{cheat,player_control,game_character}.h`,
`src/game/selection.c` and the character definition, action, player motion,
neutral blend and jump tables under `src/character/`.

The simulation follows `src/pad/{initialize,update,clear,read,repeat,
vibration,cheats,cheat_data}.c` and `src/character/{pad_mapping,player_main,
command_data,key_command,command}.c`. Connected samples start at the
successful controller-read boundary with active-high PS2 buttons. Digital
and analog press rings retain six frames, including across PadDataClear.
Per-button menu repeats and whole-mask repeats use separate timers.
The character recognizer looks back from the preceding frame and gives
buffered Square priority. Charging emits six frames beginning one tick
after release. The port returns matches to the caller. The effects of
commands and menu codes still depend on their respective game states.

`src/math/{random,effect_random,direction,scalar,sine_table}.c` and
`include/game_math.h` supply the arithmetic. Gameplay random draws take an
explicit Timer 0 COUNT sample, retaining all 32 state bits and wrapping
signed products. Effect seeds are independent. The sine table retains the
original f32 accumulation order and one-turn correction. Rust's sin and
atan2 stand in for the SDK functions. Hardware timing and exact SDK
transcendental results remain unverified.

## Kurenai save data and options (2026-12-29)

Used the user-supplied tenchu-kurenai-decomp 8ba3a03, include/save.h,
src/save/{defaults,state,requests,request_data,checksum,read,write,
menu_requests,time}.c and src/menu/{option_main,option_controls,
option_config}.c. The SLPS-25384 data file BISLPS-25384Kurenai has
0x1174 bytes with version 1100. Its XOR covers bytes 0..0x1170,
excluding the reserved halfword and the checksum. The ISO fixture
checks a new campaign against glbSaveDataDef at 0x2c0180 before
the checksum is written.

The PC adapter uses Tenchu Native's campaign catalog, atomic file
replacement and a host local BCD clock. It accepts individual extracted
data files. Icons, card images, card formatting and hardware messages
remain outside this adapter. No save or disc data is bundled.

## Kurenai disc and ground (2026-12-29)

The user-supplied Japanese Kurenai decomp at `0a13a59af` is the source for
this port. Its `config/images.json`, the original ELF program headers and
symbol table identify SLPS-25384 and the data layout. The file-backed LOAD
segment begins at offset 0x80 for 0x100000, as in WoH. The port checks the
executable digest before reading its data. There is no execution of original
code or build dependency on the decomp. Checked the earlier PS1 references
(tenchu-decomp-glitch-research `05b3cf5a0`, tenchu-decomp `78c1d9725` and
tenchu-viewer `677cdc1`) for these formats and found no Kurenai implementation.
The existing ISO/ReadAt path, PS2 address mapping and signed event cells
come from Tenchu Native `b483a3ee`. RFD's strict grid validation is retained.
Kurenai accepts a zero floor height on single-floor grids.

- `src/stage/{initialize,selectors,map*,background_read,background_stream,
  ground_read,event_blocks,event_query}.c` and `include/stage{,_resources}.h`
  describe the three independent stage tables, initial SMP blocks, SSP
  event grids and K2V banks. The THIT height array is indirect here. The
  position at `SingleStartPos` follows `src/character/player_episode.c`,
  `player_initialize.c` and `player_initialize_data.c`. Stage row 18 is
  null. Row 20 uses start 18. An occupied row need not be a story mission.
- `src/stage/ground_{select,cell,vectors,vertex_query,height,line,
  line_adaptive,sphere,trace_data}.c`, `include/{ps2_vector,stage_ground_vector}.h`
  and `src/math/{direction,vu_vector}.c` supply the queries in
  `tenchu-kurenai/src/ground.rs`. The height test uses the first three
  vertices, even on the far side of the diagonal. The fourth vertex
  participates in line checks. Height and quad queries return attributes
  from different corners. Both line tests advance in 20-unit steps and
  report an out-of-grid sample separately from a surface hit.

Tests cover source boundaries and decoded retail data. Host f32 operations
have not been compared bit-for-bit to the PS2 FPU and VU. These checks
do not cover object collision, actor movement or ordinary play.

## RFD extra-mission source inventory (2026-12-26)

`tenchu-rfd/src/extra/catalog.rs` uses the existing disc readers rather than
embedding mission tables or assets. Gaisen stage identities, starts and
layout numbering follow `WORLD.C` (`CreateStage`) in tenchu-decomp
`78c1d9725` and tenchu-decomp-glitch-research `05b3cf5a0`. The authored
`IE_1`–`IE_3` files retain their source enemy and pickup records; random
selection is not a fourth authored layout. Both heroes' CAD sequence
identities come from the player's disc. The viewer at `677cdc1` was also
reviewed for the existing source-coordinate convention; no viewer code
or TAS ownership machinery was imported.

Tenchu 2 graph traversal follows `src/game.exe/campaign.c`,
`campaign_data.c` and `include/sequence.h` in the read-only
`tenchu-2-decomp` `3d23f71`. Follow explicit success and failure links,
including appended rows 252–257 and the ending movies after the results.
Independent mission boundaries are the next mission start, rather than
the first results row. The unused E88 row at 152 has no incoming links;
the JP disc has its CAB but lacks the scene's ARC and StoryMapTable entry.
The final zero record at 258 is not an ending. Both remain in the inventory
as unassigned rows instead of being inserted into a mission.
The catalog and its disc-backed parser checks do not establish playable
RFD missions or ordinary-play equivalence.

`extra/source.rs` reads source terrain and fixed placements independently of
PS1 character and rendering resources. Gaisen's shared `stage::Construction`
reader retains the original `STAGE.CON` record indices, clone references,
selected ACM file and fixed actors/items, following `WORLD.C` in the two
T1 references above. The pirate mission also retains `BALMER.ACM` for its
boss arena. The original Gaisen mission loader uses the same parser.
T2's shared `level::Structure` reader follows `terrain_init.c` and
`map_object_load.c` in `tenchu-2-decomp` `3d23f71`: sequences 179/216 use
`map2.mcd`, 245 uses `map3.mcd`, and each gameplay/event sequence keeps its
own OSD/OBJ variant, bounds, interactive objects and trigger links. The
original T2 level loader uses the same selection and parsing. These are
inputs to the RFD remakes, not converted RFD geometry or a playable map.
The scene-only path resolves `Script::area` and the existing Japanese
StoryMapTable fallback before reading scenery, without loading scene actor
meshes or textures. All 146 reachable event occurrences retain their source
sequence context, including the five uses of shared event resources.

`extra::Prepared` and `runtime/extra.rs` install new geometry into the native
RFD runtime using a separate stage identity, BOH groups, background strip
buffers and the normal PLAY tasks. Collision headers and draw batches reuse
the existing `collision/archive.rs` and `model/stage` implementations. The
footstep palette is the retail mansion palette, with no shared mission events
or archive span. The extra path releases its own resources without awarding
retail campaign progress. This is an engine entry point, not completed missions.

`extra/source/terrain.rs` converts walkable ACM/MCD footprints, slopes and
4-by-4 masks into native floor planes. The coordinate and slope conversion
reuse this project's `tenchu-core::terrain::node_level`, T2 terrain query,
`tenchu-pc/src/debug/terrain.rs` and `tenchu2/native/inspection/surfaces.rs`.
Game coordinates divide by ten; ACM/MCD node coordinates are already native
RFD units, with positive-down Y. Blocked footprints are excluded from these
floor fixtures; walls, pits, scenery and objects still require the remake.
Owned-disc fixtures cover native loading, collision, drawing and release,
not ordinary-play verification or complete missions. Gaisen fixture entry
positions follow the opening CAD's final explicit hero placement; Cross the
Checkpoint's boot position is outside its intended walkable floor.

The native extra-stage actor path uses RFD's existing roster, model loader,
response dispatch, patrol interpreter and ambient-animal tasks. Its placement
and command encoding follows `enemy_data.h`, `enemy_command.cpp`,
`enemy_spawn.cpp` and `enemy_responses.cpp` in the read-only
`tenchu-3-decomp` at `f01592e`. No reference repository was modified.
Actor resource requests use DEFAULT.XBE profiles and animation-bank references;
weapon dependencies reuse the verified RFD custom-wave lists. Unlike the
playable-fighter lookup, the actor lookup rejects unknown type IDs.

`extra/source/population.rs` records explicit remake choices, not original
character identities: T1/T2 source slots and kinds remain separate from the
selected RFD actor/response IDs. The choices use the local RFD model catalog,
T1 `game_types.h` in `78c1d9725` and T2's disc-backed actor registry. The
names and source roles still need visual review as part of complete missions.
Authored patrol points reuse `tenchu-core/src/actor/patrol.rs` and
`tenchu-core/src/tenchu2/ai/patrol.rs` as references; each route returns home.
T2 source pauses use 30 Hz ticks and native RFD pauses use 60 Hz ticks.
Cat/rodent replacements use templates from RFD's own animal tables. T2 shark
and chicken records are retained separately as unresolved special actors;
they must be implemented before a completed mission can be offered.
The expanded map fixtures check native resource loading, floor contact and
roster allocation, and remain distinct from playable-mission validation.

`extra/source/walls.rs` uses opaque vertical source map panels as invisible
collision blueprints, with both collision windings and authored openings.
It does not submit PS1 scenery or textures to the renderer. World transforms
and quad ordering follow the existing Gaisen/T2 map renderers. T2's shared
`Structure::geometry` factors the original grid-to-MDL load out of `Level`;
both callers retain the same authored cell positions and model records.
The extra-stage below-map boundary uses RFD's existing pit/death tasks and
resolves failure through ordinary cleanup, without a retail stage-31 scene.
Owned-disc checks cover all 33 T1 layouts and 56 T2 gameplay variants with
these collision panels, plus isolated doorway and pit-cleanup fixtures.
They do not establish visible remakes, complete missions or ordinary play.

`darkness/props.rs` shares I.CON section decoding with the native legacy model
loader. It follows `model/legacy_mesh.cpp`, `legacy_draw.cpp`,
`legacy_files.cpp`, `results/flower.cpp` and the item-room callers in the
read-only RFD reference `f01592e`. The catalog retains the native paths,
normal/color formats, material texture indirection, triangle ranges and
packed vertex colors. Cloth `.nu` files remain a distinct resource type.
The owned-disc palette check covers all 498 distinct legacy mesh paths.
`extra/scenery.rs` places these RFD meshes into the remake's static scenery;
source collision remains separate. Native local mesh vertices use positive-up
Y, while gameplay placements and collision use positive-down Y, as in this
project's `model::flip_y` and `model::placement`. Extra-stage BGM submission
performs the same conversion at the rendering boundary. No exported mesh,
texture or disc data is included in Git.

The provisional Gaisen construction view identifies source materials through
the existing `tenchu-pc/src/visuals/catalog.rs` texture-region rules, now shared
in `tenchu-assets/src/texture/region.rs`. Source pixels identify the authored
material only; rendered pixels come from the user's RFD texture containers.
Initial material assignments use the local campaign art inventory and its
semantic authoring notes. They remain subject to visual review; they are not
an assertion that every architectural component has been rebuilt. Invisible
source materials stay invisible. New timber details use RFD's wood palette;
barrels and pots reuse native I.CON meshes. Construction views report each
unreplaced prop explicitly. They have no mission objectives or cutscene
playback, and do not establish a completed mission or a playable release.

Extra scenery's explicit texture bindings retain the full T.CON member path.
Native RFD areas can use different images with the same basename (for example,
`mapobj00.con/taru.dds` and `st00_a00.con/taru.dds`). These bindings use the
existing archive read/upload/release operations but stay outside the retail
shared-name overlay table. Draw parts and image metadata keep the native
basename for RFD's material effects and Modern water/foliage recognition.
The owned-disc fixture checks distinct source pixels, draw
bindings and release, alongside the unchanged retail basename binding.

The T2 construction view uses the existing sequence-aware `Level` loader for
its collision, architecture and source material identities. The provisional
table covers 1,845 architecture identities reviewed from the local JP disc
catalog. A wider native palette separates masonry, rock, bark, snow, foliage,
tatami, cloth, rope and other materials, with explicit atlas crops and native
alpha-test settings. T1 assignments also use the existing semantic authoring
notes and private source-image review. These tables contain identities and
RFD member names, not source or generated pixels. Map 22's architectural statue
still has a provisional stone surface and is reported as unfinished alongside
the unreplaced static/dynamic props and special actors. Construction coverage
does not establish complete scenery, hazards, objectives or cutscenes.

Extra backgrounds split across the existing eight native area mesh/draw slots
when they exceed one six-group mesh. Their native per-group vertex, index and
material limits remain unchanged. All area buffers use the ordinary native
stage release path. T2 map 6 exceeds the single-mesh limit after adding timber
details; its fixture checks preservation of every visible triangle and release
of both area slots and their native texture bindings.

Extra-stage checkpoint capture reuses the existing immutable shared-resource
encoding for `Arc<Prepared>`. Consecutive captures retain one encoded map while
native task/RAM state remains mutable. The large T2 construction fixture checks
resource identity and restore/replay continuation through the native checkpoint
codec. This does not establish extra-stage multiplayer or ordinary-play parity.

The extra-stage T2 objective adapter follows `mission.c` in the read-only
`tenchu-2-decomp` at `3d23f71` and the existing scalar T2 mission implementation.
It keeps authored success/failure links, last-match actor targets, the first
target's player fallback, source population groups and signed region tests.
Replacement combat uses native RFD health, including a strict native half-health
threshold. A missing/unloaded native actor is not a defeated target. Observed
deaths remain available after the native roster releases their tasks.
The native mission timer polls once per two active 60 Hz ticks; paused or repeated
timer callbacks cannot advance an objective. Shared spatial checks consider
living native players, while pending outcomes wait for their active actions.
Native sighting counts feed the source reach/kill-quota detection precedence.
The optional entry currently ends through stage-31 cleanup; retained source
scene links are not yet played. It is not a finished mission or menu selection.

The extra-stage T1 director reuses the existing scalar `Game::step_cinematic`,
`game/events.rs` and CAD interpreter, following the read-only Gaisen WORLD.C
and game_types.h references above. Its completed source roster supplies the
bindings; placement-file slots are not actor IDs. Native RFD actors retain
their combat, health and patrols. Source events observe proportional health,
native positions, sightings, kill statistics and actual native death-animation
progress at 30 Hz. Grounded event Y uses the
nearby native support plane: RFD's animated body anchor can sit above an exact
source trigger-cell boundary, without moving the native actor or its collision.
Scene actor commands also report zero-wait placements, which must be transferred before the next
observation. Hidden story actors keep their source no-floor sentinel until
activation; only the native loading anchor uses the authored story height.
During a scene, the native bridge holds actor updates, applies authored roots
and cameras, and resumes RFD actions afterward. Native failure requests wait
for the source death sequence before stage-31 cleanup. Immutable source scene
resources use the existing checkpoint capture codec. The T2-hosted Gaisen
director and its isolated route fixtures were reviewed as behavior references;
no T2 World, controller or physics machinery was imported into RFD.
Scene props and effects are still pending. S1/S2/ARROW remain explicit special cast identities.
It does not establish finished cutscene presentation or ordinary-play parity.

The T1 dialogue/subtitle adapter uses the existing source `audio::Catalog`,
`audio::Stream` and cinematic text interpreter, including localized XA tracks
and Japanese/Tanka bitmap glyphs from the supplied disc. The caption canvas
contains only the source text sprites, with their original opaque nonzero
texels and color modulation. Native RFD draws that canvas after its ordinary
world pass, below the paused menu, with the original letterbox and additive
screen fades. Repeating source music is excluded from the dialogue bank.
The fractional voice cursor advances with active native mission ticks and is
captured with the owned source director. Pause, restore and GPU pixel checks
are distinct from complete scene or ordinary-play verification. No decoded
audio, font atlas or generated image is included in Git.

Native scene pose sampling follows `model/motion.cpp`, `model_motion.h` and
`stage/actor_animation.cpp` in the same read-only RFD reference. Common motions
use the replacement actor's own animation directory and V2 banks; action choices
come from this port's verified patrol, movement, air, hit and combo handlers.
Sampling follows the source clip's progress without running native animation
events, combat or a second root displacement. Weapon visibility follows the
source scene's drawn state. The existing PC PlayStation-to-S4 pose conversion
is shared in `tenchu-rfd/src/retarget.rs`; bespoke choreography uses source joint
rotations on the RFD mesh, retaining native bone lengths and bind transforms.
The source pelvis height scales to the replacement body's proportions.
Original-animation fallbacks remain provisional until the per-scene replacement
and visual review is complete; this is not a claim that all available RFD
scene assets have been exhausted. Native skin, clothing and weapon assets
remain disc-backed. The full 41-motion CAD inventory uses the read-only
`tenchu-decomp/tools/motion_catalog.py` parser and supplied local disc data.

The T2 extra-scene bridge reuses the scalar `tenchu2::story::Playback`, source
motion spline tables, presentation commands and decoded dialogue from the
supplied disc. Event model identities follow `src/game/event.bin/story_model_names.c`
and `include/story_resource.h` in the read-only `tenchu-2-decomp` reference
at `3d23f71`. Scene IDs are distinct from the gameplay actor directory. Humanoid
choreography uses the shared pose converter, T2's verified joint permutation and
native RFD meshes and bone lengths. Unmapped props, animals and effects remain
explicit; the cast inventory is not a finished replacement or visual audit.
Native scene projection converts the source fixed-point camera, including roll,
to RFD's render matrices at the presentation boundary. Source scene updates run
at their nominal rate independently of draw cadence. The mission route owns the
selected source graph and stops at its mission boundary, requesting each area,
scene or presentation from the frontend only after native cleanup. No source
gameplay world or controller runs in the RFD scene bridge.

Area transitions retain owned copies of the RFD player's health, item wheel,
equipped item and mission statistics. Restoring equipment uses the existing
native attachment and motion handlers from `actors/player/loadout.rs`; wheel
selection and transient pickup state are rebuilt for the new area. Native
health gauges are synchronized without replaying damage or equipment costs.
T2 Tatsumaru routes select the RFD playable profile 86 while retaining a valid
retail campaign selector. The source scene RNG is retained across event rows.
These are optional mission adapters, not imported T2 gameplay state.

Full checkpoint replay exposed unordered archive metadata in `Files::capture`:
restoring a HashMap could reorder the same open containers and their encoded
directories. The six container types now use an ordered map, preserving their
contents and native access while making checkpoint bytes stable. The regression
checks both a retail RFD mission and the large extra map with active objectives.
The retail comparison also exposed the same ordering issue in weather tasks.
Task-address registries now serialize their entries in ascending address order;
native task scheduling, runtime lookup and update order are unchanged.

## PlayStation 2 (2026-12-26)

The PS2 frontend shares the Vita port's mission flow, original game
state, projection, visibility, poses, HUD and XA playback. The projection
and depth cue use the same Gaisen references recorded below. The GS
backend takes the same clipped triangles as the Vita rasterizer and
uploads indexed pages and palettes from the player's PS1 VRAM image.

The device boundary and GIF packets follow the [PS2SDK](https://github.com/ps2dev/ps2sdk)
headers for libpad, audsrv, graph, draw, DMA and `gs_gp.h` shipped with
[PS2DEV 2.0.0](https://github.com/ps2dev/ps2dev/releases/tag/v2.0.0).
`packaging/ps2` adapts the pinned Rust standard library's single-threaded
backends, bridges o32 to the SDK's n32 ABI and adapts LLVM instructions
using the R5900 assembler as reference. The ELF embeds PS2SDK's usbd,
usbhdfsd, libsd and audsrv modules.

## PlayStation Vita (2026-12-26)

The handheld frontend uses this project's scalar Gaisen simulation, asset
readers, mission visibility, actor poses, effect materials and sound mixer.
The software renderer uses the projection distance and depth cue in
`tenchu-core/src/projection.rs`. Checked against `src/main.exe/tuning.h`
in tenchu-decomp at `78c1d9725` and tenchu-decomp-glitch-research at
`05b3cf5a0`, and `src/fog.rs` in tenchu-viewer at `677cdc1`. No code
from those trees was copied into the Vita crate.

Platform declarations follow [VitaSDK](https://github.com/vitasdk/vita-headers/tree/ebc8f4f7ac8313fe4f74ca95724116b224bad184/include)
controller, display, kernel, power and audio headers. The LiveArea layout
follows the SDK's hello_world example and uses the project's Cut seal.
`packaging/vita.nix` records the toolchain, runtime sources and notices.

## Gaisen mission hints (2026-12-22)

In `../tenchu-decomp` at `78c1d9725eb5bd7da87b974ab87a3395f36619d8`,
`src/main.exe/WORLD.C` (`CreateStage`) reads the stage title immediately
after equipment selection. The port follows `TITLE_SPRITES_PTRS` at
`0x80012090` in SLPS-019.01 MAIN.EXE for each language. The 320×240
TIM includes the title and hints. Image 45 supplies the logo at the
center-relative position (52, 67). The prompt uses the disc font and
the four corner colors of `FILEIO.C` (`cbAccess`), advancing by eight per
frontend tick. Its right edge follows the original 72-pixel access image
at (214, 217). Waiting for confirmation and adapting the button label to
the menu settings are new to the port.

## Return from Darkness disc identification (2026-12-20)

The reference ISO and `tenchu-3-decomp` f01592ee `tools/xbe.py` agree
on the reference file digest. Checked the USA/Asia, Europe/Australia
and Japanese title IDs against the [Xbox title database](https://mobcat.zip/XboxIDs/).
The reference file's region mask and digest differ from the catalogued
USA/Asia file. The Rust game uses its data tables.

The game-data SHA-256 in `tenchu-assets/src/darkness.rs` covers bytes
4 through 19 of each 56-byte section record in order, then the file
contents of `.rdata` and `.data` without alignment padding. Verified
section extents with the read-only XBE reader above. A local diagnostic
filled the code and other sections outside these ranges after the header
with a sentinel before building the Rust tables. All reference encounters
and boss checks passed. Only the digest is stored in the repository.

## Tenchu 2 and Return from Darkness network play (2026-12-20)

The shared rooms extend the Gaisen client, relay and GGRS transport in
`tenchu-pc/src/netplay`. Two-device games advance with confirmed inputs.
Return from Darkness enters the existing title flow and uses both local
ports, following `title/multiplayer_art.cpp` and `stage/player_starts.cpp`
in the supplied tenchu-3-decomp f01592ee. No Xbox service code is involved.

Tenchu 2 co-op is a new optional mode. It reuses the native Japanese game's
controller programs in `tenchu-core/src/tenchu2/ai/behavior.rs`, the two
controller slots and the stage's existing character resources. Two copies
of the stage hero share the mission. Independent cameras, target selection,
team defeat and either player reaching a goal are port-specific rules. No
retail multiplayer equivalence is implied.

## Return from Darkness defeat scenes and gameplay checks (2026-12-20)

Restored character-specific dispatch in `runtime/failure.rs` using
`tenchu-3-decomp` f01592ee, `src/results/rikimaru_scene.cpp`,
`src/results/tesshu_load.cpp` and `src/stage/stage_layers.cpp`. The earlier
adapter at ae3ef3b7, `crates/tenchu-rfd/engine/failure.cpp`, distinguishes
Rikimaru's camera address from Tesshu's load and view commands.

The disc fixtures in `tests/reference.rs` use the earlier adapter at
ae3ef3b7 with the supplied f01592ee sources as the reference on Linux x86-64.
For each story selection, pair layout 0, 1 or 2 with the same difficulty.
Hash the public state, actor records, sound samples, animation clocks and
visibility queries each tick. Compare the 360 ordered hashes as one digest.
The second run moves the player near the closest living actor in categories
1000–9999. Scripted events prevent this in four selections. The suite stores
only numeric checks and loads the game data from the user's disc.

Samurai Mansion uses the stage 29 event boxes from `events/bonus.rs` and
the target models from `results/clear/extra.rs`. The boss and results
timings and the final RNG values are from the same ae3ef3b7 build.

## Return from Darkness bonus mission portal (2026-12-20)

Restored the stage 17 opening heading from tenchu-3-decomp f01592ee
`src/stage/stage_wind.cpp`. Checked the two visible faces of the portal
beam against the earlier adapter at ae3ef3b7.

## Return from Darkness WebGPU model shaders (2026-12-20)

Ported the actor, camouflage, distant, highlight, key_blend, legacy, pose, shadow and vertex_color NV2A programs from the supplied tenchu-3-decomp f01592ee src/model/shaders. WebGPU retains homogeneous clip position and handles perspective division. Preserve the two-joint row ordering, pose interval, capture normal offset and two specular terms. The local WGSL replaces the Python translation and Nix no longer fetches the reference sources.

## Return from Darkness Native Rust application and task dispatch (2026-12-20)

Ported the local application, actor, stage, menu, item, draw, sound and task adapters from a485db89. Used the user-provided tenchu-3-decomp f01592ee declarations and Clang syntax and layout reports to recover typed argument widths, field offsets, initializers and callback signatures. Grouped shared action handlers and specialized the game-over and portrait paths in Rust. The 32-bit data and temporary offsets belong to one Rust game instance, including on wasm32. Core updates, callback selection, data setup and presentation no longer compile or run C++, wasm2c, or a second WebAssembly instance. The Xbox warning image and game tables still come from the selected disc. Snapshot compatibility includes the Rust data layout and service definitions. The shader conversion in this revision is still a build-time reference dependency.

## Return from Darkness Projectile dispatch and fire attachments (2026-12-20)

Adapted the projectile, item impact, weapon wave, blood pulse, muzzle flash, gun trails, fire and arrow tasks from the local adapters for tenchu-3-decomp f01592ee. The Rust scheduler now owns their update and draw pairs, including the separate discharge release, launch and hit sounds, the order of collision removal and the view index left by spark draws. Reuse the actor listener and the position of each player when firing.

## Return from Darkness Mission editor and offscreen activation (2026-12-20)

Moved F1 scenario launch, item, player and enemy edits, actor activation exceptions and manual spawn ownership into Rust. Reuse the title prompt, placement, gauge, health and hit credit paths from tenchu-3-decomp f01592ee. Restored edits must still refer to the same roster slot and actor. Editing the mission does not advance a tick. Remove the callback for edit commands and the old inspection handoff.

## Return from Darkness Build boundary and remaining math helpers (2026-12-20)

Adapted draw/effect_queue, draw/effect_view, math/distance, math/vector and math/projection from the supplied tenchu-3-decomp f01592ee. The Rust model pass consumes both command counts before clearing them. The F1 editor tests the diagonal terrain ray or the vertical THIT floor against the nearest 0x20000 stage face. Keep the two directions for the BS02 cut. No sibling C++ translation unit is built. Local C++ adapters, layout declarations and the shader build still require work for a Rust-only build.

## Return from Darkness Flame tasks, contact lists and breakable props (2026-12-20)

Adapted stage/flame_tasks, stage/prop_draw, the inert draw/packet_api passPacket path and existing engine body lists from tenchu-3-decomp f01592ee. Preserve flame block shapes, order and lifetimes, the sixteen-entry list growth and null sentinel, per-view visibility, stage six campfire radius, chip W writes and projection, and shard shadow fade cutoff. Use a zero vector for the uninitialized center used to reject prop dust, consistent with the portable comparison. Xbox stack content remains unverified.

## Return from Darkness The traveling weapon wave and material response (2026-12-20)

Adapted weapon_wave, wave_ribbon, effect_surface and material_effect in stage from tenchu-3-decomp f01592ee. Preserve the attack animation frames, collision before movement, delayed removal after crossing 800, continued ribbon motion on a hit, the reversed eight blade samples and alternating ground plumes. Keep the three randomized surface contacts out of split play. Removed inactive recorded effect paths from the build.

## Return from Darkness Oni, stage nine and the poem (2026-12-20)

Adapted stage/oni_effect, oni_fire and oni_particles, oni_aura, oni_draw, stage9_boss, stage9_boss_draw, stage9_foot, mayu_spark, mayu_draw, poem and poem_draw from tenchu-3-decomp f01592ee. Read the two light presets and spark and flare centers from DEFAULT.XBE at 482840 through 48289f. Preserve the second layout visibility overrides, the product of segment and vertex in the arm fade, twenty active mist slots with ten drawn, both foot submissions on view zero, the five moving poem strips and final fade.

## Return from Darkness charged attacks and actor effects (2026-12-20)

Ported charge, charge_draw, gatotu, gatotu_layers, gatotu_draw, muramasa with particles and drawing, kim_to, kim_draw, kim_layers, tornado, vanish, death_aura and vanish_draw with their particle and ribbon helpers from tenchu-3-decomp f01592ee. Read the joint and lifetime tables at 4829dc, 4829fc and 482a1c from DEFAULT.XBE. Keep the second blade cursor difference, the two muzzle offsets, per-viewport charge sampling and the near ember pass overlapping the velocity and phase fields. Scripts continue to share release and cancellation through the two action slots.

## Return from Darkness weapon trails, impacts and ice (2026-12-20)

Adapted mc_gun, mc_particles, mc_draw, attachment_sparks, wire_effect, wire_particles, wire_draw, blow_effect, blow_draw, ice_effect, ice_particles and ice_fragments from tenchu-3-decomp f01592ee. Retained all eight gas slots with six drawn, the delayed planar cloud and independent burst, random draws for every chip face per view with the first chip rotation, and the final particle update after the ice model stops drawing. Model bindings and the shorter shot in vanish still pass through adapters.

## Return from Darkness area weapons, poison and power-ups (2026-12-20)

Ported stage/karyu and its center, motion and draw layers, kekkai and its light and ring layers, sinm and its motion and drawing, power_aura and power_aura_draw and poison_effect (including the shared breath_particles rules) from tenchu-3-decomp f01592ee. Read the six powerJoints from DEFAULT.XBE via config/symbols.txt. Keep Karyu radius and life shared with the contact task, both barrier passes on the first viewport, the different gold and red renewal paths and the retained glow index reaching the adjacent velocity and fade fields.

## Return from Darkness explosions, rocket and impact sparks (2026-12-20)

Ported stage/explosion and its draw, flash, line, spark and smoke layers,
fireworks, firework_quad, firework_draw, firework_streak, firework_trail_draw,
item_fireworks, g_effect and g_effect_draw from tenchu-3-decomp f01592ee.
Read the explosion vectors, impact UVs, texture and timing from the user
disc using config/symbols.txt. Preserve the delayed position reads, late
line view, second vertical streak, blocked ascent and first-view integration.
After ascent the source leaves its trail light unset. Model the previous
burst tail or flare clipping row on adjacent callbacks as observed in the
portable build, otherwise use zero. The retail stack contents are unverified.

## Return from Darkness flying groups and stage lights (2026-12-20)

Ported stage/flying_groups, flying_motion, flying_wings, mosquito, fireflies,
firefly_group, firefly_motion, firefly_sites, light_glow, stage17_effects and
their included motion and orbit rules from tenchu-3-decomp f01592ee. Read
placement, wing geometry, UVs, lamp counts, phases, angles and orbit settings
from the user disc using config/symbols.txt. Preserve wing jitter on redraw,
scatter, the active firefly count and delayed pulse transition, and the
stage 17 beam rotations.

## Return from Darkness stage wind and lava (2026-12-20)

Ported stage/stage_wind, lava, lava_draw, lava_doors, lava_vents, steam and the shared steam motion and quad definitions from tenchu-3-decomp f01592ee. Read the vent and door sites from DEFAULT.XBE using config/symbols.txt. Run all three timers before particle updates and keep the distinct spray, smoke and steam camera and wind tests. World startup still calls one adapter for stage wind. The stage's effects are selected in Rust.

## Return from Darkness stage water patches and crystal field (2026-12-20)

Ported stage_splash, splash_pools, splash_bursts, splash_sites, crystal, crystal_draw, glisten, stage_drips and water_drops from tenchu-3-decomp f01592ee and the included crystal rules. Read styles and site positions from the supplied DEFAULT.XBE using config/symbols.txt. Respect the first-site area check, primary camera eye and target checks, second transform of crystal centers, surface depth carry-over and comparison of drip Y with the previous player X.

## Return from Darkness character and water task dispatch (2026-12-20)

Ported the task, cutscene and contact dispatch from tenchu-3-decomp f01592ee stage/bubbles, surface effects, breath, blood, smoke, ripples, spray, dust and the local temporary adapters. Keep the weapon contact order, stream grouping, view selection and effect layer boundaries. In wet regions where waterRegion reports a hit without setting the output height, keep a scratch height across adjacent bubble and rain updates. Clear it between such runs. This matches the portable trace for stage zero. Retail stack contents have not been verified.

## Return from Darkness direct story, weather and water task dispatch (2026-12-20)

Ported the remaining story command dispatcher and task inputs from tenchu-3-decomp f01592ee stage/cut_bursts, cut_endings, stage atmosphere and water code and the local temporary adapters. Campaign setup places the stage 4 and 6 waterfalls before population. River activity, prologue spray, rain, lightning, dust and change effects follow the game tick. Tag effects after sorted packet submission so F1 weather controls leave Izu thunder and stage four water alone. Blood and spray callbacks still use the temporary adapter.

## Return from Darkness apparitions and fire bursts (2026-12-20)

Translated tenchu-3-decomp f01592ee stage/appear, appear_draw, fire_burst, burst_draw, burst_fire, burst_spark_draw and burst_trails, including the twice-wrapped apparition strip, delayed group transitions, per-face clipping and separate additive batch. Burst sparks update without drawing on the initial tick. Use zero in the unset homogeneous coordinate of streak depth. Unused stage effect tables, effect mask and math transform units are no longer linked.

## Return from Darkness shockwaves, rocks, spouts and spell effects (2026-12-20)

Translated tenchu-3-decomp f01592ee stage/cut_wave, cut_wave_draw, rising_rock, spout, magic_arcs, magic_spark, magic_spark_draw, spark_motion and spark_ground. Share column motion and arc geometry. The wave consumes jitter independently per view. Rocks stop drawing one tick before teardown. Spout depth uses zero for the homogeneous component the source leaves unset. Preserve the spell circle's vertex permutation and the last corner depth.

## Return from Darkness stage nine lighting and ending sequences (2026-12-20)

Ported tenchu-3-decomp f01592ee stage/ending_effects, ending_flares and discharge. Stage nine initializes the core light directly. Wind, moving shot, lightning, cut sphere, pulse, eye flare, cocoon, ending lights and enchantment scheduling now run in Rust. Retain the discarded fade in the 01a ending by passing full strength. The 01b ending fades over ten frames. A shot cancelled before the first tick has no glow to fade.

## Return from Darkness portal, window and sphere tasks (2026-12-20)

Translated tenchu-3-decomp f01592ee stage/portal, portal_cues, portal_trails, portal_draw and portal_rings. The ring capture consumes random numbers only after culling, and clipped trail quads overwrite the center used by subsequent glints. Keep the shared audio delay across stages. Stage area sampling, window, spotlight and moving and stationary sphere task dispatch now run in Rust. Ignore tint and release cues without a portal and retire pending color tasks if it disappears.

## Return from Darkness actor scene commands, wind and light tasks (2026-12-20)

Translated tenchu-3-decomp f01592ee stage/cut_commands, cut_light_commands, cut_circle, cut_orb, cut_orb_draw and mirror, plus the associated stage wind, cut sprite, joint-light and weapon effect scheduling. Use the original joint 20 for both orb modes and multiply the billboard center by the single-precision reciprocal as in ApiVector4. Preserve the retained stage-five explosion position. Guard the mode change when there is no active enchantment. Task bindings for shared lights, clothed actor effects and damage are still in the temporary adapter.

## Return from Darkness scene explosion, shimmer, dust and falling models (2026-12-20)

Ported tenchu-3-decomp f01592ee stage/cut_blast_motion, cut_blast_draw and its include, cut_explosion, cut_shimmer, cut_debris and cut_rubble. Preserve the haze fallthrough and second spawn, the unconditional smoke and haze submissions, and the final dust frame before model release. Use shared motion and submission state for the seven ending models and jitter all corners before deciding visibility.

## Return from Darkness story cues, endings and life emitters (2026-12-20)

Translated tenchu-3-decomp f01592ee stage/cut_tasks, cut_cues.h, cut_life, cut_bursts, cut_portal and cut_endings into events/cues.rs. Sample the preceding shot even while the scene is inactive and keep the last emitter in the rewind snapshot. Stage 4 ignores opening visibility writes when the portal is absent. Ported life_effects, life_motion, life_particles.inl, life_draw and its include using per-particle Rust state. The frame reads current cameras and wind for every task. Remaining effect constructors are temporarily selected through cues.def.

## Return from Darkness frame capture, gamma and history blending (2026-12-20)

Ported tenchu-3-decomp f01592ee draw/screen_capture.cpp and the active draw/initialize.cpp operations to the Rust graphics path. Retain the capture before cloth and the two-pass update before overlays. Use the same render state and restore wrap mode after the history pass. Removed redundant device methods and unused geometry, sprite, initial matrix and remote frame routines. The texture cache and clip bounds still belong to the shared stage state.

## Return from Darkness stage lights, area moons and background tasks (2026-12-20)

Based on tenchu-3-decomp f01592ee stage/lamps.cpp, area_moon.cpp, background.cpp, stage_layers.cpp, area_meshes.cpp, footprints.cpp and model/legacy_init.cpp. Read the lamp and background records from the disc at the addresses identified in config/symbols.txt. Use the existing scenery operations for the lamp models. Area moons retain the source comparison and integer W reinterpreted as float. Background work hooks do nothing on Xbox but scheduling, count and retirement still matter. The footprint count has no increment in the supplied game, and the old layer presets have no readers. The separate sky and landscape tasks remain active.

## Return from Darkness Rust tick and campaign dispatch (2026-12-20)

The tick order follows the supplied tenchu-3-decomp f01592ee application update and render, task scheduler, and mission code. The Rust scheduler now calls the campaign routes directly, from initial loading through character, mission and equipment selection, stage play, score, credits and title return. It retains the callback's original input and stage snapshot across actions. A high bit distinguishes Rust-owned tasks from the remaining table indices while the two sets share a list. Movie, controller, drawing and sound ticks use the same sequence for desktop and web.

## Return from Darkness controller input and F1 inspection (2026-12-20)

The Rust tick consumes controller samples from Game::tick directly and reads post-update player, mission, title, event, task and enemy state in the same place for desktop and web. Field layouts follow tenchu-3-decomp f01592ee include/stage.h, collision.h, game_state.h, mission.h, results.h, save_task.h, and model_draw.h. Addresses of fixed data and task callbacks are bound once at startup. These addresses belong to the current build and are not part of portable save data.

## Return from Darkness X-ray attacks, heart model and contact effects (2026-12-20)

Ported tenchu-3-decomp f01592ee stage/xray.cpp, xray_draw.cpp, xray_motion.cpp, heart.cpp, aim_marker.cpp, frame_steps.cpp, frame_step.inl, hit_spark.cpp and spark_draw.cpp. Read the seven X-ray layouts from DEFAULT.XBE 0x482c08 through 0x482c94 on the user disc. The solid border flags in submitXRayMask are uninitialized in the reference. Translucent blending matches all masked variants. The heart uses the shared legacy model, attachment and blood paths. Foot impacts dispatch the existing weather, water, and dust logic.

## Return from Darkness offline account selection and console input (2026-12-20)

Used the supplied tenchu-3-decomp f01592ee stage/session_menu.cpp, online_lobby.cpp, lobby_accounts.inl, lobby_exit.inl, lobby_display.cpp and lobby_art.cpp for the reachable path through the Live menu. The background, heading, prompts and panels are loaded from DEFAULT.XBE at 0x456058, 0x4560b8, 0x4565d8 and 0x456af8. Following stage/session_update.cpp, session_frames.cpp and invite_account.cpp, there are no invites, accounts, peers or connection when the platform is offline. Removed the Xbox Live transport, matchmaking, remote replay and SDK shims from the build. The local controller, co-op and Versus paths remain. stage/recorded_ids.cpp is still linked for legacy effect callers. The original dashboard action still exits the game.

## Return from Darkness selector effects, window lighting and result digits (2026-12-20)

Ported tenchu-3-decomp f01592ee title/menu_smoke.cpp, portrait_* including portrait_motion.inl, item_window.cpp, stage/window_{tables,lights}.cpp, window_{scroll,sequence}.inl, spotlight{,_draw}.cpp, spotlight_sprites.inl, draw/window_beams.cpp and window_beam.inl. Window shapes and stage 3 spotlights come from the player disc at DEFAULT.XBE 0x47c960 through 0x47fec8. Selectors preserve all RNG-consuming slots and submit only the first half. The character overrides on both local ports share these tasks. Removed unused debug_menu and extra_art tables. High-definition text also tags the time and score in results/bridge/draw.rs. The portal and ending effects still access the shared spotlight fields.

## Return from Darkness leaf, flower and ripple animation (2026-12-20)

Ported tenchu-3-decomp f01592ee results/{scene_leaves,leaf_spawn,leaf_motion,flower,flower_paths,falling_flowers,floating_flowers,flower_wave}.cpp and draw/{water,water_grid,water_surface,water_drop,ripple}.cpp to failure/scenes. Read DEFAULT.XBE 0x4a8980, 0x4a89a8, 0x4a8b90, 0x4a94a8, 0x4a94e8, 0x4a9548 on the player disc. Preserve the 24 delayed ripple slots and fan order. Only controlWater calls addWaterDrop, always with a one-shot drop at the surface, so the drop expires on the same update, before the airborne drawing path. The 236 display delay and 65 by 65 grid follow the game, independent of PC presentation.

## Return from Darkness defeat screens, cameras and retry menu (2026-12-20)

Ported tenchu-3-decomp f01592ee results/{rikimaru_scene,rikimaru_camera,rikimaru_backdrop,ayame_scene,flower_camera,tesshu_scene,tesshu_load,crows,game_over_data}.cpp and model/mark_motion.cpp to failure/scenes. The three localized resource tables and crow origins come from the player disc, DEFAULT.XBE 0x4a6f80, 0x4a8c30, 0x4a8c60 and 0x4a8fc0. The linker folds loadResultTexture and uploadResultPage to inert hooks. Keep the three Rikimaru page ticks and the actual texture groups. The cutscene tasks still share water, foliage, smoke, stage layers and draw bindings with the transitional engine.

## Return from Darkness model catalog and stage prop lists (2026-12-20)

Replaced tenchu-3-decomp f01592ee model/files.cpp, locations.cpp and legacy_files.cpp tables with Rust decoding of DEFAULT.XBE 0x458018, 0x458ac0, 0x458be0, 0x458c70, 0x4594ec, 0x459c10, 0x4ee520 and 0x4eef28. Item and equipment filenames are the first 107 prop entries. Retain alias identity and nulls when binding paths in the transitional loader. Cloth slots and object buffer handles remain shared with the existing adapter. Stage release already lives in model/requests/scenes/campaign.rs. Unused alternate_pose and placement_tables data are no longer compiled.

## Return from Darkness campaign scene figures and hanging decorations (2026-12-20)

Ported stage/scene_figures.cpp, stage/stage30.cpp and the associated
stage/start_missions.cpp branches in tenchu-3-decomp f01592ee.
Stage 3, 4, 5, 7 and 30 placements come from the disc tables with
the original poses, channels, event visibility, blood, swing arithmetic
and alternate passes. The stage 30 view selector is already in
areas/rooms/late.rs. Three empty model slots remain in the adapter.

## Return from Darkness ability selectors, save messages and language settings (2026-12-20)

Ported the remaining save/settings.cpp rules and save/messages.cpp
display alongside stage/skill_menu.cpp and the score/time overlay
of system/update_input.cpp from tenchu-3-decomp f01592ee. Skill labels
come from DEFAULT.XBE .rdata and the nineteen dialog layouts from
0x459e00. The unused card_art.cpp tables are no longer built.
Keep the US startup language, relative voice selection, local voice
on load, volume limits and regional item layouts. Ability rows draw
before input, the cursor wraps after selection, and a simultaneous
confirm outside the mask array does not consume an unrelated word.

## Return from Darkness high-definition text (2026-12-20)

The queue tags original glyphs and actual HUD digits at submission.
The optional WGPU pass uses the existing clamped cubic reconstruction
and sharpens coverage before the game applies its color and fade.
Sources are the player's font pages and HUD atlas with the existing
Xbox text layout. No replacement font or digit images are included.

## Return from Darkness pinwheel flight and blades (2026-12-20)

Ported tenchu-3-decomp f01592ee stage/pinwheel_flight.cpp, pinwheel.cpp
and item_flight.h. The explosive and blade now share a Rust joint search
with arrows. Preserve spin timing, random draws, skipped release draw,
sweeps, wall bounce, detonation checks and the tilted local transform.
The bounce reads an uninitialized direction in the source. Use a zero
vector as observed in both forced falls. Stack contents can change the
resting tilt after natural wall contact. No game data is included.

## Return from Darkness enemy response dispatch (2026-12-20)

Ported the placement-specific handler table and actor input selection in
tenchu-3-decomp f01592ee stage/enemy_responses.cpp, enemy_decision.cpp
and enemy_behavior.cpp. Rust now reads and applies the decision fields
on the actor, checks player eligibility, requests action 94 and restores
weapon visibility. ID 21 uses the guard patrol and search handlers and
boss 13 in combat. Removed the build-time rewrite of the C++ response
table. StageActors storage from stage/actors.cpp remains in the adapter
while the other systems still share its address.

## Return from Darkness F1 distant sliding doors (2026-12-20)

Extended the Rust translation of tenchu-3-decomp f01592ee stage door
updates and legacy model drawing. The optional layer uses disc panel
geometry, the current slide amount, joint-free placement and a private
copy of the model lighting and device state. It never submits a game
model or modifies its matrices. The renderer checks stage vertices
against each opening with a ten-unit gap allowance to avoid panels
floating outside drawn rooms. The artwork and scenery come from the disc.

## Return from Darkness thrown items and action tables (2026-12-20)

Ported tenchu-3-decomp f01592ee stage/item_caltrop.cpp, item_whistle.cpp,
item_transform.cpp, item_definitions.cpp and item_arc_step.inl. Rust handles
the caltrop spray, the whistle and dog spawn, the trap and broken egg model
changes and fades. The 60 item records and 166 callback slots are read from
the user's XBE with addresses from config/symbols.txt. The remaining
dispatch bridges map known IDs to local handlers. No retail code is executed.

## Return from Darkness traps, Mind Control and the kumihimo (2026-12-20)

Ported tenchu-3-decomp f01592ee stage/trapped.cpp, mind_control.cpp,
cord_action.cpp, kumihimo.cpp, puppet_manager.cpp, puppet.cpp and
puppet_draw.cpp. The Rust actors use the same hit, combo and drop states
as other moves. Cord sounds and both victim tracks, and the two control
tracks, are loaded from the user's XBE at the addresses in config/symbols.txt.
The timed effect slots, particle lifetimes and two cord ends advance on
the original update callbacks. Alternate callbacks only redraw.

## Return from Darkness enemy paired attacks (2026-12-20)

Ported the supplied tenchu-3-decomp f01592ee stage/paired_scene.cpp,
paired_actions.cpp, kagura_wolf.cpp, kagura_draw.cpp and kagura_mist.cpp.
The Rust joint scene player now also handles BS05 and the Kagura/wolf
encounter, with separate lead action timing, camera resets, actor recovery,
56 drifting particles, light layers and a directional flare. The events,
animations, sounds and textures come from the user's Xbox disc. Attack
positions follow stages 0, 4, 18 and 30. Out of those stages the original
leaves XYZ uninitialized and the port uses zero.

## Return from Darkness blade clashes (2026-12-20)

Ported tenchu-3-decomp f01592ee stage/clash.cpp and
stage/clash_action.cpp. Keep body iteration order, the failed-roll
contact clear, line-of-sight test, separate leader and follower clocks,
button margins, pairing and animation watcher. The lead faces using
headingXZ, with atan2 of the stage position difference.

## Return from Darkness duel chains and enemy decisions (2026-12-20)

Ported tenchu-3-decomp f01592ee stage/duel_chains.cpp,
stage/duel_decisions.cpp and stage/combo_behavior.cpp. The PL20, PL01
and PL02 attacks reuse the guard chain, with queued follow-up readers
identified and dispatched in Rust. Read their padded attack windows
and the PL20 finisher from the XBE. Preserve inclusive chance thresholds,
individual contact latches and the extra direction and finisher rolls.

## Return from Darkness Feign Death and ceiling cling (2026-12-20)

Ported tenchu-3-decomp f01592ee stage/feign_death.cpp and
stage/ceiling_cling.cpp. Read the two fall and two strike event lists
from the XBE. Feign Death uses the actual protected self-hit followed by
a separate drain while prone. The ceiling action preserves the saved
drop height, pre-snap and post-snap landing checks, stick overrides,
item and animal call handling, and the two original motor pulse sources.

## Return from Darkness actor effects, bait and trap defeat (2026-12-20)

Ported tenchu-3-decomp f01592ee stage/timed_damage.cpp,
stage/eat_bait.cpp, stage/stage_defeat.cpp and the remaining defeat
camera call in stage/position.cpp. The original effect without a source
leaves its airborne transition unset. The supplied reference build uses
ten blend frames on all three heroes, including a lethal hit. Keep that
value explicitly. Read bait timing from the XBE at 0x4a65a8 and share
pickup and consumption with EM12, retaining different cancel priority.

## Return from Darkness stage introductions and mission timing (2026-12-20)

Ported tenchu-3-decomp f01592ee stage/intro.cpp and
stage/mission_timer.cpp. Read all three tables from the user's XBE
at 0x4c04f0 through 0x4c085f. Rust retains the selected music and
timer handle with rewind state, preserves the separate load and play
ticks, and keeps the reversed frame subtraction for both optional limits.

## Return from Darkness stage lifetime, focus and lighting (2026-12-20)

Ported tenchu-3-decomp f01592ee stage/active.cpp, stage/control.cpp
and stage/stage_state.cpp from the supplied sources. Stage selectors and
alternate handlers live with the Rust map state. Preserve the delayed
shutdown, script drain, reverse mesh release, binding strides, actor
lighting gates and camera or actor focus. The remaining engine tasks still
share storage for flags, fog, stage IDs and camera data.

## Return from Darkness mission startup and stage placements (2026-12-20)

Ported f01592ee stage/start_scene.cpp, fixed_start.cpp, start_early.cpp,
start_missions.cpp, start_gardens.cpp and start_scenery.cpp from the supplied
tenchu-3-decomp. Preserve startup tick counts, layout branches, task order
and priorities, guard scripts, light and flame capacities and contact setup.
Rust schedules the trees, bells, bird, doors and moon tasks and selects the
remaining engine callbacks. Read panel, transom, tree, prop and moon data
from XBE addresses in config/symbols.txt. No stage data is bundled.

## Return from Darkness late story, prologue, bonus and fixed rooms (2026-12-20)

Ported src/stage/late_areas.cpp, extra_areas.cpp, bonus_areas.cpp,
stage30.cpp (selectStage30View) and fixed_scenes.cpp in the supplied
tenchu-3-decomp f01592ee. Preserves paused Stage 9 swaps, first-layout
dismissal limits, route-specific scene masks, two-step bonus returns,
fixed room lighting and the prologue exit. Source data comes from the
user's XBE at config/symbols.txt addresses. The existing Rust event
regions supply the ordered bonus checks. Tesshu's scene still calls the
shared Rust mesh reset through the engine callback.

## Return from Darkness opening mission areas (2026-12-20)

Source reference tenchu-3-decomp f01592ee src/stage/stage0_areas.cpp and
early_areas.cpp, inTowerView in extra_areas.cpp, and the gated transition
test in bonus_areas.cpp. Use the disc's room masks, draw volume, original
arrival lists and overlapping Stage 0 camera region (config/symbols.txt).
Keep the guard order, two-way random pick from each group of three, and
unconditional mesh draws during lightning. Existing engine task hooks
still provide streaming, sky, cameras, control locks and model submission.

## Return from Darkness stage 3 to 7 room transitions (2026-12-20)

Ported the supplied tenchu-3-decomp f01592ee src/stage/stage3_areas.cpp,
garden_areas.cpp, stage6_areas.cpp and stage7_areas.cpp. Rust reads room
masks, scripted draw slots, binding counts and arrivals from the disc
using config/symbols.txt. It selects the room, camera zones, streaming and
transition requests, light sets and ordered draw slots. The existing task,
streaming, model submission and camera callbacks remain at the engine boundary.

## Return from Darkness stage hives and bee behavior (2026-12-20)

Ported stage/hive_sites.cpp, hive_load.cpp, hive.cpp, hive_draw.cpp,
bee_behavior.cpp, bee_flight.cpp, bee_target.cpp and nearest_actor.cpp
from the supplied tenchu-3-decomp f01592ee. The two Stage 3 sites and
the Stage 6 site come from the user disc at 0x4f9060 and 0x4f9080.
The five contacts share an attack timer and alternate the active sting.
The release routine retains the repeated unregister through the hive
address. The unwritten fourth component on a steering displacement is
zeroed for the contact in Rust. The draw path sets the model W to one.

## Return from Darkness alternate combat death poses (2026-12-20)

The optional F1 setting uses the player animation table for death actions
47 through 49 from the supplied game. Checked shot selection against
the f01592ee combat defeat logic and the Xbox image on all three heroes.
The draw pass samples one of the other two clips from the same bank and
restores the original bone matrices and palette for Retro. Selection uses a
separate random stream, and the event clock stays on the original clip.
Prone deaths, paired executions and detached joints keep their own motion.

## Return from Darkness hot spring and wall and ceiling traps (2026-12-20)

Ported stage/hot_spring.cpp, wall_hazard.cpp and ceiling_trap.cpp from
the supplied tenchu-3-decomp f01592ee. This retains the original heal call
that clears an effect relative to the spring task, the wall hit volumes,
the twelve drops and the different failure and exit paths on Easy.
The user disc supplies the strips (0x4f8f30 and 0x4f8f90), the fixed posts
(0x4f9020) and the initial ceiling position (0x4be630).

## Return from Darkness Stage 5 seals and three-hand trap (2026-12-20)

Ported stage/seal_gates.cpp, seals.cpp, seal_draw.cpp, hand_trap.cpp,
trap_hand.cpp and hand_grip.cpp from the supplied tenchu-3-decomp f01592ee.
The player activation, seal and prop handlers use Rust for placement, contact,
checkpoint changes, lights, smoke and all three hands. The positions, gate
models, travel and trigger radii come from the user disc at 0x480ad0, 0x4bbaac,
0x4bbad0 and 0x4f9040. The callback adapter passes the scene, collision
registration, sound and camera requests to the existing stage services.

## Return from Darkness Stage 7 hazards (2026-12-20)

Ported stage/trap_master.cpp, trap_zones.cpp, trap_shadows.cpp,
spike_launch.cpp, spike_rows.cpp, spike_row.inl, spikes.cpp,
spike_motion.cpp, blast_traps.cpp, trap_cannon.cpp, gas_trap.cpp
and magma_trap.cpp from the supplied tenchu-3-decomp f01592ee.
The 69 four-word records beginning at 0x4f8ae0 come from the disc
at load time. Rust controls placement, timing, movement, collision,
damage, rendering and cleanup. engine/traps.cpp connects task callbacks
and the common roster, camera, sound and item services.

## Return from Darkness Optional guard executions (2026-12-20)

The Xbox guard extension reuses the existing F1 execution settings
and the paired attack and victim code ported from the supplied
tenchu-3-decomp f01592ee. Checked the attack queue in enemy_input.cpp,
guard profiles in actor_types.cpp, the player action tables and the
matching clip and event numbers on the supplied Xbox disc. The guard
borrows only the requested ground clips and uses its own normal profile
to recover. The eligibility check and the use of the script change event
for a rear head cut are native options, disabled by default.

## Return from Darkness Optional dismemberment on fatal combat hits (2026-12-20)

Extended the RFD joint release, wall collision, gravity, bounce and skin
palette from the supplied tenchu-3-decomp f01592ee. The arm cuts and
optional head rest poses are native F1 extensions. Reused
tenchu-core/src/game/dismemberment.rs for the enemy and player settings
and verified shoulder, elbow and wrist joints against the disc skeleton
and weapon sockets. The mesh drops triangles straddling the elbow and
keeps the original texture coordinates on both sides.

## Return from Darkness Castle machinery (2026-12-20)

Ported stage/gear_traps.cpp, gears.cpp and guillotines.cpp from tenchu-3-decomp f01592ee. Read gear file IDs, axes, masks, paths and lift and blade limits from the Xbox executable. Stage 7 mechanisms share the mission signals and scenery body lists. The blade timers keep running away from floor 6 while their hit segments remain in place. The lift takes a second geometry group in load order.

## Return from Darkness Breakable scenery and the cave switch (2026-12-20)

Ported stage/bamboo.cpp, breakable.cpp, props.cpp, prop_handlers.cpp, prop_hit.cpp, stage4_walls.cpp, prop_particles.cpp, shard.cpp, shard_data.cpp and shard_slots.cpp from tenchu-3-decomp f01592ee. Read durability, file indices, fragment offsets, bamboo rows and cave positions from the user's Xbox executable. The original fragment-zero table indexing, bamboo contact-category check, delayed launches and initialization-time chip destruction are intentional. The cave wall uses an identity orientation for unused scratch rotation. The remaining prop packet emitters and special stage handlers still use the shared task bridge.

## Return from Darkness Tesshu skills and optional unarmed attacks (2026-12-20)

Ported stage/tesshu_skills.cpp and stage/tesshu_charge.cpp from tenchu-3-decomp f01592ee, using the four original event tracks in the user's XBE. The F1 option borrows Tesshu’s animation bank, attack tracks and charge action through the existing shared motion channel for grounded punches without changing either player's equipment. The guard options act on remapped stage buttons. Xbox Live effect replication remains offline.

## Return from Darkness room shutters, stage props and gates (2026-12-20)

Ported src/stage/fixtures.cpp, prop_task.cpp, scenery_files.cpp,
scenery_tasks.cpp, event_gates.cpp, event_door.cpp, drop_doors.cpp and
falling_panels.cpp from tenchu-3-decomp f01592ee. The Rust asset reader
takes model indices, transforms, area masks and travel limits from the
user's executable. Gate setup retains the repeated write to the first
task's pause callback in stages 4 and 30. Area changes, sound playback,
wire and dust effects still pass through the stage callbacks.

## Return from Darkness sliding doors and key encounters (2026-12-20)

Ported src/stage/doors.cpp, door_data.cpp, door_slide.cpp and its inline
body, register_door.cpp, door_lock.cpp and event_bosses.cpp from the supplied
tenchu-3-decomp. Rust reads model selections, placement, approach zones and
lock tables from the user's executable. The motion code reuses the existing
door-facing and collision queries. Event actors share that geometry with keys
and scripted targets. The stage draw hook still advances the model a second
time after the normal panel update.

## Return from Darkness stowing weapons (2026-12-20)

The optional Movement controls follow the local Gaisen sheathing settings
and bare guard taps in tenchu-core. The Xbox equivalent hides equipment
during the prop draw, preserving its model, device and light state. It uses
the supplied tenchu-3-decomp stage/actor_actions.cpp free stances and
stage/item_explosion.cpp pinwheel priority. PC settings, saves and live
camera bindings are specific to RFD. Attacking draws the weapon immediately.
No authored draw animation or imported PS1 clip is used.

## Return from Darkness mission maps and recovery (2026-12-20)

Reimplemented the offline map tasks, drawing and projections from the supplied
tenchu-3-decomp src/stage/mini_map.cpp, map_{area,bounds,coordinates,draw,
markers,objectives,tiles}.cpp. The pause label and objective text follow
src/draw/pause_screen.cpp and src/stage/pause_objective.cpp. Projection tables,
tile records, goals, training triggers and alternate strings are read from
the player's executable. The area crossing and easy continue use stage/checkpoint.cpp
and stage/restore_player.cpp, including the order of reattachment, animation
reset, cleared flags, camera reset and the pending control lock. The original
split-screen restriction on checkpoints remains in place.

## Return from Darkness credits, results stage and environment (2026-12-20)

Port results/credits.cpp, results/monzen.cpp and draw/environment.cpp and fog.cpp from the supplied tenchu-3-decomp f01592ee. Retain the actual task order, single-precision scrolling, looping song, on-disc camera track, actor and linked door models, stage overrides and cleared fog colors. The remaining task bindings supply shared model and camera addresses. Pages, textures, meshes, audio and tracks still come from the checked user disc.

## Return from Darkness mission rewind and recording (2026-12-20)

Reuse the Gaisen and Tenchu 2 recorder, reversible deltas, .treplay container and F1 timeline. Use the checked Xbox executable identity, RFD tick rate, shared texture and sample banks, stage grids and page comparisons to bound storage. Record the current local camera and light as metadata. Imported recordings enter practice so they cannot overwrite the player's campaign.

## Return from Darkness mission checkpoints and save slots (2026-12-20)

Adapt the existing Gaisen and Tenchu 2 checkpoint recorder, savestate container, campaign state directory and F1 controls to the live Rust RFD simulation. Keep a disc open and retain the selected mission, camera, pending IO, mapped skeleton, animation base, renderer state, player ports and sound position. Reopen the WMA decoder from the same cached track on demand. Include the live resource and task memory while the temporary ABI is present, keyed to its exact build. Game data in local state files belongs to the user. No disc files or states shipped.

## Return from Darkness Rust local multiplayer selection (2026-12-20)

Use the supplied tenchu-3-decomp f01592ee title/multiplayer_load.cpp, roster.inl, multiplayer_stage.cpp, multiplayer_art.cpp, math/angles.cpp and config/symbols.txt for the shared local co-op and versus screens. Read the actual grid, panel timing, layouts, alternate faces and stage order from the user disc. Keep per-player input order, co-op character exclusivity, hidden cells, stage gaps, time selection, exit and re-entry timing. Use the existing Rust task, dialog and audio implementations. Legacy effects, mode switch and controller services use the temporary bridge. Xbox Live sessions are outside these local paths.

## Return from Darkness Rust tutorial and options (2026-12-20)

Port the tutorial and all playable options screens in title/tutorial_*, title/options_*, title/menu_background.inl and results/digits.cpp from the supplied tenchu-3-decomp f01592ee. Read lesson counts, clip diagrams, layouts, page transition moves and mission order from DEFAULT.XBE on the user disc via config/symbols.txt. Keep the shared port selection, frame order, button bindings, controller vibration, record scrolling, unlock checks and preview timing. Xbox omits the unused output mode row. Movie surfaces, save task startup and applying settings still cross the temporary bridge.

## Return from Darkness F1 movesets (2026-12-20)

Use the three player entries of the actor directory from stage/actor_types.cpp in tenchu-3-decomp f01592ee and their disc-backed motion and model lists. Borrow a playable profile during stage load. Keep campaign statistics, roster and hero-specific spawn positions separate from the profile. Restore the story weapon on exit and keep the bamboo gun restricted to a moveset with its clips.

## Return from Darkness Rust mission results and rewards (2026-12-20)

Port the result display, training verdict, stage, Master and Tesshu backgrounds, prize rows and money counter from results/{start,prepare,finish,show_scores,show_rewards,digits,reward_line,money,verdict,stage_backdrop,master_backdrop,tesshu_backdrop} in tenchu-3-decomp f01592ee. Use its config/symbols.txt for result directories, sprite layouts, durations and cues. Read them from the user disc, including the physical index across groups for the bonus stages. Reuse Rust grading, inventory, payout sprites and progression. Monzen still uses its dedicated model callback.

## Return from Darkness F1 weapon models (2026-12-20)

Map disc equipment slots via model/equipment_paths.inl and load_parts.cpp from the supplied tenchu-3-decomp f01592ee. Retain distinct models by WEP number. Reuse the Rust legacy material renderer, stage equipment pool and both original hand transforms. Preserve the original pass and submit replacement equipment only for held player meshes. F8 selects the original. All geometry and textures come from the user disc.

## Return from Darkness character selection (2026-12-20)

Translate the eleven title/character_*.cpp units (load, menu, labels, lights, shadow, figure, pose, equipment, scenery, wave and art) and draw/sprite.cpp tile and region rules in tenchu-3-decomp f01592ee. Read the sprite and motion directories from the user disc at the addresses in config/symbols.txt. The Xbox wave tasks immediately release empty buffers, and the flicker passes do not modify the light bank. Reuse Rust model submission, channels, motion, lighting and effect queues. The portrait particles and shared wind still use their original task entry points.

## Return from Darkness item room and loadout (2026-12-20)

Translate title/item_load.cpp, item_room.cpp, item_menu.cpp, item_overlay.inl, results/funds.cpp and reward_sprites.h from the supplied tenchu-3-decomp f01592ee. Use the existing Rust bag, stock, campaign, model and packet routines. Read the item room directory, display meshes, positions, captions, prompts and camera targets from the user disc via the addresses for title/item_room_data.cpp in config/symbols.txt. The Start path enters the last fade step directly. The item window still shares the stage window beam renderer.

## Return from Darkness F1 player bodies and voices (2026-12-20)

Use the existing tenchu-assets M.CON directory and S.CON and E.CON sound catalogs. Reuse the S4, joint palette, model and cloth routines translated from tenchu-3-decomp f01592ee model/ and the original cue schedule from audio/. Bind a replacement mesh by joint identity. Use separate cloth RNG and keep both original and replacement draws for presentation. Individual sound replacements have priority over voice substitutions. Read meshes and sounds from the user disc.

## Return from Darkness mission selection and briefing (2026-12-20)

Translate title/mission_load.cpp, mission_select.cpp, mission_overlay.inl,
mission_art.cpp, preview.cpp and preview_data.cpp from tenchu-3-decomp
f01592ee. Read map, route, marker, rank and movie placements at 004f6074
through 004f7053 and narration sheets, music, voices and timings starting
at 004c41f0 in the supplied DEFAULT.XBE. Use the existing Rust selection,
movie, bank, save, overlay and packet code. Keep the shared movie targets
and task callbacks in engine/menus.cpp.

## Return from Darkness mission loading screens (2026-12-20)

Translate title/loading_start.cpp, loading_path.cpp, loading_routes.cpp,
loading_draw.cpp and loading_hints.cpp at tenchu-3-decomp f01592ee. Read
the 30 story and six bonus route command lists from the player's DEFAULT.XBE
via 004c4040 and 004c41d8. Rust owns the map, two-span trail, labels,
hints and fullscreen timing. Reuse the sprite queue and original fade
and indicator services. The task slot retains the source allocation size.

## Return from Darkness smooth character motion (2026-12-20)

Sample consecutive character palettes, held weapon attachments and both
gameplay cameras for display. Reuse native interpolation::blend_affine
with the actor, stencil, camouflage and rigid weapon draws translated from
tenchu-3-decomp f01592ee model/passes.cpp and legacy_draw.cpp. Exclude
unrelated model lifetimes, camera cuts and teleports from interpolation.
Keep the original draw queue and gameplay state untouched.

## Return from Darkness stage loading and room changes (2026-12-20)

Port tenchu-3-decomp f01592ee stage/load.cpp, load_maps.cpp, init_stage.cpp,
the fixed scene startup in fixed_scenes.cpp, replacements.cpp, map_tables.cpp
and relocate.cpp. Read BGH and SMP directories, block sizes, slot capacities,
room replacements, arrival positions and the stage 5 mask data from the
verified user XBE. Use the regular queue for map, camera and binding reads.
The stage scripts still pass their list indices to the Rust loader. Keep the
published collision maps separate from pending buffers until the read completes.

## Return from Darkness view projections and screen depth (2026-12-20)

Translate tenchu-3-decomp f01592ee camera/state.cpp, setup.cpp, aim.cpp,
angles.cpp, projection.cpp, views.cpp, depth.cpp and math/inverse.cpp.
Keep the scalar adapter's look-at rounding and the reduced row operations,
including the pivot search limit. Both players use the first screen's
projection for depth. The service boundary retains the camera, screen
and active-view addresses for stage, effect and model readers.

## Return from Darkness authored cameras and stealth transitions (2026-12-20)

Port the authored shots, stage events, anchor tracking, motion paths,
timers, collision and weighted selection from tenchu-3-decomp f01592ee
camera/anchors.cpp, data.cpp, load.cpp, shots.cpp, motion.cpp and event.cpp.
Load offsets from the verified user executable and queue CAM.BIN through
the resource system. The F1 option uses the existing native stealth
camera interpolation on presentation poses. Queries for a safe eye use
a local copy of the collision scratch.

## Return from Darkness follow camera and authored viewpoints (2026-12-20)

Port camera/controller.cpp, player.cpp, follow.cpp, look.cpp,
modes.cpp, orbit.cpp, regions.cpp, shake.cpp and terrain.cpp in the
supplied tenchu-3-decomp f01592ee. Preserve the separate clipped eye,
stick ramps, PAL timing, cut conditions, contact writes, shared
sway/tremor state and angular limits. Read the tables described in
camera/presets.cpp, zones.cpp, terrain.cpp and shake.cpp from the
supplied disc at run time, including the entry immediately beyond
each zone on an unmatched search. Temporary controller dispatch in
engine/camera.cpp still reaches the shot and event playback code.

## Return from Darkness player view and orbit controls (2026-12-20)

Port player bindings, temporary shot subjects, White-button latches,
pose rebasing and player camera tracking from the supplied
tenchu-3-decomp f01592ee stage/player_camera.cpp and camera/tracking.cpp.
The remaining controller updates run through engine/camera.cpp. The
optional orbit uses the shared desktop navigation settings and RFD
terrain and camera probes, with the Xbox aim and peek modes taking
control during play. No camera data is packaged for the orbit.

## Return from Darkness scene actors and props (2026-12-20)

Port character commands, resume and waiting tasks, speech keys, equipment,
prop lights and attached, layered and placed props from tenchu-3-decomp
f01592ee stage/event_{actor,track,timing,props,prop_types}.cpp. Parse
the 28 distinct prop lists and 93 references at 0x4784e0 in the player's
DEFAULT.XBE. Map function addresses to placement kinds. Keep the
relative delay quirk, PAL speech frame catch-up and the fixed light
joint. The event channel bitmap has no readers. Retain actual channel
starts and stops. engine/performance.cpp dispatches the remaining shared
model, stage, camera, checkpoint and effect callbacks.

## Return from Darkness story audio and mission handoff (2026-12-20)

Port the scene loading and exit phases, score queue and voice selection
from tenchu-3-decomp f01592ee stage/event_{setup,finish,state,banks,
music}.cpp. Keep the separate clocks for loading voices, fading music,
restarting the stage sounds, chaining scenes and returning to play. Read
the branching voice lists at 0x478700 and 0x478720 and the level variant
indices at 0x478918 from DEFAULT.XBE on the user's disc. The callbacks
in engine/handoff.cpp still share the stage, actor and file pool records.
The unused write-only ambience counter has no role in the mixer.

## Return from Darkness story playback and subtitles (2026-12-20)

Port the scene commands, branch selection, light and camera cues, skip
rules and separate 50/60 Hz clocks from tenchu-3-decomp f01592ee
stage/event_{playback,cut,commands,choice,camera}.cpp and the camera
step in event_timing.cpp. The offline build leaves the four event image
bindings empty. Keep slot zero for that path. engine/film.cpp connects
the remaining task, actor and credits callbacks.

Use the scene number and line indices from the original voice track
to select alternate subtitles at draw time. Read the TCDt directories
and glyphs from the player's CSBIN/T*P*TD.TCD files. A missing group
or line uses the game's original line. An empty translation remains
blank. Save the preference separately from the PS1 disc settings.

## Return from Darkness title and attract screens (2026-12-20)

Port the opening and title sequences and the shared menu to Rust from
tenchu-3-decomp f01592ee stage/{opening,title}.cpp and title/{start,
menu,localized,menu_draw,background,flash,glyph,lettering,prompt}.cpp
and menu_flow.inl. Keep the two introductions, title timeouts, animation
and song transitions, controller loss, bonus mission and tutorial return
paths. The player’s DEFAULT.XBE provides all 51 layouts and two cursor
positions from title/art.cpp. The offline build still selects the localized
title for the US disc. engine/title.cpp registers the remaining callbacks.

## Return from Darkness game tick, input and pause (2026-12-20)

The native scheduler now runs the application loop, title and mission controller
polls, pause menus, warning and exit dialogs, input codes and device setup
from tenchu-3-decomp f01592ee system/ and draw/{dialog,message_window}.cpp.
The last tick of a closing prompt still submits a border. The four player
ports are fed by the host pads, including the independent movie button latch.
The pause, cursor, prompt and warning records come from 688 bytes of the
player's disc. No console resources are included. Dashboard exit returns
to the host as in the offline build. Startup and task dispatch still use
temporary adapters during conversion.

## Return from Darkness F1 movement controls (2026-12-20)

Use the RFD stick sector and three reverse openings in
tenchu-3-decomp f01592ee stage/attack_direction.cpp and player_chains.cpp
for the optional Back + attack shortcut. Map the shared Circle and R1
preferences independently for Xbox gameplay using the binding order in
stage/player_input.cpp. Swap bindings so the previous action remains
accessible. No game content is included.

## Return from Darkness mission and menu transitions (2026-12-20)

Port the game modes, clocks, campaign process, mission preload and
activation sequence, defeat and retry, title return, selection menus,
endings, autosave and results transitions from tenchu-3-decomp f01592ee
system/game_state.cpp, stage/mission{,_load,_run,_menu,_end,_results}.cpp
and stage/coop_results.cpp to Rust. Preserve immediate polls, task order,
mode locks, player requests and the distinct split-screen return paths.
Read the 31 by 3 sound preload flags from the user’s DEFAULT.XBE.
engine/mission.cpp forwards task and scene callbacks while those other
subsystems still share the original address space. Xbox Live stays offline.

## Return from Darkness scene loading and resource lifetime (2026-12-20)

Port tenchu-3-decomp f01592ee stage/scene_load.cpp, startup_resources.cpp,
common_resources.cpp, stage_resources.cpp, selection_resources.cpp,
stage9_swap.cpp, multiplayer.cpp, preview.cpp, model_lists.cpp and
their group selectors. Retain scheduler waits and fallthroughs, request
merging, the two stage 9 lists, the six stage 21 replacement pairs,
stage cloth and prop ownership, and the queued pause text read.
Read the model and text directories from the disc executable at
004ef8fc–004f06a0, 004f1f48, 004f2240 and 004f29d0. Omit the unused
legacy directories from stage/archive_pages.cpp.

## Return from Darkness optional player bleeding and bandages (2026-12-20)

Reuse tenchu-core/src/game/bleeding.rs with a per-player clock for
Xbox ticks and fractional health. The damage, recovery and item hooks
follow tenchu-3-decomp f01592ee src/stage/actor_damage.cpp,
item_recovery.cpp, item_dispatch.cpp and src/items/selection.cpp.
The extra bag position, F1 controls and HUD are native extensions. They
use the shared Gaisen and T2 wound rules and a separate RFD setting.

## Return from Darkness boss and duel tactics (2026-12-20)

Port the combat choices, movement and follow-ups in tenchu-3-decomp
f01592ee stage/fight_bs*.cpp, fight_duel.cpp, boss_attacks.cpp,
boss_decisions.h, combat_decisions.h, boss_stage3.inl and
boss_step_attack.inl. Read the 27 CombatTactics records from the
user's executable at the addresses in config/symbols.txt. Compare
the bytes with stage/boss_tactics.cpp. The temporary adapter passes
the existing engagement, pursuit, action, voice and item callbacks.

## Return from Darkness guard reinforcements (2026-12-20)

Adapt the optional recruitment and witness rules from
tenchu-core/src/tenchu2/world/reinforcements.rs to Xbox actor slots,
units and patrol eligibility. Follow tenchu-3-decomp f01592ee
include/stage.h, stage/enemy_retreat.cpp, stage/stealth.cpp and the
regular enemy spawn, sight and search routines. Require a concealed
standing position using the existing terrain and collision traces for
both players. The Xbox mission roster holds 128 enemy slots.

## Return from Darkness F1 guard behavior profiles (2026-12-19)

Use tenchu_core::ai::profiles for the assignment seed, modes, overrides
and Watchman allowance. Adapt the T2 profile decisions in
tenchu-core/src/tenchu2/ai/profiles.rs to the Xbox guard ranges, response
table and patrol commands in tenchu-3-decomp f01592ee stage/fight_*.cpp,
enemy_script.cpp and enemy_tactics.cpp. Retain placement and stage
restrictions. The Watchman uses the regular RFD item action with separate
per-guard stock.

## Return from Darkness guard combat decisions (2026-12-19)

Use tenchu-3-decomp f01592ee stage/enemy_responses.cpp,
guard_tactics.cpp, combat_decisions.h, the guard_*.inl variants and
fight_{contact,counter,em00,em02,em09,ranged,special,variants}.cpp.
Read signed weights from the player's DEFAULT.XBE. Preserve the placement
response ID independently of model, the timing of random draws, range
limits, and per-guard overwrites and switch fallthroughs. Item dispatch,
voice and pursuit reuse the existing runtime entry points.

## Return from Darkness actor profiles, actions and motion data (2026-12-19)

Use stage/actor_types.cpp, actor_actions.cpp, actor_behaviors.cpp,
{boss,civilian,enemy,equipment,player}_profiles.cpp and voice_cues.cpp
in tenchu-3-decomp f01592ee. Resolve the directory and shared tables from
the player’s verified DEFAULT.XBE. engine/profiles.cpp maps Xbox action
addresses from config/symbols.txt to the remaining runtime entry points.
The Rust loader preserves shared slots and keeps distinct handler tables
separate even where all their functions match.

## Return from Darkness F1 independent attacks and shuriken evasion (2026-12-19)

Use stage/enemy_tactics.cpp, combat_decisions.h and enemy_input.cpp
from tenchu-3-decomp f01592ee for the optional shuriken sidestep. Reuse the
queued input and action lookup for both dodge motions. Count the cooldown
in unpaused ticks separately per guard. Keep the target and player-side
checks when bypassing the three attacker slots.

## Return from Darkness patrol and pickup banks (2026-12-19)

Port stage/enemy_data.cpp, enemy_placements.cpp and
item_locations.cpp from tenchu-3-decomp f01592ee. Reuse the disc
layout reader for EN_SDATA offsets, fixed guards and patrol bindings.
Read item lists, bundles and randomized choices from DEFAULT.XBE
004d68c8, 004d83b0 and 004d87a8–004d89ea. Preserve the empty list
with a non-null pointer, packed campaign indices, sector alignment
and two script slots per patrol. Bind through the same resource pool
and asynchronous read queue used by other stage data.

## Return from Darkness enemy aura layers, blood and breath (2026-12-19)

Port stage/aura.cpp, aura_motion.cpp, aura_draw.cpp, aura_lines.cpp,
second_aura.cpp, second_aura_draw.cpp, aura_breath.cpp and
aura_smoke.cpp from tenchu-3-decomp f01592ee. Read the fourteen
joint indices and breath vector at 004828d0 and 004828ec from
DEFAULT.XBE. Share the wind and particle motion with head
lights and the bleed scheduler with regular injury effects.
Preserve the first-screen refraction and live smoke source.

## Return from Darkness skull and head auras (2026-12-19)

Port stage/skull.cpp, skull_draw.cpp, head_aura.cpp, head_draw.cpp,
aura_layer.inl and aura_layer_draw.inl from tenchu-3-decomp
f01592ee. Read the eleven skull joint indices at DEFAULT.XBE
00482a3c. Both head layers submit to the first view, using
each half's detail separately. Skull refraction consumes all
sample jitter even for particles rejected by the camera.

## Return from Darkness lightning damage and cutscene discharges (2026-12-19)

Port stage/special_damage.cpp, special_damage_draw.cpp and
damage_variants.cpp from tenchu-3-decomp f01592ee. Share the
arc generator with weapon lights. Sample a newly chosen joint
one tick after generating the discharge, center on the nine
segment starts and stop the attached effect on a cut change.

## Return from Darkness fuses and cutscene fade (2026-12-19)

Port stage/fuse.cpp, fuse_draw.cpp, cut_fuse.cpp and cut_fade.cpp
from tenchu-3-decomp f01592ee. Follow the live position until
the owner disappears, age existing spark trails during shutdown
and extinguish a cinematic fuse on cut change. Retain the
16-bit fade addition before clamping and split-screen line tests.

## Return from Darkness healing, bell, jewel and wand lights (2026-12-19)

Port stage/cut_lights.cpp and stage/wand_light.cpp from
tenchu-3-decomp f01592ee. Read the eight healing joints and
four wand offsets and velocities from DEFAULT.XBE at 004818b8,
004818c8 and 00481908. Preserve the attached glow lifetime,
early bell cancellation, per-corner rotation order and wand
visibility measured at the origin. Reuse the scene flare
and moving sphere render paths.

## Return from Darkness cutscene sword lighting and sparks (2026-12-19)

Port stage/iza_light.cpp, iza_light_draw.cpp, ayame_sparks.cpp,
ayame_sparks_draw.cpp and their shared arc_segment and orbit
includes from tenchu-3-decomp f01592ee. The Iza trail wraps
its index and trims both ends. Ayame samples the preceding
pair directly, including the fields just before slot zero.
Share that read with the curse effect and the electrical
arc generator with the arm discharge.

## Return from Darkness forearm loops and electrical discharge (2026-12-19)

Port stage/arm_effect.cpp, stage/arm_spark.cpp, stage/arm_draw.cpp,
orbit_arcs.inl, orbit_lines.inl, orbit_points.inl, arc_points.inl
and the arm path of magic_arcs.inl from tenchu-3-decomp f01592ee.
Share glint geometry with Hadou. Retain the hidden arc bank's
random draws, the tenth frame with no sparks, the independent
life counters and the two-view submission order. The optional
network record still uses the disabled session adapter.

## Return from Darkness eye trails and glow (2026-12-19)

Port stage/eye_glow.cpp and stage/eye_draw.cpp from
tenchu-3-decomp f01592ee. Read five pairs of offsets from the
disc executable at 0047ffa8. Keep head-space transforms,
midpoint sorting, grouped eye draws, individual halo passes
and split-screen projections. If both centers are clipped
the reference can read uninitialized halo color bits. Use
transparent black in this case, matching the observed alpha.

## Return from Darkness character effects and flies (2026-12-19)

Port stage/enemy_effects.cpp, stage/aura_presets.cpp and
stage/fly.cpp from tenchu-3-decomp f01592ee. Share model effect
dispatch with the split-screen player. Select rain, cold
breath, bubbles, colors, insect count and character-specific
jobs before starting the remaining aura callbacks. Flies
approach joint twenty at constant speed with random steering
and an independently changing flight height.

## Return from Darkness cold breath and periodic water rings (2026-12-19)

Port stage/breath.cpp, breath_draw.cpp, bubbles.cpp,
foot_splash.cpp and foot_splash_draw.cpp from tenchu-3-decomp
f01592ee. Use joint eleven and its attachment basis for the
six breath particles. Preserve the interval restart, submitted
frame check for water, conditional height write to the caller's
scratch word, ordered joint tests and independent redraws.
The rings use the original uncropped draw queue.

## Return from Darkness player loading, stage entry and equipment (2026-12-19)

Port stage/player_load.cpp, stage/player_starts.cpp and the
entry path of stage/skills.cpp from tenchu-3-decomp f01592ee.
Read the three position tables from DEFAULT.XBE at 004d9320,
004d9560 and 004d9690. Share collision registration, attachment
creation, status and bag handling with the existing Rust game.
Keep asynchronous retries, player activation, Tesshu's stage
exceptions, split-screen setup and stage effect ordering.
Camera creation, motion and individual effect jobs still go
through the shared callback adapters.

## Return from Darkness player creation and mission exit (2026-12-19)

Port stage/player.cpp from tenchu-3-decomp f01592ee. Preserve
the two release ticks and differences between unlocked stock,
equipped weapons and carried item 21. Use the scheduler,
contact lists and model release path shared with the guard
roster. Match the health routine's extra slot using the death
manager address from config/symbols.txt. Effect jobs remain
callbacks.

## Return from Darkness enemy activation, pose and collision setup (2026-12-19)

Port stage/enemy_update.cpp and stage/enemy_init.cpp from
tenchu-3-decomp f01592ee. Sample the local anchor from joint
one in clip zero. Share the placement structure with direct
mission challenges, the actor funds path with pickups, and
body, model, attachment and motion services with existing
actors. Preserve multi-tick load, visibility, scripted delays,
manual placement and effect startup through the remaining
callbacks.

## Return from Darkness initial placements and reinforcements (2026-12-19)

Port stage/enemy_spawn.cpp, the first phase of
stage/enemy_update.cpp and stage/enemy_setup.inl from
tenchu-3-decomp f01592ee. Use the same inventory, funds RNG
and scheduler as initial load. Preserve difficulty skips,
the special stage 16 reinforcement layout, unwrapped event
headings, failed placement accounting and slot limits.

## Return from Darkness enemy roster lifecycle (2026-12-19)

Port stage/enemy_roster.cpp from tenchu-3-decomp f01592ee.
Read the three roster count tables from the supported
DEFAULT.XBE per config/symbols.txt. Keep initial enemy
creation separate from reinforcements, including per-slot
delay rolls, the challenge placement pass and the stage 9
roster query. Preserve detachment and two-step release timing
using existing body, equipment and model services.

## Return from Darkness local and playback enemy ticks (2026-12-19)

Port stage/enemy_run.cpp, stage/enemy_remote.cpp and
stage/enemy_attachment.inl from tenchu-3-decomp f01592ee.
Keep stage reactions ahead of damage, effects, items and
behavior. Preserve the original 16-tick sight stagger, contact
radii, attachment exceptions and alternate drawing. Use the
same stealth and Keep Active controls without patching the
reference update. Model and registered action callbacks,
terrain, sight and remaining status services stay connected
to the task loop. Playback here describes the actor path
only. Xbox Live remains offline.

## Return from Darkness enemy manager and shared alerts (2026-12-19)

Port stage/enemy_master.cpp from tenchu-3-decomp f01592ee.
Read the defeat sound lookup from the supplied DEFAULT.XBE
using config/symbols.txt. Use the same actor condition,
inventory, lighting, cloud and body code as the player and HUD.
Reproduce stage 24 shared alerts, separate proximity ranges
and the original recording field layout. Keep registration,
mode and playback pointers at the remaining task boundary.

## Return from Darkness enemy defeat and revival (2026-12-19)

Port stage/enemy_defeat.cpp from tenchu-3-decomp f01592ee.
Reuse actor actions, motion and channel evaluation, the fallen
roster and exit hooks. Keep the remaining camera and body-list
registration callbacks at the boundary. refreshActorModel has
no effect in this build.

## Return from Darkness match introductions and result panels (2026-12-19)

Port stage/match_banner.cpp, stage/match_results.cpp and
stage/match_prompt.inl from tenchu-3-decomp f01592ee. Read the
sprite layouts in DEFAULT.XBE according to config/symbols.txt.
Keep the original countdown boundaries, both result prompt
animations and alternate draws. Stage, mode and message
callbacks still cross the bridge. Session-specific result
scripts continue to use a copy of two disc tables while the
game runs offline.

## Return from Darkness training lesson pages and disc objective data (2026-12-19)

Port stage/stage_lesson.cpp from tenchu-3-decomp f01592ee
using the Rust scheduler, controller edges, original action and
pose paths, HUD queue and fade with the existing camera reset.
Read the training tables, objective zones, escort waypoints,
stage 5 waves, stage 21 pairs and versus limits from DEFAULT.XBE
at the addresses in config/symbols.txt, using the existing data
section mapping. Player placements embedded as instructions in
the lesson routine follow the source constants.

## Return from Darkness objective task dispatch and pause display (2026-12-19)

Port stage/clear_setup.cpp and the retirement path of
stage/clear_event.cpp from tenchu-3-decomp f01592ee using the
Rust task scheduler. Keep the registered and unregistered
layout distinctions, zones, callbacks, timers, lock and
split-screen group changes. Retain narrow task accessors
for remaining scripts. Correct the stage 7 alternate HUD draw
to use the same fixed position as the live countdown.

## Return from Darkness versus completion and clocks (2026-12-19)

Port stage/clear_versus.cpp from tenchu-3-decomp f01592ee.
The timed match includes zero and tests timeout before knockout.
Keep the float conversion for PAL, byte-sized totals and streaks,
draw handling and local rematch/result controls. The network
branches still run against the offline session adapter.

## Return from Darkness timed fights and training triggers (2026-12-19)

Port stage/clear_special.cpp from tenchu-3-decomp f01592ee.
Keep the exact lesson rectangles, separate event and fade waits,
the stage 16 and 28 defeat checks, four-enemy gate, camera
handoff, song 63 load/play and timeout priority. Use the original
stage lesson script through the task adapter.

## Return from Darkness stage 5 enemy waves (2026-12-19)

Port stage/clear_waves.cpp from tenchu-3-decomp f01592ee.
Keep the masked selection, predecessor rule and RNG advance,
the nine character choices, delayed initialization and the
shared wave count decremented by the light task. Actor creation,
task scheduling, spout emission and music still use adapters.

## Return from Darkness story mission sequences (2026-12-19)

Port stage/clear_sequences.cpp from tenchu-3-decomp f01592ee.
Keep the same-tick handoffs, target scans by index, character,
enemy ID and model, render frame healing, event mask changes and
alternate final revival. Use existing adapters for detachment,
unregistration, placed spawns, music, event admission and revival.
Use Rust pose playback and the game fade for the second defeat.

## Return from Darkness extra mission endings (2026-12-19)

Port stage/clear_extra.cpp and reuse the stage 2 test from
tenchu-3-decomp f01592ee. Preserve the nonzero flag check, distinct
slot ranges, excluded characters and additional attacker category in
stage 29. Preserve phase fallthrough, nearby list reset, group counts,
fade and time recording in all six layouts.

## Return from Darkness solo mission targets, exits and clocks (2026-12-19)

Port stage/clear_conditions.cpp and clear_timer.cpp from
tenchu-3-decomp f01592ee. Reuse the existing actor action and
item cleanup paths. Preserve per-layout defeat signals, the
post-decrement of the stage 7 timer, the double precision stage 2
retreat comparison, strict zone bounds and task and mission
handoff order. Share the clock drawing and objective record
with co-op, keeping separate color and zero-display rules.

## Return from Darkness co-op objective displays (2026-12-19)

Port stage/coop_status.cpp from tenchu-3-decomp f01592ee using
the existing HUD text and sprite queue. Retain original numeric
padding and shared text buffer, the split/connected coordinates,
the stage 20 centiseconds and item icon UV endpoint convention.
The score leaves the current text page intact.

## Return from Darkness co-op round changes (2026-12-19)

Port stage/coop_rounds.cpp and round_intro.inl from
tenchu-3-decomp f01592ee. Track separate local and guest round
indices per game. Preserve the five pairs, health updates and
scan by character after the intro, loss before joint victory,
fade and removal order and first-pair intro timing. Loading,
banners and session signals use the existing adapters.

## Return from Darkness co-op objectives and escort route (2026-12-19)

Port stage/clear_coop.cpp, coop_flow.inl and civilian_route.cpp
from tenchu-3-decomp f01592ee. Share the last route point and
strict 45-unit finish test with the escort mission. Stage 20
awards time per changed counter and increments the clock during
the sightings cap check. Preserve the signed HUD counts, order
of drawing, timeout and success, local and guest signal phases,
and stage 25 victory before alarm failure. Session transport
remains offline.

## Return from Darkness civilian motion and gestures (2026-12-19)

Port stage/civilian_gestures.cpp, civilian_turn.cpp and both
civilian_motion.inl profiles from tenchu-3-decomp f01592ee.
Share patrol stepping, animation events, input and recovery.
Preserve first-match gesture order after the optional random
bit, turning through a gesture, NPC00's distinct walk and
alarm clips, and the delayed reaction in phases 20-22.

## Return from Darkness civilian alert and escape decisions (2026-12-19)

Port stage/civilian_alert.cpp and civilian_escape.cpp from
tenchu-3-decomp f01592ee. Share the movement timers with
patrol. Resolve voice choices in sequence before later rolls,
keep both voice cues on the initial watch tick, the injury
reversal for close threats, glancing contacts and the distinct
facing and jump checks during escape.

## Return from Darkness enemy combat tactics and reactions (2026-12-19)

Port stage/enemy_tactics.cpp, enemy_aim.cpp, enemy_reactions.cpp
and both enemy_pursuit.inl paths from tenchu-3-decomp f01592ee.
Preserve signed weights, missing roll coverage, option priority,
guard and boss height tests and the light reaction's unusual
contact mask. The retreat state is a signed byte immediately
before the effect phase. Keep item use and full sight checks
in order when resuming blocked movement.

## Return from Darkness guard archery (2026-12-19)

Port stage/guard_bow.cpp from tenchu-3-decomp f01592ee.
Share the Rust weapon pool and actor action implementation.
Aim the first arrow at the joint on the draw tick, subsequent
arrows at the elevated origin, keep the separate height
thresholds and release frames, and check the old repeat count
before rolling. The shot does not use the player item slot.

## Return from Darkness enemy investigations and pursuit (2026-12-19)

Port stage/enemy_investigation.cpp from tenchu-3-decomp
f01592ee. Keep the previous-value floor and wall timeouts,
different jump buttons, movement inhibition exceptions and
the return path's clearing of fallen and object flags instead
of ReturnToPoint. Use the patrol turn input for steering.

## Return from Darkness guard conversations and idle pairs (2026-12-19)

Port stage/guard_dialogue.cpp, guard_conversation.cpp,
guard_scenery.cpp and idle_guard.cpp from tenchu-3-decomp
f01592ee. Keep the stage and layout selection, per-clip PAL
rounding, unscaled scenery delays, partner order, idle group
and expression changes, and separate interruption paths.
The dialogue table holds scheduling and sound IDs only. All
voice data remains on the user's disc.

## Return from Darkness free guard and civilian patrols (2026-12-19)

Port stage/guard_patrol.cpp and civilian_patrol.cpp from
tenchu-3-decomp f01592ee. Preserve the separate model and body
headings used by floor probes and obstacle rays. Civilians
check the blocked flag even on an expired walk, keep most
durations unscaled, and can stay in phase zero after rolling
a new walk duration. Share turn, recovery and contact handling
while keeping the distinct sight and fall checks.

## Return from Darkness patrol commands and script playback (2026-12-19)

Port stage/enemy_command.cpp and enemy_script.cpp from
tenchu-3-decomp f01592ee. Share turn input and waypoint selection
with guard and boss searches. Keep the roll before jump resolution,
height and option widths, signal returns, writable repeat operands,
blocked timers and the two contact rolls. Walk immediate jumps
iteratively and report cycles in malformed command data.

## Return from Darkness guard searches and dialogue recovery (2026-12-19)

Port stage/guard_search.cpp from tenchu-3-decomp f01592ee.
Keep the separate order of the floor and restriction checks,
backward probe during local movement, distinct postdecrements,
jump and turn paths, full gesture input and the command 14
animation recovery. Share the two blocked-jump height tests
with pursuit.

## Return from Darkness guard target watch and boss area search (2026-12-19)

Port stage/guard_watch.cpp and boss_search.cpp with the turn
input calculation from enemy_command.cpp in tenchu-3-decomp
f01592ee. An exactly aligned approach still uses the left button.
Preserve the guards' unsigned comparison of the previous command
count, the delayed input after a boss movement roll, glancing
wall stops and the separate sidestep and queued command paths.

## Return from Darkness guard and boss threat assessment (2026-12-19)

Port stage/enemy_threat.cpp and the alert state transfer from
tenchu-3-decomp f01592ee. Share the existing Rust alert transition,
including reaction clips, the campaign spotting counter and F1
stealth and detection damage settings. Preserve the immediate
assessment countdown and repeat attempts after a failed rank
check, and both turns on boss contact.

## Return from Darkness patrol interruptions and engagement (2026-12-19)

Port stage/enemy_engage.cpp and enemy_switch.cpp from
tenchu-3-decomp f01592ee. Preserve pre-turn angle comparison,
the three behavior returns, the stage 30 override, home radius
and level-ground checks, light and object interrupt order and
the first eligible carried slot even with count zero. The 30%
item threshold is double precision. Leave the behavior alone
on a jump return for types without a defined successor.

## Return from Darkness enemy attention and voices (2026-12-19)

Port stage/enemy_attention.cpp and actor_voice.cpp in
tenchu-3-decomp f01592ee. Keep the horizontal hearing tests in
slot order, different command 14 response, PAL search duration,
look clamps and per-voice cooldowns. Use the original voice
tables, preserving the target category variant selection and
silent entries. Use category zero if a voice has no target.

## Return from Darkness surface footsteps and noise (2026-12-19)

Port stage/footsteps.cpp in tenchu-3-decomp f01592ee. Read
each stage's surface-sound bank from its pointer at 0x4a6080
in the user's Xbox executable. Keep the left/right toggle on
steps 0, 2 and 4, surface flags, the overwritten model 54
selection, offline playback route and ring of timed noises.

## Return from Darkness idle and alert guard stances (2026-12-19)

Port stage/guard_stance.cpp, stance_frames.cpp and the shared
recordNoise operation from footsteps.cpp in tenchu-3-decomp
f01592ee. Keep the three distinct weapon and alert thresholds,
gesture channels, spotting cooldown and noise at actor position,
and preserve the fallthrough to the look and recovery checks.

## Return from Darkness guard movement and forward strikes (2026-12-19)

Port stage/guard_movement.cpp from tenchu-3-decomp f01592ee.
Share run offsets, directional controls, event dispatch and pivot
movement with the existing player and EM06 actions. A turn can
still pivot after a gesture starts, while a jump or releasing the
direction skips the pivot. Keep both steering checks during running
and the retreat clip for alert guards.

## Return from Darkness enemy attack exit hooks (2026-12-19)

Port stage/enemy_exit.cpp from tenchu-3-decomp f01592ee,
including the character table and alternate playable entries.
Use the offline stops in kim_to.cpp, poison_effect.cpp and
gatotu.cpp, oni_aura.cpp's first matching model and the same
capture-trail toggles as BS21/22. The affected action, model and
area callers use a single Rust dispatch. Ignore a missing cloud
or equipment slot on release.

## Return from Darkness enemy focus, proximity, floor and retreat (2026-12-19)

Port stage/enemy_focus.cpp, enemy_proximity.cpp, enemy_floor.cpp
and enemy_retreat.cpp from tenchu-3-decomp f01592ee. Preserve the
tie order as displaced attackers move through each player's three
slots, the nearest downward stage hit before terrain fallback,
the postincrement of blocked frames and the separate health rolls
and timers. Reuse the EM06 stance channels and the actor turn
helpers. Missing targets cannot join a nearby list or begin retreat.

## Return from Darkness EM09 trail and ectoplasm effects (2026-12-19)

Port stage/siki_trail.cpp, siki_draw.cpp, ectoplasm.cpp,
ectoplasm_draw.cpp, ectoplasm_layer.inl and the relevant
capture_samples.inl, capture_quad.inl and cut_quad.h paths
from tenchu-3-decomp f01592ee. Keep the moving attack sample,
retraction, mist and orbit lifetime updates, draw-time jitter,
the first view's two split strips and their submission order.

## Return from Darkness EM09 casting, trail attacks and cloud contact (2026-12-19)

Port stage/em09_actions.cpp from tenchu-3-decomp f01592ee.
Track the eight moving points by the low three timer bits, including
the serial changes while active and the final unregister. Retain
the two timing modes and separate pulse and visual lifetimes.
Skip a missing trail instead of reading a null point.

## Return from Darkness EM09 and EM22 restraints (2026-12-19)

Port stage/em09_capture.cpp and em22_grab.cpp from
tenchu-3-decomp f01592ee. EM09 has a shared stage delay and
preserves the pulse at zero when the victim leaves action 39.
EM22 calls its hit on the captive itself, uses the paired subject
and launches after the release clip. Both consume four escape
inputs at a time, adjusting the delay before the postdecrement.
Use zero for a nonplayer's absent stick input.

## Return from Darkness EM11, EM15, EM22 and EM25 ground attacks (2026-12-19)

Port stage/em11_actions.cpp, em15_actions.cpp, em15_lunge.inl,
em22_actions.cpp, em25_actions.cpp and em25_fire.inl from
tenchu-3-decomp f01592ee. Use config/symbols.txt to load six event
lists from the user's disc. Preserve single and double strikes,
the optional melee followup, end-of-clip decisions, target turns,
side-specific motion, first shot delay, the noncontiguous burst
mask and the charge's extra recovery displacement.

## Return from Darkness EM08 attacks and pickup (2026-12-19)

Port stage/em08_actions.cpp from tenchu-3-decomp f01592ee.
Read the three timing windows at 0x48d6d0 from the disc, per
config/symbols.txt. Preserve attack power and impact reuse on
each eighth whirl tick, PAL turning in enemy_focus.cpp, the
two-joint volley, item joint 10, recovery intervals, crouching
pickup and three identical attack clips with distinct input
callbacks. The throw skips releasing an absent item on allocation
failure. Share the decelerating slide with EM05, retaining each
profile's initial speed and frame interval.

## Return from Darkness EM08 flight, idle and grab (2026-12-19)

Port stage/em08_flight.cpp and em08_grab.cpp from
tenchu-3-decomp f01592ee. Preserve the free fuel interval before
first thrust, altitude change before thrust, airborne burst timer,
steering after turning, idle input fallthrough and landing events.
Pair the captive immediately when its holder has already started.
Keep the frame 80/108/120 strikes, health source and separate turns
and horizontal anchor releases on landing.

## Return from Darkness EM12 leap, bite and bait (2026-12-19)

Port stage/em12_leap.cpp, em12_leap.inl, em12_grab.cpp,
em12_grab.inl and em12_bait.cpp from tenchu-3-decomp f01592ee.
Keep type 68's direct bites after frames 29 and 58 separate from
frame events, with cumulative button presses and an escape roll
every second cycle. Load the chance tables and bait frames from
the user's disc (config/symbols.txt 0x49b134, 0x49b234, 0x49b16c).
Use the Xbox data following each table when the index exceeds six.
The last reachable row is bounded by the nondecreasing input group,
checked on both tables using the most unfavorable roll.

## Return from Darkness EM06 and EM12 locomotion and stance changes (2026-12-19)

Port stage/em06_input.cpp, em06_stance.cpp, em06_motion.cpp,
em12_input.cpp, em12_stance.cpp and em12_motion.cpp from
tenchu-3-decomp f01592ee. Use config/symbols.txt to load the EM06
attack events at 0x48b5c0 from the disc. Reuse the retreat action
with EM06's input and event exceptions. Keep the order of EM06's
independent steering checks, ten-step braking, delayed weapon events
and EM12's earlier alert flag and separate walking turn rates.

## Return from Darkness EM04 capture and rushes, EM05 grab and guard defeats (2026-12-19)

Port stage/em04_capture.cpp, em04_rush.cpp, em05_grab.cpp and
guard_defeat.cpp from tenchu-3-decomp f01592ee. Read all seven guard
tracks from the user's disc per config/symbols.txt. Keep EM04's
player damage reduction after protection, EM05's independent hold
counters and the contact, blockage and expiry branches of the twin
blast rush. The second item receives joint 5 when allocated. Skip
the write on allocation failure instead of the source's null write.
Guards credit their enemy for action 94 while providing the damage
record themselves.

## Return from Darkness BS21 charge, capture and BS21/22 combo decisions (2026-12-19)

Port stage/bs21_actions.cpp, bs21_decisions.cpp and bs21_grab.cpp
from tenchu-3-decomp f01592ee. Use config/symbols.txt for the extra
BS21 counter track. Keep the latched contact across the input
window, two independent draws for the alternate queue, BS22
routes 60 and 70 falling through route 80, and both blade trails.
The capture shares the BS05 callback and selects a separate exit
when the paired animation is interrupted.

## Return from Darkness BS22 chain selection and wind-up attacks (2026-12-19)

Port stage/bs22_chains.cpp, bs22_chains.inl and bs22_actions.cpp
from tenchu-3-decomp f01592ee. The five combo tracks already live
in the type 105 table. Read the wind-up, release and five windows
at config/symbols.txt addresses. Keep guard and free input priority,
blade trail, early cancel and the short blend for a third swing reached
through the back attack.

## Return from Darkness BS18 gun attacks, holds and wire throw (2026-12-19)

Port stage/bs18_actions.cpp and bs18_grab.cpp from tenchu-3-decomp
f01592ee, sharing the weapon selector with BS22. Source the two
attack windows, blank shot and wire tracks from the disc using
config/symbols.txt. Keep the volley RNG, player shot queue,
direction of the muzzle flash, two distinct drop speeds and the
contact normal passed to the wire effect.

## Return from Darkness BS01 captures, throws and grabs (2026-12-19)

Port stage/bs01_grab.cpp from tenchu-3-decomp f01592ee.
The capture callback advances the game RNG after each protected
hit and before displaying health. Preserve the final unprotected
hit, horizontal-only releases and the impossible throw escape
check on a stable holder.

## Return from Darkness BS02 grabs, capture, throws and health transfer (2026-12-19)

Port stage/bs02_grab.cpp and bs02_capture.cpp from tenchu-3-decomp
f01592ee. Keep the separate hit source, HUD subject and recipient of
restored health, the raw knockdown timers, and each lethal hit before
release. All callers pass zero for the optional cut. Use zero for the
uninitialized body radius in the capture floor probe. Instrumented
reference checks read zero or a tiny value (3.72e-38) with the same
bounds at the tested positions. Record the hit triangle in shared
collision scratch space as testBodyContacts does.

## Return from Darkness BS13 and BS19 grabs and arm capture (2026-12-19)

Port stage/bs13_grab.cpp and bs13_grab.inl from tenchu-3-decomp
f01592ee. Read both grab tracks at the addresses in config/symbols.txt.
Preserve BS19's position tracking and landing height, BS13's material
effect and lower damage, and the transition into arm recovery.

## Return from Darkness BS13 and BS19 slides, strikes and combo (2026-12-19)

Port stage/bs13_actions.cpp and bs13_strike.inl from
tenchu-3-decomp f01592ee with the BS19 attack window located
through config/symbols.txt. Preserve the differing order of slide
movement and events, the two passes over the BS19 attack list
and the input direction of a playable BS19.

## Return from Darkness BS11 grabs and airborne throws (2026-12-19)

Port stage/bs11_grab.cpp from tenchu-3-decomp f01592ee.
The two grab hits damage the shot target because this grab links
the victim first. Keep both vibration pulses, the interrupted grab
reaction, the lethal drop and the one-tick delay between the end
of clip 88 and knockdown processing.

## Return from Darkness BS11 attack strings and blood pulses (2026-12-19)

Port stage/bs11_actions.cpp from tenchu-3-decomp f01592ee.
Keep the silent middle clip between two immediate event tracks,
the separate eight and sixteen frame intervals, and the early
removal of a blood pulse on contact. Follow math/matrix.cpp's
combineMatrices argument order for the rotated attachment.

## Return from Darkness BS10 charged thrust, slide and bow (2026-12-19)

Port stage/bs10_actions.cpp in tenchu-3-decomp f01592ee.
The embedded hitbox takes the portable build's defined Y and W
for its offset. Preserve delayed registration at frame 10 and
separate expiration and action-end removal. The slide stores slot
seven on the actor but plays the separate bs10SlideEvents list
shared with BS03. The bow restores the alternate profile weapon
only after leaving the recorded action.

## Return from Darkness BS08 attacks, item drops and shot changes (2026-12-19)

Port stage/bs08_actions.cpp, the body category test in enemy_focus.cpp,
the profile change from enemy_switch.cpp and camera binding and
restoration in player_camera.cpp from tenchu-3-decomp f01592ee.
Retain the two-point overload of headingTo from math/angles.cpp.
The item stance can leave the volume limited after restoring the
camera. Split screen suppresses the shot and retains the control
lock changes.

## Return from Darkness character animation and paired-scene events (2026-12-19)

Port the data lookup for stage/actor_cues.cpp, bs03_events.cpp
and paired_events.cpp in tenchu-3-decomp f01592ee, using addresses
and sizes in config/symbols.txt. Compact 49 profile tables from
the disc with shared tails, null slots and four directly played
scripts. Check allowed callbacks and their signatures per script.
The paired scene hit damages player one even when the shot subject
is a different actor.

## Return from Darkness BS00, BS16, BS17 and EM15 holds (2026-12-19)

Port stage/bs00_grab.cpp, bs00_grab.inl, bs16_grab.cpp,
bs17_grab.cpp and em15_grab.cpp from tenchu-3-decomp f01592ee.
Preserve BS16 damage on alternate frames and BS17 damage every
30 ticks of the hold. Read the thirteen EM15 events located via
config/symbols.txt. Zero padding follows the last sound.
Reserve a zero record for lookahead.

## Return from Darkness BS03, BS04 and BS05 grabs and captures (2026-12-19)

Port stage/bs03_grab.cpp, bs03_throw.inl, bs04_grab.cpp and
bs05_capture.cpp from tenchu-3-decomp f01592ee, including the
second BS04 landing, interruption paths and BS05 protected damage
and health display. Preserve the three-tick slam vibration on BS03.
Finish the death voice at the end of a lethal knockdown without
re-entering phase zero of the caller after action 24 takes over.

## Return from Darkness BS03 and BS04 attacks (2026-12-19)

Port stage/bs03_actions.cpp and bs04_actions.cpp from
tenchu-3-decomp f01592ee. Share the target turn calculation
with enemy_attention.cpp while keeping the multiply-by-six
then divide-by-five order in enemy_focus.cpp for the variable
rate. Keep the blocked charge branch that leaves guard active,
the two whirl passes, the sound and spark cadences, paired
shot joints and the original zeroed single-strike window.

## Return from Darkness boss frame event tables (2026-12-19)

Read stage/bs01_events.cpp, bs02_events.cpp, bs04_events.cpp and
bs05_events.cpp from the disc using the table ranges and local
callback names in tenchu-3-decomp f01592ee config/symbols.txt.
Validate each referenced track before copying it into shared
storage. BS01 enters one throw at its opening and again at
the frame-45 voice after frame 204. Accept only the observed
out-of-order entry. Bind the 21 BS01 direct capture calls, one
BS05 parameterized hit and four previous BS17 calls locally.

## Return from Darkness BS01, BS02 and BS05 attacks (2026-12-19)

Port stage/bs01_actions.cpp, bs02_actions.cpp, bs02_chain.inl,
bs05_actions.cpp and bs05_combo.inl from tenchu-3-decomp
f01592ee. Use the XBE records identified by config/symbols.txt
for the two BS01 event lists and eight attack windows. Preserve
the shared opener and fourth animation of BS01, the BS02 slide
window on the guard finisher and the separate player window,
direction rules, input polling order and attack-specific slides.

## Return from Darkness multi-target melee option (2026-12-19)

Follow tenchu-core actor/combat.rs and actor/tests/multi_target.rs
for the once-per-target rule. Use Xbox attack serials from
tenchu-3-decomp f01592ee stage/actor_attack.cpp. Keep the first
player, terrain or prop collision and the player’s original
contact pointer. Only active player segments can fill additional
actor contacts. Avoid reapplying the shared weapon modifier as
each target processes the same swing. The feature defaults off
and enabling it takes effect with the next attack window.

## Return from Darkness guard block decisions and special attacks (2026-12-19)

Port stage/guard_special.cpp and enemy_block.cpp from tenchu-3-decomp
f01592ee. Preserve the equipment, combat flag and enemy mode
branches for retaining or clearing input, including the EM00
attachment 24 exception. Keep the last held step of EM23 attack
58 and the decelerating slide on the same tick. Load three more
frame event lists via config/symbols.txt from the user's XBE.

## Return from Darkness guard attack choices and combo input (2026-12-19)

Port stage/enemy_combo.cpp, three_hit.cpp, guard_strikes.cpp and
lunge_combo.cpp including the two shared inlines from
tenchu-3-decomp f01592ee. Match the per-variant hit chances and
consume the roll even for a guaranteed button press. Keep the
EM29 live window, EM07 half-clip input and initial facing, and
the separate guard and playable lunge continuations. Read 47
window records and three frame tracks from the disc according
to config/symbols.txt. Only local callbacks run.

## Return from Darkness weapon selection, rising strikes, hook follow-up and slides (2026-12-19)

Port stage/attack_selection.cpp, combo_select.h, player_strikes.cpp
and tesshu_combo.cpp from tenchu-3-decomp f01592ee. The binding
table supplies action handles. Rust checks equipment, direction
and the no-op selector, installs the attack and uses the short
combo runner. Read 17 more tracks using config/symbols.txt on the
user XBE. Preserve the fixed three-slot hook scan and cancellation,
separate slot and model blends, special attack contact timing,
mid-frame action change, slide reductions and distinct uppercut
fallthrough. Use the same hook item, aim and release path as other
actions.

## Return from Darkness optional forward melee assistance (2026-12-19)

Use the same preference for a clear approach near the center of
the forward arc and retention on later swings as tenchu-core
actor/tracking.rs and tenchu2/world/controls/tracking.rs. Scale
the scoring penalty from the PS1 3000-unit scan to a nominal 300.
Keep the Xbox radius-dependent range, height, versus roster and
turn cap from tenchu-3-decomp f01592ee stage/attack_target.cpp.
Use the pre-activation interval of stage/attack_chain.inl. The
additional chest-height sight test uses a copy of the collision
projection scratch. No assist on the reverse openings, other
attack actions or AI-controlled actors.

## Return from Darkness hero attack chains (2026-12-19)

Port stage/player_chains.cpp and the route predicate in
stage/pause_objective.cpp from tenchu-3-decomp f01592ee.
Read all 25 frame tracks and the five active window sets from
the user disc at the addresses in config/symbols.txt. Preserve
skill and release checks, queued command priority, alternating
input callbacks, actor-specific reset widths, slide damping
and the separate Tesshu handoff to action 57. The old actor cue
table still shares its references to these tracks.

## Return from Darkness BS16 and BS17 melee actions and magic (2026-12-19)

Port stage/bs16_actions.cpp, bs16_chains.cpp and bs00_events.cpp
from tenchu-3-decomp f01592ee. Read BS00/16/17 event tracks and
window ranges on the disc using config/symbols.txt. Keep aliases,
including the separate grab continuation after the two sounds.
Check the four references to damageShotSubject in the BS17 capture
track against the symbol address and bind them to the local handler.
Reuse the paired turns, shared chain and BS00 projectile logic.

## Return from Darkness spell collision bodies and emitters (2026-12-19)

Port stage/bs00_magic.cpp, bs16_magic.cpp, rock_wave.inl and
stationary_attack.inl from tenchu-3-decomp f01592ee. Use the same
priority 9300 tasks and attack records as the other projectiles.
Retain the eight warning and strike positions, pre-movement rock
emission, decaying angular increment, final poison movement and
separate unregister and destroy ticks. createIceEffect copies
direction before initialization so the effect gets the initial
zeroed vector as on the original task allocator.

## Return from Darkness ice, rock and thunder actions and magic warp (2026-12-19)

Port stage/bs00_actions.cpp and the other branch of fixed_warp.inl
from tenchu-3-decomp f01592ee. The spell timers fall through
immediately when a preparation clip ends. Preserve the fan angle
conversion and the per-visit check at multiples of five. Load the
eight stage 9 destinations (0x472c70 per config/symbols.txt) from
the Xbox disc. Share the distance scan and alignment with BS06,
retaining its distinct stages, clips, voice and effects.

## Return from Darkness optional repeat-detection damage (2026-12-19)

Reuse tenchu-core::ai::escalation counters from Gaisen and Tenchu 2
with the sight, target and alert transitions from tenchu-3-decomp
f01592ee stage/enemy_run, enemy_sight and enemy_master. Alarm
levels zero and one count as calm. The last direct sight test must
identify the player being targeted. The roster entry is reset at
enemy_update spawn. The collision serial from actor_attack changes
on every attack and cannot identify an encounter. Scale player
health loss after the Xbox damage draw, using the existing owner
credit from the original hit.

## Return from Darkness attack windows, combo recovery and grab protection (2026-12-19)

Port stage/attack_chain.cpp and .inl, guard_chain.cpp, chain_grace.inl
and both combo_step files from tenchu-3-decomp f01592ee. Keep the
pending input reader distinct from the current one and blend using the
old window. Keep the early movement and command exits, the conditional
two-frame grab protection, player drop before horizontal release, guard
visibility, and the reverse offset from animation zero.

## Return from Darkness BS06 combos, seal attacks and controlled warp (2026-12-19)

Port stage/bs06_actions from tenchu-3-decomp f01592ee. Bind
the two attack windows from the disc executable (0x473890 per
config/symbols.txt). Keep separate player and guard input windows,
the frame-50 volley and delayed shot, the two dive heights and
the falling attack landing check. The projected lock origin during
warp is body position plus previous displacement. Clip the step
against the stage destination before accumulating either position.

## Return from Darkness chain inputs and attack directions (2026-12-19)

Port stage/chain_input and attack_direction from tenchu-3-decomp
f01592ee. Preserve the two separate queued-input masks, button and
motion priority, simultaneous replacement of the current and next
readers, both wraps relative to the camera, and the language-specific
directional cutoff. The callback wrappers remain addressable by
the action tables.

## Return from Darkness BS06 chain selection and fixed warp (2026-12-19)

Port stage/bs06_enemy and the BS06 branch of fixed_warp.inl
from tenchu-3-decomp f01592ee. Read the two used groups of eight
destinations from the user's Xbox executable (bs06WarpPoints,
config/symbols.txt 0x473710). Preserve hit-dependent chain odds,
guard RNG, the first-strictly-farther search order, the position
adjustments from eat_bait::alignActorToBody and the arrival yaw
from math/angles::headingTo.

## Return from Darkness BS06 seal counterattack (2026-12-19)

Port stage/charm_counter from tenchu-3-decomp f01592ee, using
the existing actor animation, drop, anchor and action handlers.
Retain the independent damage timer and circle lifetime, the
frame 26–99 contact gate, half-step angular separation, alternate
callback rotation and delayed fall. Use the original projection
order and shared task slots so seals follow their live sources.

## Return from Darkness charm projectiles (2026-12-19)

Port stage/charm_shots from tenchu-3-decomp f01592ee using the
same attack pulse layout as the other boss projectiles. Retain
zero-displacement traces and range increments on the delayed shot,
the separate near-target and split-screen button triggers, and the
diving shot's additional registration followed by two removals.
The adapter exposes the actor list, effect task and sound callbacks.

## Return from Darkness secondary motion (2026-12-19)

Extend the existing tenchu-pc Gaisen/T2 bounded displacement
solver to the 60 Hz Xbox clock, preserving 120 Hz integration. The
new authored regions in crates/tenchu-pc/data/rfd-motion.json use
S4 material labels, joint indices, binding weights and dimensions
inspected locally on the supplied disc for Rikimaru, Ayame and
Tesshu. See tenchu-3-decomp f01592ee model/passes.cpp and the
existing Rust S4 group and palette readers. Apply the visual
offset in bind space to uploaded meshes and to attachment points
used by the blood renderer. No mesh or texture data is included.

## Return from Darkness seal flight, rings and spheres (2026-12-19)

Port stage/ofuda_flight, ofuda_flight_draw, ofuda_ring, ofuda_sphere,
ofuda_sphere_draw, ofuda_motes.inl and arc_segment.inl from
tenchu-3-decomp f01592ee. Use prop_draw's normalized orientation
for the four arcs. Preserve the delay before turning, ring spin,
release into a falling seal and the two-step advance for mode zero.
Each view draws the previous slice centers before replacing them,
including on alternate (paused) draws. As with the other effects
this covers local play. Xbox Live event replication is external.

## Return from Darkness falling paper seals (2026-12-19)

Port stage/ofuda_fall, ofuda_draw, ofuda_smoke, ofuda_corners.inl
and ofuda_smoke_draw.inl from tenchu-3-decomp f01592ee. Reuse
the effect floor query and slope orientation. Preserve the final
velocity step on floor contact, the 32 smoke particles, their
recycling cutoff, mode-specific shading, stepped alpha and view
selection. Teleport flames can spawn a seal directly in Rust.

## Return from Darkness actor fire and teleport flames (2026-12-19)

Port stage/burning, joint_flames and joint_flame_draw (including
inline helpers) from tenchu-3-decomp f01592ee. Read both joint lists
from the user's executable (config/symbols.txt, 0x47fee0, 0x4828fc).
Retain the ten managed slots, five-tick sampling and one particle
inheriting joint motion per sample, separate fade modes and the
model draw gate. After a hidden model retires a task the manager
still reads the old slot's model and life until the latter drops
to one, including if the task pool reuses the block. Keep those
fields visible to the manager after dropping the Rust particles.

## Return from Darkness screen transitions and indicators (2026-12-19)

Port draw/fade, frame_effects, indicator, overlay and screen from
tenchu-3-decomp f01592ee. Preserve the extra completion tick, opacity
bit tests including signed zero, half-mode masking, both independent
indicator clocks and last-write deferred overlays. Retain the original
letterbox extents, split divider exception, ramp mask and history
alpha. The adapter still exposes the shared flags, applies gamma
and switches the render targets for history.

## Return from Darkness continue and game-over prompts (2026-12-19)

Use results/continue.cpp and results/game_over.cpp from
tenchu-3-decomp f01592ee for the half-black delay, action gate,
opacity, input and music shutdown, hero selection and seven-part
message. Use draw/sprite.cpp to convert the disc sprite layouts to
fixed-point screen corners and UVs. Read continueMessage (0x45a100)
and gameOverLayouts (0x4a6a40) from the user’s executable. The scene
adapter still starts the three character scenes and applies locks.

## Return from Darkness optional death observation (2026-12-19)

Adapt the desktop Gaisen death hold from window/playback.rs to the
last unfaded tick of a fatal stage/mission_failure.cpp delay. The
Easy continue prompt in stage/mission_run.cpp runs first. Extra live
ticks use neutral pads. Sample the seed on the original teardown tick
and restore it at actual cleanup. Keep the extra model cloth draws on
the fully obscured tick out of that seed, as src/model/submit.cpp in
tenchu-3-decomp f01592ee skips models at alpha 128. The fixture uses
the existing Defeat action and damage dispatch on the player.

## Return from Darkness mission failure and retry routing (2026-12-19)

Use stage/mission_failure.cpp in tenchu-3-decomp f01592ee for
the post-death delays, fade and music handshake, stage teardown,
character scene, inventory recovery, retry and save/title paths.
Read the three layout song IDs at 0x4db390 from the user’s executable
(config/symbols.txt). Keep the unsigned post-decrement and same-tick
callbacks, including the first release poll. The stage adapter still
connects the camera, fade, scene, save and title routines.

## Return from Darkness scene sprite cues (2026-12-19)

Port stage/cut_aura, cut_curse, cut_dust, cut_moth, cut_sprites_draw
and cut_billboards.h from tenchu-3-decomp f01592ee. Resolve actor
joints and the prior signed weapon-trail index through the model
code. Keep all 32 aura slots active while drawing half, draw every
flame slot, expire the moth at the cut change and apply the delayed
dust lifetime alpha after the distance ramp. Use the stage clearance
test and wind for dust. The adapter supplies scene flags and task
callbacks.

## Return from Darkness transformation clouds and flashes (2026-12-19)

Port stage/change_cloud, change_cloud_draw, timed_flash and cut_flash
from tenchu-3-decomp f01592ee. Keep the 60-tick particle expansion,
shared depth including inactive slots and sounds on multiples of 13
including zero. Preserve 50 Hz duration conversion and same-tick fade
transitions, the immediate primary draw and the sorted additive
cinematic quad. The adapter still connects effect tasks and flags.

## Return from Darkness smoke balls, shadows and scene smoke (2026-12-19)

Use tenchu-3-decomp f01592ee stage/smoke_ball, smoke_ball_draw,
smoke_shadow, smoke, smoke_draw and smoke_wind. Keep the live source
address and the earlier floor probe task for gas and item clouds.
Simulate forty particles and submit only the even slots. Preserve
the results scene’s distinct 24-slot redraw and local projection,
and the WIND task’s accumulating acceleration. Read the seven
Stage0Regions records at 0x4b5fc0 from the player’s executable as
in config/symbols.txt. Xbox Live tracking remains outside offline play.

## Return from Darkness artwork packs and export (2026-12-19)

Use the existing T.CON reader, Xbox DDS decoder, and the PC
artwork catalog’s image ID (little-endian width and height followed
by decoded RGBA). Share tenchu-pc’s pixel type and ID function in
tenchu-assets. Read overrides with the existing version 1 pack and
archive loaders. Keep original texture pixels and sampler coordinates
in game state. Only the GPU upload and derived surface maps use the
selected override. The exporter verifies the player’s disc and lists
each group name under the corresponding ID. No media is included.

## Return from Darkness texture reconstruction (2026-12-19)

Move the Scale2x algorithm from tenchu-pc’s visuals/pixels.rs into
tenchu-assets. Run the same passes on static RFD disc images as on
PS1 textures. Leave movies and feedback surfaces at their native
sampling scale. Build optional surface slopes at the original
resolution and regenerate cached textures when the scale changes.

## Return from Darkness Wrath of Heaven actions (2026-12-19)

Port `src/stage/wrath_action.cpp` from tenchu-3-decomp f01592ee.
Install its five animation event scripts from the player's executable
at the addresses in `config/symbols.txt`. Retain each character's dash
speed limit, frame and contact gates, health cost, paired camera timing,
release and fall damage. Select Ayame’s next target by body-list order.
Use the existing drop, health, knockdown and Wrath effect routines.
The actor adapter passes stage tables and resumes after frame events,
camera, sound and cut callbacks.

## Return from Darkness Wrath of Heaven strike (2026-12-19)

Port `src/stage/wrath.cpp`, `wrath_{arcs,motion,draw,lightning,sprites,smoke}.cpp`,
`wrath_{faces,strip,halo}.inl` and `wrath_color.h` from tenchu-3-decomp
f01592ee. Use the stage light bank, keep expired bolt motion and hidden
sparks and planes, and submit each camera’s smoke to the last global
effect viewport. Enforce the split-screen limit for simultaneous strikes.

## Return from Darkness Wrath charge and dash (2026-12-19)

Port `src/stage/skill_{cast,motion,glyphs,dust,draw}.cpp` and
`skill_{cast,glyphs,sprite}.inl` from tenchu-3-decomp f01592ee.
Retain the empty prayer callback for Rikimaru, delayed glyph placement
and fade by character. Use joint 11 for the common stretch after the
initial model position. Sample feet before spawning each dust cloud.
Share the existing gauge UVs with the skill demonstration. Xbox Live
effect recording remains outside this offline runtime.

## Return from Darkness dust and blade contacts (2026-12-19)

Port `src/stage/{ground_dust,colored_dust,dust_draw,attachment_dust,weapon_dust}.cpp`
from tenchu-3-decomp f01592ee. Preserve the blade's previous trail sample,
per-swing slot reuse, two ground burst restrictions, and the distinct
lifetimes of rotating and drifting particles. Share collision and water
height queries with mist and surface effects. Start ring, fine spray
and standing spray in that order on a qualifying water contact.

## Return from Darkness ambient petals, dust and wind (2026-12-19)

Port cherry petals, pond rings, maple leaves, dust and the two wind
effects from `src/stage/{cherry,maple,foliage_draw,stage3_dust,stage6_wind,crystal_wind}.cpp`
and `wind_particles.inl` in tenchu-3-decomp f01592ee. Read maple volumes
and emitter tables from the user's executable via the addresses in
`config/symbols.txt`. Retain the different visibility, random sampling
and lifetime rules at each site. Initialize the shared dust test vector's
unwritten depth and W to zero before the first puff. Compare with both
the original and an explicitly initialized reference build.

## Return from Darkness tree variation, vegetation volume and breeze (2026-12-19)

Identify static plant strips by the opaque stage pass and disc
T.CON names. Convert the Xbox world strip into the existing PC
vegetation format, sharing the position and color conversion with
water and using the full texture as the UV region. Reuse connected
components, the rooted botanical variation, volume and wind weights
from `tenchu-pc/src/visuals/vegetation`. Share the existing foliage
shader via tenchu-assets between the PC and Xbox scene and shadow
passes. Use the unpaused 60 Hz clock. Keep the original stage strip
when the result would exceed the 16-bit vertex limit.

## Return from Darkness seasonal foliage (2026-12-19)

Use the stage geometry format in tenchu-3-decomp f01592ee
and the user disc's BGM strips and T.CON textures. Group the indexed
branches spatially during loading. The file bounds for a whole strip
can include the origin or several distant trees. At Echigoya use
`zmoon13` on the trees, excluding the loose and grounded petals.
Use the first three `kareha` textures for each Buddha Temple area.
Reuse the shared canopy color calculation, wind, settling and contact
effects. Account for the baked light on each patch. The optional
effects use presentation time and their own random sequence.

## Return from Darkness footstep and landing scatter (2026-12-19)

Reuse the shared Gaisen and Tenchu 2 step tracker and contact
particles. Sample the player and enemy slots at 30 Hz, using the
airborne bit from `src/stage/{jump_action,air_attack,knockback_landing}.cpp`
and snow material 11 from `src/stage/material_effect.cpp` in
tenchu-3-decomp f01592ee. Keep both split-screen players in range.
The Bamboo Forest uses the disc material underfoot. Additional snow
and puddles use the surface weather and overhead shelter test.

## Return from Darkness actor and prop instances (2026-12-19)

Port model table setup, appearance changes and prop lifetime from
`src/model/{pool_init,legacy_slots,legacy,legacy_cache,actor}.cpp` in
tenchu-3-decomp f01592ee. Reserve the fixed tables at heap startup.
Preserve animation channels and joint state on appearance swaps.
Release the associated cloth or owned file when dropping a model.
`engine/appearance.cpp` passes the current split-screen flag, device
and resource lists to the Rust loader.

## Return from Darkness stage model requests (2026-12-19)

Port `src/model/requests.cpp`, `src/model/load_parts.cpp` and
the remaining folder selection from `src/model/mesh_data.cpp` in
tenchu-3-decomp f01592ee. Preserve the request-list cap, intersect
the flags for common slots and skip the disabled release scan.
Split-screen and language substitutions differ from single-player
inventory and progress choices. Use the destination for the motion
file and for both arguments to loadSelectedModel. Retain the two
load phases across pending M.CON reads. The last legacy item and
equipment file indices remain selected on completion.

## Return from Darkness character cache and model pool (2026-12-19)

Port tenchu-3-decomp f01592ee `src/model/cache.cpp`,
`src/model/open.cpp` and `src/model/pool.cpp` to the shared
M.CON queue, mesh loader and resource pool. Match names by requested
prefix in insertion order and release the mesh input after upload.
Motion cache hits share the original RAM bank. A mesh cache hit shares
the group and skeleton but takes separate copies of the attachments.
Slot cleanup always supplies the force flag, so the Rust caches can
discard the matching entry without storing unused reference counts.
Retain the first-record release sizes for skeletons and groups.

## Return from Darkness character meshes (2026-12-19)

Port `src/model/mesh.cpp`, the index copy from
`src/model/mesh_data.cpp` and free slot selection from
`src/model/pool.cpp` in tenchu-3-decomp f01592ee. Retain the
four polling steps per group, the split streams, three-register
palette stride and sparse position key mapping. Carry the unused
material slots into the next group for the variant mask. Use the
shared rig and cloth readers before binding the embedded DDS
textures with the three folder choices. Bound reads by the M.CON
member length and preserve the first-record pool occupancy checks.

## Return from Darkness surface depth (2026-12-19)

Reuse the existing `tenchu-pc/src/visuals/relief.rs` texture
analysis in `tenchu-assets/src/relief.rs`. Adapt the eight-step
intersection in `tenchu-pc/src/renderer/relief.wgsl` to full
Xbox textures with the original sampler addressing. Use only
opaque static UV strips from the stage mesh pass when the second
texture stage is free. The secondary texture is derived at run
time from the current disc image and invalidated on a new upload.
Pass its perturbation to the shared lighting shader, retaining the
unperturbed face normal for shadow offsets.

## Return from Darkness braided grapple (2026-12-19)

The F1 option follows the same cosmetic approach as
`tenchu-pc/src/visuals/contact/rope.rs`. Use the line strip from
the Rust grappling and retrieving hook effects and the first legacy
item mesh (tenchu-3-decomp f01592ee `src/stage/item_spawn.cpp`).
Sweep three strands together along the existing points and refine
the rigid mesh with the character edge splitter. Keep those meshes
in the renderer. The original line submission count, including
the one-point loose path, and the item transforms are unchanged.

## Return from Darkness frame rendering (2026-12-19)

Port the offline model pass from tenchu-3-decomp f01592ee
`src/model/frame.cpp`, `src/model/frame_nodes.cpp`,
`src/draw/stencil.cpp` and `src/draw/effect_pass.cpp`. Preserve
the order of the shared queue across split views and keep the
logical model view separate from the device viewport. Use the
stage queue for the first applicable view. Render the skies,
actor and prop passes, stencil shade, effects and deferred draws
with the original state transitions. Keep the call site for remote
effects in the adapter. Xbox Live is unavailable.

## Return from Darkness stage mesh loading (2026-12-19)

Port `src/model/stage_geometry.cpp` and `src/model/stage_mesh.cpp`
in tenchu-3-decomp f01592ee. Load the texture group before polling
the numbered files from G.CON. Retain the shared load phases, the
first vertex batch on the allocation tick, the 8,192 vertex limit
per update and the separate final release and completion steps.
Validate the group, part and byte counts before copying. Bind animated
surfaces using the stage texture name. Release the texture group
before disposing of each pair of geometry buffers.

## Return from Darkness device resources and shared textures (2026-12-19)

Move allocation and coalescing from the local runtime adapter,
and buffer headers and surface references from the local graphics
adapter, to Rust. Keep the aligned first-fit order, texture serial
numbers and end-of-frame retirement. Complete the group registration
and release logic from `src/draw/textures.cpp` and prop buffer ownership
from `src/model/legacy_mesh.cpp` in tenchu-3-decomp f01592ee. The Rust
texture cache now owns the address for each shared name and updates
the packet queue as entries are bound or released. All source texture
and geometry bytes still come from user media.

## Return from Darkness stage drawing (2026-12-19)

Port stage nodes, visibility, strip submission and the bounded
deferred queue from `src/model/{frame_nodes.cpp,stage_draw.cpp,
stage_pass.inl,stage_visibility.cpp}` in tenchu-3-decomp f01592ee.
The immediate pass updates visibility counters and may stop at the
first visible transparent section. The queued pass resumes inside the
same group, including the previous wall texture for ST03. Keep the
two scrolling water transforms separate per pass and increment the
two grass clocks only on their own submitted draws. Retain the padded
group stride even when the last group extends into spare entries.

## Return from Darkness model queries and bone axes (2026-12-19)

Move visibility boxes, debug joints and pass sequencing into
`model/pass` from `src/model/{occlusion,axes,lighting,passes,cloth_draw,
camouflage}.cpp` in tenchu-3-decomp f01592ee. Keep the nine saved
states separate from persistent changes to texture, shader, color
mask, shade mode and transforms. Retain query flags and stencil draws
even though the game discards the returned sample count. The debug
axis code requests two lines with only one pair of endpoints. The
second is degenerate to avoid reading unrelated stack contents.

## Return from Darkness lighting and model preparation (2026-12-19)

Port character and prop submission from `src/model/lighting.cpp`
and `src/model/render_actor.cpp` in tenchu-3-decomp f01592ee. Keep
the camera-dependent distance and detail changes, nearest-light
selection and the four-component ambient interpolation. Apply
channel blends before testing bounds, add wind even when paused,
and preserve the distinct visibility tests for shadows and meshes.
Use zero for uninitialized light fields. In particular the C++ local
shading structure leaves the first color W unwritten for actors. The
actor, pose and key-blend programs use its RGB components only.

## Return from Darkness character surface refinement (2026-12-19)

Adapt the shared desktop character surface and normal controls
(`crates/tenchu-pc/src/visuals/{refine,smooth}.rs`) to the two position
keys, texture coordinates, normals and palette weights read by
`src/model/shaders/{actor,pose,key_blend,camouflage,distant}.vsh` in
tenchu-3-decomp f01592ee. Keep the original vertex indices, open seams
and skin boundaries fixed. Match both positions and skinning across
UV splits. The optional subdivision uses both keys, including when the
mesh is submitted for shadows. The presentation cache checks the live
index and stream bytes before reuse. No replacement meshes are stored.

## Return from Darkness prop and equipment meshes (2026-12-19)

Port the two packed material layouts, mesh and texture bindings,
stage prop loading, instance slots and cache from `src/model/{legacy_mesh,
legacy_cache,legacy_slots,legacy_files,cache}.cpp` in tenchu-3-decomp
f01592ee. The legacy mesh cache uses a case-insensitive prefix match
for the requested filename. Copies borrow the vertex and index buffers
and retain their destination slot. Releasing the owner or forcing a
close has different behavior from releasing a copy. Read all payloads
from the disc and validate section sizes before uploading buffers.

## Return from Darkness items, equipment and prop rendering (2026-12-19)

Port `src/model/{legacy_draw,legacy_item}.cpp` in tenchu-3-decomp
f01592ee. Keep the separate vertex-color and normal formats, old
texture binding on missing material textures, mixed-case weapon
highlight check, second-stage detail texture and actor light update.
The direct item path initializes the unused two nearest-light indices
and untouched lighting fields to zero. The recovered routine leaves
those fields unwritten on its stack.

## Return from Darkness character rendering passes (2026-12-19)

Port the offline model passes and group submission from
`src/model/{detail,passes,occlusion}.cpp` in tenchu-3-decomp f01592ee.
Reuse the Rust palette, matrix math, nearest-light bank and indexed
draw capture. Preserve the first usable group in detail selection,
one-shot detail overrides, depth and color passes, material culling,
split position keys, screen projection, both stencil faces and the
partial state restore. The numeric shader keys belong to this
renderer. Xbox Live guest synchronization remains outside offline play.

## Return from Darkness character cloth and camouflage (2026-12-19)

Use `src/model/{cloth_draw,camouflage}.cpp` in tenchu-3-decomp
f01592ee for the two-sided clothing passes and the screen capture
applied across a pinned mesh. Preserve the first matching texture
within each group, normal reversal, joint offsets, pause behavior,
light radius and the previous vertex read for each slot. Project
only the opposite corners before interpolating in capture pixels.
The two views use different halves of the same capture.

## Return from Darkness stage cloth (2026-12-19)

Derive the stage file selection, shared texture ownership, culling,
wind response, lighting and draw order from `src/model/stage_cloth.cpp`
and `legacy_files.cpp` in tenchu-3-decomp f01592ee. Read the mesh and
texture payloads from the user's disc. Preserve the previous vertex
read at the start of the first mesh and the second visibility check
after motion. Submit the shaded vertices through the Rust renderer.

## Return from Darkness joint and projectile enchantments (2026-12-19)

Port the attached and moving lights, sparks, arc strips and dust
from `src/stage/{enchantment,enchant_burst,enchant_draw,enchant_motion}.cpp`,
`enchant_step.inl`, `cut_billboards.h` and `prop_draw.cpp` in
tenchu-3-decomp f01592ee. Preserve the wind vector's fourth component,
the stage 6 exit condition and the separate handling of split-screen
sparks and arcs. Share the strips with hadou while retaining the
different corner normalization order in each path.

## Return from Darkness sphere lights and scene controls (2026-12-19)

Use `src/stage/{sphere_glow,sphere_draw,cut_sphere}.cpp`,
`sphere_views.inl` and `sphere_draw.inl` in tenchu-3-decomp f01592ee
for the fixed and attached lights, wind cocoon, eye flare and
pulsating scene light. Preserve active area checks, the single
camera distance cutoff, base corner visibility and inverted slice
UVs. Reuse the hadou slice math, directional flares and color
conversion from the local Rust renderer.

## Return from Darkness hadou halo and arcs (2026-12-19)

Port the offline projectile effect from tenchu-3-decomp f01592ee
`src/stage/{hadou,hadou_draw,hadou_arcs}.cpp`, `hadou_shell.inl`,
`arc_segment.inl`, `arc_points.inl` and the orientation calculation
in `prop_draw.cpp`. Keep the center mutation on arc creation and
the final camera's slice positions on redraws. The timeout fade
uses the last attached center. Reuse the local RNG and packet
queue. Xbox Live effect recording remains outside the offline port.

## Return from Darkness hadou attacks and EM10 movement (2026-12-19)

Use `src/stage/{em10_actions,em10_hadou,em23_hadou,bs19_hadou}.cpp`
from tenchu-3-decomp f01592ee for the slide, rush and casting
states, steering, delayed launch, owner cancellation and impact
handling. Preserve pitch addition and yaw subtraction, double
timer increments on launch, and both release callbacks at timeout.
Dispatch model events, sounds and the attached particle tasks
through the remaining stage entry points.

## Return from Darkness breath action, guard blasts and EM11 (2026-12-19)

Port `src/stage/{fire_action,guard_blast,em11_shot}.cpp` in
tenchu-3-decomp f01592ee. Share attack body initialization,
timed expansion, terrain and collision handling with the other
projectiles. Preserve the last expanding step at distance 200
and EM11's mixed aim (target elevation with the shooter's XZ).
Start explosions, wind, sound and registration through the remaining
stage adapters. The item light reuses the Rust impact layers.

## Return from Darkness fire breath particles (2026-12-19)

Follow `src/stage/{fire_breath.cpp,breath_particles.inl,
fire_breath_draw.cpp}` and `include/fire_breath.h` in tenchu-3-decomp
f01592ee for the five-slot manager, joint 10 emission, fire and
smoke decay and texture selection. Both split-screen passes
use the first camera and effect queue. Alternate draws emit
the existing particles without consuming random values.

## Return from Darkness gunshot bodies and execution shots (2026-12-19)

Port launch, tracking, swept contact, terrain response and late
removal from `src/stage/{em08_shot,em25_shot,bs04_shot,gunshot}.cpp`
and the corresponding attack setup in `fire_action.cpp` in
tenchu-3-decomp f01592ee. Reuse held target damage, gun impacts
and the enemy health queue. Keep the joint discharge's fourth
direction component at zero. The recovered aimed path initializes
only XYZ, leaving a stack value that also copies to position W.
The two horizontal coordinates and height match without this
normalization. Stage callbacks still attach sounds and effects.

## Return from Darkness optional bamboo gun grants (2026-12-19)

Use the hero equipment menus and master rewards (item 26), and
`src/stage/ranged_actions.cpp` in tenchu-3-decomp f01592ee, to
restrict optional bamboo gun grants to Tesshu. Forced use with either
ninja stays on frame zero of motion 219, action 90. Check the active
hero for live edits and each chosen hero for challenge equipment and
randomized pickups. Keep original item IDs across the filtered menus.

## Return from Darkness modern gunfire (2026-12-19)

Reuse the PC gunfire envelopes, geometry and muzzle lighting for
RFD shots. Take origins and directions from the original discharge
tasks and spark endpoints from the live muzzle and impact trails.
Tag the original effects in both queues so the renderer can select
the Xbox output on the same tick. Preserve the game RNG and clocks.

## Return from Darkness gun impacts (2026-12-19)

Ported `src/stage/gun_hit.cpp`, `gun_hit_draw.cpp` and the shared
`impact_smoke.inl`, `impact_sparks.inl` and `impact_quad.inl` at
f01592ee. Reuse item smoke, spark trails and cloud submission. Keep
the gun's light on first spark, projection at the world origin for
lines, tile stride of 32.5 and additive flash blending.

## Return from Darkness gunfire (2026-12-19)

Ported `src/stage/gun_effect.cpp`, `gun_particles.cpp` and
`gun_effect_draw.cpp` with their flash, smoke and trail includes
at f01592ee. Use joint 5 or the supplied direction, model-specific
offsets, separate fire, smoke, trail and spark tasks, timed Nak
discharges at both rates, McGun joint offset, late stop and redraw
paths. Share the centered cloud renderer with item impacts while
keeping their distinct projection and texture coordinates.

## Return from Darkness PL20 versus throw (2026-12-19)

Ported `src/stage/duel_grab.cpp` at f01592ee. Preserve both
increments after a target release, the two anchor releases in the
exit path, landing damage before shared pose alignment and immediate
dispatch of knockdown or hit reactions. Reuse the carried position,
launch and landing helpers from Rikimaru's throw.

## Return from Darkness Rikimaru carry and throw (2026-12-19)

Ported `src/stage/rikimaru_grab.cpp` and `thrown_actor.cpp` at
f01592ee. Read the three event tracks at 0x4cdb90, 0x4cdbd8 and
0x4a3fe8 from the user's XBE per `config/symbols.txt`. Preserve
the initial turn, grab timer, carried movement, forced flight,
shared clip alignment on landing and subsequent recovery. Share
the lift and release logic with dragging and the nonplayer health
display with the other throws.

## Return from Darkness Tesshu and enemy throws (2026-12-19)

Ported `src/stage/tesshu_grab.cpp` and `enemy_grab.cpp` at f01592ee,
including the standard enemy's frame 18, 38 and 42 fallthrough and
the immediate hit reaction at the end of Tesshu's held animation.
Read both Tesshu event tracks from the user's executable at 0x4d3d38
and 0x4d3d80 per `config/symbols.txt`. Keep the existing Slam vibration
source, damage adjustments and landing branches.

## Return from Darkness Ayame and BS22 throws (2026-12-19)

Ported the paired actions from `src/stage/ayame_grab.cpp`,
`ayame_held.inl` and `bs22_grab.cpp` at f01592ee. Read the event
tracks at 0x4d21d0 and 0x4727d0 from the supplied XBE using
`config/symbols.txt`. Preserve the two conversions of the 50 Hz
knockdown timer, shared animation selection, release paths,
weapon-dependent BS22 fallback and differing camera and damage frames.

## Return from Darkness dragging fallen bodies (2026-12-19)

Ported `src/stage/drag_body.cpp` at f01592ee with the three event
tracks from the user's XBE, addresses 0x474868, 0x474880 and 0x4748bc
from `config/symbols.txt`. Preserve the separate phases, trigger latch,
hand joint and heading sources, signed stick adjustment on joint 20,
disabled interruption branches and return to the fallen roster.

## Return from Darkness standing grabs and drag selection (2026-12-19)

Ported `src/stage/grab.cpp`, `grab_select.cpp` and the remaining
partner release checks in `grab_action.cpp` at f01592ee. Share the guard
reversal, sight, terrain and fallen roster code. Preserve the reversal
draw even for ineligible enemy models, the last passing body rather
than the nearest one for dragging, and the later camera write to the
last candidate even if it failed a subsequent check.

## Return from Darkness guard cancel and magic guard (2026-12-19)

Ported the flash, forty streaks, two waves and rotating guard rings
from `src/stage/guard_cancel.cpp`, `guard_cancel_draw.cpp` and
`magic_guard.cpp` at f01592ee. Keep the four updates of local light,
the unscaled fourth component of the attachment delta and submission
order in both views. Average spark positions by multiplication by the
rounded reciprocal as in `ApiVector4::operator/=`.

## Return from Darkness modern water contacts (2026-12-19)

Reuse the shared PC contact effects for RFD water entries and steps.
Mark the original packets in both effect queues so only the matching
sprays and ripples are hidden while the F1 replacement is active.
Use the height of the paired ring when a foot is underwater and keep the
two event streams independent. Ground marks use the shared projected
wet contact mesh. The Xbox effects still run on every logic tick.

## Return from Darkness water spray (2026-12-19)

Ported `src/stage/spray.cpp`, `spray_motion.cpp`, its inline motion
and `spray_draw.cpp` at f01592ee. Standing spray staggers droplets on
creation, while the other two kinds stagger on their first update.
Preserve the first droplet's lifetime as the retirement condition,
the stage-dependent height rules and the write to the regular spray's
input vector. Pass the three contact kinds to presentation separately.

## Return from Darkness surface ripples (2026-12-19)

Ported the ripple source, motion and draw routines in `src/stage/ripple_*`
at f01592ee. Keep the 50-tick joint emitter, delayed narrow ripples,
immediate wide ones, stage height adjustment and independent queues for
both views. The last narrow interval submits the same additive layer twice.
Expose successful starts to the presentation layer once per logic tick.

## Return from Darkness special contacts (2026-12-19)

Ported `src/stage/special_contact.cpp` and `item_resistance.cpp` at
f01592ee, including hooks, traps, blasts, barriers, flame hits, melee
effects and paired item actions. Test the actor's own armor flag on
an attachment contact. Preserve the contacts that bind a target,
stamp a serial or retire the item before immunity is tested.
Share the existing Rust blast bands and world item transitions.

## Return from Darkness combat damage dispatch (2026-12-19)

Ported f01592ee `src/stage/damage_dispatch.cpp` with its guard
and reaction calls inside the Rust collision handler. Keep the stage
nine exception, model 103 rear deflection, weapon multipliers, serial
check and behavior callbacks. Paired victims borrow the action table
and clips from the other fighter. Defeat stores the low byte of a
masked bit 8, which clears the reaction even if that bit was set.

## Return from Darkness damage reactions (2026-12-19)

Ported f01592ee `src/stage/actor_damage.cpp`, `damage_reaction.cpp`,
`player_damage.cpp`, `enemy_damage.cpp`, `guard_damage.cpp` and
`model_damage.cpp`. Preserve the player and NPC order of height and
knockback checks, paired attack sight and stage-five bounds, bosses'
guard limits, model 18's second damage application, and the distinct
armor reductions before consuming damage. F1 armor overrides the
player check while NPCs still use their own flags.

## Return from Darkness damage and kill credit (2026-12-19)

Ported `src/stage/damage_credit.cpp` at f01592ee and moved the F1
god mode check to the Rust damage roll. Read the source model slot
before classifying the contact, including for items and effects.
Difficulty multipliers precede stealth overrides. Kill credit can
follow ownership, while healing still tests the contact itself.
Reuse the existing stealth, gauge, scoring, clothing and HUD logic.

## Return from Darkness guard and parry recovery (2026-12-19)

Ported `src/stage/guard_action.cpp` at f01592ee. A deflection ends
the strike even outside the usual combat state. Block recovery adds
the slide twice, including on the tick returning to stance. The
defender’s model pitch and yaw place the magic shield. The broken
guard uses a separate linear deceleration and a 50/60 Hz delay.

## Return from Darkness guard decisions and deflections (2026-12-19)

Ported f01592ee `src/stage/guard.cpp` and the action and equipment
tests in `grabCanBeReversed` from `grab.cpp`. Preserve the behavior
callback between eligibility and the button check, the short guard
timer, the armor roll on a missed input and the distinct reactions to
a parry for grounded, airborne and model-specific attackers.

## Return from Darkness modern contact sparks (2026-12-19)

The F1 effect reuses the native contact simulation and spark lights.
The game supplies the world position of a blocked strike or an item
impact. Both ticks of each 60 Hz pair can emit within one 30 Hz
particle step. Neither view advances the effect while drawing.

## Return from Darkness projectile impact lights (2026-12-19)

Ported f01592ee `src/stage/item_light.cpp` and `item_light_draw.cpp`,
including `impact_smoke.inl`, `impact_sparks.inl`, `impact_quad.inl`
and `item_lines.inl`. The flash tests visibility at the camera origin.
Smoke transforms its mean a second time. The last ten fragment flags
are zero-filled allocation padding. The source reads line depth before
assigning it. Use zero as in the reference adapter. Publish original
projectile flashes and hand contact points for presentation.

## Return from Darkness equipment ribbons (2026-12-19)

Ported f01592ee `src/stage/attachment_ribbon.cpp`, `ribbon_draw.cpp`
and their history, sample and projection includes. Spline weights
follow `src/math/spline.cpp`. The view samples each reflective edge
one vertex behind, except for the first pair. Keep the special tint,
blend and width choices per weapon.

## Return from Darkness held weapons and hand attachments (2026-12-19)

Ported f01592ee `src/stage/attachment_model.cpp` and
`attachment_pair.cpp`, including their inline bodies and
`attachment_empty.inl`. The primary pass checks the requested frame.
The alternate pass checks the submitted frame. Hit sparks sample the
oldest blade trail point after the history cursor advances. The remote
callbacks retain the separate original phase and visibility rules.

## Return from Darkness melee attack segments (2026-12-19)

Ported f01592ee `src/stage/attack_segment.cpp` and its include plus
`attachment_transform.cpp`. Both hands and the twin weapon path use
the same ordered four-component bounds across current and previous
endpoints. Preserve joint reach, forced motion resets, alternate
bindings, and the default power applied even to a hand that did
not publish the segment.

## Return from Darkness arrow flight and impacts (2026-12-19)

Ported f01592ee `src/stage/arrow_flight.cpp` and `flying_model.cpp`.
Flight uses the disc preset endpoint for the stage sweep. Impacts
can stop on the terrain, lodge in a joint, or begin a fire burst.
The hit sound samples the start of the sweep, before the body is
repositioned. Embedded shafts keep the joint-relative transform
until the timeout or the fourth newer shaft.

## Return from Darkness arrow release (2026-12-19)

Ported f01592ee `src/stage/arrow_start.cpp` and `arrow_velocity.inl`.
Bow shots stay attached until a release flag is observed. Trap shots
can launch without a model. Targeted and free shots consume different
vertical random offsets. The fire arrow's initial yaw uses the original
matrix multiplication even at zero yaw.

## Return from Darkness weapon effect pool (2026-12-19)

Ported f01592ee `src/stage/weapon_effects.cpp`. The 36 model, collision and
trail profiles at 0x4fb480 come from the user disc. Rust owns starting,
reusing, ticking and retiring the 32 slots. Traversal checks the next
slot after each callback to see activations within the same tick.
The offset scan only called the unused resource check.

## Return from Darkness fire arrow flight effects (2026-12-19)

Ported f01592ee `src/stage/fire_effect.cpp`, `fire_sprites.cpp`,
`fire_sprite_draw.cpp` and their included bodies, plus `fire_trail.cpp`
and `fire_trail_draw.cpp`. The flame and smoke emitters follow the
arrow. The flash and trail use its initial position. The trail tests
life before initialization and its center uses the vector division
operator's reciprocal multiply.

## Return from Darkness metal weapon reflections (2026-12-19)

The F1 slider reuses the native renderer's sky gradient, surface
reflections and shadow visibility. It identifies the same submitted
attachment transforms and `weap01.dds` blade material as the weapon
blood display. The original preset uses no added reflection.

## Return from Darkness weapon attachments (2026-12-19)

Ported f01592ee `src/stage/attachment.cpp`. Weapon creation, pairing,
replacement, retirement and task allocation now use the Rust scheduler.
Reusing a blade keeps its trail storage and rotates an off-hand model
about Z. Creating a new off-hand blade rotates it about X and Y.
Small and paired models retire on a separate two-update schedule.

## Return from Darkness inventory action selection (2026-12-19)

Ported f01592ee `src/stage/item_callbacks.cpp`. Action 90 selects and
stores its replacement callback, then invokes it immediately. Rust uses
the item IDs in `engine/item_actions.def` for both inventory eligibility
and callback lookup. Revival is automatic and is excluded from the
manual selection. Invalid action slots return a diagnostic error.

## Return from Darkness equipment changes (2026-12-19)

Ported the remaining actions in f01592ee `src/stage/equipment_action.cpp`.
The player reads the eight sound tracks from the disc, binds the
matching animation and blend profiles, and charges health on the two
cursed weapons. The outgoing weapon determines which motion to play.
Three alternate character profiles also reset their command histories.

## Return from Darkness disguise, camouflage and fire scrolls (2026-12-19)

Ported f01592ee `src/stage/disguise.cpp`. The appearance tables
at 0x4cd318, 0x4d1468 and 0x4d3520 and Tesshu's sound track at
0x4d3ea0 come from the user disc. Stage 2 restricts Rikimaru's
disguise draw to one pair according to the current event. The motion
uses the animation model, while selection uses the base appearance.

## Return from Darkness food and potion actions (2026-12-19)

Ported f01592ee `src/stage/item_recovery.cpp`. Food restores health at
the bite. The four potions apply their effects and release the bottle
on separate frame checks. The existing health queue updates previously
displayed health, including the opposite-player rule and nonplayer healing.

## Return from Darkness throw, placement and charm actions (2026-12-19)

Ported f01592ee `src/stage/item_throw_action.cpp` and
`item_set_action.cpp`. The game overrides the initial grenade timing
for model 9. Wall throws keep their selected animation and side.
Ayame's prayer and charm at 0x4d2224 share a terminator on the disc.
The charm starts with the third command. The reader preserves the
frame 20 to frame 10 transition at that exact position.

## Return from Darkness ring, barrier and gun shot contacts (2026-12-19)

Ported f01592ee `src/stage/item_effect_contacts.cpp`. The rotating
ring visits one point each update and changes collision serials at the
outer radius and every twenty ticks after that. The barrier uses the
item contact counter and remains allocated for a short delay after
unregistering. The gun shot sweeps one final time even when the
height check schedules its removal.

## Return from Darkness bamboo gun, spread shots and hand throws (2026-12-19)

Ported f01592ee `src/stage/ranged_actions.cpp` and `item_release.cpp`.
Gun, hand throw and whistle events come from the three tracks at
0x4d3ec4, 0x4cf0ac and 0x4cf0dc on the user disc. The shot takes
its horizontal origin from the actor. The flash uses joint 4 on
all axes. Wall and ceiling releases return to the stored animation
and state with different blends.

## Return from Darkness bow, blowpipe and fire arrow aiming (2026-12-19)

Ported f01592ee `src/stage/aimed_shot.cpp`, `bow.cpp`,
`ready_shot.inl` and `low_shot.inl`. Both frame event tracks come
from the disc executable at the addresses in `config/symbols.txt`.
Regular projectiles and the new weapon actions share the hold and
low stance transitions. Bow restoration reads the equipped item
after the actor leaves action 84.

## Return from Darkness attack credit and hit direction (2026-12-19)

Ported f01592ee `src/stage/actor_hit.cpp`. The direction calculation
shares the existing melee bearing and retains the source even when
its owner supplies the position. Attack categories select different
owner slots and some have no attacker. The health queue receives
the previous health before an imposed reaction changes the action.

## Return from Darkness burning arrows (2026-12-19)

Ported f01592ee `src/stage/arrow_fire.cpp`, `arrow_fire_particles.cpp`,
`arrow_fire_particles.inl` and the card ordering in `cloud_quad.h`.
Smoke and flame share a joint-relative origin. Each layer has ten
independent slots with its own velocity, tile, fade and size changes.
The pause callbacks draw the current batches without consuming RNG.

## Return from Darkness dropped equipment (2026-12-19)

Ported f01592ee `src/stage/equipment_pickup.cpp` into the item
factory and the defeat action. Equipment retains the parent model
and follows joint 1 for contact. A changed action or missing owner
releases a reservation. Retiring a reserved weapon hides its model.

## Return from Darkness defeat and revival (2026-12-19)

Ported f01592ee `src/stage/defeat.cpp`, including the stealth branch,
fallen roster, post-drop delay, equipment selection, model fade and
death tracking. The fall, inventory, revival and detached joint paths
share their Rust implementations with other actions. Revival can
replace the action during a single update before tracking resumes.

## Return from Darkness lethal hits and death event playback (2026-12-19)

Ported f01592ee `src/stage/lethal_hit.cpp` and read the four command
tracks from the disc using `config/symbols.txt`. The frame reader accepts
the exact transition from footstep 253 to effect 235 in defeat48Events
at 0x4a3a7c. The effect stays pending in normal forward playback, as in
`src/stage/actor_events.cpp`. Enemy counters share the signed wraparound
of the fall path.

## Return from Darkness wall impacts and tumbling (2026-12-19)

Ported f01592ee `src/stage/wall_impact.cpp`. Tumble and impact commands
come from the player executable at 0x4cf1a0 and 0x4cf218. Wall contact
uses the offset heading, an angle strictly below 45 degrees and the
sign of the current pose's root Z before setting the joint anchors.
Floor contact still checks the roll input first.

## Return from Darkness prone, barrier and fire arrow reactions (2026-12-19)

Ported f01592ee `src/stage/prone_hit.cpp`, `arrow_fire_hit.cpp` and
`barrier_hit.cpp`. The prone sound track is read from disc at 0x4a3fd0.
Barrier knockback replaces the source with the victim for the launch
while retaining the original source for the first animation. Only the
ordinary barrier repeats the drop after continued contact.

## Return from Darkness launched, spinning and dropped hits (2026-12-19)

Ported f01592ee `src/stage/hit_launch.cpp` and `hit_landing.cpp`,
including the spin's rotated root offset, four-unit inset, delay before
floor contact and the early drop branch that resets the recovery frame
on the following tick. Normal launches apply the drift on contact and
spins defer it until the second drop ends.

## Return from Darkness standing and falling hit setup and flinches (2026-12-19)

Ported f01592ee `src/stage/hit_setup.cpp`, `flinch.cpp` and the rest of
`hit_animation.cpp`. Each clip applies timed effects before playback,
then health and noise, voice, hit effects, expression channels and the
attacker camera. Attacker feedback follows the active player slots and
vibration settings. Actor class, strike height and flags determine the
flinch and whether it can be interrupted.

## Return from Darkness lost items and defeat drops (2026-12-19)

Ported f01592ee `src/stage/item_loss.cpp` and `defeat_drops.cpp`.
Knockdown picks scored slots and the scheduled task consumes each code
when its delay expires. Defeat consumes items in code order. The second
money drop uses the first balance to choose the model. The turn ignores
the random sign but still consumes its draw.

## Return from Darkness caltrop groups (2026-12-19)

Ported offline creation, staggered release and contact state from
f01592ee `src/stage/caltrop_group.cpp`. The expected settled count
includes failed allocations. Once the parts settle they share a cylinder
with negative height. Removing parts resizes the cylinder without adding
another entry to the contact roster.

## Return from Darkness Ukemi recoveries (2026-12-19)

Ported the skill and action checks, normal recovery, roll and reverse
roll from f01592ee `src/stage/ukemi.cpp`. All nine character event
tracks are read from the disc executable using the addresses in
`config/symbols.txt`. A flinch needs the recent trigger input, while the
roll on landing accepts the held input. Speed is signed and decays before
the frame events.

## Return from Darkness heavy, rising and repeated hits (2026-12-19)

Ported f01592ee `src/stage/knockback.cpp`, `knockback_motion.cpp` and
`knockback_landing.cpp`. The rising hit converts the incoming angle to an
integer in radians. Repeated hits keep event control at the apex. Floor
contact, item loss and the animated drop have different orders for heavy,
front, rear and repeated hits.

## Return from Darkness knockdown and returning to combat (2026-12-19)

Ported f01592ee `src/stage/player_knockdown.cpp`, `enemy_knockdown.cpp`,
`get_up_events.cpp` and the unrestricted turn in `enemy_attention.cpp`.
The four recovery tracks come from the player disc's executable at
0x4a5814–0x4a585b. The mission-specific turn leaves final yaw unwrapped,
and enemies clear flame hits before testing whether they grant protection.

## Return from Darkness hooked actors and hit reactions (2026-12-19)

Ported f01592ee `src/stage/hook_hit.cpp`, knockback setup from
`knockback.cpp`, recovery timers from `grab_action.cpp`, alert recovery
from `get_up_events.cpp` and the flame counter, paired slowdown and
attacker camera from `hit_animation.cpp`. The pulled actor uses the
vector heading from `src/math/angles.cpp`. Only the initial vertical
speed uses the shorter 50 Hz duration. Landing begins a second drop
before the ordinary player or enemy knockdown.

## Return from Darkness aimed throw and hook actions (2026-12-19)

Ported f01592ee `src/stage/hook_action.cpp`, `hook_action.inl`,
`aimed_throw.cpp`, the ordinary projectile branch in `low_shot.inl`,
`projectile_actions.cpp` and remaining `item_use.cpp` helpers. Read the
seven animation and sound records at Xbox address 0x474920 and the
hook event script at 0x4cf07c from the supplied executable. View locks
and camera state priority follow `src/stage/player_camera.cpp` and
`src/camera/controller.cpp`. Preserve post-increment timers, animation
release frames, cancellation refunds, the immediate status poll and
queued melee inputs during hook recovery.

## Return from Darkness F1 custom audio (2026-12-19)

The Xbox frontend uses the shared sound library, pack reader, audio
loader and original preview mixer. The 66 music cue IDs follow
f01592ee `src/audio/names.cpp` and the script commands in
`src/stage/event_music.cpp`. The two entries for STM10 remain separately
configurable. Combat shortcuts follow `guard.cpp`, `guard_action.cpp`,
`clash_action.cpp` and `item_transform.cpp` in the same stage sources.
Effect IDs hash the PCM decoded from each resident and streamed bank
pair on the user’s disc. Substitutions use the existing Xbox channel
timing, gain and fades while the original packet queues keep advancing.

## Return from Darkness retrieving hook and iron spike (2026-12-19)

Ported f01592ee `src/stage/hook_launch.cpp`, `hook_launch.inl`,
`hook_return.cpp`, `hook_draw.cpp` and `hook_strip.h`. Preserve the
compounded 50 Hz launch speed, the signed component comparison for the
return duration and the distinction between the moving line and alternate
draw. Only the latter restarts the two horizontal waves in view zero.
The existing hook pickup search runs after drawing the outbound item.

## Return from Darkness spread attacks and motion trails (2026-12-19)

Ported f01592ee `src/stage/item_spread.cpp`, projectile transforms
from `item_projectile_draw.cpp` and `motion_trail.cpp`. The eight shots
read power relative to each item’s address, target alternate two-step
intervals and use an earlier ring field than single shots. Shared trap
and projectile trails retain eight samples, skip the first recording
and freeze the frame counter during pause. The adapter calls the existing
model, visibility and effect services.

## Return from Darkness item creation and hand release (2026-12-19)

Ported f01592ee `src/stage/item_spawn.cpp` using the existing
Rust slot manager, item setup, attachments and joint sampling. Keep
the old slot’s model position through initialization, distinguish the
revival mesh, preserve the rice color sequence, and link the pinwheel
blade to its parent. Both floor and held spawns initialize the shared
model through the same adapter.

## Return from Darkness throwing, aiming and gunfire (2026-12-19)

Ported f01592ee `src/stage/item_projectile.cpp`, `item_projectile.inl`,
`item_projectile_aim.cpp` and the trail setup in `item_trail.h`. Retain
the first sweep from the owner’s position, joint 20 targeting, the
blowpipe’s unnormalized range calculation, the two scale operations
and the different fall-through rules for blades and needles. The gun
keeps its direction on contact. A free dart copies the release step’s
unwritten fourth component to its position. The reference varied
between zero and one. Rust initializes this direction component to
zero. An isolated reference with that one initialization matched.

## Return from Darkness projectile impacts and landings (2026-12-19)

Ported f01592ee `src/stage/item_projectile_hit.cpp`. A floor contact
copies the body before raising the model. Needles orient after the sweep.
Blade bounce height is 12 at both rates. Magazines use the notice list
when they land. The impact flash precedes the update that changes the
item phase. Flight effects share names in `engine/flight.def`.

## Return from Darkness seeded missions and patrols (2026-12-19)

The F1/F7 editor and seed domains extend the existing native randomizer.
Use the user disc’s EN_SDATA.BIN and f01592ee `include/enemy_data.h`
for placement fields and patrol profile pairs. Verified against 99
entries, `src/stage/actor_types.cpp` and the bonus mission placements
in `enemy_placements.cpp`. Apply the optional rules at roster creation
and initial health setup in `enemy_roster.cpp`, `enemy_update.cpp`
and `player_load.cpp`. The RFD inventory and placement rules retain
authored keys, bundles, traps and the Tesshu caverns equipment scatter.
A suspended normal game keeps its own live state and campaign file.

## Return from Darkness stage pickups, bundles and scattered supplies (2026-12-19)

Ported f01592ee `src/stage/stage_items.cpp`, `stage_pickup.cpp`,
`stage_loadout.cpp` and `enemy_funds.cpp`. The packed list skips stages
10 through 28 in all but the first layout. The same slot holds both the
bundle contents and the ring index. Keep one placement per callback,
the stock and bag checks, the 50/60 Hz independent RNG order, and the
seven scatter coordinates. Model setup and registration still use the
shared callbacks. The stage tables are read through the adapter.

## Return from Darkness bomb flight, flash reactions and potions (2026-12-19)

Ported f01592ee `src/stage/item_bombs.cpp`, `item_bomb_*.inl` and
`item_potion.cpp`. Smoke and flash bombs have a special launch arc.
Grenades use the ordinary gravity step and project their shadow on launch.
A bouncing smoke bomb keeps separate collision and smoke radii. Flash
checks traverse the live actor table, including its empty and waiting
slots. The adapter retains fades, area updates and hit and exit callbacks.

## Return from Darkness explosives and pinwheel trigger (2026-12-19)

Ported f01592ee `src/stage/item_devices.cpp` and `item_explosion.cpp`.
Preserve the pressure and timed triggers, the pinwheel's exact reserved
flag comparison, area-dependent input consumption and joint or surface
attachment. Mines and boxes can start the second damage period on the
last expansion tick. Grenades decrement below zero before transitioning.
The effects adapter still submits the camera, wind, noise and audio calls.

## Return from Darkness device placement and blast range (2026-12-19)

Ported f01592ee `src/stage/item_place.cpp`, `item_place.inl` and
`item_placement.cpp`. Preserve the clearance probe beyond the intended
floor point, the comparison with the terrain and the fractional 50 Hz
trap threshold that integer refund ticks never reach. The blast bands
subtract the square of the inflated body radius before testing range.

## Return from Darkness flight and bounce actions (2026-12-19)

Ported f01592ee `src/stage/item_flight.cpp`, `item_flight.h`,
`item_flight.inl`, `item_release_y.inl`, `item_drop.cpp` and `item_bait.cpp`.
Retain the first sweep from the owner's model, floor precedence, the
overwritten aimed release speed, and the distinct bounce counters and
50 Hz adjustments. Dropped explosives branch on their own RNG draws
and use the original item definition callbacks on contact.

## Return from Darkness deflections and fuse timers (2026-12-19)

Ported f01592ee `src/stage/item_fuse.cpp`. Resolve item contact in
player order before consulting other bodies. A repeated source cannot
deflect the same throw twice in a row. Preserve the two independent
deflection draws, the grenade failure roll even on forced detonations,
and the gap between the 50 Hz smoke burst and its first stagger tick.

## Return from Darkness held items and model attachment (2026-12-19)

Ported the remaining f01592ee `src/stage/item_hold.cpp`,
`item_attachment.cpp` and `attached_items.inl`. Keep the model-specific
joints, per-item offsets and phases, separate parent and owner checks,
release heading draw and reverse traversal for pickup markers. Preserve
the distinctions between dropping, retiring and hiding an interrupted item.

## Return from Darkness pickup actions (2026-12-19)

Ported f01592ee `src/stage/pickup_action.cpp` and the corresponding
low-stance return, item attachment and removal paths from `aimed_throw.cpp`,
`item_hold.cpp` and `item_attachment.cpp`. Standing pickups check the
animation frame. Crouched pickups use two post-increment delays and
retire matching equipment across the stage. Preserve bait animation
fallthrough, player and NPC exit conditions and the conditional RNG draw.

## Return from Darkness item landing and retrieval (2026-12-19)

Ported f01592ee `src/stage/item_settle.cpp`, `item_settle.inl` and
`hook_pickup.cpp`. Preserve the one-probe limit across all special-floor
items each tick, key initialization, replacement and bait interruption.
The retrieving hook searches newest first, stops at the first rejected
inventory check, and prioritizes consumption over a simultaneous drop.

## Return from Darkness item shadows (2026-12-19)

Ported f01592ee `src/stage/item_shadow.cpp` and `item_shadow_draw.cpp`.
The stage trace searches for the nearest line hit. The terrain path
uses the first three cell vertices. Preserve the third-vertex less-than
comparison on both axes, the steepness cutoff, the combined rise applied
to each column and the shared list of 24 references. Off the grid, use
zero rise when the terrain query leaves all three vertices unwritten.

## Return from Darkness world item drawing (2026-12-19)

Ported f01592ee `src/stage/item_draw.cpp`. Attached items use their
owner's position. The first camera controls the height cutoff, while
horizontal range uses the nearer eye in split screen. Only range and
area change the cull flag. Keys continue to flash every 150 or 180
ticks, including when out of sight.

## Return from Darkness world item pickups (2026-12-19)

Ported f01592ee `src/stage/item_pickup.cpp`, `item_collect.cpp`, reservation
and discard from `item_settle.cpp` and funds from `enemy_init.cpp`. Keep
grapple exclusions, Tesshu's solo substitution, separate bait responses
and the guard reaction to the held object even for bundles. Collection
checks for -1 on a full bag, where the original add routine returns 0.
The same two bytes encode signed funds or an unsigned bundle quantity.

## Return from Darkness awareness symbols and sparks (2026-12-19)

Ported f01592ee `src/stage/alert_display.cpp`, `alert_symbol.cpp`
and `alert_sparks.cpp`. Preserve the language-dependent ignition and
respawn masks, first-spawn velocity multiplier, lifetime draws from the
game RNG and independent 30-tick shutdown. Sprite positions follow the
first viewport's vertical scale. The original passes switch between
translucent and additive blending.

## Return from Darkness player HUD (2026-12-19)

Ported f01592ee `src/stage/player_hud.cpp`. Preserve the priority-10
owner, frame and child callback order, alternate draws, local split-screen
offsets, Tesshu funds and the inventory exception for character 100.
Nearest enemy samples are consumed once per player. Outside detection
range the raw distance overwrites the preliminary cap while the last
symbol scale survives.

## Return from Darkness player health (2026-12-19)

Ported f01592ee `src/stage/player_gauge.cpp`, including the separate
damage trail and paused callbacks, one-point animated recovery, condition
colors and proximity digits. A negative animated health digit indexes
the end of the item atlas immediately before the first health digit in
DEFAULT.XBE. Use the disc layout even when the host linker orders these
tables differently.

## Return from Darkness text and pickup notices (2026-12-19)

Ported f01592ee `src/draw/debug_text.cpp`, `text.cpp` and
`src/stage/pickup_notice.cpp`. Read font advances (0x478a50 and
0x478b10), message rows (0x478bd0) and localized explosives labels
(file offsets 0x3fb2a8 through 0x3fb300) from the user's executable.
Pixel text rounds each advance separately. Fixed-point menus and
Japanese wide text retain fractional spacing until each draw. The
pickup timer shares the last inventory slot. The USA build initializes
release language to English. For the unused Japanese label path,
unwritten sprite fields are zeroed.

## Return from Darkness vibration settings (2026-12-19)

Source f01592ee `src/system/input.cpp`, `poll_input.cpp`, `controller.cpp`
and `frame_update.cpp` supply the request, poll and physical-port timing.
Keep the event category through polling, before equal motor levels can
merge. The controls menu uses `src/title/options_controls.cpp`. Stage
events come from `actor_events.cpp`, `hit_animation.cpp`, the grab and
throw routines, `ceiling_cling.cpp`, `fall_action.cpp`, `trapdoors.cpp`
and `alert_display.cpp`. Only the desktop motor output is scaled.

## Return from Darkness inventory selection (2026-12-19)

Ported f01592ee `src/stage/item_display.cpp`, `item_controls.cpp`,
`item_cursor.cpp` and `item_cursor.inl`. The cursor moves before the
selection task. During a slide the Black button gets a separate delay
while direction repeats remain active. The highlight retains the Xbox
projection write, integer conversion before halving Y, and different
rotation steps for the two timing modes.

## Return from Darkness inventory icons (2026-12-19)

Ported f01592ee `src/stage/item_icons.cpp` and `item_tiles.cpp`. The
live inventory wraps the seven visible icons around the bag and shrinks
the selected item before consumption. Recorded icons arrive in display
order. Extra pickup flashes retain the accumulated sprite offsets when
several pickups blink at once. The item atlas and versus substitutions
come from the user's disc.

## Return from Darkness health bars, funds and digits (2026-12-19)

Ported f01592ee `src/stage/health_bars.cpp`, `health_digits.cpp` and
`health_hud.cpp`. The newest five eligible bars take priority, with
older live entries retained in order. Redraws may share an entry across
players and raise its previous value after healing, but leave the loss
delay, pulse intensity and duration alone. The user's XBE supplies item
tiles at 0x4f2c68, adjacent digit tables at 0x4f3088 and 0x4f3128 and
versus substitutions at 0x4f3280.

## Return from Darkness item lifetime (2026-12-19)

Ported f01592ee `src/stage/item_lifetime.cpp` and shadow initialization
from `item_shadow.cpp`. A world item runs its current action and the
resulting post-action before checking the fall map. Cleanup handles
ordinary and noticeable registration separately, including the unusual
mask that preserves just the notice bit. Compound items clear the
indexed part. A later update releases the model and recycles the slot.

## Return from Darkness world item management (2026-12-19)

Ported the local manager in f01592ee `src/stage/item_manager.cpp`,
`item_pool.cpp` and `item_sound.cpp`. The active list is walked
oldest first. At 60 slots the manager marks one eligible item for
retirement, even when there are no free slots for the current request.
A release preserves the link used to resume traversal. The 16-entry
ring clears the displaced item's tracked bit. Sound cooldowns start
after the sound callback and use integer scaling at 50 Hz.

## Return from Darkness item discovery, actions and locks (2026-12-19)

Ported f01592ee `src/stage/item_notice.cpp`, the remainder of
`enemy_notice.cpp`, `item_dispatch.cpp`, `item_actions.cpp`,
`item_boxes.cpp` and `triggers.cpp`. As for fallen actors, removing
a noticeable item scans the full array and shifts without clearing
the last slot. Item visibility also records squared distances for
nearby objects outside the guard's field of view.

The loadout now holds a stage rule number. The user's executable supplies
the stage 2 and 3 key boxes at 0x4b8324 and 0x4b8990. A key opens only
the first matching locked door. Its icon shrinks before the inventory
changes. The powder box uses the player's current ground map instead of
the cached area. The action adapter still invokes equipment, sound and
animation callbacks before counting a successful use.

## Return from Darkness corpse discovery (2026-12-19)

Ported the fallen search in f01592ee `src/stage/enemy_notice.cpp`
and the angular test in `src/stage/item_notice.cpp`. The guard stores
one bit per actor index modulo 32 and remembers incompatible bodies
before the height and facing checks. The optional F1 rule follows
Tenchu 2's strict corpse visibility setting, with an additional RFD
terrain and object trace from head joint 9 to body joint 1. It has
its own projection scratch and leaves the original trace index alone.

## Return from Darkness falls and health displays (2026-12-19)

Ported f01592ee `src/stage/actor_fall.cpp` and `health_queue.cpp`.
Stage 7 supplies the only actor response callback. Pit defeat requires
a drop strictly greater than 800 units from detachment. Player gauges
retain the last displayed value and enemies enter the ten-slot damage
queue. The queue checks capacity before looking for duplicates and
playback uses only the low four flag bits.

## Return from Darkness fall zones and trapdoors (2026-12-19)

Ported f01592ee `src/stage/fall_zones.cpp` and `trapdoors.cpp`.
The user's XBE supplies gear boxes at 0x4bde0c, door file IDs at
0x4bdf08, model placements at 0x4bdf48 and indexed trigger boxes at
0x4be0c8, as identified in `config/symbols.txt`. The castle uses the
static floor lookup even for an actor. Only player triggers shake
the lid. The first downward step also disables the collision group,
and the final fade frame still draws before the trigger clears.

## Return from Darkness standing and patrol input (2026-12-19)

Ported f01592ee `src/stage/standby.cpp`, `guard_input.cpp` and
`civilian_input.cpp`. A standing turn can preempt the blend check,
and the two feet roll separate ripple timers. Patrol and alert stances
reverse the Black button's walk/run selection. The directional dodge
now enters the same standing input path starting at frame 23.

## Return from Darkness item aim and revival charm (2026-12-19)

Ported f01592ee `src/stage/item_aim.cpp` trajectory, heading, turn,
power and pulse calculations, `item_revival.cpp`, `item_flight.h`
and `item_arc_step.inl`. Camera throws start from the eye while a
locked pinwheel probes from the target. A clear step takes the
displacement's fourth component from `src/math/vector.cpp` addPosition.
The revival charm keeps its own contact timer and can still bounce
after the player starts waiting. The shared phase reset and retirement
rules come from `src/stage/item_lifetime.cpp`.

## Return from Darkness world item movement (2026-12-19)

Ported f01592ee `src/stage/item_move.cpp`, `item_edge.inl` and the
floor check from `item_aim.cpp`. Direct stage hits and the ordered list
of nearby faces have different ceiling responses. The X and Z sweeps
disagree on how to classify a corner. The 16-bit flag operation leaves
the two high special-surface bits alone. A floor contact clears the
special wall bit at the end of the step.

## Return from Darkness player revival (2026-12-19)

Ported the remaining action phases from f01592ee
`src/stage/revival_action.cpp` and the character restrictions in
`src/stage/item_pickup.cpp`. The player spends a charm before starting
the action. Its consumed flag starts a separate three-second wait, with
the original post-decrement test, before the destination search.
The hit category and attacker type determine which search to use.

## Return from Darkness revival destinations (2026-12-19)

Ported f01592ee `src/stage/revival_search.cpp` and
`src/stage/revival_point.cpp`. A search tries six headings near an
attacker or eight around the fallen player. The two paths count a
successful attempt differently. Each candidate goes through both stage
and terrain clearance tests, then the two diagonal obstruction checks.

## Return from Darkness grapple travel (2026-12-19)

Ported f01592ee `src/stage/grapple_pull.cpp`, using the animation
offset in `src/model/sample.cpp` and the displacement rules from
`src/stage/actor_attack.cpp`. The initial pitch uses the direction
before the model shifts by 94 units. Stage 4 skips the later forward offset.
The camera catch-up phase already moves the actor. A blocked pull can
increment its counter twice or expire it immediately on a large turn.
Arrival probes the floor before trying the joint-4 ledge reach.

## Return from Darkness grapple action (2026-12-19)

Ported f01592ee `src/stage/grapple_action.cpp` with `item_use.cpp`
and `aim_turn.cpp`. The four grapple events come from the user's
disc at 0x4cf16c per `config/symbols.txt`. The throw checks the integer
animation frame after dispatching events. The upward test uses the
normalized view direction and the reticle initially displays an invalid
target on the transition into aim.

The reference assigns only XYZ of the launch point. Recompiling after
moving the traces changed the unwritten W in the hook's collision
position, displacement and launch position. Rust uses zero. The 7,120
tick comparison differed only on those three components and matched
in full with the reference launch W initialized to zero.

## Return from Darkness grapple flight and cable (2026-12-19)

Ported f01592ee `src/stage/{grapple,grapple_draw,grapple_curve}.cpp`,
the strip layout from `src/stage/hook_strip.h`, vertex packing from
`src/draw/trail.cpp` and item scheduling and retirement in
`src/stage/item_lifetime.cpp`. The head uses the sagged position and
the straight displacement for pitch. Settling still draws one last
curved cable on the tick that schedules a taut cable. The taut strip
queues the final full step before replacing the point with the endpoint.
The loose strip counts only its last write. Both views receive the same
path and advance the wave phase once between them.

## Return from Darkness grapple targeting (2026-12-19)

Ported f01592ee `src/stage/grapple_target.cpp`. The reticle and the
launch have different origins but both measure range from joint 9.
The terrain test shortens the stage segment and backs up one cell on
diagonals only. Direct hits take priority over projected hits within
30 units. An in-range face with bit 8 changes the target and vetoes
attachment. The Rust terrain step uses zero for the unwritten fourth
component, matching the captured target records.

## Return from Darkness hanging and climbing (2026-12-19)

Ported f01592ee `src/stage/ledge_action.cpp`, `ledge_align.cpp` and
`ledge.cpp::turnAlongLedge`. The grab and climb event arrays come from
the user's executable at 0x4cf248 and 0x4cd9fc, three records each
per `config/symbols.txt`. The action keeps the release delay, heading
adjustments, diagonal transitions and late trigger cancel in phase order.
Dropping still runs the character's action 28 after the ledge update.

## Return from Darkness ledge selection (2026-12-19)

Ported f01592ee `src/stage/ledge.cpp` (tryGrabLedge), `ledge_faces.cpp`,
`ledge_clearance.cpp`, `ledge_terrain.cpp`, `ledge_axis.cpp` and
`ledge_axis.inl`. The face list can supply an alternate after a blocked
direct hit. Triangle approach uses ordered bounds tests and interpolated
heights. Terrain uses signed component order and retains the first
scan's final position. Both paths check clearance from joint 10. The
successful wall path clears its own wall flag before entering action 26.

## Return from Darkness ledge traversal (2026-12-19)

Ported f01592ee `src/stage/ledge_move.cpp` and the height offset in
`src/stage/ledge.cpp`. The slide uses headingXZ from `src/math/angles.cpp`.
Nearby upward normals reuse the last angular difference, even when the
current sweep did not set it. Preserving this value across sweeps matched
the unmodified reference. A forbidden face stops movement and writes
the side direction. Two lateral wall traces set the next corner heading.

## Return from Darkness wall response and fast steps (2026-12-19)

Ported f01592ee `src/stage/{actor_walls,actor_steps,terrain_walls}.cpp`,
`actor_steps.inl`, `actor_wall_push.h` and the remaining clipActorStep
routine in `wall_probes.cpp`. Ground sweeps test the corrected endpoint
only for travel of at least four units. The upper air sweep can qualify
by endpoint distance and then correct by line distance. The lower sweep
counts projected normals twice. Fast terrain motion visits the larger
component first, starting with Z on ties. The warp probe restores the
actor's position and motion after computing the displacement.

## Return from Darkness careful steps and ceiling traversal (2026-12-19)

Ported f01592ee `src/stage/actor_footing.cpp` and the extrema rules in
`src/stage/actor_wall_push.h`. Careful movement starts the wall sweep
with the terrain-adjusted movement. On a ceiling, terrain contributes
to a separate correction and only opposing Z pushes set the opposing
walls flag. Both paths check support per axis. The ceiling path uses
the clipped destination for its final height probe.

## Return from Darkness vertical movement and ledge grip (2026-12-19)

Ported f01592ee `src/stage/{actor_vertical,ledge_grip}.cpp`, including
hover height, ceiling skill and trigger checks, grapple recovery, the
two stages of ceiling recoil, ledge clearance and the reach before a
grab. Falling off the ceiling also updates the material shared by the
actor ground checks.

The reference can read an unwritten local face on a normal-only hover
contact. Rust requires a direct hit to obtain a platform height. In a
mixed diagnostic, unrelated stack bytes also replaced the missing-cell
material. The comparison used an empty local hover result and a shared
material initialized to zero, leaving the contact algorithms intact.

## Return from Darkness ground and landing (2026-12-19)

Ported f01592ee `src/stage/actor_ground.cpp` using the Rust THIT contact
and BOH strict sweeps. A platform can win a height comparison while the
terrain point still replaces the landing coordinates. Airborne landings
use the stored face for bit 0x400000 and the new hit for the surface.
A sliding landing can stop vertical movement without setting ActorLanded.
Tracing the reference showed follow, climb and landing read the same
temporary byte when a terrain cell is missing. The Rust terrain keeps
the last material from these actor checks until the maps are cleared.

## Return from Darkness paired movement and slope forces (2026-12-19)

Ported f01592ee `src/stage/actor_pair_motion.cpp`,
`src/stage/terrain_walls.cpp` (pushFromTerrain), `include/actor_walls.h`
and the corresponding operations in `src/math/{products,vector,distance}.cpp`.
The first sweep applies the moving model's wall and slope corrections to
both actors. The second sweep tests their combined cylinder at the
midpoint. A pinch restores the partner's position, clears the camera
modes and breaks the pair. The reference only assigns the temporary
point's fourth component when both X and Z change. Rust initializes
that component to zero on the other paths.

## Return from Darkness actor movement (2026-12-19)

Ported f01592ee `src/stage/actor_movement.cpp`. A pair separates if
either action has changed or the models differ by more than 60 in Y.
The unpaired step scales movement, incorporates anchor travel and uses
the same forward offset as contact resolution. Carry is consumed on a
reversal. A smaller movement with the same sign can keep the prior
carry. The wall-follow path now uses the Rust cover probes directly.
One Rust update runs the horizontal step, resolves vertical support
and restores the position vectors' fourth components, in that order.
A failed grapple reach restores the saved collision origin before
the ceiling drop.

## Return from Darkness actor bounds and contact response (2026-12-19)

Ported f01592ee `src/stage/actor_position.cpp`, `actor_contact.cpp`
and `contact_push.inl` using the vector operations in `src/math/vector.cpp`,
`angles.cpp` and `distance.cpp`. The cylinder follows the active joint
anchors, with separate rules for the four appearances tracking joint ten.
Players test the other player first. Guards can adjust their movement
several times. Yielding ignores the forward offset of the previous
position. Resistance includes it and drops the separating force when
the computed strength exceeds two.

## Return from Darkness player task (2026-12-19)

Ported f01592ee `src/stage/player_frame.cpp`, the update and redraw
routines in `passage.cpp`, and `revival_player.cpp`. The player keeps the
current update path for the entire tick even if an action replaces its
callback. Normal movement copies three components into the previous
position, and ungrounded motion takes W from the displacement as in
`src/math/matrix.cpp` and `vector.cpp`. The stage is updated by player
one after body placement. Damage, animation, terrain, stage
and checkpoint callbacks still use the shared engine interface.

## Return from Darkness player controls and recovery (2026-12-19)

Ported the pad reads from f01592ee `src/stage/player_frame.cpp`,
`player_pad.inl` and `passage.cpp`, the timers and command dispatch in
`enemy_input.cpp`, and equipment drain in `equipment_action.cpp`.
Manual camera latching precedes the item/trigger mask. A camera cut
retains the old basis until the stick turns more than 45 degrees or
its speed reaches zero. Passage input follows the camera yaw directly.
Repeated B presses reset the cooldown without reopening the window.
The playback adapter retains the original frame counters. The Xbox
Live service remains offline.

## Return from Darkness input sequences (2026-12-19)

Ported f01592ee `src/stage/actor_commands.cpp`, `command_actions.cpp`,
`player_input.cpp`, the input history initialization in `enemy_init.cpp`
and queued attacks 58 and 59 in `item_use.cpp`. Compared the three command
tables and their button and stick sequences in `command_patterns.cpp`
with the Xbox disc using `config/symbols.txt`. The Rust reader stops each
group at the first null entry. Digital commands include the newest tick
and read controller zero. Stick commands begin one tick earlier and can
use either a prior heading or the camera and body as their reference.
The camera uses `src/math/angles.cpp` headingXZ, with direct yaw for
vertical views. The load and equipment tasks retain table identities.

## Return from Darkness crawlspaces (2026-12-19)

Ported the passage action and its guard search, sound and exit routines
from f01592ee `src/stage/passage.cpp` using the layout in `include/stage.h`.
A guard spotting the entry diverts the player into a four-blast sequence.
The search keeps the last eligible guard within range. The damage roll
comes after spawning the explosion and setting the delay. The passage
player update and redraw are covered by the player task port.

## Return from Darkness revolving walls and paired starts (2026-12-19)

Ported the wall task in f01592ee `src/stage/revolving_walls.cpp` and
the relocation and spawn routines in `src/stage/position.cpp`. Used
`include/stage_scenery.h`, `src/math/rotation.cpp` and `transform.cpp`
for the task layout and pivot calculation. A zero-angle turn still
translates the player and both animation anchors. The wall waits for
the blend signal, holds for 30 ticks and rotates for 60 before waiting
for the camera. Confirmed ten sets of zone, camera and model records
and five pairs of starts against the disc using `config/symbols.txt`.
The model, camera and sound callbacks still use the reference engine.

## Return from Darkness cover controls (2026-12-19)

Ported f01592ee `src/stage/wall_action.cpp` and `wall_views.cpp`.
Verified the three view records and 22 events from six tracks against
the Xbox disc via `config/symbols.txt`. The action uses the Rust cloth
simulation and shared RNG. Turning the camera can change which side
receives a movement or item animation. Releasing the trigger during
the animal call can skip the alert. Lowering the cloth while staying
on the wall and leaving cover have separate animation paths.

The 104 cover setups matched across 17,040 ticks, including the direct
state fixtures for both peek directions, camouflage on both characters
and interrupted calls. Stage 7 exercise covered all ten entry zones at
both rates. Five zones reached the turn from the fixture positions.
The others interrupted entry with a fall and were also checked starting
from the signal that the entry blend had finished. The revolving props
still used the reference task during this comparison.

## Return from Darkness wall contact (2026-12-19)

Ported the terrain and face probes in f01592ee
`src/stage/wall_probes.cpp`, wall entry in `wall_cling.cpp` and lateral
motion in `wall_follow.cpp`. The warp action calls the Rust wall
resolvers through `clipActorStep`. The initial head check
can hit a projected face. Shoulder checks require direct hits or a
steep terrain diagonal. The terrain search uses the contact plane but
always projects from corner zero. The trailing side can extend a wall
across a gap when the leading side is still supported.

Compared 9,216 setups on two stages, including 380 successful entries.
The probe results, successful contact coordinates, normals, flags,
distances and motion fields matched. Followed with 68 grab attempts
and 36 direct wall action setups at both rates. Seven longer runs
differed after damage reused the wall fields for an attacker pointer
and landing callback. Recording the actor slot and callback identity
gave matching samples and frame hashes across all 17,040 updates.

## Return from Darkness passage alignment (2026-12-19)

Ported f01592ee `src/stage/bounds.cpp`, `box_queries.cpp` and
`wall_alignment.cpp`. Read the 52 passage boxes via the same disc
bounds decoder as the event triggers. Checked all six coordinates per
box using `config/symbols.txt` and `include/stage0_regions.h` for the
overlapping region and wind tables. The stage 3 callback uses the
player's map position. The other stages use the current area.
Turning away during alignment leaves the timer intact.

Compared the center, return code, heading, route correction and wall
fields in 10,368 setups with both tick rates on two resident stages.
These include boundary coordinates, layouts, mission flags, leaving
the box, and facing outside the allowed angle. 2,723 reached alignment.
All fields matched, as did the separate wall and movement fixtures.

## Return from Darkness crouching and directional actions (2026-12-19)

Ported f01592ee `src/stage/crouch.cpp`, `directional_dodge.cpp`,
`directional_input.cpp`, `backward.cpp` and the crouch use of
`wantsAnimalCall` in `wall_views.cpp`. The flip and turn reuse the
Rust forward offset code from `motion_offset.cpp`. Verified the four
crouch tracks (22 events) and both pairs of turn tables (16 entries)
using `config/symbols.txt` and the user's executable. Actor scratch
space overlays the turn table addresses with wall alignment fields.
Rust stores the Xbox addresses there and selects the data by stance.

Compared 112 setups across both tick rates. Four guard runs differed
in the low half of a relocated address. Recording the Xbox addresses
for those tables in the reference gave matching fields and frame
hashes across all 14,336 ticks. Guards can resume AI immediately.
The 96 movement cases, five encounters, 14 stage traces and 61,981
frame packet comparisons also matched.

## Return from Darkness optional walking (2026-12-19)

Used the existing F1 walking controls with the Xbox input quantization
from f01592ee `src/system/poll_input.cpp` and free movement from
`src/stage/player_motion.cpp`. The configurable threshold and Left thumb
modifier are native extensions. Only free movement sees the override.
The live Ayame mission test switches gaits with the stick packet still
at speed 2 and checks reset with Retro enabled. All 17,040 movement
updates still matched with the option disabled.

## Return from Darkness player movement (2026-12-19)

Ported f01592ee `src/stage/player_motion.cpp`, `player_idle.inl` and
`resetActionState` in `revival_action.cpp` with the action availability
test from `item_use.cpp` and grab grace from `enemy_input.cpp`.
Checked 54 events in eight tracks using the character and animation
structures and `config/symbols.txt` against the Xbox executable. The
walk to run transition is immediate. Returning to a walk can take
seven ticks. The first displacement of an evasion is on the setup
tick. Idle and moving characters give simultaneous inputs different
priorities. Rust also handles blocking, dashes, model 43 input, the
versus idle and reset for non-player actors. Grabs, item use, attacks,
camera state and wall contact still involve the adapter.

Matched 17,040 updates in 96 isolated movement cases at both timing
rates with all three protagonists. The checks include forced actions,
the long idle animation, changing speeds and directions, locking on,
evading and dash interruption. Also matched all jump cases, guard and
mission traces and 61,981 updates of the draw packet checks. The
short idle was exercised on the protagonists. Versus characters with
unique grab or weapon handling need separate coverage.

## Return from Darkness jumps and steering (2026-12-19)

Ported f01592ee `src/stage/actor_jump.cpp`, `jump_action.cpp`,
`wall_jump.cpp` and the dual button skill check in `player_motion.cpp`.
Checked both active profile tables, the unused copy before Tesshu's
definition and 46 animation event entries against the Xbox disc using
`config/symbols.txt`. Rust reads the profiles and scripts from the
user's executable. The standing jump suppresses forward drift through
a double jump. A rebound always adds a second movement component.
Jumps out of cover keep their initial heading through camera changes.
Frame effects, stealth and prone attack attempts, and returning to
cover still use callbacks.

Matched 11,520 updates in 72 isolated cases at both timing rates with
the three protagonists and a guard. These include forced actions and
cover both steering modes, enemy side jumps, rebounds and the four
directions out of cover. Also matched the fall, wall kick, guard
encounter, mission scene and draw packet comparisons.

## Return from Darkness airborne strikes and landings (2026-12-19)

Ported f01592ee `src/stage/fall_action.cpp` and `air_attack.cpp`
using the shared action, animation, collision and hit code. Verified
the 34 entries in the six landing and strike scripts against the
user's disc and `config/symbols.txt`. The model height determines
the landing sound and effect. The contact height and left trigger
determine the hard landing. The attack checks the weapon, appearance
and active damage window on impact so short jumps can still hit.
Vibration, noise, camera shake, aura changes and some frame callbacks
still use the adapter.

Matched all 4,620 updates in 28 cases with hard landings, rolls,
delays and attack transitions, all 4,200 wall kick updates and the
guard and scene traces. The disc tests cover the three protagonists
and guard falls. Special enemy attack lists remain to be exercised.

## Return from Darkness drops and clearance (2026-12-19)

Ported f01592ee `src/stage/fall_motion.cpp`, `fall_step.inl`,
`actor_offset.cpp` and the ground probes, grapple reach and ceiling
correction in `grapple_ground.cpp`. Used the original contact modes
from `src/collision`. Both upward and downward sweeps start at joint
one. The line probe keeps the shared triangle index unchanged.
The overhead sweep on a delayed fall considers the extra contacts
before movement starts. The wall kick uses the same ceiling check
as a grapple.

Compared 288 setups with changes in height, reach, timing and stick
direction. Also matched the 4,620 fall updates, 4,200 wall kick
updates and the guard encounter and mission scene traces.

## Return from Darkness wall kick (2026-12-19)

Ported f01592ee `src/stage/wall_kick.cpp` using `actor_fall.h`,
`character.h`, `stage.h`, `src/math/orientation.cpp`, `products.cpp`
and `matrix.cpp`. Verified all four event records against the disc at
0x4cd9b4. The kick keeps a valid joint direction or reconstructs it
after clipping the pitch against sine values. Movement uses the old
speed, even for the step beyond the cap. Rust applies the strike,
slide and release at the original phases. Ceiling correction, sounds,
camera shake and dust still cross the adapter.

Compared 4,200 updates in 30 cases at 50 and 60 Hz, including rejected
inputs, launch, impact, slide and recovery. Only Rikimaru and Ayame
normally have the skill. Forcing it on Tesshu held animation 73 at
frame zero in both builds. The targeting, encounter and mission scene
comparisons matched.

## Return from Darkness combat targeting (2026-12-19)

Ported the roster scans and turn rules in f01592ee
`src/stage/aim_turn.cpp`, `attack_target.cpp`, `get_up_target.cpp`,
`lock_target.cpp` and `fall_attack.cpp`. Used `actor_hit.cpp`,
`actor_attack.cpp`, `src/math/angles.cpp` and `include/stage.h`
for the collision and model headings, attack turns and field layout.
Lock-on prefers a front target and retains it at extra range.
The first nearby prone actor decides the result. Recovery can lose a
match to a later, farther candidate. The camera and attack turns retain
their distinct handling of the final partial step. The adapter still
hands off to stealth preparation and the wall kick action.

Compared 288 target arrangements over three heroes and two timing
modes, including contact, stick, attack and aim turns. Also compared
the existing guard encounters and mission scenes.

## Return from Darkness appearances and props (2026-12-19)

Ported the model setup, channel binding and cleanup from f01592ee
`src/model/actor.cpp`, `bindings.cpp`, `legacy.cpp` and
`legacy_setup.inl` using `include/lighting.h`, `model_motion.h`,
`model_channel.h` and `model.h`. Rust allocates one joint for an
older prop and 34 records for a 31-joint actor. Only the first load
resets the actor pose. A disguise keeps the motion running and takes
its bounds from the parts array. Channels are detected on the
instance and bound against the original model. Mesh cache access,
attachment copies and device resources still use the adapter.

Compared 20 switches between a hero and a guard in five mission
fixtures. Checked channel states, pose, animation, sound, motors and
draws over 875 updates. The 14 mission pose and 36 stealth attack
comparisons matched as well.

## Return from Darkness model draws and stealth needle (2026-12-19)

Ported f01592ee `src/model/draw_list.cpp`, `submit.cpp`,
`offset_motion.cpp` and `src/stage/stealth_needle.cpp`. Used
`include/lighting.h`, `model_draw.h`, `model_motion.h` and `stealth.h`
for the shared records. Rust maintains the ordered layer links, projection
snapshot, draw flags and bounds. Actors and older props have distinct
sort keys. Tesshu's needle follows its owner's joint in either task pass
and releases the model after the action changes. Mesh loading and the
final traversal still go through the adapter.

The draw table at 0x4c1be8 holds 104 entries. The last three actor
slots read the first six bytes of the following joint matrix at
0x4c1cb8. Confirmed both addresses against `config/symbols.txt` and
the user's executable. The previous host layout changed draw order on
eight opening ticks of Ayame's Samurai Mansion. Giving the reference
the Xbox values matched all 4,830 updates across fourteen mission cases.
Compared 8,076 attack updates, including 678 with a needle task, and
all 24 co-op stealth scenes. The same correction to the reference
matched all 5,332 quick mission draws and the other thirteen scenes
matched without changes.

## Return from Darkness stealth HUD (2026-12-19)

Ported f01592ee `src/draw/stealth_gauge.cpp`, `gauge_award.cpp`
and `gauge_fragments.cpp` using the positions in `gauge_uv.cpp` and
the field conversion in `src/math/projection.cpp`. The meter crops
the partial symbol and its texture together. Its pulse advances even
when the overlay is hidden. The award burst uses the queue's triangle
fan. Individual particles keep their lifetime, rotation and texture
tile, including the early respawn window. Other HUD tasks query the
same visibility rules through the adapter.

Compared 2,662 updates covering gains, losses, skips, multiple symbols
and both timing modes. Also compared the individual particle fields
by repacking them in the original order for the test only. The skill
demonstrations, encounter and scene checks and all 61,981 drawing
queue frames matched.

## Return from Darkness drawing queue (2026-12-19)

Ported f01592ee `src/draw/queue.cpp`, `submit.cpp`, `flush.cpp`,
`packet_api.cpp` and `movie_draw.cpp`. Used `color.cpp`, `textures.cpp`,
`include/draw_packets.h`, `draw_queue.h` and `render.h` for component
order, slot lifetime, fixed coordinates and render state. Rust now
owns the depth-sorted queue and the 266 texture slots. The archive
adapter registers resources when a group loads. A sprite uses the
dimensions at selection, even when the texture changes before flush.
Movie rectangles place a separate video draw in the same stable order.
The first flat draw inherits the previous shade mode. The HUD, sky
and movie plane share inline draw submission.

Compared 61,981 frames from 14 existing disc scenarios before and
after the conversion, including intro movies, options, both local
multiplayer modes, tutorials, actor placement and combat. Checked
device state, order, vertices and cinematic bar identification along
with non-queue render state. Also compared the twelve stealth gauge
and eight skill demonstration traces and thirteen reference images.

## Return from Darkness co-op mist (2026-12-19)

Ported f01592ee `src/stage/joint_effect.cpp`, `joint_effect_draw.cpp`,
`joint_mist.inl` and `joint_overlay.inl`. The scheduled effect advances
100 particles, including on its final update. Each viewport clips the
first 50 by the four rotated corners. The separate full-width playback
effect advances only 50. The game still runs offline.

Compared both halves of the local split-screen overlay across the 24
joint attack fixtures. All 8,266 updates matched the previous draw,
random state and scene traces, including early skips. Tested seam
contact and the transparent tick before a particle restarts.

## Return from Darkness co-op stealth attacks (2026-12-19)

Ported f01592ee `src/stage/joint_selection.cpp`, `joint_scene.cpp`
and `joint_actions.cpp`, with role assignments from `actor_actions.cpp`
and the counters in `include/results.h`. Confirmed all 259 events in
the twelve scripts against the user's executable and read those scripts
from the disc at runtime. The lead supplies the animation bank and action
table. Either player can skip after the three actors are ready. Gameplay,
controls and the timer resume on separate updates. The adapter still
creates the attachments and starts camera shots, frame events and
health displays.

Compared 8,266 updates of co-op play on stage 23 using isolated attack
fixtures. Both lead choices and both sides for each character pairing
matched through normal completion and early dismissal. Checked scene
phases, temporary actors, mission counters, audio, motors, RNG, command
counts and fixed-function draws.

## Return from Darkness scene performers (2026-12-19)

Ported the model task phases and skill demonstration animation
from f01592ee `src/stage/scene_actor.cpp`, with character setup from
`player.cpp` and the camera reset from `player_camera.cpp`. Checked
`include/stage.h` and `scene_actor.h` for the shared actor fields.
The skill performer repeats clip 174 four times. Joint attacks keep
their assigned actions and release the attachment one tick before
the model. The adapter loads and draws models, frees attachments
and updates the player camera.

Compared 4,760 skill effect updates, 4,280 skill control updates and
8,266 joint attack updates against the preceding implementation. The
joint cases cover all six ordered pairs on both sides, with normal
completion and early dismissal. These are isolated scene comparisons.

## Return from Darkness skill sequence (2026-12-19)

Ported f01592ee `src/stage/skill_demo.cpp` with the gauge trigger,
actor activation from `src/stage/player.cpp` and timings from
`include/skill_demo.h`. Schedule the ten effects in creation order,
including both rings. Use separate timers for the camera sequence
and the skill card. The transition waits for Start. A second press
restores the player camera and the skill bit arrives after the fade.
The scene performer, camera, environment and game mode still cross
the adapter.

Compared the 4,760 effect updates again as well as 4,280 additional
updates with Start near the actor's ready tick, voice delay and reveal
threshold. Checked performer flags and animation, suspension, clear
events, controller checks, camera mode, both countdowns, the learned
skill, audio and draws in both timing modes.

## Return from Darkness skill demonstration effects (2026-12-19)

Ported f01592ee `src/draw/skill_rings.cpp`, `skill_symbols.cpp`,
`skill_light.cpp` and `skill_overlay.cpp`. Checked glyph texture
coordinates against `src/draw/gauge_uv.cpp`, the period and voice
delays against `src/stage/skill_demo.cpp` and the fixed-point
backdrop against `include/draw_packets.h`. The disc and two rings
run independently. The wheel draws all nine trails before updating
their saved corners. The flash starts on the reveal tick, one update
before the backdrop. The backdrop still uses the HUD packet queue.

Compared all eight skill traces at 50 and 60 Hz. Task fields were
converted to their original layouts for comparison, including the
two rings' wave heights, previous glyph positions and fading colors.
The 4,760 updates matched through dismissal and skill acquisition.

## Return from Darkness skill particles (2026-12-19)

Ported f01592ee `src/draw/skill_fragments.cpp`, `skill_smoke.cpp`
and `skill_panels.cpp`. Reused the view, projection and effect queue
from the other Rust producers and the original identifiers from
`config/symbols.txt`. The fragments use their update routine even
during an alternate pass. All 600 pieces consume random numbers,
including the 300 in the middle that never draw. Smoke draws every
third puff. Panels grow during the opening frames and only even
indices below 44 are submitted.

Compared 4,760 updates for the two heroes at both rates, with early
and late Start presses. A private comparison converted the owned
particles back into the reference layout to check the individual
positions, phases, angles, colors and timers. The skill task data,
draws, sound, actor state and random stream agreed.

## Return from Darkness stealth gauge (2026-12-19)

Ported f01592ee `src/stage/stealth_gauge.cpp` and fragment creation
in `src/draw/gauge_fragments.cpp`. Used `include/stealth_gauge.h`,
`results.h` and `task.h` for layout, scheduling and HUD counters.
The award pauses actors, blocks events and starts the skill sequence
before removing its own block. The displayed count continues to catch
up after the award ends. Packet drawing and the skill sequence are
separate from these updates.

Compared 12 gauge scenarios over 2,662 ticks, including both clock
rates, dismissal, character exclusions, split screen, full gauge,
skill reveal and broken symbols. Compared another 8,076 attack updates
and 4,760 updates through the skill demonstration for Ayame and Rikimaru.
These are direct task and actor fixtures using the supplied disc.

## Return from Darkness effect pass (2026-12-19)

Ported f01592ee `src/draw/effect_pass.cpp` and `effect_render.cpp`
using `include/effect_queue.h`, `effect_render.h` and `render.h`.
The effect identifiers come from `config/symbols.txt`. The order of
functions in a particular build can affect vertex data because
`src/draw/skill_fragments.cpp` requests 150 quads even in a short
batch. The next header can appear in the vertex stream. Keep those
original identifiers and the original draw counts.

Compared all 31 callbacks in both views, including zero counts,
color and stencil write masks, texture switches, stream data and
device state at the end of each pass. Compared the fixed-function
draws through 2,662 updates of gauge and skill scenarios using the
same identifiers in a separate reference build.

## Return from Darkness target selection and kill effects (2026-12-19)

Ported f01592ee `src/stage/stealth.cpp`, including the target list
order, borrowed victim action, equipment restrictions, health and HUD
updates and end of the stealth camera effect. Checked the status reset
against `src/stage/actor_status.cpp`, the blend flags against
`src/draw/screen.cpp` and the task layout against `include/stealth.h`.
The co-op branch still calls the joint scene selector.

Compared victim and healing state in 45,120 direct cases across all
three playable characters. Compared another 8,076 updates starting at
the target search, including skipped attacks, timer flags, frame blend,
health arrays and stealth gauge. The Rikimaru aerial approach in this
setup selects the step attack. The paired tests separately exercise
his aerial action directly.

## Return from Darkness approach and landing probes (2026-12-19)

Ported the model, alert, position and facing tests in f01592ee
`src/stage/stealth_check.cpp` and the three floor queries in
`src/stage/actor_floor.cpp`. Checked `src/math/angles.cpp`, `distance.cpp`
and `vector.cpp` for the subtraction, wrapping and length calculations.
Ground checks use the collision yaw and the full distance. Air checks
use the animated heading and the horizontal distance. The height limit
for recovering after a skip uses the unshifted stage position.

Compared 96 variations at each of 705 sampled updates in stages 1–3.
Checked model classes in both screen modes, attack directions, all six
sight modes, landing points, face indices, vertical movement corrections
and the restored body coordinates. The ordinary and interrupted paired
action fixtures also matched after connecting the floor query directly.

## Return from Darkness actor inspection (2026-12-18)

The live animation sample uses f01592ee `include/stage.h` and
`include/lighting.h`. Read the model frame, event index and flags
independently of the action phase timer. Verified on the user disc
in Ayame's first mission. When the side attack severs the head, the model
frames are 64 and 65 and both phase timers are zero.

## Return from Darkness stealth recovery (2026-12-18)

Ported the ground, aerial and step phases, movement after release,
interruption and return to the resting stance from f01592ee
`src/stage/stealth_step.cpp`, `stealth_drop.cpp`, `tesshu_air.cpp`,
`stealth_skip.cpp` and `stealth_skip.inl`. The reverse animation offset
also used by crouch and combo actions comes from `motion_offset.cpp`.
Compared the four Tesshu aerial event records in the user's DEFAULT.XBE
to the source list. They use the same runtime disc reader as the other
attacks. Repeated the paired comparisons below through release and
recovery. Isolated checks cover landing on the last approach frame
and forced separation beyond 90 units, including a held skip button.

## Return from Darkness paired attacks (2026-12-18)

Translated the link and unlink operations, paired actor references,
camera setup, body headings and animation selection from f01592ee
`src/stage/actor_pairing.cpp`, `stealth_attacks.cpp` and
`side_stealth.inl`. Unpairing keeps the shot references. Checked
`src/math/angles.cpp` for the two wraps in the side entries. The
attacker tables in DEFAULT.XBE use the addresses in `config/symbols.txt`.
Compared the 66 commands in the ground, shared aerial and step scripts,
including the terminators, to the corresponding source lists.

Direct actor fixtures exercised all six directions and three heroes
in stages 1 and 3 with and without an early B input. Compared 8,076
updates including the two animation frames and event indices, pair
link, action state, actor roster, random seed, audio, vibration, draw
counts and model transforms. The phase timer can stand still for the
entire attack. Tesshu's left attack finishes on update 472 in this setup.

## Return from Darkness stealth victims and decapitation (2026-12-18)

Compared all 301 entries including terminators in the 18 victim motion
scripts in the user's DEFAULT.XBE to f01592ee `src/stage/stealth_victim.cpp`
and `config/symbols.txt`. The disc reader bounds each script and excludes
callback addresses. The Rust victim action selects the attacker's shared
animations by body category. It steps the fall, releases the anchors
and changes action before continuing the current event list.

Only six scripts allow the F1 chance overrides. Rikimaru's front,
left and right attacks test at frames 98, 121 and 163. Ayame's test at
114, 64 and 115. The default path uses the original unsigned threshold
and the original random draw. Regional and model restrictions still
apply. The separate event in `src/stage/joint_selection.cpp` keeps its
own rule. Checked the six disc values, live zero and full probability
at Ayame's left attack with F8 active, and the normal 370-tick trace.

## Return from Darkness action transitions and falls (2026-12-18)

Ported f01592ee `src/stage/actor_action.cpp` and `actor_drop.cpp` with
projection and transform arithmetic from `src/math/{rotation,matrix,
projection,transform,vector}.cpp`. Behavior changes compare handler
addresses. Action changes restart both phase counters. Animated drops,
jump landings and advancing to another clip while airborne have distinct
completion results. The 50 Hz mode multiplies gravity by six before
dividing by five.

Checked all three routines with ended and looping clips, both field
rates, initial and repeated drops, landing offsets, anchor release
and behavior aliases. Sixteen cases across 705 actor updates matched
the recovered implementation including the projection matrix. Also
compared the skin and pose sequences and the guard 23 separation.

## Return from Darkness animation events (2026-12-18)

The Rust actor event reader follows f01592ee `src/stage/actor_events.cpp`,
`include/actor_events.h`, `stage.h` and `lighting.h`. It checks the sentinel
on entry, runs both matching frames in table order, and keeps the event
pointer independent of changes to the actor index. The remaining stage
callbacks receive the original parameter address. A category in the
9000–9200 range uses global playback even for random group zero.

Compared 16 variations at each of 705 character updates with the
recovered reader, including callbacks changing the index, frame and
blending flag, guard transitions, model channels and the frame zero
sentinel. Also checked the 370-update Bamboo Forest separation, poses
and guard encounters against the preceding game implementation.

## Return from Darkness attack windows (2026-12-18)

Translated f01592ee `src/stage/actor_attack.cpp` with the heading and
movement arithmetic in `src/math/{angles,vector}.cpp`. Checked the actor,
type, body and model layouts in `include/{stage,collision,lighting}.h`
and player code bits in `include/input.h`. Each swing can reuse the
previous signed 16-bit impact time. A zero damage mask and the end of
a swing clear different model flags.

Compared movement, rotation, joint anchors, guard timing, attack state,
damage, serial numbers and effect bits after repeated swings. Applied
16 variations per update to each of 235 actor snapshots for Ayame,
Rikimaru and Tesshu. All three digest sequences matched the original.

## Return from Darkness severed wound sprays (2026-12-18)

The optional F1 emitters follow the body and detached part at joints
10 and 11, using f01592ee `src/model/break_apart.cpp` and the joint
transforms used by `src/stage/cut_spray.cpp`. The model 54 scatter
uses a separate animation. Both extra emitters reuse the Rust spray
step and atlas selection with a private random sequence. Modern uses
the T1/T2 projected drop shape. Optional contacts use presentation
surfaces, including water. No extra game task is scheduled.

The Bamboo Forest fixture uses Ayame's side attack on guard 23. The
separation occurs on tick 74. Compared 370 updates of state, roster,
random seed, sound output, vertex streams and transforms with and
without collecting the attachment poses. Checked spray origin, density,
texture styles, the one-second cutoff and original appearance on GPU.

## Return from Darkness cloth attachments (2026-12-18)

Rust uses f01592ee `src/model/{cloth,cloth_transform}.cpp`, the
attachment reader in `mesh_data.cpp` and the normal and lighting
routines in `cloth_draw.cpp`. Layouts follow `include/model_pool.h`
and `model.h`. The disc stores links for loaded cloth. The camouflage
grid takes the first nine distinct neighbors in index order, retaining
the six shortest links with ties in discovery order. Disabling cloth
on an empty slot still consumes two random values. Lighting evaluates
only the first two light arguments and scales each contribution before
adding ambient light.

Compared four different grids, pin movement, large jumps, flipped
normals, two lighting directions and resident stage attachments for
235 updates each in three missions against the recovered C++ routines.

## Return from Darkness blood in water (2026-12-18)

For the optional F1 effect, reuse the T1/T2 diffusion, projection and
texture drift routines. Identify horizontal water faces from the same
Xbox draw calls as the water renderer. The slower V transform moves by
−0.0016 per update in f01592ee `src/model/stage_pass.inl` and −0.0128
on the prologue river in `tenchu-rfd/src/river.rs`. Use one copy of each
triangle across texture passes and local views. These extra surfaces
are for presentation only. Game contacts still use the stage terrain.

## Return from Darkness water regions (2026-12-18)

Rust replaces f01592ee `src/stage/water_region.cpp`. The two shallows
rectangles for stage 4 are read from `stage4Shallows` in the disc
executable. Stage 28 retains the conditional height writes even when
suppressing ripples. Compared status and height, including calls with
no output location, at 864,000 points around the stage edges and
terrain thresholds.

## Return from Darkness model channels (2026-12-18)

Rust replaces f01592ee `src/model/{channels,bindings,materials}.cpp`
using the layouts in `include/{model,model_channel,lighting}.h`. Read
the 13 eye and eight mouth sequences from the user's executable via
`eyeSequences` and `mouthSequences` in `config/symbols.txt`. A timed
sequence tests the old counter before decrementing. A stopped sequence
can continue blending and reports saturation only past weight one.

The first material of a group supplies its key mask. Lookup accepts
wildcards while application wraps key shifts to five bits. Tested
playback, reset, timeouts and direct changes for every sequence, as
well as eye, mouth and both hand material lookups, against the C++
implementation over 705 fixture frames.

## Return from Darkness cloth motion (2026-12-18)

Rust implements the spring order, pinning, floor contact, grid correction
and normal calculation from f01592ee `src/model/cloth_motion.cpp` using
`include/{model_pool,model_render}.h`. In a grid the signed remainder
can include vertex −1 for the top left corner. The Xbox addresses in
`config/symbols.txt` put `stageCloth` (0x7c7c60) just after
`legacyEquipment` and `activeCloth` (0x5b94a0) four bytes after
`actorLights`. The preceding positions come from the last equipment
model's material count, mode and stride, or the radius scale and first
two light indices, respectively. Other attachments have preceding
storage in their own arrays.

An isolated comparison build used those same fields for the corner
input. This removes an accidental dependence on link order in the
temporary build. Verified all four pin and link configurations, including
positions, velocities, normals and the stage fabrics, over 235 ticks for
each of the three heroes.

## Return from Darkness actor animation and model slots (2026-12-18)

Replaced f01592ee `src/stage/actor_animation.cpp` and
`src/model/resources.cpp` with Rust. Actor layout and playback records
follow `include/{stage,scene_actor,actor_animation,model}.h`. Borrowed
clips use the target's bank. Blend requests reset the event clock, and
the first tick of the selected clip follows the final blend tick and
its ground effects. The recorded source switches to the scene leader
for stand-ins. The temporary adapter still dispatches ground effects
and calls the model's release methods.

Model slots retain their animation bank and two high flag bits on a
swap. The retail 17-byte copy moves only the low byte of the first
part. Availability affects lookup separately from the ready bit used
to decide whether a swap runs.

## Return from Darkness skeleton loading and pose fitting (2026-12-18)

The Rust skeleton reader follows f01592ee `src/model/{mesh,mesh_data,bones}.cpp`
and `include/{model,model_mesh}.h`. Palette slots match prefixes, while
the joint map uses complete names and is built once from the first rig.
The two sets of 31 rest translations and the attachment basis come from
the user's executable at the addresses for `pl00Offsets`, `em00Offsets`
and `jointAxes` in `config/symbols.txt`.

Height fitting follows `src/model/fit_pose.cpp`. The lower reference foot
and lower live foot can be on opposite sides. Their difference shifts
the mesh, palette and local poses before rebuilding bounds. Compared
the original and Rust fitted poses, flags, bounds, bones and palettes
on 235 ticks per hero with five reference choices.

## Return from Darkness clip selection and frame advance (2026-12-18)

Rust replaces f01592ee `src/model/{banks,motion,offset_motion,step}.cpp`.
The lighting, bone and animation fields follow `include/{lighting,model,model_motion}.h`.
Clip numbers count the two leading words of the bank. The request guard
accepts the index at count plus two while mesh selection rejects it.
Legacy, banked and external transitions retain the different address
and offset conventions. Root blending keeps the original argument order.

Attachment transforms follow `src/math/{matrix,rotation}.cpp`, including
the reversed product order and the fourth translation component. Motion
slowdown precedes pose evaluation. The end flag is published separately
from the last pose, including the early return on a held frame.

## Return from Darkness skeletal animation and visibility (2026-12-18)

Rust replaces f01592ee `src/model/{keys,evaluate,sample,playback,visibility}.cpp`
using `include/{model,model_motion}.h`. The camera tests keep the source
near interval, height exception and independent corner checks. Regular
clips use sampled or static tracks with signed 16-bit keys. The last
rotation may wrap while the translation stays on the final key. External
motion uses fixed interleaved tracks and the previous length during pose
evaluation. Blending advances separately from the clip clock.

Quaternion products, interpolation and matrix conversions keep the
scalar order from the existing `engine/math.cpp` D3DX adapter. Three
combat fixtures matched all 1,170 hashes of character shader constants.
Fourteen mission and scene fixtures matched the prior actor state,
transforms, shader constants and command counts across 4,830 updates.

## Return from Darkness character geometry and wound attachment (2026-12-18)

Rust now implements the palette upload from f01592ee
`src/model/passes.cpp`. The device and model layouts come from
`include/{render,model,model_mesh}.h`. The vertex and joint stream layouts
and the submitted triangle lists and strips follow
`src/model/{mesh,detail}.cpp`. The CPU positions used for optional
surface marks follow `src/model/shaders/{actor,distant,key_blend,pose,camouflage}.vsh`.
All 1,170 frame hashes of the first 90 vertex constants across
Rikimaru and Ayame stealth kills and a guard attack matched the previous
C++ upload. These are isolated encounter comparisons.

The initial cut stream and the first active emission of a joint bleed
supply the injury positions. Death bursts wait for both zero health
and the opening emission. Player and stage model ownership follows
`include/{stage,lighting}.h`. Each wound uses the shared T1 and T2
projection and drip logic. The optional attachment to the animated
triangle uses two edge coordinates and the normal offset. It runs
outside gameplay, with a separate visibility check in each viewport.

## Return from Darkness weapon coatings and capture scaling (2026-12-18)

Weapon poses use the live actor and attachment fields in f01592ee
`include/{stage,attached_body,lighting}.h`. The cue comes from
`src/stage/{actor_attack,hit_effects,frame_effects,attachment_blood}.cpp`.
Each hand uses its own transform. The Y conversion and blade material
follow `src/model/{lighting,legacy_draw}.cpp`. The optional coating uses
the user's submitted triangles, the shared T1 and T2 coverage, flow and
shedding rules and the RFD stage surfaces. The Xbox positions keep their
floating-point precision when converted from centimetres to millimetres.

Screen capture dimensions follow `src/draw/screen_capture.cpp`,
`src/system/frame_update.cpp` and `src/stage/{mission_run,scene_load}.cpp`.
The wgpu copy fills the entire capture texture. Its sampler uses the
logical dimensions set by the game. The 640×480 history texture retains
its own coordinates.

## Return from Darkness poison attack and contact timing (2026-12-18)

Rust replaces f01592ee `src/stage/{gero_action,item_contact}.cpp`.
The actor turns during animation 118 and waits for its end before
counting 120 ticks. The collision body runs before both spray tasks at
the same priority. It takes its turn in the item manager's four-call
rotation and leaves the actor list two ticks before deletion. The
damage source and stop flag follow `include/gero.h` and
`src/stage/{special_contact,actor_hit,damage_credit}.cpp`. Animation,
anchor changes and target turning still use the shared actor callbacks.

## Return from Darkness cutscene and poison effects (2026-12-18)

Rust replaces f01592ee `src/stage/{hya_effects,hya_draw,gero,gero_draw,
gero_marks,gero_ground,oni_mist}.cpp` and `gero_motion.inl`. Cutscene
spray and floor marks have separate lifetimes. The poison emitter rolls
the marks and mist delays on contact before updating the remaining drops.
Both split-screen iterations use the first camera. Texture coordinates
come from the user's XBE at 0x482914, 0x482918, 0x48291c and 0x48297c,
identified in `config/symbols.txt`. If the attacker vanishes early, the
contact still observes the last drop and life in the released task slot
until reuse. Its offsets follow `include/gero.h`.

## Return from Darkness boss and weapon effects (2026-12-18)

Rust replaces f01592ee `src/stage/{bo_blood,bo_ground,bo_draw,attachment_blood}.cpp`.
The boss uses the first drop's contacts, delays the start of each patch
and steam particle, and checks the center of each quad against the first
camera as in `src/stage/cut_quad.h`. The boss reads the original fixed-point
coordinates from the user's executable. These differ from the half-texel
adjusted coordinates used by regular cuts. The attachment state layout
matches `include/attachment.h` while other model updates still share the
same object. Its full group of drops ends on the first timer's expiry.

## Return from Darkness joint bleeding (2026-12-18)

Rust now runs f01592ee `src/stage/{bleed,bleed_motion,bleed_draw}.cpp`
using the offsets in `include/bleed.h` and the joint selection in
`src/stage/{second_aura,cut_commands}.cpp`. Transform and ribbon width
follow `src/math/{matrix,products,orientation}.cpp`. The three strips
and ten particles use the existing per-view queue and the user's common
effect texture. The placement and flags of the remaining callers pass
through the temporary task interface.

## Return from Darkness blood presentation (2026-12-18)

The optional desktop blood styles use the shared settings and palette.
Each camera's packet ranges follow f01592ee `src/draw/effect_render.cpp`,
`src/stage/blood_quad.h` and the Rust cut, mark and pool tasks. The renderer
uses the user's effect atlas, including the original alpha and subtractive
draw order. Original HD uses the existing cubic magnification filter.
Modern combines the submitted mask with a soft center and separate pigment.
The original red comes from the regular spray color in `src/stage/cut_draw.cpp`.

Persistent effects re-use the desktop surface projector, storage, runoff,
trail and fade logic. Each mark from the Rust ring and each growing pool
gets an identity independent of the addresses used by the Xbox tasks.
The effect sprite sheet is the user's `256_candle07.dds` in T.CON.
The optional player effect uses the grounded phase of the animation in
`src/stage/lethal_hit.cpp`, ending when `src/stage/defeat.cpp` sets the
settled flag. Projected marks and early player pools are presentation only.

## Return from Darkness joint poses and flight (2026-12-18)

Model placement, blend completion, joint bounds, detached joint motion and
palette writes follow f01592ee `src/model/{pose,detached,bones}.cpp` and
`include/{model,model_motion,lighting}.h`. Collision probes use
`src/collision/body.cpp` and the same stage geometry as actor movement.
The temporary engine bridge advances the animation and dispatches
`src/stage/ground_dust.cpp` after landings.

Private comparisons with 00e41b96 matched 1,530 isolated pose ticks in
five stages. Inputs exercised both single and scattered parts. The checks
included flags, joint positions, velocities, matrices, bounds, palettes,
collision indices, ordered draws, actors, RNG and audio.

## Return from Darkness hit and animation effects (2026-12-18)

The Rust cut and damage decisions follow f01592ee
`src/stage/{frame_effects,hit_effects,model_sounds}.cpp`.
Joint release follows `src/model/break_apart.cpp`. Joint access and the
model and actor layouts follow `src/model/step.cpp` and
`include/{model_motion,lighting,stage,collision}.h`. The frame joints,
sound groups, default cut flags and attachment axes are read from the user's
executable at 0x4a39a8, 0x4a3a08, 0x4a61e8 and 0x4c1cb8 respectively,
following `config/symbols.txt`. Remaining animation callbacks use those
sound groups through the temporary engine bridge.

Private fixtures matched 54995350 across 2,800 ticks and five stages.
They compared poses at joint release, draw data, sound, RNG, actors and
game state across frame effects, damage types and regional settings.

## Return from Darkness cut sprays and streams (2026-12-18)

The Rust joint emitters follow f01592ee `src/stage/{cut_spray,cut_motion,cut_draw}.cpp`,
`src/stage/{cut_motion.inl,blood_quad.h,effect_corner.h}` and the task layouts
in `include/blood_effects.h`. Joint selection and local axes follow
`src/model/step.cpp`. Wall and ground contacts use the queries in
`src/stage/effect_surface.cpp` and the same BOH and THIT data as the stage.

Private comparisons with d573421b matched 2,482 ticks in five stages.
The fixtures exercised flags 0, 1, 2, 4 and 8, isolated streams, pauses,
joint movement and new marks. They compared ordered draw data, RNG, audio,
actor and game state. These were isolated effect tests.

## Return from Darkness blood marks and pools (2026-12-18)

The Rust mark ring and expanding pools follow f01592ee
`include/blood_effects.h` and `src/stage/{blood_marks,blood_draw,blood_surface,death,death_draw,effect_surface}.cpp`.
Projection and texture order follow `src/stage/{blood_quad.h,mark_uv.inl}`
and `src/math/{matrix,orientation,rotation}.cpp`. The U and V tables at
0x45ac98 and 0x45acf8 in `config/symbols.txt` come from the user's executable.
The remaining C++ draw code accesses the same disc tables.

Private comparisons with 5ac2d4b3 covered 3,682 ticks in stages 0, 1, 2, 3
and 5. The fixtures checked ordered draw data, RNG, actors and audio across
ground and wall marks, replacement after 32 marks, pauses and deaths.

## Return from Darkness optional weather (2026-12-18)

The desktop weather page reuses the shared Rust weather, footprints,
audio, exposure and surface shaders. `window/darkness/weather.rs` converts
the Xbox stage coordinates to millimetres and runs the existing 30 Hz
simulation on pairs of unpaused 60 Hz ticks. The two views share the
ground, tracks, sky time and sound mix. Each has its own precipitation.

The original draws are identified from their effect queue ranges, following
f01592ee `src/draw/effect_render.cpp`. The comparisons leave the queue, game
tasks and effect voices running. Shelter and contact triangles come from
the loaded THIT grids and BOH faces. Snow material 11 follows
`src/stage/surfaces.cpp`. Foot positions use the submitted model and joints
25 and 30 in `src/stage/snow_tracks.cpp`, with the layouts in
`include/{lighting,stage}.h`. The original thunder sample IDs follow
`src/stage/thunder.cpp`. The GPU separates stage surfaces and animated
models using the programs in `src/model/{stage_pass.inl,passes.cpp,legacy_draw.cpp}`.

## Return from Darkness lightning and screen effects (2026-12-18)

`tenchu-rfd/src/lightning.rs`, `lightning/{bridge,draw,izu}.rs` and
`effects/screen.rs` follow f01592ee `include/thunder.h`,
`src/stage/{thunder,lightning,izu_thunder}.cpp` and
`src/draw/{screen_quad,effect_queue,effect_render}.cpp`. The scene bridge
is shared with rain and snow. The offline audio path uses the two original
stereo thunder cues. The folded backdrop symbol has no draw operation.

Five private disc comparisons against ccbe92f4 matched across 6,240 ticks,
including pauses, the two stage 0 heroes, stage 2, isolated Izu strikes and
screen quads. Checks cover flash state, random seeds, actor state, PCM and
the line, glow and quad draw packets.

## Return from Darkness snow, mist and haze (2026-12-18)

`tenchu-assets/src/darkness/snow.rs` reads snow shelters and track corners
from the verified user executable at the addresses in f01592ee
`config/symbols.txt`. In `tenchu-rfd/src/weather` the snow and cloud layers
follow `src/stage/{player_snow,snowfall,snowfall_draw,stage_mist,stage_mist_draw,haze,pool_steam}.cpp`.
The point list accounts for the packet header before clipping each point.
The stage 7 mist uses the collision hit height where the cemetery uses 10.
The bridge retains the last line hit index for subsequent collision calls.

Footprints and powder follow `snow_tracks.cpp`, `effect_surface.cpp`,
`snow.cpp`, `snow_motion.inl`, `snow_draw.inl` and
`src/math/{orientation,rotation,matrix}.cpp`. Track spacing is six updates,
with old slope normals surviving until the next print in the same slot.
The narrow and wide spray, fine particles and dust matched 512 isolated
sequences of 46 updates. The private disc fixtures matched 3,600 ticks of
Bamboo Forest and Tenrai Fortress, and 3,420 ticks of Cemetery and Amagai
Castle. The compared data includes actor state, PCM, random seed and
world effects including point lists on the snow runs.

## Return from Darkness rain (2026-12-18)

`tenchu-rfd/src/rain.rs` and `rain/{bridge,draw,model}.rs` follow f01592ee
`src/stage/{weather_region,rain,rain_particles,rain_draw,rain_splash,model_rain,model_rain_draw}.cpp`.
`tenchu-assets/src/darkness/rain.rs` uses `config/symbols.txt`, `stage_rain.h`
and `model_rain.h` to read leaf geometry, tile coordinates and bone pairs from
the verified disc. The shared effect queue now includes additive triangle fans.
The temporary callbacks in `engine/weather.cpp` pass stage and camera state.
The model pose reader also serves prologue spray.

The isolated Rust comparison matched 8,192 storm updates, including particle
positions, angles, life flags, alpha, texture frames and the VC7.1 seed.
The region and density comparisons matched 65,536 positions in each of
stages 0 and 5. Five mission fixtures matched the preceding build over
3,840 ticks of world effect draws, simulation snapshots, actor data, RNG
and PCM including pause and resume. These fixtures use direct placement.

## Return from Darkness skies (2026-12-18)

`tenchu-assets/src/darkness/sky.rs` follows f01592ee `config/symbols.txt`,
`include/sky.h` and `src/stage/{sky_tables,sky_stars}.cpp` for the three
layout maps, dome and landscape presets, stage 4 regions and 32 stars.
All tables come from the player's verified executable. The -1 landscape
overlaps the preceding region table and has zero texture frames.

`tenchu-rfd/src/sky.rs` and `sky/{draw,mesh,moon}.rs` follow
`src/stage/{sky,sky_grid,sky_points,sky_color,sky_draw,sky_stars,landscape,moon}.cpp`,
`src/draw/{billboard,color}.cpp`, `src/camera/anchors.cpp` and
`include/render.h`. The Rust renderer emits inline draws using the device
state at the sky pass in `src/model/frame.cpp`. Landscape uses the previous
dome projection for that viewport. Sky scrolling, the landscape task and
moon visibility have distinct lifetimes. `engine/sky.cpp` passes camera,
texture and mission state and connects task callbacks. The separate area
moon sprite path remains in the bridge build.

The recovered grid and ring builders matched all 54,516 expanded vertices
across 39 presets. The disc-backed test hashes counts, colors and UVs in
preset order so that it does not depend on platform trigonometry. An
isolated comparison across 17 setups matched 2,584 frames including
split-screen, pause, resume and preset changes. It hashes the depth-disabled
textured draws including their state, textures, transforms and vertices.

## Return from Darkness animals and model floors (2026-12-18)

`tenchu-assets/src/darkness/animals.rs` reads the model and clip selections
and route programs for 12 spawns from the verified user executable. The
addresses and layouts follow f01592ee `config/symbols.txt` and
`src/stage/animal_paths.cpp`. Both stage 0 variants and stages 3, 5, 26
and 28 use these tables.

`tenchu-rfd/src/animals.rs` and `animals/{route,bridge}.rs` follow
`src/stage/{stage_animals,animal_routes,animal_motion}.cpp`,
`include/stage_animals.h` and `src/math/{vector,angles,distance,products}.cpp`.
The cat selects the second stance but turns toward the first player at
equal distances. The split-screen route test checks player one twice.
Prologue footsteps now use the beetle's previous translation directly.
`src/collision/trace.rs` follows `src/model/floor.cpp` for the closest
BOH hit, scratch index, THIT fallback and the separate no-line result.
`engine/animals.cpp` still connects model loading, clip advancement,
sound and noise events and drawing to the recovered engine.

Isolated comparisons with the recovered routines matched 98,304 updates
including 15 cat alerts. Five mission fixtures matched 6,770 ticks of
model poses, clip state, sound, actor state and draw counts. The prologue
comparison matched another 4,376 ticks including its effect packets.

## Return from Darkness prologue spray and footsteps (2026-12-18)

`tenchu-rfd/src/cascade/prologue/{spray,step,trails}.rs` follows f01592ee
`src/stage/stage26_spray.cpp`, `stage26_foot_splash.cpp`,
`src/model/step.cpp` and the layouts in `include/water_pillar.h`,
`lighting.h` and `model_motion.h`. The emitter samples joints 23 and 28
independently. The spray task's initial life never counts down. The
falling version updates 32 slots and submits at most 20.

The recovered foot splash transforms an uninitialized point. The portable
reference reuses the previous stage beetle translation with Y inverted
at the first splash of an advancing tick, and the origin during alternate
draws. Each billboard and horizontal ripple passes its transformed point
to the next, even when clipped. Rust carries this explicitly. Tracing
4,314 splash pairs over 574 ticks showed 564 advancing and 10 paused
initial points. This is a portable reference observation. Retail Xbox
stack reuse is unverified. The two spray pools, foot delays and RNG also
matched an isolated 4,096-tick run with changing joint positions.

## Return from Darkness river and lens effects (2026-12-18)

The RFD stage 26 foam, mist, splash, sun and flash in `src/river` and
`src/effects/flare.rs` follow f01592ee `src/stage/river_particles.cpp`,
`river_particle_draw.cpp`, `river_task.h`, `river_flash.cpp` and
`stage26_flare.cpp`. The same projection path handles the general
`lens_flare.cpp` patterns. Directional lights use separate view queues.
The prologue sun uses separate camera positions with a shared queue.
The sunlight test uses the original nearest BOH trace with mask 0xffffff
and exclusion 16. The flash advances on submissions, including redraws.
The river keeps simulating while the scene hides it.

`tenchu-assets/src/darkness/lighting/flares.rs` reads all eleven patterns,
four UV tiles and the separate sun and river tables from DEFAULT.XBE.
See `config/symbols.txt`, `include/lens_flare.h` and `flare_presets.cpp`
in the reference. An isolated draw comparison exercised 10,720 camera
positions, 10,720 directional requests and 4,690 flash cases. All 185,229
submitted quads matched the previous build, after normalizing function
addresses. The unchanged prologue transition also matched for 4,376 ticks.

## Return from Darkness prologue waterfall (2026-12-18)

`tenchu-rfd/src/cascade/prologue` follows f01592ee
`src/stage/waterfall.cpp`, `waterfall_particles.cpp`, `waterfall_draw.cpp`,
`waterfall_spray.cpp`, `fall_stream.cpp`, `fall_stream_draw.cpp`,
`water_pillar.cpp`, `water_pillar_draw.cpp` and the billboard and quad
macros. The two stream layers share one path, changing the winding
between adjacent faces. All the mist, spray and foam pools advance even
when only half their particles are eligible for drawing. The foam uses
its top V to compute the right U. The impact jet and its spray stop
recycling on different ticks. Only the basin survives the first end signal.

An isolated 2,048-tick comparison with the recovered updates included
all 1,264 particles, the stream path, waves and random state. The first
80 ticks provide the regression seed in `prologue.rs`. The stage 26
transition matched the previous portable build for 4,376 ticks of
state, audio, random state and effects, including the unskipped scene.

## Return from Darkness cascades and pools (2026-12-18)

`tenchu-rfd/src/cascade` follows f01592ee `src/stage/cascade.cpp`,
`cascade_stream.cpp`, `cascade_face.cpp`, `pool_particles.cpp`,
`pool_particle_draw.cpp` and its inline body. The ring tasks follow
`fall_rings.cpp`, `fall_ring_draw.cpp`, `fall_rings.inl`,
`fall_ripple_step.inl`, `fall_ripple_draw.inl`, `pool_quadrant.inl` and
the pillar ring path in `water_pillar_draw.cpp`. See `include/waterfall.h`
and `water_pillar.h` for the original task reservation sizes.
`pool_area.h` and `effect_mask.cpp` select stage 4 by horizontal position
and mask. Other pools use the regular activity query. As in the source,
the sheet overwrites its last sample, wraps scroll at 128, and retains
the unsplit depth key when a face crosses a texture repeat.

A scalar comparison with 4,096 updates covered the sheet, particle
motion, rings, tile clocks and seed. Stage 4 (Rikimaru and Ayame) and
stage 6 (Rikimaru) matched 2,145 ticks of state, PCM, seeds and submitted
effects from the previous portable build. The prologue test also matched
4,376 ticks. These are direct state and transition checks.

## Return from Darkness water presentation (2026-12-18)

The optional water pass in `tenchu-pc/src/visuals/water/darkness.rs`
uses material basenames read from the disc's T.CON and the formats in
f01592ee `src/model/stage_mesh.cpp`, `stage_pass.inl` and
`src/stage/{river_draw,cascade_face,fall_stream_draw,fall_ring_draw}.cpp`.
The independent sheets, flat strips, pool rings and billboards sometimes
share a texture or a scroll transform. The application checks the format,
mesh, transform and atlas region before adding an effect. The prologue
uses two layers with alternating winding. The stage 4 cascades extend
below the pool so the optional mist uses the water surface above impact.

Curves, spray and reflection shading use the existing Tenchu Native
water, lighting and PN triangle paths. World coordinates are converted
from centimetres with positive Y up to millimetres with positive Y down.
The substitutions are per draw and never enter collision or simulation.
Verified GPU controls against a pool in stage 4 and the prologue river,
plus the stage 7 lava exclusion. Checked 1,745 texture operations against
the earlier portable build. No texture bytes are embedded.

## Return from Darkness prologue water (2026-12-18)

`tenchu-rfd/src/river.rs` and `river/bridge.rs` follow f01592ee
`src/stage/river_grid.cpp`, `river_draw.cpp`, `river_layer.inl`,
`river_scroll.inl`, `stage26_river.cpp`, `river_task.h` and
`include/stage26_river.h`. The first layer's uninitialized depth is
zero in the portable build. The second uses the last corner transformed,
even if clipped. The river keeps advancing when a scene suppresses its
submissions. Both split-screen passes use the first camera and queue.
The adapter in `engine/river.cpp` still starts the smoke, splash and
lens flare tasks.

All four meshes and 65,536 scroll and intensity steps matched the supplied
code. Compared the original portable build at db21a960 with the Rust port
over 4,376 prologue ticks, including the opening scene, pause and movement.
All 2,930 river packets matched, including 76,920 quads, transforms, draw
order and depth keys.

## Return from Darkness movie playback (2026-12-18)

`tenchu-rfd/src/movie/controller.rs` follows f01592ee
`src/draw/movie.cpp` and `movie_open.cpp`, including the three calls
for streamed startup, the 4 KiB pool reservation, audio attenuation,
the early return for direct files with audio, 50/60 Hz timing, skipped
frame retry and alternating targets. The Rust XMV decoder already owns
the packet data, so the unused second read into Xbox packet buffers
and the file handle adapter have been removed. The remaining C++ draw
code still uses two texture handles. `tenchu-assets/src/darkness/movies.rs`
reads movie paths at 0x45a490, 0x4f5ff8 and 0x4fa8f0 from the user's XBE
using `src/draw/movie_paths.cpp` and `config/symbols.txt` for the layout.

The full opening, Start and A skips, mission preview and 25 tutorial
clips matched 19,581 ticks from the previous portable build. Compared
state, PCM, decoded picture digests, texture selection and movie vertices.
The tutorial advances once more after closing. It must leave the visible
frame at -1 even if the decoder had produced frames before the close.

## Return from Darkness archives and texture groups (2026-12-18)

The packed stream decoder in `tenchu-assets/src/darkness/archive/packed.rs`
follows the supplied f01592ee `src/system/archive.cpp`. The shared ConnectFile
parser in `darkness/archive.rs` also handles the 6.01 texture dimensions.
`darkness/texture.rs` reads 266 draw queue names from the user's XBE at
0x454ee8, following `config/symbols.txt` for `draw/texture_names.cpp`.

`tenchu-rfd/src/files/media.rs` and `textures.rs` follow
`src/system/media_index.cpp`, `media_read.cpp`, `media_archive.cpp`,
`texture_index.cpp`, `src/model/stage_archive.cpp`, `legacy_archive.cpp`
and `src/draw/textures.cpp`. The live model, stage and audio loaders
share the Rust queue. The graphics adapter still turns texture bindings
into handles for the remaining renderer. The directory and staged read
buffers retain their allocation order in the game resource pool.

Decoded 213 distinct character and item selection, game over and
result entries from the Japanese, English and French tables. All
29,212,016 bytes matched a standalone build of the reference decoder.
The seven disc fixtures matched 1,745 texture creations and releases,
1,322 transfers and 14,938 ticks of task and allocation records.
Compared streamed uploads with synchronous uploads for all 14 groups
larger than the batch limit, including dimensions and slot reuse.

## Return from Darkness file transfers (2026-12-18)

`tenchu-rfd/src/files/queue.rs` follows the supplied f01592ee
`src/system/file_queue.cpp`, `resource.cpp`, `read_task.cpp` and
`include/file_queue.h`. Rust keeps the 32 request IDs, eight completion
slots and original read task ordering. Transfers run on reaching the
head, as in the portable reference. Successful ReadAt operations fill
the available bytes. Short reads at EOF still report the requested size
to queue clients. The virtual Z drive belongs to a single game and
all writes are confined to that memory cache.

The two story openings, co-op, versus and stages 5, 6 and 30 matched
the previous portable loader across 1,322 transfers including byte
digests and 14,938 ticks of resource allocations and task order.

## Return from Darkness ambient sounds (2026-12-18)

`tenchu-assets/src/darkness/sounds/places.rs` reads river segments, hives,
waterfall points, the two stage 17 voice IDs and attenuation factors from
the verified executable. Addresses follow f01592ee `config/symbols.txt`.
`tenchu-rfd/src/audio/ambient.rs` and its submodules follow
`src/audio/ambient.cpp`, `ambient_levels.cpp`, `river.cpp`, `hive.cpp`,
`ambient_cues.cpp` and `stage3_cue.cpp`. Task sizes, priorities, groups
and alternate handlers follow `include/ambient_sound.h` and those units.
The camera, fade and area callbacks still communicate with stage tasks.
The channel reset and level hooks have no effect in this version of RFD.

Compared 6,825 ticks across eight disc fixtures in stages 0, 1, 3, 4,
6 and 17, including the stage 3 camera handoff. Per-cue timing and
level state, the game snapshot and the stereo mixes matched the previous
portable build. F1 markers use those same sources. Preview playback
reads the loaded bank separately and uses the desktop audio preview.

## Return from Darkness mixer, listener and effects (2026-12-18)

The Rust mixer follows the supplied f01592ee reference under `src/audio/`.

- `tenchu-assets/src/darkness/sounds/{catalog,pcm}.rs` uses the executable
  tables in `names.cpp` and `config/symbols.txt`, plus the MLP/MLS sample
  layout in `include/audio_sample.h`. The catalog includes alternate stage
  and cutscene banks and the additional playable characters.
- `tenchu-rfd/src/audio/banks.rs` uses `bank_paths.cpp`, `banks.cpp`,
  `bank_loader.cpp` and `init.cpp`. It shares the resource pool and
  archive queue, including the separate poll for the stage sound map.
- `audio/effect.rs` and `effects.rs` follow `effects.cpp`, `level.cpp`,
  `mix.cpp`, `mix_levels.cpp`, `sample.cpp`, `sound.cpp`, `playback.cpp`,
  `mixer.cpp`, `mixer_init.cpp` and `mixer_create.cpp`. The mixer has
  48 game channels and 62 simultaneous voices including retiring effects.
  Device time advances in 800-frame chunks at 48 kHz. Service on odd
  frames replaces Xbox worker scheduling, locks and wall-clock polling.
- `audio/listener.rs` follows `listener.cpp`, `position.cpp`, `spatial.cpp`,
  `actor_sound.cpp`, `reverb.cpp` and `src/math/distance.cpp`. The stereo
  output preserves the earlier port's attenuation and panning. Room
  selection is tracked. The Xbox hardware reverb DSP is not emulated.

Checked all 20,742 sample headers and extents from 531 banks on user media.
Compared active and fading channel counts, per-channel state and stereo
samples over 4,200 ticks across four stages. This includes replacing
channels under load and exhausting all mixer slots. The comparison is
against the previous portable build, separate from retail audio capture.

## Return from Darkness music selection (2026-12-18)

`tenchu-rfd/src/audio/playlist.rs` follows f01592ee `src/audio/music.cpp`,
`track_cache.cpp`, `volume.cpp` and initial values in `init.cpp`. The 66
track names come from the user's executable via `tenchu-assets`. The lookup
uses `config/symbols.txt` and the table order in `src/audio/names.cpp`.
The archive adapter reports an unreadable stream as a media error.

Compared all 149 polls and stereo mixes in a sequence of 34 requests,
including cache eviction, the sixth request for a cached track and
invalid track fallback. The 4,540 mission ticks below also matched.

## Return from Darkness music streaming (2026-12-18)

`tenchu-rfd/src/audio/stream.rs` implements the queue, control flags,
decoder service, volume, repeat and end callback in f01592ee
`src/audio/stream.cpp` and the status queries in `audio/spatial.cpp`.
It uses this port's WMA reader, sample conversion and mixer timing.
The Rust mixer inserts music into the output order on first service and
preserves the previous contents of reused music packet storage.

Compared music state and the mixed stereo samples for 4,540 ticks over
12 stages, including pauses, fades, stops, restarts, level changes and
pitch. Desktop music during pause is optional. A disc-backed test compares
59 chunks and the subsequent resumed chunk with uninterrupted playback.

## Return from Darkness task order and resource blocks (2026-12-18)

`tenchu-rfd/src/pool.rs`, `tasks.rs` and `tasks/bridge.rs` follow
f01592ee `src/system/block_pool.cpp`, `task.cpp`, `empty_task.cpp` and
`initialize.cpp`. Rust maintains the ordered list, cursor, suspension
rules, bitmap and allocation slots. The temporary callback adapter
shares the original data buffer and task headers with remaining code.
The list links remain visible to the title and tutorial inspectors.

Compared 65,536 allocation operations including resize failures, and
32,768 scheduler passes including callbacks that insert work and
change suspension. The original and port produced the same task
and block histories over 14,938 ticks in seven disc-backed fixtures.

## Return from Darkness flame placements and contacts (2026-12-18)

`tenchu-assets/src/darkness/lighting/rooms.rs` reads the 51 placement
groups and campfire position from the verified executable. Addresses and
sizes follow f01592ee `config/symbols.txt`, `src/stage/flame_placements.cpp`,
`fixed_scenes.cpp` and `visible_flames.cpp`. The stage creation order and
visibility rules in `tenchu-rfd/src/flames/fixed.rs` also use
`fixed_flames.cpp`, `start_missions.cpp`, `early_areas.cpp` and
`extra_areas.cpp`. Stage 7 uses seven of its last thirteen lanterns.

`flames/lists.rs`, `bodies/flame.rs` and `lighting/scene.rs` follow
`src/stage/flame_lists.cpp`, `flame_contact.cpp`, `event_lights.cpp`,
`event_setup.cpp` and `src/title/item_load.cpp`. Contact bodies step
through the reserved points, including old positions after a room change.
Compared 2,093 placements across layouts, 65,536 visibility decisions
and 8,192 cutscene command lists with the reference. Repeated the
campfire, world effect, combat and scene checks.

## Return from Darkness wind and campfire (2026-12-18)

`tenchu-rfd/src/wind.rs` and its bridge follow f01592ee
`src/stage/wind.cpp`, `stage_wind.cpp` and the gust loop in
`weapon_effects.cpp`. `src/flames` also follows `stage/campfire.cpp`.
Stage effects still use the shared task and effect queues. Rust updates
the wind vector, cloth forces and particles. Campfire sparks add wind
before their own motion and check both camera distances for visibility.

Compared 32,768 wind updates, gusts, cloth samples and random seeds with
the C++ routines. Repeated the 17 scene effect comparisons and a 520-tick
stage 6 close-up, including 914 campfire draws, against the previous build.

## Return from Darkness flame effects (2026-12-18)

`tenchu-rfd/src/flames` and `flames.rs` implement f01592ee
`src/stage/flame_tasks.cpp`, `flame_motion.cpp`, `flame_motion.inl`,
`flame_glow.cpp`, `flame_views.cpp`, `flame_sprites.cpp`,
`flame_halo.inl`, `flame_particles.cpp`, `flame_particles.inl` and
`flame_heat.cpp`. The original task list still schedules each emitter
and reserves its blocks. Rust owns the individual particles and builds
the cards. `src/effects.rs` follows `src/draw/effect_view.cpp`,
`effect_queue.cpp` and `src/stage/capture_{diamond,quad,samples}.inl`.
Matrix operations use this port's scalar D3DX adapter order.

Compared all motion fields and the random seed for 4,096 updates against
the C++ routines, varying wind and lantern flags. Compared seeds, colors
and 261,733 submitted effect draws across 15 mission entries and two
local multiplayer modes for 135 ticks each, including pauses.

## Return from Darkness optional F1 lighting (2026-12-18)

The GPU adapter reuses this project's Gaisen and T2 light grid, source
selection, shadow maps, filtering, heat and surface lighting. It converts
Xbox stage positions to the renderer's millimetres and reconstructs the
same points from projected X, Y and W of the skinned and stage draws.
The depth pass reuses RFD texture alpha tests. f01592ee
`src/lighting/nearest.cpp` supplies the point-light eligibility and search
radius, `src/stage/area_lights.cpp` the flame flags and `src/model/frame.cpp`
the original stencil shading sequence. Only the optional lighting uses the
new surface response. Actual visibility and model colors use the source
light bank. The existing lighting demos cover the shared controls on PS1
stages. RFD uses its own F1 shadow preview and inspection camera.

## Return from Darkness room lights and flame placement (2026-12-18)

`tenchu-assets/src/darkness/lighting/rooms.rs` reads pointers, group
membership, lamps and ambient colors from the user's DEFAULT.XBE. The
addresses come from f01592ee `config/symbols.txt`, `src/lighting/presets.cpp`
and `src/stage/light_tables.cpp`. `tenchu-rfd/src/lighting/area.rs` follows
`src/stage/area_lights.cpp` and the fixed lists in `stage0_areas.cpp`,
`late_areas.cpp`, `early_areas.cpp`, `start_gardens.cpp` and `fixed_scenes.cpp`.
Stage callbacks still choose the set and consume the resulting sites.

Compared 32,768 camera and capacity combinations across 161 set selections
against the original lists. Checked active distances, lamp contents,
light bank, flames, candles, contact positions and flame light indices.
13 Bamboo Forest captures matched the earlier renderer byte for byte.

## Return from Darkness stage and model lighting (2026-12-18)

`tenchu-assets/src/darkness/lighting.rs` reads the 35 stage banks from
the user’s DEFAULT.XBE at 0x4b4f10. `tenchu-rfd/src/lighting/{bank,model}.rs`
follows f01592ee `src/lighting/{stage,lights,nearest}.cpp` and
`src/model/local_lights.cpp`. The geometry adapter passes the same
inverse matrices as the earlier build. The source’s seventeenth dynamic
light overlaps the update flag and the first two volumes at 0x8e3490
in `config/symbols.txt`. A bounded byte copy models the overlap.

Compared 32,768 states, including changes to the light and ambient banks,
nearest pairs, model colors and shadow direction. The initial standalone
C++ comparison disagreed on stage 5. Its ten-light scan reads two entries
past the eight in `stage5Lights`. The standalone compiler reordered the
globals. Repeating the comparison with the original sequence of
`stage5Lights`, `stage5Ambient3` and `stage5Group1` from 0x4ad450,
0x4ad550 and 0x4ad560 matched the disc-based Rust reader.

## Return from Darkness lighting regions and visibility (2026-12-18)

`tenchu-assets/src/darkness/lighting.rs` reads the 104 patches and the
three raised areas from DEFAULT.XBE using f01592ee `config/symbols.txt`
and `include/light_patch.h`. `tenchu-rfd/src/lighting/{patch,visibility}.rs`
follows `src/lighting/{areas,patch}.cpp` and `src/camera/visibility.cpp`.
Sloped patches and THIT use the same plane projection. A degenerate plane
rejects a sloped patch and retains the input Y for terrain queries.
Compared 131,072 placements, including strip seams, raised floors, the
skipped tenth prologue record, solo play after split screen and strict
view box edges. The stage 3 camera task still reads its copy of the three
raised areas through the temporary room adapter.

## Return from Darkness sight and targeting (2026-12-18)

`tenchu-rfd/src/enemy/{sight,target}.rs`, `src/collision/path.rs` and
`src/lighting.rs` follow f01592ee
`src/stage/{enemy_sight,enemy_path,enemy_target,enemy_trace,enemy_alert}.cpp`,
`src/lighting/query.cpp` and `src/math/{angles,distance,vector}.cpp`.
The existing THIT and BOH queries run in that order. The model callbacks
supply joint positions and keep the hit index in the shared collision
workspace. F1 uses the actual sight test for the selected guard, including
previous visibility, target effects, light and alert state. Its stance
previews use the same range and angle calculations.

Compared 65,536 cases against the supplied sources for vision, selection,
alert counts and light volumes. Of these, 11,798 reached the terrain
query. Those isolated checks used controlled collision responses. The
five 960-tick encounters and fourteen scene sequences used the user's
disc and matched the previous build.

## Return from Darkness actor status and scheduling (2026-12-18)

`tenchu-rfd/src/actors` follows f01592ee
`src/stage/{actor_status,actor_tasks,event_transition,player_load}.cpp`
and `include/{stage,task}.h`. Rust owns actor serials, event and pause
counts, the rotating death list, inversion timers, status arithmetic and
eligibility decisions. The task adapters apply changes to the model,
ramp, suspension and fade callbacks. Compared 65,536 status cases and
65,536 screen-effect updates with the supplied code, including nested
pauses, split screen, timer expiry and cancellation by action changes.

## Return from Darkness guard decisions (2026-12-18)

`tenchu-rfd/src/enemy` ports f01592ee
`src/stage/{enemy_area,enemy_layer,enemy_decision,enemy_behavior,fallen}.cpp`
and the response codes in `include/{enemy,enemy_behavior}.h`. The fallen
list keeps the tail on removal and scans its full capacity. The layer
and distance checks use the two player distances and the original room
maps. The remaining character behavior callbacks and model actions
are dispatched by `engine/enemy.cpp`. Compared 65,536 generated cases
covering both layer selectors, area registration, patrol, investigation,
stance, alert history, input selection and clash RNG. Five controlled
960-tick guard encounters also matched the previous build, including
actor records, sampled audio, vibration and draw counts.

## Return from Darkness scene regions (2026-12-18)

`tenchu-rfd/src/events/bonus.rs` follows `stage29AreaAt` and
`stage30AreaAt` in f01592ee `src/stage/bonus_areas.cpp`. Compared
65,536 positions on each map with the recovered selector, including
overlapping openings, exact boundaries, layout and scene gates.
The F1 inspector uses these regions and the scene selector's own
conditions, intersecting room runs from the live area files with door
and height limits. Map selection follows `early_areas.cpp`,
`stage3_areas.cpp`, `garden_areas.cpp` and `stage7_areas.cpp`.
The overlay shows spatial conditions. A scene may also depend on a
signal, a facing direction, or a player action.

## Return from Darkness mission scene selection (2026-12-18)

`tenchu-rfd/src/events` follows f01592ee
`src/stage/{events,event_load,event_triggers,door_zone}.cpp`, including
the stage 0 Tesshu fallthrough, delayed starts, wall and door tests,
the separate route checks for files and captions, and draining cancelled
loads. The player, resource and task callbacks are in `engine/events.cpp`.
`tenchu-assets/src/darkness/events.rs` follows the pointers from
`caption_tables.cpp` and `event_tables.cpp` at 0x4755f8, 0x475d50,
0x4763c8 and 0x476768 in the user's executable, plus the eight stage 8
and 9 branch lists. The two unused stage 16 aliases advertise five entries
in a four-entry list. Trigger volumes come from 0x4b8978, 0x4bd1d4
and `door_data.cpp` zones at 0x4b5c70 and 0x4bf488. Compared 151,552
trigger cases against the recovered code, including delay, signals, gates,
door locks, area transitions and clear callbacks. Compared 4,830 ticks of
14 controlled scene sequences across all three heroes before and after
the port, including mode, event state, requests, caption count and draw
command count.

## Return from Darkness area streaming (2026-12-18)

`tenchu-rfd/src/areas` follows f01592ee
`src/stage/{area_change,area_transition,area_queue,area_load,area_reads,initial_areas}.cpp`
and the initial and in-game polling sites in `control.cpp` and `relocate.cpp`.
`tenchu-assets/src/darkness/areas.rs` reads file names, directories, layouts,
extra blocks and request ranges at Xbox addresses 0x4b5590, 0x4b5610,
0x4c0b18, 0x4c0b98 and 0x4c0c90. The lengths of the unterminated lists
and the nine destination table addresses follow `area_tables.cpp`,
`area_files.cpp` and the corresponding stage symbols. The bridge still
operates the draw nodes and reads SMP bindings through the resource task.
Compared 2,200 ticks of slot changes, draw modes, queue activity, flags
and rendering counts across stages 0 through 9 using populated geometry.
Invalid draw slots in unused records are rejected.

## Return from Darkness active areas (2026-12-18)

`tenchu-rfd/src/terrain/area.rs` follows f01592ee
`src/stage/{area,area_active,area_layers}.cpp`. Static and tracked
positions can use different layers. Preserve stage 3's fallthrough,
stage 7's delayed stair changes, wrapping bit shifts and the overlapping
5690 and 5700 edges of stage 30. `tenchu-assets/src/darkness/areas.rs`
reads the stage 5 masks and stage 7 passage bounds at 0x4bbc98 and
0x4be288 from the user executable. The signed -1 garden index addresses
the last draw mask at 0x4bbc94. Compared 65,536 generated combinations
of positions, layers, masks and activity flags with the recovered code,
using in-range garden indices.

## Return from Darkness sight, surfaces and camera (2026-12-18)

`tenchu-assets/src/darkness/collision.rs` reads the BOH offsets and
lengths at Xbox virtual addresses 0x4a9030 and 0x4a90b0, and follows the
stage material pointers at 0x4a6168 in the verified user executable.
`tenchu-rfd/src/collision` and `src/bodies/bridge.rs` follow
`src/collision/{archive,body,sight,surface}.cpp`, `src/stage/surfaces.cpp`
and `src/camera/collision.cpp` at f01592ee. This includes the archive
read and ready ticks, two-step sight clearance, stage-specific margins
and asymmetric camera radius adjustment. Stage scripts still use a
relocated group table. The task, resource and model adapters in
`engine/{bodies,collision,camera}.cpp` still exchange transforms,
joint positions and workspace results. Compared 7,428 probe records on
15 stages for all seven sight modes, surface queries and four camera
checks, including positions, normals, material bytes and clip radii.

## Return from Darkness body contacts (2026-12-18)

`tenchu-rfd/src/bodies` ports the active lists, ordering, geometric
tests, queries, contact priority and update pass from f01592ee
`src/collision/{body_list,contact_task,contact_query,contacts,overlap}.cpp`
and `include/{body_list,collision}.h`. Keep the single sweep at three
entries, heap children at twice the root index, squared radii sum,
segment bounding box, compound parts and distinct player and actor
scan termination. Compared 8,192 generated cases with the original
routines using the same isolated stage-hit condition. The two story
fixtures exercise the real stage geometry. Remaining actor tasks use
the pointer list published by `engine/bodies.cpp` and the pose and
contact fields exchanged via `src/bodies/bridge.rs`.

## Return from Darkness stage object collision (2026-12-18)

The BOH reader in `tenchu-assets` now exposes the unfiltered group records.
`tenchu-rfd/src/collision` follows `include/{collision,stage_collision}.h`
and `src/collision/{archive,bounds,triangle,intersection,group,leaves,trace,radius}.cpp`
with the associated search and tree includes at f01592ee. Stage callbacks
still control the active group flags and sliding-door surface masks.
Preserve repeated visits to a shared group, immediate left leaves but
deferred left branches, per-branch strict thresholds, the one-ULP facing
exception, stalled zero flags, tie order, and the old triangle index for
nearest-line results. Compared 59,424 queries on 15 stages with the
recovered functions, including normal lists in original order, caller
fields, body positions, face flags, and archive-relative triangle offsets.

## Return from Darkness terrain (2026-12-18)

The live stage uses the existing `tenchu-assets` THIT and area readers.
`tenchu-rfd/src/terrain.rs` and its submodules port `src/stage/area.cpp`,
`map_select.cpp`, `terrain_contact.cpp`, `terrain_edges.cpp`,
`src/collision/terrain.cpp`, `grid.cpp`, `grid_{cell,line,bounds,faces}.inl`
and `projectHeight` from `src/lighting/patch.cpp` at f01592ee. The
completion points in `src/stage/load_maps.cpp` and `relocate.cpp` publish
the decoded maps to Rust. Stage 0's alternate map can be cleared. Stage 30
can select unpopulated slots. Preserve truncation at negative boundaries,
the local and world projection orders, the third and fourth corner material
lookups, 20-unit step overshoot, both diagonal choices and the separate
steep contact rules. Compared the returned bytes against 16,384 cases
using the recovered routines, including unchanged output fields.

## Return from Darkness mission and equipment menus (2026-12-18)

Ported the mission and layout selector in `src/title/mission_select.cpp`
and item selection and stock setup in `item_menu.cpp` and `item_load.cpp`
at f01592ee. The remaining title callbacks still run the presentation,
including the map preview movie, item models, message timer and fade.
`tenchu-rfd/src/menu.rs` preserves the horizontal search, vertical fallback
and early exit at a map boundary. `items/room.rs` uses the signed shop
limits, ordered cursor links, simultaneous purchases and refunds, and the
original index-based icon radii. Compared the state and effect sequence of
each menu with 16,384 cases from the original callbacks.

## Return from Darkness scores, rewards and RNG (2026-12-18)

Ported the calculations in `include/results.h`, `src/results/score.cpp`,
`scoring.h`, `prepare.inl`, `unlocks.inl`, `carry.inl`, `award.inl`,
`rewards.cpp` and `prizes.cpp` at f01592ee into `tenchu-rfd/src/results.rs`
and `items/rewards.rs`. Score and reward processing still occur on the
two original screen updates. Preserve signed quantity comparisons, the
write to the next prize list on overflow, Tesshu's transposed item lookup
and the separate per-layout ranks and shared best time. The bonus mission
looks past the master prize table into zero padding, verified in the
supported Xbox executable at 0x4ecea0. `src/random.rs` implements the
VC7.1 generator per game, with the integer product preceding conversion
to float in `src/math/random.cpp`. Compared 1,024 cases against the
recovered functions, including progress, prize lists and final seeds.

## Return from Darkness inventory (2026-12-18)

Ported `src/items/{carried,loadout,selection,storage,starting,save}.cpp`
from f01592ee to `tenchu-rfd/src/items.rs` and `items/stock.rs`.
The metadata in `items/tables.rs` is transcribed from `defaults.cpp`,
`limits.cpp`, `menu.cpp` and `icons.cpp` in that directory. These are
costs, restrictions, grid links and tile indices. All artwork still comes
from the user's disc. The original presets have no reader. Preserve
the eighth slot's overlap with the pickup fields, the single copied
co-op starting item, the order of stance tests and the different cursor
updates on use, consumption, removal and refund. A missing discard stops
at the end of the bag. This has the same no-change result without the
original out-of-bounds search. The stage callback runs only after the
stance check. Fixed item counts and atomic edits are handled in Rust.

## Return from Darkness campaign and practice (2026-12-18)

The mission order, reverse lookup and skill logic in
`tenchu-rfd/src/campaign.rs` follow `src/stage/skills.cpp` and
`include/character.h` in the supplied f01592ee source. Stage labels
follow `src/title/debug_menu.cpp`. Mission lists use the limits in
`src/title/mission_select.cpp` plus the prologue, bonus and training
routes in `src/stage/mission_menu.cpp` and `src/title/menu_flow.inl`.
The practice entry hands the selected mission to the title's normal
phase 100 fade and close, then uses choice 10 in `src/stage/title.cpp`
to load player resources, the hook, the retry inventory and the scene.
The direct-load fixture accepts the event choice in
`src/stage/event_choice.cpp` and the lesson in `src/stage/stage_lesson.cpp`.
It verifies entry only.

## Return from Darkness Rust progress and save tasks (2026-12-18)

The payload layout, hero stock, ranks, skill flags and defaults in
`tenchu-rfd/src/save.rs` follow `include/save.h` and `src/save/progress.cpp`
in the supplied f01592ee tree. The 0x434 bytes exclude the 24-byte prefix
used by the options menu. `storage.cpp` checks the digest after reading
the payload and restores the previous voice setting only on success.
The portable signature remains SHA-256. `save/transfer.rs` follows
`auto_load.cpp`, `manual.cpp`, `warnings.cpp` and `message_draw.h`.
Preserve switch fallthrough, the 60-tick reading and writing displays,
shared versus assigned-pad confirmation, and the deletion on accepting
the unreadable-file notice. The local slot always has room for one file.
The desktop persists completed writes atomically. Account and dashboard
flows are outside this offline save path. The remaining task scheduler
and sprite renderer use the small adapter in `engine/save.cpp`.

## Return from Darkness Rust input (2026-12-18)

The Rust controller readers in `crates/tenchu-rfd/src/input.rs` and
`input/codes.rs` follow `src/system/{controller,input,input_codes,poll_input,shared_input}.cpp`,
`pack_controller.inl` and `src/math/angles.cpp` from the supplied
`tenchu-3-decomp` at f01592ee. Preserve the three setup polls, the two
independent repeat delays, the square stick thresholds and the 16-bit
wrap after combining controllers. The Xbox reads both motors from the
large motor byte. Code recognition on the title uses the previous shared
sample. The temporary adapter copies the results to the remaining tasks
and reads back the pause menu's stick-history reset and injected Start.
The build omits the four replaced input translation units.

## Return from Darkness inspection camera (2026-12-18)

The device's view and projection matrices follow `system/frame_update.cpp`
and the viewport split in `model/frame.cpp` from the pinned Xbox source.
The inspection camera changes only the first world pass. Its fixed function
transform and uploaded shader rows use the same conventions as
`model/passes.cpp` and `model/legacy_draw.cpp`. The original matrices,
culling and motion checks remain active in the game. The player trail
uses logic positions. Sight overlays use the horizontal range and angle
multipliers from `stage/enemy_sight.cpp` before terrain occlusion.

## Return from Darkness mission tools (2026-12-18)

The optional tools use the same pinned Xbox source as the application.
Actor slots follow `stage/enemy_roster.cpp`. Position copies follow
`stage/stage_lesson.cpp`, and removals use `runEnemy`'s pending request.
Floor snapping and picking combine `stage/enemy_floor.cpp` and
`collision/grid_line.inl` with the original triangle query. Placement uses
`stage/enemy_spawn.cpp` with an existing actor's type and response ID.
For editor spawns, `stage/enemy_update.cpp` takes the dynamic branch even
on built-in stages with no spare placement entry. Offscreen actors edited
or explicitly kept active use `model/playback.cpp`'s bone evaluation to
keep their collision bounds and animation anchors in world coordinates.
Defeat uses the case for action 23 in `stage/damage_dispatch.cpp`.

The editor uses `items/carried.cpp` and the callbacks at
`stage/item_callbacks.cpp`. The seven-slot limit includes the hook.
It preserves equipped weapons, special items and deferred HUD operations.
The build instruments damage credit and armour at the original deduction
and protection checks. Sight, alert and activation controls use the original
enemy sight, target, area and behavior loops. The overrides are local host
features and disabled by default.

## Return from Darkness desktop integration (2026-12-18)

From the same f01592ee source, `include/input.h` and
`src/system/pack_controller.inl` define button bits and signed stick
directions. The desktop maps these through the existing control bindings.
`src/audio/stream.cpp` creates an output stream only when the decoder
first reports ready during a mixer update. The port reports the stream
ready after the first service call, even if playback was requested earlier.

`include/save.h` and `src/save/{storage,progress,auto_load,manual}.cpp`
define the 0x434-byte payload, its defaults and the save and load tasks.
The host verifies its portable 32-byte digest before committing the file.
A private disc fixture navigates the localized Options pages, changes
difficulty, writes progress, then checks that a new session loads the
changed difficulty and recognizes a damaged payload. A separate title
capture goes through the desktop command and GPU readback.

## Return from Darkness movies (2026-12-18)

The f01592ee application's movie controller supplies clip paths, playback
ticks, looping, mix-bin levels and render surfaces. The portable XMV v4
reader in `tenchu-rfd/src/movie.rs` uses the disc's packet lengths, picture
timestamps, WMV2 flags and interleaved PCM. FFmpeg's `libavformat/xmv.c`
from the pinned nixpkgs source served as a format reference. The decoder
is `wmv-decoder` 0.2.0 (MPL-2.0). Tutorial video has 176 coded rows
and 168 visible rows. The tenth WMV2 picture of the first OP_NTSC packet
ends one word beyond its declared video span. The decoder needs that
word to finish the picture, so PCM starts immediately after it.

Private checks decoded all 42 disc movies through completion or a loop.
ATVI and ED PCM matched FFmpeg byte for byte. OP also retained the audio
at the packet boundary where FFmpeg omitted a block. Sampled luma from
ATVI, MANOME and OP was compared against FFmpeg during development. This
does not establish exact video matching or console playback timing.

## Return from Darkness renderer (2026-12-18)

The Xbox renderer recognizes deferred draws by their inline vertex
addresses in `include/draw_queue.h` and `src/draw/flush.cpp`. The original
slot numbers in `src/stage/{player_hud,health_bars,item_controls,stealth_gauge,mini_map}.cpp`
identify the gameplay gauges and items. `drawLetterbox` in
`src/draw/screen.cpp` specifies the two solid rectangles and their depth.
`src/system/frame_render.cpp` orders capture and history before the 2D
queue. PC post-processing reuses the Gaisen and T2 renderer after converting
the game color to linear RGB and resolving the nearest depth. The optional
occlusion pass uses a 10:1 scale between PS1 and Xbox stage coordinates.


The optional filters use the existing desktop renderer's
`renderer/materials.wgsl` close-up curves with Xbox sampler coordinates
and texture alpha. `src/model/frame.cpp` case 13 in the supplied source
composites the preceding stencil before clearing it for current actors.
Keep that input separate from the current depth and stencil, as well as
the previous capture and motion history, when repainting a paused tick.


The same f01592ee revision supplies the nine readable
`src/model/shaders/*.vsh` programs, `src/model/shaders.cpp` declarations,
`tools/vertex_shader.py` operand syntax and instruction validation, and
`include/render.h` state values. The build translates the instructions
to WGSL, retaining simultaneous reads, register masks, palette offsets
and the r12 position alias. WebGPU performs viewport transformation and
perspective division. Fixed-function paths use the packet vertex formats,
texture operations, fog, depth and stencil state. Capture and history
follow `src/draw/screen_capture.cpp`. The final display pass applies the
game's channel ramps after blending.

`src/stage/sky_tables.cpp` selects landscape -1 for Bamboo Forest and
other stages. The original layout in `config/symbols.txt` places the four
SkyRegion records at 0x479380 and LandscapePreset[0] at 0x4793c0.
The preceding 28 bytes therefore supply a zero texture count and nonzero
row count. The build makes that specific read explicit. Otherwise a
different linker layout can fault at the division in `stage/landscape.cpp`.
Private GPU captures cover the title, character menu, stage 26, Ayame's
mission preview, equipment, loading, stage 1 and HUD.

## Return from Darkness application and devices (2026-12-18)

The source input for `tenchu-rfd` is the supplied Xbox decompilation at
[Fuuzetsu/tenchu-3-decomp f01592ee](https://github.com/Fuuzetsu/tenchu-3-decomp/tree/f01592ee288a91eee4c86583eef0025142dd3818).
The sibling checkout and its documentation were used read-only. Nix pins
this same revision and verifies the archive. The build uses its headers, shader
program descriptions and translation tools. The reference project's match
count of 5,899 covers its Xbox build. It does not establish the behavior
of a different compiler, math library, device adapter or platform.

- `packaging/rfd.py` prepares headers for the local adapters. Cargo compiles
  these with Clang for 32-bit linear memory to retain the game's pointer
  layout and packed file references. The two linker
  aliases into MissionStats use the character fields at offsets 16 and 44.
  Native builds translate the linked module to C with WABT wasm2c. Browser
  builds instantiate that module directly. Generated files stay in the
  Nix store or Cargo output directory.
- `src/system/main.cpp`, `system/disc_error.cpp`, `system/font_startup.cpp`,
  `model/shaders.cpp` and `audio/thread.cpp` have host replacements. The
  application follows `system/frame_update.cpp` and `system/frame_render.cpp`
  at 60 Hz, including the game's task and packet
  submission order. The mixer runs at 30 Hz and outputs 48 kHz stereo.
  `engine/folded.cpp` follows `config/symbols.txt` at 0x13c50, 0x22f120
  and 0x22eb40. The remaining platform services implement the interfaces
  declared in the reference headers. No Xbox SDK or retail library code
  is linked. The console network adapter reports offline.
- The existing XDVDFS reader verifies a user-provided game partition and
  title ID 41560026. DEFAULT.XBE SHA-256 is
  `e7a2909056a56f38f857d9abb23724a10ae377b7dc39de3522ecac9e8915faef`.
  The warning DDS at virtual address 0x434d28 comes from that file at run
  time. Archives, DDS artwork, WMA tracks and movies come from the disc.
  Z: is an instance-local cache. The original save task uses a separate
  portable U: payload with SHA-256 in place of a console signature.
- The owned-disc prologue test exercises startup, input, title music,
  character selection, loading, stage 26, a cutscene and analog movement.
  It checks the spawn against `stage/player_starts.cpp` entry 16. It uses
  immediate movie end-of-stream and has no renderer or retail replay.
  The PS1 reference repositories supply the project's existing validation
  tools. They contain no matching Xbox game implementation.

## Demo characters and regional HUD artwork (2026-12-17)

The resource readers reuse the existing portable ISO/AFS, TPD/TIM, MAD/AMD and
PS-X executable parsers. Read-only references were `tenchu-decomp`'s
`tools/extract-demo.py`, demo symbol tables and `src/main.exe` HUD/motion sources,
`tenchu-viewer`'s texture and motion readers, and the scalar character/motion
lookup already checked against `tenchu-decomp-glitch-research`. No disc bytes or
reference repository files are imported into Git.

PAPX-90029's active `GAME.EXE` HumanData at `0x8007f8cc` and common registrations
at `0x8007dedc` identify TUZI `0x82`, KIMEN13 `0x60`, ONIKERAI `0x61` and ONIKUNO
`0x62`. TUZI occupies JOUKA `IE_1` slot 13 in the demo and is absent from that
retail RNK layout. Its stage directory is at `0x80010afc`, order 2; CASTLE is at
`0x80010b88`, order 7. The importer therefore uses COMMON/RIKIMARU plus STAGE2
or STAGE7 AMD banks, not the unused ACTIONS bank with conflicting IDs. The shared
guard clip 192 is identical in the RIKIMARU and AYAME banks. Character registrations take priority over common actions. `IMAGE/TIM.TPD` supplies each
model's own texture/palette data. The gold ONIKERAI appearance was compared with
Gaisen's guard in matching model-preview captures. Host AI, equipment and voice
fallbacks apply; this is not a demo campaign or a claim of demo gameplay parity.

RNK SLPS-01272 `GAME.EXE` places PutNumber at `0x8003cc74`, PutStrain at
`0x8003cd38`, PutLifeBar at `0x8003ced0`, PutLifeBarS at `0x8003d0e4` and the
64-byte bar styles at `0x80082f2c`. Verified bar masks are `(-27,2,58,4)` and
`(-27,-3,54,6)`, mask RGB `(24,20,16)`, number glyph width 4/advance 6, and the
low-health flash threshold is one seventh on odd source clocks. The retail
52-image `IMAGE/IMAGES.TPD` supplies bars 6/7, digits 19 and Ki images 20/38/39.
Its SHA-256 is `68f4528cc2bad464ddfa617a30eba3013455743a7e59d64326b9f678be6d60bd`;
the demo bank differs and is never used as an RNK fallback. Both supplied USA
SLUS-00706 Rev 1 and Europe SLES-01374 SA discs use Ki images 46–49 in
`IMAGE/IMAGES.ARC`. Resources stay separate from the host VRAM.

This option changes artwork: Gaisen's Ki detection/scaling/blink and distance
number remain in use. RNK's red symbol covers both of Gaisen's alert states,
and the five host enemy bars remain available instead of RNK's four. Missing
resource discs fall back to Gaisen. Owned-disc checks cover all four imports,
player/enemy replacements, health/alert and pixel/sharp-text combinations.
Review captures remain outside Git under `private/dec17-feedback`.

## Optional stealth camera (2026-12-17)

The PAPX-90029 GAME.EXE critical-camera table at 0x80080984 contains three
position/reference pairs; the same first pair is present in SLPS-01272
GAME.EXE at 0x80082d20. Earlier demo PSX.EXE symbols name CamPosCriticalHit
at 0x8008e088 (see the read-only tenchu-decomp reference symbol tables).
This option is a new presentation transition, not an assertion that the
retail camera was removed for performance or a restoration of demo code.
It retains Gaisen camera selection/RNG and uses the existing ground_ray
query with its own cursor. Easing advances on nominal logic ticks and
render sampling is read-only. The transition orbits around a blended focus so
large camera cuts keep the subject framed. Source ground-ray results at time
4096 mean the path is clear, not a shortened final sample. The camera and
gameplay state remain separate.

## Severed wound effects (2026-12-13)

T1 reuses the port's `Effects::gore_world` and `Effects::step` in an isolated
scene for the two wound positions. See `../tenchu-decomp/src/main.exe/MOTION.C`
(the death emission window), `EFFECT.C` (`SetGore`, `DrawGore` and `DrawImpact`)
and `../tenchu-viewer/src/effects.rs` (impact image 12, scale, rotation and
frame timing). T2 reuses the native `Event::Blood` spurt, including the
three scheduled point waves and the normal contact and fading code.
Placement on both ends, strength, duration and independent cosmetic RNG are
port features. Neither engine borrows source effect slots. Comparison
captures from the locally supplied discs stay outside Git in `private/spurts`.

## T1 movement audio (2026-12-13)

`../tenchu-decomp/src/main.exe/sound.h` and `MOTION.C` use
`SE_ACROBATIC_MOVE` (0x13) for directional rolls and dashes, climbing and
the crouching backflip. Compare the ledge and roll branches in
`../tenchu-decomp-glitch-research/tools/tenchu-sim/src/hang.rs` and
`input_fsm/rules.rs`. The first three actions get separate optional audio
rules at emission. The backflip keeps the shared recording.

## Death replays and observation (2026-12-13)

The owned Gaisen MAIN character registrations give both Hikone (0x8d) and
Bizenya (0x94) clip 422. STAGE11's health threshold and the discussion in
`../tenchu-decomp-glitch-research/tools/tenchu-sim/src/scenario.rs` distinguish
Hikone's knockdown from a completed kill. See also the HIKONE CAD notes in
`../tenchu-decomp/docs/psx-sym.md`. The existing AMD reader (compare
`../tenchu-viewer/src/motion.rs`) and preview fixture were used to check both
heroes. T2 JP civilian kinds 61, 65, 67 and 6b (hex) register the seated 725
pose at action b00. Only optional presentation catalogues omit these clips.

Owned STAGE1, STAGE7 and STAGE10 scripts cover Hanbe's victory/loss scenes,
Onikage's Mission 9 entrance and the opening Mission 4 boss fight. Gaisen
ESD 2/3 use live target and player bounds before replaying MOT_DEAD. The
optional dismemberment timing and post-death boss withdrawal are port
extensions. T1 stars follow the existing Effects::gore_at Impact(2) sprite
and additive draw mode. Music rows follow `../tenchu-decomp/src/main.exe/music.h`.
Mission 4 starts on 111 before 126, so observation can need the stage row
without a preceding request for it. No disc data or screenshots are bundled.

## Switchable resource discs (2026-12-13)

The PS2 readers and character labels come from this repository's v0.50.1
Wrath of Heaven importer. See the original asset and combat notes below.
The updated readers share the Xbox importer's stage, rig, motion timing and
host combat paths. PS2 key rotations are conjugated at the decoder boundary.
The supplied US SLUS-20397 image was checked alongside the Xbox game
partition. Character discovery walks 16-byte-aligned MDSP records in
`ARC/CHARA.BIN` and keeps their offsets as identities. The importer does
not require a fixed number of models.

## Xbox Return from Darkness resource import (2026-12-12)

The source is the privately supplied Xbox game partition with XBE title ID
`41560026`. The disc reader checks for the XDVDFS descriptor at sector 32
relative to either the image start or the Xbox game partition at sector
`0x30600` before reading any ISO-9660 volume. See
[XboxDev's full-disc layout notes](https://github.com/XboxDev/extract-xiso/issues/32)
and [XDVDFS](https://xboxdevwiki.net/XDVDFS). The directory word links were cross-checked
against the local `tenchu-3-decomp/tools/extract.py` and that project's
research notes. The older PS2 importer in this repository and private
`tenchu-native-wrath-assets` observations helped identify shared structures.
The T1 and T2 adapters retain this project's ordinary scalar host paths.
No code or media was copied from sibling repositories.

- The Xbox ConnectFile directories and member sizes were checked against
  the ISO. M.CON supplies S4 parts, skin indices, bind matrices, DDS textures,
  alternate palettes and the V2 tracks. The primary body packages and the
  gallery use the same identifiers. The S4 bind tree is in traversal order
  while motion tracks are keyed by joint ID. Cross-checked the four model
  face counts against `tenchu-3-decomp/tools/check_mesh.py` and the disc.
  The non-shadow materials of `pl01` contain 5,573 nondegenerate strip
  triangles and eight triangle-list faces.
- The supported DEFAULT.XBE's player records and action tables select the
  banks and speeds. Its melee events and combo tables supply attack frames
  and damage. These file offsets are specific to the checked build. Rig
  reduction, rest-pose alignment, directional host slots, foot tracking
  and gait timing are local adaptations. The walk period is derived from
  the two extremes of foot separation at the disc speed. The cyclic
  correction offsets the residual fore/aft motion without changing actor
  velocity. Dash and contact timelines keep their original tick counts.
- The shared SMP files contain their own layer groups. The extra ST29 and
  ST30 segments come from G.CON with T.CON textures. BOH offsets and lengths
  are from DEFAULT.XBE at file offsets `0x499490` and `0x499510`. BGH ground
  grids, including ST16's shared ST00 grid, were checked on the same disc.
  The host engines handle collision queries and guard behavior. See the
  stage and placement notes below for starting positions.
- E.CON and S.CON pair MLP prefixes with MLS tails. The S.CON soundtrack
  uses fixed-size ASF packets. The game passes their WMAv2 payloads to
  [oxideav-wma](https://github.com/OxideAV/oxideav-wma) through oxideav-core.
  A private FFmpeg comparison of AM01 found a two-block decoder delay.
  Removing it and clipping to the ASF duration aligned the streams with
  a correlation of 0.998 over the sampled left channel.

All proprietary data is read locally. Private catalogue scans, decoded audio
and screenshots stay outside Git. The tests exercise imported resources and
host rules, without claiming Xbox campaign or retail gameplay parity.

## Direct multiplayer rooms (2026-12-12)

The [Return from Darkness recompilation's online guide](https://github.com/Llamapixels/TenchuRFDRecomp/blob/v0.1.6-alpha/docs/release/ONLINE.txt)
informed the request for join codes and automatic forwarding. This
implementation uses the existing T1 room protocol and GGRS rollback. Its
invite format includes an IPv4 address, TCP port and random room key. It
uses [STUN Binding](https://www.rfc-editor.org/rfc/rfc8489.html#section-14.2)
for address discovery and UPnP IGD WANIPConnection or WANPPPConnection
for a single TCP lease. The LAN option uses neither. No recompilation
code, Xbox services, game data or sibling-repository code was imported.

## Remembered Experiment equipment (2026-12-12)

The opt-in F1 feature from `ecf06d8d` now remembers explicit equipment edits.
The two read-only decomp checkouts agree on `src/main.exe/ResetInventory.c`
and `ITEM.C`. The first initializes persistent stock and the second handles
live item counts including ITEM_INFINITE. The viewer's `src/world_items.rs`
covers active item instances separately. These settings apply after mission
loadout construction and leave the campaign stock and active item systems
alone. Gaisen reuses the live editor's HUD selection repair. Native T2 uses
its own inventory IDs and `Inventory::set_amount`, including the separate
resurrection count. Item persistence now has its own switch. The optional
fixed-count mode restores edited slots after item updates and before HUD
selection. Normal consumption remains the default. The fixed quantities
come from preferences on each tick and stay out of checkpoint data.
The feature imports no sibling code or disc data.

## Execution alert cleanup and Mission 9 identity (2026-12-11, #82 follow-up)

Mortimer's edited feedback corrects the intended male demon from ONIKERAI to
KIMEN13. `../tenchu-decomp/src/main.exe/game_types.h` assigns 0x60/0x61, and
`src/trial.exe/EDITORUTIL.C` labels them demon/sword and demon/spear respectively.
Owned Mission 9 character definitions and animation registrations are checked in
the focused fixture: KIMEN13 carries KATANA_1 (0x1c), ONIKERAI carries NAGI
(0x27). KIMEN13 joins both original/imported execution families. ONIKERAI now
requires the separately requested, default-off toggle; opting in also permits
its rear animation to use the execution decapitation slider. Older settings
without the toggle deserialize to off. Ordinary dismemberment remains independent.
This supersedes the narrower ONIKERAI assumption recorded below for v0.45.0.

The Mission 9 fixture also exposed a stale `items.dog_actor` slot after the
initial model-loading actors are removed in `game/setup.rs`. The first guard
can reuse that slot. Actor edit/kill protection now also checks that the actor
is the summoned dog (0xa9), retaining protection for actual dogs without
blocking an ordinary guard. This changes editor eligibility, not source setup
or the dog item's lifecycle.

Read-only `THINK.C::StateTransition` in the decomp and glitch-research copies
resets StrainRatio when the player's collision actor updates. The optional paired
execution removes that collision body immediately, bypassing the reset and
leaving the KI combat value at zero. The source StageEnd branch also retains
combat-phase flags and repeatedly faces/backs away from the corpse. The optional
execution path now resets alert/KI each tick, clears guard combat phases and
queued movement/attacks, and sheathes at a free stance. Existing paired motions
finish without interruption. Nearby live actors contribute their ordinary
positive distance to KI; zero separation is clamped to one to avoid encoding a
combat alert. The completion/death-voice state already stored in saves keeps this
cleanup active after the attacker finishes. Live death scene observation retains
its explicit return-to-patrol behavior with player detection disabled.
Source-default StageEnd and player stealth kills keep their existing transition
path. No source AI is claimed for this explicitly optional behavior; the viewer
animation representation remains unchanged and reference repositories are not
modified. Running the expanded fixtures with overflow checks also reached the
existing SoundEx vertical-distance subtraction at i32::MIN. It now explicitly
wraps, preserving release arithmetic; the SEMNG.C/PlaySE oracle includes that
edge instead of letting debug builds panic.

## T1 Game Over poems (2026-12-12)

Both decomp trees' `src/main.exe/game_over_screen_.c` and `images.h` select
`DEMO/GOV_<language>_<r/a>.ARC` entry 0 for the grave and entries 1–3 for the
additively blended poem at centered y offsets 0, 20 and 40. The localized
title is entry 0 of `GOV_<language>.ARC`. Read these TIMs from the player's
disc at startup and language changes. Use the fully revealed skip frame with
the port's immediate retry/menu actions. No transcription or bundled text.

## T1 game-over grave backgrounds (2026-12-11)

`../tenchu-decomp/src/main.exe/game_over_screen_.c` selects `Gov_<language>_<r/a>.ARC`
entry 0 for the grave background and `Gov_<language>.ARC` entry 0 for the title.
The owned disc's `GOVER_R.ARC` / `GOVER_A.ARC` backgrounds are pixel-identical to
all four localized versions. The port reads those images from the user's disc,
retains the existing campaign retry/menu behavior and makes it available without
waiting through the original title animation. Frontend raster/GPU comparisons
cover both heroes and all languages; packed/unpacked HD frames match exactly.

The optional artwork-v5 paintings were generated with imagegen using those
owned backgrounds as composition references. The two generated files and their
hashes are documented in `artwork/provenance.json`; reference images, exported
TIMs and verification captures remain outside Git and outside the artwork pack.
Modern High/Ultra already enable replacement artwork. Original still disables
it, and the two grave showcase entries keep comparisons in the visual catalog.
Browser artwork preparation includes both identities in the menu boot set.

## Combat-style loading and presentation (2026-12-11)

The supplied v0.42 report and corrected feedback identify a temporary slowdown
across T1/T2 switches. The real application switch rebuilt the unchanged selected
body through `Appearance::build`, including artwork-pack reads. With the supplied
body/weapon settings this took 231–234 ms per switch locally. Reusing the existing
appearance when the rendered body and scabbard identity are unchanged reduces it
to 2.3–2.6 ms across six switches. New weapon geometry still takes the full path;
changed scabbards still refresh the player. A full rebuild comparison covers
rendered vertices and bound materials. Motion caches/interpolation are reset.

Only the host time spent preparing the style is excluded from the next display
interval; already-pending logic ticks and fractional phase are preserved. This
also applies to the native T2 switch. No source tick, RNG, motion, collision or
AI arithmetic is changed. The isolated Linux Vulkan fixture measures the first
60 presented frames, including active movement/attacks/audio; it explicitly
waits for GPU completion and is not an ordinary-play/BizHawk parity recording or
a test of the reporter's Windows driver.

## Enemy execution variants and death halt (2026-12-11, #82 follow-up)

The T2 importer now includes all seven registered pairs at 0x920–0x926 /
0xb10–0xb16. The event-table order is drawing, falling, crouching, front, back,
right, left; the animation-action order is front, back, right, left, falling,
crouching, drawing. This mapping is verified against the owned JP/EU registries,
`../tenchu-2-decomp/src/shared/actor_attack_start.inc`, `actor_attack.inc`,
`actor_death.inc` and `src/game/datamng.bin/stealth_events.c` at
7ea7aee6d9b5f3f3dd886b6d7139be6f152d96e8. The existing importer retains authored
30 Hz timing. This optional enemy selection plays those full paired animations
from the existing rear-facing grounded trigger; it does not import T2 enemy AI.

The four original action IDs and event slots remain stable. Extra enemy pairs
append at 0x73c–0x744 / 0x112c–0x1134; extra player event slots follow the enemy
tables. Source bone/root conversion remains the existing scalar implementation,
checked against `../tenchu-viewer/src/motion.rs`. T1 halt/state behavior was
rechecked in the read-only decomp and glitch-research MOTION.C/CHRANIM.C copies.
The optional enemy trigger enters StageEnd immediately and retains it through
pair completion/interruption so guards stop fighting the dead player.

Execution decapitation is restricted to rear animation pairs and distinct from
ordinary combat-death dismemberment. MAIN.EXE character table 0x80088a8c identifies
ONIKERAI (0x61) with NAGI (0x27), a polearm. Its explicitly requested execution
animations remain available, but its execution cannot remove the player's head.
Other non-ninja actor kinds cannot initiate this feature. No game assets or
reference-repository files are included or modified.

## Mali scene-shader compilation (2026-12-11, #173)

The supplied v0.40.0 Android report identifies realme RMX2151, Android 12,
Mali-G76 MC4 and driver r26p0, with startup stopped at the first opaque scene
pipeline. Its 20,000-byte attachment is truncated. The recovered partial native
trace shows the main thread waiting in Mali's `cmpbe_v2_compile_multiple_shaders`
from wgpu's Vulkan render-pipeline creation; the faulting thread is missing.

Independent compilation with Arm Performance Studio 2026.5's Mali Offline
Compiler 2026.5.0 (Bifrost r51p0) reproduces SIGSEGV for our alpha fragment entry
on Mali-G76. Both software-checked and native-robust image-load variants fail;
the opaque entry succeeds in this newer compiler. The same failure and workaround
reproduce with the v0.40.0 shader composition. This is evidence of a shader
compiler defect, not proof that the reporter's earlier opaque failure is resolved.

The authored workaround removes the redundant `SurfaceMaterial.semi` return
field. `prepare_material` already discards fragments whose per-texel transparency
does not match the requested pass. `shade` can therefore use `translucent_pass`
when constructing alpha, while preserving the independent blood coverage value.
Its depth/sky early returns occur before this alpha calculation. The portable
WGSL change retains Vulkan and does not disable runtime bounds checks.

The optional Linux fixture composes the runtime source and uses pinned Naga 24's
SPIR-V 1.0 writer with the flags/bounds policies in
[wgpu-hal 24's Vulkan adapter](https://github.com/gfx-rs/wgpu/blob/wgpu-v24.0.5/wgpu-hal/src/vulkan/adapter.rs).
The external [Arm compiler](https://developer.arm.com/Tools%20and%20Software/Mali%20Offline%20Compiler)
and all reports/captures remain outside Git. This renderer work reuses the
existing presentation implementation and GPU fixtures; it imports no gameplay
algorithm or assets from the sibling decompilation/viewer repositories.

## European chapter and prologue narration (2026-12-03)

The optional cutscene language also selects complete chapter/prologue resources
from the user's European disc. The hash-verified regional `GAME.EXE` introduction
bodies are JP `0x80062b90..0x8006320c` and EU `0x80061484..0x80061b60`;
`MENU.EXE` prologues are JP `0x80110dac..0x8011123c` and EU
`0x8010fdcc..0x8011025c`. The recovered Japanese C in read-only
`tenchu-2-decomp/src/game.exe/introduction.c` and `src/menu.exe/prologue.c`
was reviewed at `2e2218f30a5383eb437b344f54d5cdbc52e03974`. European MENU.EXE
SHA-256 is `0fa5e5de3e77aafba47c50fa5d61bd0f6f2327387da3d4fd88f5fd171652f82f`.
Existing native menu parsing remains restricted to the Japanese executable;
only the prologue accepts the separately verified European menu image.

The European GAME/MENU narration tables at `0x8007f3f4`/`0x8012ddc8` are
identical, including cue117 for the prologue. The existing BCD sector reader
selects `NARAT_E.XA`; Japanese `NARAT_J.XA` and tables remain unchanged.
All narration audio and images are owned by the loaded content. A later language
or disc-list change does not replace active resources. Missing regional resources
fall back as a whole at construction. Neither introduction state nor prologue
state gains serialized fields; these campaign presentation phases remain outside
gameplay/story checkpoint coverage.

European chapter titles draw both halves of each heading slice: the source
Y positions are -50 and90, retaining the original full-slice pivot. Narration
uses the same16 reversed columns but launches at floor((index+1)*100/3), versus
Japanese40-tick intervals. PAL narration presents every3 nominal50Hz vblanks;
prologue columns launch every25 updates and present every2 vblanks. Japanese
narration and prologue remain15Hz. A rational host accumulator preserves these
rates independently of rendering. Audio completion and resume use the selected
source's elapsed time. The source control-bit difference is translated at the
presentation boundary so Start/Circle and Start+Select retain their existing
Japanese campaign meaning. Campaign identity, objectives, inventory and RNG
are not replaced by the narration option.
European GAME/MENU graphics initialize320×256 with a160/128 drawing center.
The shared canvas now accepts this regional extent; its existing320×240 default
and160/120 center are unchanged. Full source background quads reach all four
viewport edges, retaining the existing4:3 presentation rectangle.

Private checks adapt the existing introduction/prologue Unicorn recorders to
reviewed European addresses, retaining their supplied resource, input, XA and
draw boundaries. These execute original instructions, including fades, column
launch/expiry, held/released inputs and exits. They are isolated source fixtures,
not retail ordinary-play recordings. The existing JP traces remain regressions.
Regional asset/host checks compare decoded PCM, full unskipped playback,
load/fallback, active-language ownership, exact nominal clocks and campaign
transitions. Matched disc-artwork captures remain outside Git. Calligraphy is
still Japanese; no translated subtitle asset or generated dialogue is bundled.
Training lessons are separate: source table layouts, two target coordinates and
22 of28 used narration durations differ. They retain the Japanese source.
Graphics presets and demo selection do not change the language preference.

## European campaign movies (2026-12-03)

The user's hash-verified European `GAME.EXE` has the campaign movie frame table
at `0x80083c60`, referenced by its `RunMovieSequence` at `0x80061b60`.
The read-only Japanese `tenchu-2-decomp` `src/game.exe/movie_sequence.c` remains
the reference for the existing default path (`0x8006320c`, table `0x80085ba0`),
reviewed at revision `2e2218f30a5383eb437b344f54d5cdbc52e03974`.
The European instructions confirm the same final-frame-minus-three cutoff;
its regional confirm bit differs, so optional English presentation deliberately
keeps the active Japanese campaign's existing skip/quit controls.

All ten campaign STR files have consecutive frame numbers at a nominal ten CD
sectors per Japanese frame and nine per European frame. When a European frame
start collides with an XA sector, its header occupies the following sector;
the next frame returns to its nominal position without cumulative drift. Every
shifted header is checked against that preceding XA sector. Decoded audio and
complete file extents independently confirm the 150-sector/second cadence. Playback uses that encoded cadence on the host's unchanged 30 Hz clock:
15 frames/second for JP and 50/3 for EU. The 25 Hz in-engine scene clock does not
apply to STR movies. No renderer costs or dropped presentation frames determine
movie progression. Original title movies retain their original path and cadence.

The existing portable STR/MDEC and XA decoders read the whole selected regional
movie, retaining its 320×240 JP or 320×256 PAL decoded image in the existing
4:3 movie viewport. Its open disc handle remains attached for the movie's lifetime; changing
preferences or removing the remembered path cannot splice Japanese sectors into
an active European stream. Missing/unreadable European resources fall back on
load. Movies already sit outside savestate/rewind coverage, so checkpoint schemas
are unchanged. Asset fixtures inspect every frame-start header and decoded XA
extent; host fixtures compare every decoded frame of movie 1 in both regions,
original cutoffs, PCM source identity, live preference/disc-list changes,
next-sequence transitions, elapsed audio seek position and held/skip/quit inputs.
These checks do not claim hardware pixel parity or ordinary-play validation.

## Optional European English cinematics (2026-12-03)

Host pacing follow-up (2026-12-12, #174). The existing 30 Hz recording uses
six updates for five European story frames. Waiting a full 30 Hz interval
for each update delayed the first frame in each group to 66⅔ ms. The host
now splits the first 40 ms into the original input-only tick at 33⅓ ms and
the remaining 6⅔ ms, then schedules four 40 ms frames. Interpolation spans
the split and audio seeks use the same deadlines. This is host scheduling
code. Scene data, script steps, recorded tick order and save formats are
unchanged. The disc-backed timing fixture compares E113 at 10, 25, 60 and
144 display updates per second with direct playback and checkpoint bytes.

This extends the existing EU Toda event importer to the 141 event IDs reachable
from the JP campaign starts through next/failure links. The user's JP and EU
`GAME.EXE` sequence records have identical event identities and link topology;
the one differing gameplay objective coordinate remains owned by the JP game.
Every reachable EVT has the same explicit area in both editions. Only 14 scenes
have equal wall durations at 30/25 Hz, and only two camera tracks are identical.
Consequently the option uses the complete EU scene and its own XA descriptor,
rather than stretching English dialogue over Japanese tracks. EU scripts have
zero caption commands/text offsets; JP has 1,339 captions across 133 of these
scenes. English subtitles and training dialogue are not supplied. Chapter/prologue
resources are covered by the later regional narration work above.

Read-only `tenchu-2-decomp` revision
`cb50ec5389466a2ae97ea638f875da8720c42f5d` supplies the existing scalar story
and map references. Comparing its compiled objects' relocation masks against
retail EU instructions confirms `map_object_load` and `map_load` at EU executable
file offsets `0x3a2d0`/`0x3574c` differ only by relocated references. Their event
sequence/variant selection is therefore shared. Story rotation, spline-control
and face-update routines also match after relocation. Model names retain the
existing EU catalog mapping that omits JP SAKI, and the five particle rule tables
used by the existing EU importer remain byte-identical. No sibling repository
or source architecture was changed or copied.

The expanded effect comparison also confirms relocation-only code for the
effect dispatcher/pool, sprite and smoke updates, trail/explosion creation,
airborne/submerged blood, particle and water creation, weather controls and
initialization, snow updates, wind/leaf creation and movement, and story flames.
The PAL differences found in rain, blood/pool, quad, point and ripple drawing
are eight-pixel vertical culling limits, not effect timers. The existing host
renderer remains shared; exact PAL clipping/pixel parity is not established.
Actor-paper Rising/Burst transitions have PAL-specific lifetimes, but cinematic
dispatch uses the separate Leaves effect and does not create actor paper.

EU `EVENT.BIN` SHA-256 is
`d05cd65b510dc71029bf933a61f592b73038043d0169b42fadecbe016c97fd5b`;
JP is `2e53ea10431b94e7a9c8aa14aa625de4b400e815b121c2dca5885846c25a6b4a`.
EU `UpdateStoryCommands` at `800d1ff8` writes portrait Y plus 16, starts a hide
at age 67, and stores picture total as raw duration times 5 while remaining is
signed `(raw * 25) / 6`, then narrowed to 16 bits. EU draw/step at
`800d2944`/`800d2ef8` end portraits after 75 updates, fading after age 67;
the eight-update fade-in is unchanged. JP retains Y, hide82 and lifetime90.
These values are selected from the scene edition without adding serialized
presentation fields. The optional choice lives in the existing host disc JSON;
old JSON defaults to Japanese. Settings, postcard/rewind schemas and the existing
story edition/phase checkpoint format remain unchanged. Restore uses the saved
edition, while the current preference selects subsequent scenes.

Private verification reuses `tools/check_story_commands.py`'s instruction
machine, overlay recorder and supplied GPU/effect boundaries with reviewed EU
addresses. It executes the retail command/draw/step instructions for all 141
scenes, including draw skips; records remain outside Git. Full native loading
also decodes every scene's XA stream and advances all authored tracks. These
are isolated instruction/resource fixtures, not ordinary-play recordings or a
claim of complete EU gameplay. Existing JP instruction fixtures remain the
default behavior reference. Modern High/Ultra and the demo catalog do not select
a language; the option is discoverable in the native F1 page.

## Android physical controller adapter (2026-12-02)

The adapter follows Android's documented [controller event sources, keys and
axes](https://developer.android.com/games/sdk/game-controller/controller-input),
[device IDs and connection changes](https://developer.android.com/games/sdk/game-controller/multiple-controllers),
and [MotionRange calibration](https://developer.android.com/reference/android/view/InputDevice.MotionRange).
InputManager supplies device descriptions and joystick ranges; the existing
NativeActivity queue supplies KeyEvent and historical/current MotionEvent samples.
Standard X/Y and Z/RZ sticks, RX/RY fallback, HAT_X/Y, and the L/RTRIGGER and
BRAKE/GAS aliases map to the existing controller readings. Separate key/axis
reports are combined before binding, menu-edge and focus handling.

Pinned Winit 0.30.13 translates joystick motion as touch and provides no native
input hook. Android's [ViewRootImpl native input stage](https://android.googlesource.com/platform/frameworks/base/+/26e6cc9ec782d183ef564cdad5f14b59fa9db3e9/core/java/android/view/ViewRootImpl.java)
precedes Java view dispatch, so a Java Activity override cannot recover an event
already consumed there. The narrow [vendor patch](vendor/winit/PORT-PATCH.md)
adds an optional handler before the unchanged Winit translation. Exact published
archive hash, upstream revision and licensing are recorded alongside the copy.
The event loop, touch/keyboard translation and Android activity glue are reused.

The existing Tenchu bindings, pad sampling, navigation and menu adapters are
reused. Read-only review of the decomp/research input references and viewer found
no Android backend to import; this change does not alter any source gameplay
algorithm or bring in another input/replay framework. Desktop/WASM backend choices
and graphical presets/demo defaults are unchanged. Android adapter fixtures and
cross-compilation do not establish physical USB/Bluetooth or ordinary-play parity.

## Optional native T2 Back + attack backslash (2026-12-02)

Read-only `tenchu-2-decomp` revision
`dcfba0bc1bcefd30f4957e0506a773d81c342998` supplies the behavior reference:
`src/shared/actor_attack_start.inc::StartCurrentActorAttack` (SHA-256
`525597b9f445790e521f97af8e168452e63c089ce89ff3b5e075b8bf18a2f90f`)
selects `0x913` from pending backward dodge `0x112`, after stealth, drawing,
airborne and crouched cases. `actor_attack.inc` (SHA-256
`528117bdd1d20bc14b97c756dfe7d0584831d102465f655696633e721d3db68d`)
retains the finishing 2048-unit turn. Existing native scalar entry, motion,
collision and attack code is reused without copying another state architecture.

Verified local retail GAME.EXE hashes: Japan SLPS-03040
`3bbc636c1d18dba2827b61dab84ae247218d7073eab7482ce382d15402dd829b`,
Europe SLES-02452
`55151e486984c1794ce4f48ab7e91b2d3a5b1abeb7a30ab8d1b326b2606d5422`.
Their standing/crouch/jump command tables match at JP
`80083410/80083460/800834b0` and EU `800814e0/80081530/80081580`.
The JP selector at `800235b4` compares pending action `0x112`; the EU selector
at `80022ee8` tests held Down before selecting `0x913`. This optional shortcut
uses the active registry's existing attack, including clips `0x6d`, `0x4d3`
and `0x4c1` on the three JP heroes. Retail assets remain loaded from the user's
disc; no binary or extracted asset is committed.

The T1 decomp's `MOTION.C`, research `input_fsm/rules.rs` and viewer
`weapons.rs` were reviewed as read-only references for the existing Gaisen
shortcut and drawn equipment. Gaisen selection remains unchanged. The shared
Movement setting is reused; graphical presets and the demo catalog retain their
defaults because this is an optional control change, not a rendering feature.

## User-provided block and clash sounds (2026-12-02)

Read-only comparison of T1 `tenchu-decomp/src/main.exe/MOTION.C` at
`78c1d9725eb5bd7da87b974ab87a3395f36619d8` confirms `DamageControl` emits
character cue 3 after a successful melee block, while `ActBOW` uses that same
cue for firing. `ActATTACK` emits direct cue `0x36` for a weapon clash. The
optional replacement therefore marks only the successful block dispatch, rather
than replacing every character cue with that numeric ID. No source cue ID,
arithmetic, event order, RNG call or game tick changes.

The native T2 comparison uses `tenchu-2-decomp` at
`cb50ec5389466a2ae97ea638f875da8720c42f5d`,
`src/shared/actor_damage.inc::ControlCurrentActorDamage` and
`src/shared/actor_attack.inc::ControlCurrentActorAttack`: successful melee or
projectile parries emit character cue 3, bow nocking also uses cue 3, and weapon
clashes emit `ACTOR_SOUND_WEAPON_CLASH` (31, `include/actor.h`). The port's
existing damage and attack adapters retain those cue/position/bank requests and
attach nonserialized presentation metadata only at the verified dispatches.
T1 transient block metadata is omitted from both JSON and postcard; its old
four-field voice event remains byte-compatible. A pending saved T1 block cue
uses the source sample on restore, rather than inferring its cause from later
actor state. New blocks receive metadata normally.

The portable scalar mixer plays user PCM in the original 24-channel pool:
T1 still advances round-robin before each effect; native T2 uses the slot already
allocated by source audio. User files play once, with normal spatial levels,
effect/master gain and pause behavior. File decoding and bounded storage reuse
the existing Level Studio importer and Symphonia; file access remains in the
host. Settings, gameplay snapshots and replay formats are unchanged. The shared
F1 panel is available with every preset; no bundled asset or demo soundtrack
is introduced. The research model and viewer were reviewed read-only; no
sibling source code or game assets were imported.

## Optional T2 paired executions in T1 (2026-12-03)

The opt-in T1 adapter reads each T2 hero's attacker registrations `0x920..0x923`,
victim registrations `0xb10..0xb13` and front/back/right/left event tables from
the user's JP or EU disc. Both tracks use the existing `gaisen_pose` bone mapping;
the raw 30 Hz event counts are retained before the EU runtime's 25 Hz conversion.
The ordinary moveset importer and default six T1 executions are unchanged.

Read-only source review used `tenchu-2-decomp` at
`6f9cc1537dd597912ab58d9a8aeb2031835cd5ac`, especially
`src/game/datamng.bin/actor_motion_players.c` (SHA-256
`58086c5ff61c2163ec8464de6ec0b0b99e00a568bd835862f53e79ab75035d4d`),
`stealth_events.c` (`36f1173b21528f4675e01a0381d40985c9d59cb47e1aec031ad777fba1c607d5`)
and `src/shared/actor_death.inc`
(`f90a9c8a6024afcf4772fb70ba0cea38c18507ac14a4c2ee34ce74d8d1d1220e`).
The existing native scalar controls verify source event order, voice cues,
blood joints/angles, grip swaps, root freezing, camera focus and finish events.
Tatsumaru's back sequence draws at frame 41 and restores at 218. The T1 decomp's
`MOTION.C` supplies host eligibility, placement and paired interruption/recovery;
the research restoration model and viewer bone/weapon mapping were checked
read-only. No sibling repository or game asset was modified or copied into Git.

This is a bounded T1 animation/event import, not native T2 gameplay emulation.
The source tracks share the T1 eligibility snap and host collision body. Source
blood events feed the existing T1 particle backend at their authored joint,
world angle and frame; native T2 particle/abort parity, falling/crouching/counter
eligibility, and source dismemberment are not claimed. Damage and terrain
interruptions release any held weapon and use the host recovery/death paths.
Completed corpses retain the host collision/settlement boundary.

The option uses a host JSON preference, reserved action IDs and typed entries in
the existing serialized death-event table; no positional save/checkpoint field
was added or repurposed. Existing weapon-slot restoration state carries the
source grip changes. Full save and cached rewind continuation are checked while
the sword is held and the victim root is frozen. Defaults remain off; Modern
High/Ultra and Original preserve the gameplay preference. The existing demo
catalog was reviewed: built-in T1 clips do not require an imported T2 disc, so
the prerequisite and opt-in workflow are exposed in F1 help and the guide rather
than silently changing those clips.

## Independently selected Hanbe and Izayoi swords (2026-12-02)

Read-only review of `tenchu-decomp/src/main.exe/APPEAR.C:SetupWeapon` and
`MOTION.C:ActATTACK`, the research model's `reaction.rs` restoration boundary,
and `tenchu-viewer/src/weapons.rs` confirms that Hanbe's `KATANAL` blade parks
in inactive slot 2. Its hilt and scabbard occupy active slots 0/1; four attack
sequences temporarily expose the blade without using the normal draw class.
The existing source actor code retains those swaps.

The existing T2 disc weapon registry imports Tatsumaru's `izaA` blade from native
slot 3 into Gaisen slot 2, alongside the waist-mounted `izaB` grip and `izaC`
scabbard. The source fist equipment is fixed, and the blade has no normal melee
contact: character-specific sequences expose it. Merely exporting that parked
equipment made the separate Suzaku / Izayoi sword choice remain hidden when
another moveset controlled the player.

The new selection adapter copies only these explicit equipment choices and
assigns the existing single-sword draw/stow mapping. Izayoi's explicitly selected
blade is marked as a melee presentation surface; contacts and damage still come
from the host moveset. Raw equipment catalogs and imported movesets are retained;
Hanbe and Tatsumaru movesets keep their attack-controlled slots, including when
their explicit swords are exchanged. Native story equipment
uses the authored track's held/stowed state for an explicit choice. No sibling
repository, source algorithm or game asset was copied or modified. Original and
Modern preset defaults and the existing equipment selection UI are unchanged;
this is a correction to an existing option, with no new demo or preset switch.

The imported-source follow-up reuses the existing attack `holster` metadata and
slot 0/2 synchronization. Normal T1 actor control previously bypassed that update
in `play_pose`; both callers now synchronize before advancing the motion, keeping
their separate visibility, animation and pose-publication rules. Read-only review
of `tenchu-2-decomp/src/shared/actor_attack.inc::ControlCurrentActorAttack`
(revision `9ffc16f3771867aa6097aa2a33354a9b962710db`, file SHA-256
`528117bdd1d20bc14b97c756dfe7d0584831d102465f655696633e721d3db68d`)
confirms clip `0xbc` swaps native slots 0/3 at source counts 5 and 31. The existing
T2 importer maps that blade to T1 slot 2 and already records `[5,31]`; neither the
window nor source contacts are changed. The T1 decomp, research restoration model
and viewer remain read-only references for native Hanbe's separate blade swaps.
No sibling code, game assets or new rendering-cadence policy is imported.

The native T2 follow-up extracts Hanbe's four ordinary attack windows from
`tenchu-decomp/src/main.exe/MOTION.C::ActATTACK` (revision
`78c1d9725eb5bd7da87b974ab87a3395f36619d8`, SHA-256
`7d5cddc279921e20a9e1e0066370d08b1f0dd8e81a2b047d46e0995ef5df7a82`), also
checked against the research copy and the existing scalar T1 implementation.
The first attack requires source clip `0xf1`; the second, right and left cases
require `KATANAL`. Their held windows are `[6,42]`, `[1,52]`, `[16,52]` and
`[13,43]`. These use the existing imported attack metadata and mapped native
slots 0/3; generic draw classes, contacts, attack clocks and combo rules remain.

Imported temporary main-hand grips now use native T2's existing damage-release
point, verified against `tenchu-2-decomp/src/shared/actor_damage.inc` (revision
`51b048d32364294d9153b047c0da806b70b3491d`, SHA-256
`47b42248257fd9432a4c07b9e2a6f7806c3b8e20d6873fdd11bad56aaeacce72`). Original
actor-specific main/off-hand restoration and T1 Hanbe's later recovery are
unchanged. This applies the host damage rule to optional imports rather than
claiming native Hanbe boss behavior.

Missing-only legacy metadata hydration uses the loaded model library once
after restoration; it preserves explicit windows and never synthesizes a past
draw event or changes the saved pose, attachments or RNG. Without the source
library, the saved resources remain usable and hydration waits for reconnection.
The cache flag is omitted from both Serde and custom checkpoints; existing
positional layouts are unchanged. Disc-backed isolated fixtures exercise all
four windows on three hosts, native/imported bodies and Follow/explicit gear,
frozen one-shot cues, full checkpoint continuation and real weapon damage.
This is not an ordinary-play or native boss-AI validation claim. No assets or
sibling code were copied. Existing F1 choices and graphical presets are unchanged.

## Optional T2 sheath on T1 Rikimaru (2026-11-15)

Reuses the existing T2 equipment importer and its edition-qualified weapon
registry, rigid model parser and weapon VRAM. Rikimaru's accessory slot supplies
`ninC`, attached to the mapped torso bone. All geometry and textures are loaded
from the user's JP/EU disc; no retail assets are distributed. The optional
presentation edit removes the built-in scabbard faces from T1 `RIKIMARU.MAD`
and closes their shared back boundary using adjacent original cloth corners.
`RIKIMAUA.MAD` already has a continuous back without a sheath. A presentation
offset fits the accessory over T1's thicker torso. The T1 stowed grip uses the
same orientation with its origin aligned to T2's sheath opening.
Explicit equipment providing an accessory retains that accessory.

Reviewed `SetupWeapon`/`EquipWeapon` in both sibling decomps' `APPEAR.C`, the
research model's sheathing assumptions and `tenchu-viewer/src/weapons.rs`.
These confirm the T1 ninja blade is separate from the body; no sibling code was
copied or changed. Uses the shared appearance/interpolation/shadow pipeline;
the owned game state, source equipment and original rendering path are unchanged.
Modern High/Ultra retain their defaults because this is an optional design swap.
The dedicated demo makes it discoverable without enabling it in quality presets.

This is a historical implementation and verification record. Statements about
pending work describe the boundary at that entry's revision; current usage and
limits are in [the guide](docs/guide.md), [native T2](docs/tenchu2-native.md) and
[validation coverage](docs/validation.md). Preserve the recorded addresses,
source hashes and comparison evidence when updating current documentation.

No retail assets are included. The supported executable is identified at runtime
by SHA-256 `0690a5c14ff3e975ebcb3de26e196a4dbb6afc992677d0de2cbcf86af9993558`.

## Level Studio buildings (2026-12-12, #136)

An inventory of the twelve owned Gaisen themes found 14–24 retail tiles per
theme, including flat 0, 2 and 4 m foundations. Studio appends three original
untextured sections to each tile project's palette. Their meshes, colours and
layouts are new work. The first six bits of a cell hold the theme tile index,
leaving the top two bits for orientation. The original TRIAL editor, campaign
templates and disc data stay unchanged.

Verified the thick ornament flag (0x0400) and tile masks in read-only
`../tenchu-decomp/src/trial.exe/mission_editor.h`. The collision and terrain
builders there match the hashes recorded below. The shared Rust builders place
each ornament on its ground and use the combined height for full-cell collision.
The research checkout lacks the TRIAL terrain builders. The viewer's
`src/mesh.rs` confirms F4 quad ordering and untextured colour scaling.
No meshes, assets or code were copied. The Studio tour's terrain and stamp
chapters and Modern High/Ultra were reviewed. Buildings are project content
and leave graphical presets and demo maps unchanged.

## Level Studio (2026-11-13)

`tenchu-pc::level_editor` and `window::studio` are new PC authoring and host code.
They reuse the port's source-backed TRIAL mission parser, theme construction,
patrol operations and gameplay; shared authoring rules were extracted from the
existing editor in `38708a40`. The original editor still uses those same rules.
The existing `visuals::appearance::library` supplies T1/T2 characters and their
established Gaisen behavior mappings. `MissionAssets`, T2 `Level`, `Bank` and
`music::tracks` read scenery and audio from the user's discs. Imported scenery
retains its source VRAM and artwork identity and is added after source game
construction, so decorative instances do not consume gameplay RNG or collision
slots. No additional sibling-repository code, game assets or RAM was imported.

Area fills and two-layer stamps use those same TRIAL operations on a temporary
mission and commit only on success, including source patrol truncation. Snapping,
camera views, stored stamps and the mixed-disc example are new authoring tools;
they contain no retail geometry or texture data. The example resolves scenery
against the existing disc loaders and retains each game's material identities.

Studio's versioned projects, history and ordered event queues are newly authored
optional features. They do not implement another retail scripting VM or T2's
unported TRIAL editor. Event timing uses nominal game ticks; preview weather and
shader time are presentation state. The full previous campaign/native session
is retained across editor use. Modern High/Ultra and the demo catalog were
reviewed: Studio exposes existing visual presets and an editable event example;
global presets and showcase gameplay remain unchanged. Controlled fixtures and
private GPU captures cover this feature without claiming ordinary-play parity.

## Initial source references

The following local source files informed the first implementation. SHA-256
values identify the actual working-tree contents, including any local changes;
the listed Git revisions alone need not describe those contents.

| Repository | Revision | File | SHA-256 | Use |
| --- | --- | --- | --- | --- |
| `~/programming/tenchu-viewer` | `677cdc1f37710eec17b0479e7714dc3be09f2003` | `src/archive.rs` | `3d77b288c88ca1acd7257214402eeb54244e756fd993d8e435c2155cf4773d8f` | AFS format and logical asset paths; rewritten as a checked on-demand index |
| `~/programming/tenchu-viewer` | same | `src/bin/export.rs` | `b2c804ed5fbb4d7cddbf063881453121209eff1dbedfdf0e6d2c30936d50a7fd` | StageConfig layout and executable addresses |
| `~/programming/tenchu-decomp` | `cd3a505559bc748ba7be0082ccea58c1d4908407` | `src/main.exe/START.C` | `41eb63500c09fa33d8938a9e8acc541789038d9df8971c3ee14e5d835f2591e3` | Main-loop ordering and nominal presentation boundary |
| `~/programming/tenchu-decomp` | same | `src/main.exe/WORLD.C` | `f7999b02640fcdaecc8ee005941e3b7afb4108fbe598df6b8d8c8c19581e460f` | Mission construction sequence |
| `~/programming/tenchu-decomp` | same | `config/symbols.main.exe.txt` | `2e72575d7c08c455a1212ce9b461ac84d51107c5e043b13b03c39fea6510ebd8` | Retail symbol addresses |

The portable clock, byte-source interface, ISO/CUE parsing and host executable
are new code. No sibling checkout is a build or runtime dependency.

## Native T2 cutscene replacement contact (2026-11-12)

The optional story-body renderer previously changed limb lengths while retaining
the original character's joint angles and a fixed rest-height correction. This
placed replacement knees and feet below the authored contact plane. The renderer
now measures the lower edges of the posed original and replacement meshes and
applies their vertical difference to the replacement matrices. It reuses the
existing native bone mapping, inverse-bind skinning and model refinement; weapon
attachments and shadows consume the corrected matrices too. Custom OBJ bodies
use their rendered mesh, including skin weights.

This is new presentation code, not a change to native story motion, terrain or
collision. It performs no floor query: the original pose supplies the reference
height, so scripted jumps, trapdoor falls and existing source penetration remain
authored. Original bodies bypass the correction. No sibling code or retail data
was imported; the existing source-derived story playback and part hierarchy
remain the behavioral reference.

## Native T2 starting-actor replacements (2026-11-12)

The optional replacement path reuses this port's source-verified native actor,
rig, collision and behavior constructors, and its existing cross-game actor
placement loader. Like T1's `game/debug.rs::replace_actor`, it replaces an
authored slot before the first update, retaining its home, route, hidden state
and objective binding. Native controller kind remains distinct from the saved
mission role: a guard wearing a civilian body still contributes to the authored
kill quota. Original actors have no role override. Construction uses a temporary
world and restores the campaign RNG; failed replacement leaves gameplay state
unchanged. Voices and private imported definitions use the existing placement
path. Imported T1 scripts retain their original actor IDs, and positive health
thresholds scale with a replaced actor's maximum health.

The read-only references were reviewed again: `tenchu-decomp`'s
`src/main.exe/HUMAN.C::CreateHumanoid`, `tenchu-decomp-glitch-research`'s
`src/main.exe/APPEAR.C::BreedLife`, and `tenchu-viewer`'s `src/scene.rs` layout
parser and `src/weapons.rs` attachment catalog. These establish the separation
between authored placement, controller definition and equipment. No sibling
code or retail data was imported. The replacement policy is new optional code,
not a retail randomizer or a new physics algorithm. The shared state format is
38 and the native session signature is 4 at this groundwork commit. The native
randomizer lifecycle below now calls the Session replacement adapter.

## Native T2 benchmark scenes (2026-11-12)

Native benchmarks use the existing source-backed Session loader, nominal 30 Hz
updates, interpolation and ContentDrawing renderer. Four staged scenes from the
user's JP disc have fixed 60 Hz presentation timelines. Their free-camera paths
reuse the existing demo framing and path interpolation helpers; they do not
change gameplay cameras, collision, source clocks or activation rules. These are
performance fixtures, not ordinary-play or campaign-completion evidence.

Sampling, warm-up exclusion, asynchronous GPU serial filtering, distributions,
reports, automatic tuning and result UI are shared with T1. Only saved host
context is generic. Native scene ownership is separate from the live Playback;
both hosts pause the active campaign or randomizer and rebind its renderer on
return, retaining the existing presentation checkpoint for weather, wounds and
cloth. CLI selection recognizes the JP disc and uses the same standalone host.
No game assets or sibling-repository code were imported. Modern High/Ultra and
Original remain unchanged; the native benchmark catalog supplies the staged
views for the existing F1 benchmark action.

## Native T2 seeded runs (2026-11-12)

The native adapter reuses the shared randomizer editor, validated rules and
SHA-derived independent streams. Native version-one documents have a distinct
format/domain prefix. The existing T1 generator at 389fcae was compared directly
over 1,000 seed/round/rule combinations; serialized plans and document fingerprints
match. A recorded digest protects that compatibility. Native mission keys encode
the campaign hero and mission (`hero * 11 + mission`); imported T1 choices use
`100 + stage.order`. They are validated against the connected discs' catalogs.

Starting NPCs use the existing source-verified native replacement path. NPC
eligibility requires a living JP controller and available source clips; player
bodies are checked separately. T2 moveset conversion now reads its existing
imported attack/equipment bundle directly, so native-only catalogs need no T1
donor. The optional T1 donor remains for T1 movesets. Model conversions and 120
updates match between native-only and combined catalogs for 58 available movesets.
No new game asset or sibling-repository code was imported. The read-only actor
and equipment references listed above were reviewed again.

Optional run ownership lives at the native campaign boundary. It retains the
normal session, uses separate progress, suppresses normal-save writes and applies
seeded starting actors/pickups without consuming gameplay RNG. Source campaign
transitions retain inventory and a separate full-width health value for optional
rolls above 255. Unlimited supplies are replenished after original item updates;
the source inventory algorithm remains unchanged. Original play still uses its
existing carry initialization and item quantities. Saves/rewind retain active
seed metadata and require a native randomizer session when loading; its normal
return context remains the session from which the user started the run.

Both native hosts share the editor and pause/input boundary. Native setup/current
run storage is separate from T1. The common state format is now 39 and native
campaign signature 2. Graphics presets remain unchanged: this is a gameplay mode.
The existing Randomizer demo remains for T1; the native staged benchmark adapter
above is separate from enabling this mode.

## Native T2 portable unarmed export (2026-11-12)

The native F1 export action reuses `tenchu_assets::tenchu2::import` against the
running disc, including `T_00.cab/t_00.mot`, `atktbl.dat`, the existing fifteen-
bone mapping and Tatsumaru's rest yaw. It uses the same validated `.t2moves`
format and platform file boundary as T1's export. No gameplay, animation or
state format changed, and no proprietary data is distributed. Native T2's
existing unarmed loader already supplies those moves; its menu now explains
that importing the portable bundle is a T1 operation. The export works in the
main host and standalone native preview. Graphics presets and demo definitions
remain unchanged because this adds a file operation, not a visual effect.

## Native T2 alternate-death control applicability (2026-11-12)

The JP registry has no `0xb00` registration for heroes 0, 1 or 2. Their ordinary
lethal-damage path in `tenchu2/control/damage.rs` therefore follows the verified
source fallback, `0xb01 + next15() % 5`. Common registrations resolve these
actions to disc clips `0x430` through `0x434`. All five have authored root motion
and fifteen joint tracks. Native T2 already provides the variation for which
the optional T1 visual-death replacement was introduced. F1 now explains that
the T1 chance slider does not apply; no extra roll, animation replacement or
gameplay change was added. Special deaths and model movesets remain unchanged.

The existing 41,400-case original-instruction damage comparison covers the
source selection and RNG. Read-only reviews of decomp `MOTION.C`, the TAS motion
implementation and viewer `src/motion.rs` distinguish the T1 fixed-player
selection and AMD sampler from T2's native registry/sampler. No code or assets
were imported. Graphics presets and the demo catalog remain unchanged because
this is a capability explanation, not a new presentation feature.

## Native T2 ground shadows (2026-11-12)

JP `GAME.EXE` `8001c8f0` draws shadows for visible, living actors outside kind
group `0x70`, after the body and before its weapons. `8003fdb8` passes the two
cached foot records and actor width to `8003fddc`. The port already retained
those records from `8001cbb8`; it now follows the omitted drawing calculation:
maximum foot/floor Y, midpoint, three-quarter separation, 1024-unit vertical
cutoff, source VectorNormalSS and minimum length, and the half-width cross axis.
Signed narrowing and arithmetic shifts remain in source order. Original camera
screen/depth gates use the existing source projection; extended views retain the
same geometry. Gameplay consumes the existing contacts without new terrain
queries, actor updates, RNG or saved state.

JP `EVENT.BIN` `800d1c78` obtains cutscene shadow widths from `8002f11c` model
bounds (X + Z), excluding model `0x4b` and IDs 106 onward. `800d2e6c` queries
the floor 500 units above joints 8 and 14 (11 for models `0x20`, `0x21`, `0x48`,
`0x49`) and calls the same shadow routine only when both floors exist. The
unadjusted joint positions feed the geometry. The renderer uses a private
collision cursor, leaving playback/effect state unchanged. Imported bodies
reuse the existing attachment retargeting for their displayed feet.

`8003a44c` loads effect image 28 into the GT4 template at `800c5510` through
`8004324c` with mode 6. `80043a68` submits the four corners with semi-transparency,
giving the subtractive blend used by the shared renderer. A one-unit rendering
offset preserves the source ordering-table overlay on coplanar floors, including
blended imported T1 faces; collision and source geometry retain their exact heights.
The texture comes from
the user's disc. Gaisen EFFECT.C/DrawShadow was reviewed read-only to distinguish
its separate model-based shadow; that T1 implementation remains unchanged.
Modern High/Ultra already disable blob shadows in favor of model shadows. The
shared ShadowQuality demo already compares them; native demo sequencing remains
pending. The existing native graphics filter now retains this preference.

## Native T2 effect-control applicability (2026-11-12)

The shared Modern lightning control renders T1 Mei-Oh projectiles, distinct
from the optional weather lightning already supported in native T2. The burning
sound controls adjust T1's repeated effect `0x39` in `actor/shadow.rs` and
`audio.rs`. JP `GAME.EXE` burn construction at `0x8003f580..0x8003f7dc` calls the
sprite allocator at `0x8003d6b8`; its update at `0x8003d708..0x8003db48` performs
motion, projection, drawing and release without a repeating sound call. Burn
sprites use the source linear motion, as covered by the existing sprite oracle.
Native injury/fire cues have separate ownership. F1 now describes these source
differences instead of presenting the four rows as unfinished native features.
No source behavior or new effect was added.

## Native and imported T2 high-detail heroes (2026-11-12)

The port's existing `visuals/heroes.rs` and scalar bounded subdivision now serve
T2's nine protagonist outfits and four additional Rikimaru cutscene models as
well as the original T1 heroes. Model sources
carry the canonical hero part explicitly: native T2 parts use the existing
`tenchu_assets::tenchu2::BONES` mapping, while library imports already use the
canonical order. Resource IDs alone cannot distinguish these two rig layouts.
The refinement path now subdivides existing native vertex influences with the
same weight interpolation used by Character surfaces, retaining vertical joint
extents, source rigs, attachment transforms and original animation state.

Native gameplay, cutscene models and canonical appearance overrides share this
path. Replacement geometry remains exempt; neither model data nor simulation is
modified. Read-only review of the viewer's posed actor/attachment traversal,
decomp ACTION.C motion-manager ownership and research pose checks informed that
boundary. No sibling code, motion data or artwork was imported. The bounded
refinement is an optional port effect, not a source gameplay algorithm.
Modern High/Ultra already enable High-detail heroes, and the shared HeroModels
demo already exposes it; native demo sequencing remains pending. Original keeps
the authored geometry. Disc-backed checks cover both rig orders, joint bounds,
skinning, ordinary source poses, cutscene faces, custom rigs and reset rendering.

## Native T2 Modern gunfire (2026-11-12)

The optional native adapter reuses the existing Gaisen flash/smoke geometry and
three-tick muzzle-light formula. No-op presentation observers record the exact
native `item_origin(11)` and normalized `Gunshot::launch` direction, then the
original `Gunshot::advance` surface-impact or body-contact event. Original item
insertion, damage, effect/audio events, RNG calls and their ordering are retained.
Native source particles remain owned by the original effects implementation.

The shared native contact history retains at most 512 events for 16 nominal
updates, clears on discontinuities and survives saves/rewind. Redrawing neither
advances nor repeats a shot. This is new presentation glue over source-translated
T2 items and existing port effects; no sibling code or retail assets were imported.
Disc-backed fixtures exercise real native shots, body/surface contacts, finite
lifetimes, serialized continuation and paused GPU toggles. Original ranged
oracles and existing Gaisen gunfire checks cover the source and shared paths.
Modern High/Ultra already enable this setting; Original leaves it disabled.
The shared Gunfire demo remains discoverable; native demo sequencing is pending.

## Imported-stage actor shading (2026-11-11)

T1 stage import reused T2 map8 for character/effect resources but left that map's
mapfog.tim palette attached to the replacement level. T1 scenery uses authored
RGB; native T2 actors and weapons use shade indices. The import now selects the
existing neutral grayscale fallback used when a native map has no mapfog.tim.
Native T2 maps retain their own palettes, and T1's authored scenery is unchanged.
This is a cross-game presentation correction, not a source physics change.
Disc-backed checks cover every imported stage and hero, retain the real map8
palette for a before/after GPU comparison, and verify unchanged World state.
Graphical presets and the demo catalog require no new option; all presets use
the corrected imported level resource. No sibling code or assets were imported.

## Native cutscene equipment overrides (2026-11-11)

The existing EVENT.BIN resource loader resolves each script weapon entry through
the original weapon registry, retaining its actor slot, joint and source slot.
Player appearance overrides now replace those attachments through the shared
equipment library. Native slots 3/4 identify drawn weapons; slots 0/1 identify
stowed components, and slot 2 is an accessory. The common equipment catalog stores
the sheathed arrangement, so its existing Draw::swap selects visible components
without changing source animation, commands or gameplay state. T1 heroes retain
their built-in scabbards and do not render their hidden blades while sheathed.

Explicit equipment wins over an enabled moveset, then the selected body. Matching
native equipment retains the authored attachments; custom bodies without an
equipment definition keep the source fallback. Imported RGB weapons retain their
own textures and artwork identities rather than using T2 shade-index decoding.
The override and embedded equipment survive checkpoints and renderer rebuilds.
The read-only sibling attachment catalogs were reviewed; no sibling code or
retail assets were imported. Campaign fixtures cover held/stowed tracks, dual
swords, unarmed choices, untouched other actors and exact reset captures.

## Localized character voice overrides (2026-11-11)

The shared appearance library now uses `audio::Bank::load`'s existing language
prefix table (Gaisen MAIN.EXE 0x8008ea58), then extracts the original character
program with `VoiceSet::extract`. Explicit voice choices carry a language code;
plain T1 selections follow the mission's script language, while native T2's
plain selections retain Japanese. Source cue translation and independent weapon
sounds are unchanged. T1 moveset voices also retain the mission language.
Disc-backed checks compare the emitted banks against independently extracted
English/French/Italian/Japanese programs, including T2 movesets, native T2,
selection changes and serialized continuation. No replacement recordings or
sibling code are imported. This does not replace recorded cutscene dialogue.

## Native T2 optional blood sprite correction (2026-11-11)

Shared severed/death-gush droplets were passed T2 effect 0 (white), copying
T1's image index. The native source translation in `effects/blood.rs` uses
`Drop::billboard(1, Blend::Opaque, 128, ...)`; the native presentation adapter
now supplies effect 1, preserving source pixels for Original and Original HD.
Modern geometry and source simulation are unchanged. Read-only reviews of the
viewer effect image lookup and TAS bleed path confirm game-specific image
indices must remain at the presentation boundary. No sibling code was imported.
GPU comparisons cover all three styles, all native heroes and imported/custom
bodies, with saved presentation continuation and finite bleed duration.

## Native T2 gameplay presets (2026-11-11)

Native F1 reuses the shared five `settings/gameplay.rs` preset definitions and
existing native settings/debug-edit boundaries. Applying a preset resets the
same optional gameplay group as Gaisen, while original T2 controllers, current
inventory, actor edits, campaign state and presentation preferences remain owned
by their existing systems. This is host UI composition, not a retail mechanic
or a source-code import. Selection requires a playable, living-player scene;
native/imported cinematic and transition holds do not partially change settings.
Sight and practice flags keep their existing per-area lifetime. Disc-backed
native and imported-stage checks cover application, cycling, reset, pending edits,
and retained health/position/inventory/RNG/campaign/graphics.

## Native T2 optional repeat-detection damage (2026-11-11)

The native adapter reuses the existing scalar `ai/escalation.rs` settings,
per-actor encounter latch and capped positive health-damage arithmetic. T2's
translated `ai/entry`, `ai/sight`, `ai/perception` and `ai/status` delimit direct
sight and full calm: a raw recognized player sighting must survive the source
alert/script filters, while rearming requires both calm actor flags and an
expired global alarm. Training actors and scripts do not create encounters.
This is a new optional mechanic, independent of the retail detection statistic.

The bonus is applied to health damage after original damage/armour selection
and before optional sheathed vulnerability. Original attack power still controls
recoil, knockback, effects and RNG; fatal sentinels and invulnerability retain
their source handling. Melee/projectile collision owners and the existing
ordinary-arrow shooter metadata identify the attacking guard without changing
the source collider. History belongs to owned actor state; fresh area actors
start at zero, while checkpoints and rewind preserve it.

Read-only reviews of Gaisen `MOTION.C::DamageControl`, the TAS movement damage
boundary and viewer weapon attachments confirm the existing ownership and
damage/presentation separation. No sibling code or state architecture was
imported. JP original-instruction AI and damage fixtures verify the default path;
direct native fixtures check optional encounters and full-world ranged attacks.

## Native T2 optional multi-target melee (2026-11-11)

This is an optional gameplay change, sharing Gaisen's existing per-striking-limb
hit-history policy. Native `control/attack`, `rig`, `physics/contacts` and
`world/controls/injury` retain the translated source activation, frozen contact
order, terrain rejection, damage, block, recoil and weapon-clash behavior.
Only an interactive player's new swing can keep a consumed weapon contact
active for a different body; each source limb records a body once until its
next authored activation. Item/projectile and paired-kill paths are unchanged.
The original same-update contact list can already hit more than one actor;
that source behavior also remains when the option is off.

The existing scalar Gaisen implementation and read-only `MOTION.C` combat code,
TAS damage/contact boundary and viewer weapon attachments were reviewed. No
sibling code or state architecture was imported. Disc-backed fixtures exercise
native/imported/unarmed contacts, and original-instruction attack, damage and
body-response comparisons check the option-off path. Hit history belongs to
owned collision state and is validated and preserved by checkpoints and rewind.

Native Forward melee assist reuses the existing optional scalar policy in
`actor/tracking.rs`: a 3000-unit horizontal range, 1200-unit height difference,
60-degree forward cone, distance-plus-angle scoring and retained valid combo
targets. It uses T2's source direction calculation and terrain segment reader,
including imported ACM terrain, without changing the live terrain cursor.
Steering is limited to 136 angle units and stops at the earlier of the original
steering boundary or first active frame. Native attack entry distinguishes new
swings from combo continuations; source ranged clips and imported contact
metadata distinguish melee. Optional target state uses the existing actor target
and checkpoint ownership. Original nearest-target selection, steering and
attack/stealth/projectile controllers remain when disabled or ineligible.
This assist is a new gameplay option, not a claim about original T2 behavior.

## Native T2 optional bleeding and bandages (2026-11-11)

This adapter reuses the port's optional `game/bleeding.rs` scalar state and its
separate RNG, not an original retail mechanic. Native injury, healing and
resurrection hooks use the existing `tenchu2/control` and `world/controls`
source translations. Ground eligibility follows T2's head-relative terrain
probe and actor height. Ordinary NPC arrows retain their original unowned
colliders; separate shooter metadata identifies optional wounds without changing
collision filtering, damage attribution or source RNG. Native campaign Carry
retains the optional state across areas; the original 21 inventory slots and
campaign stock stay intact. The extra carousel slot and bandage icon reuse the
existing authored Gaisen feature, with native coordinates and fade/HUD handling.

Read-only checks of `tenchu-decomp/src/main.exe/ITEM.C::ProcItemKusuri`,
`tenchu-decomp-glitch-research/tools/tenchu-sim/src/items/medicine.rs` and
`tenchu-viewer/src/items.rs` confirm the existing effect-time/pickup boundaries.
No sibling code, TAS state machinery, new art or retail assets are imported.
The JP HUD, ranged-projectile and campaign instruction fixtures compare all
original fields; optional inventory/shooter metadata is checked separately.

## Optional walking, sheathing and unarmed controls (2026-11-06)

These are new gameplay options, not claims about retail player controls. Runtime
imports read the user's Gaisen disc: NinjaA/Kunoichi walk and draw/stow motions
from `HUMAN/MOTION/STAGE2.AMD`, and Onikage's grounded attacks from
`HUMAN/MOTION/STAGE4.AMD`. Character registrations and battle/hitbox data come
from the supported executable. The existing `MOTION.C`-based actor logic supplies
weapon swaps, animation timing, combo windows and limb hitboxes. No motion data
is checked in. The separate Tatsumaru importer is described below.

## T1 stages under the native T2 runtime (2026-11-11)

The experimental T1-stage/T2-runtime adapter (2026-11-11) reuses these readers
for MAD, CON, ACM and placement layouts, and the port's existing scalar
`terrain::level` for authored ACM height rows. Native T2 probes, collision
response, movement, AI and combat still operate on the native `World`.
The adapter retains inclusive ACM edges, source row priority and hole masks;
flattening the rows into one MCD list changes overlapping roofs. The existing T2
readers supply counterpart rigs, motions, weapons, statistics and VAB programs
from the user's Japanese disc.
The counterpart selection and provisional clear-the-guards objective are new
optional-mode choices. No additional game data or sibling code is copied into
the repository.

The T1 query's last-containing-node cursor is preserved in the original runtime,
as checked against `tenchu-decomp/src/main.exe/CONFLICT.C`, the corresponding
glitch-research translation and the viewer's ACM parser. That cursor can identify
an underside even when the returned height/material came from the roof above it.
The optional T2 adapter resolves the matching node in the selected ACM row before
exposing native surface metadata (2026-11-12). T2's existing slope, ledge and
grapple routines then read the surface that actually produced the height. Height
selection, source arithmetic, original T1 behavior and native T2 maps are unchanged.

The door adapter uses the original `DoorData` model slots, closed hinge offsets
and CON rotations. The existing T2 contact and trigger routines own opening,
including the terminal 33rd step and native sound. Missing T1 siblings remain
empty object slots so paired native triggers retain their original update order.
Imported bounds encode the leaf's local-X center for T2's two offset components;
meshes and `common/{id}` replacement identities are preserved. The T1 opening
controller and its shrinking hinge offset are not used in this optional mode.

Pitfall leaves follow `MISC.C::ProcMiscPitfall`: fixed hinge offsets, opposite
Z-axis rotations in 170-unit steps, clamped at 1024. T1 ACM already contains the
holes; no terrain mutation or artificial support plane is introduced. The
optional adapter assigns distinct imported object/trigger kinds and uses T2
body contacts, non-supporting hazard colliders and mechanism sound. Native T2
movement and fall/death handling remain unchanged. All original placements,
including the duplicated castle flap and the cave leftovers in the cure stage,
are retained. Their source meshes keep the existing common-model identities.
The imported closed/open kinds `0x100/0x101` do not overlap any object or trigger
kind in the 41 original Japanese scenery variants (whose kinds are 0–20).

ACM damage surfaces (attribute `0x100`, after the source water precedence) map
to reserved material `0x401` and imported trigger kind `0x102`. Grounded contacts
feed the existing native T2 scenery `Fire` mechanism. This optional mapping uses
the native visibility check, 46-update flame phase, shared collider allocation,
object-hit kind 33, burn effects, damage reactions and immunity rules. Per-actor
phases pause away from a visible hot surface and persist in world snapshots.
It neither substitutes direct health subtraction nor copies T1's napalm cadence.
The native routines and their existing recorded-source comparisons are unchanged.
All three heroes on each of the four hot-floor stages match an actual native
flame's actor state and RNG through the first hit, including the 100-to-95 health
change; airborne and invulnerable fixtures retain native behavior.

Imported texture scrolling reuses `effects::TextureScroll`, following
`EFFECT.C::UpdateTexScroll`: signed 16-bit accumulators, unsigned remainder,
four fractional bits and VRAM-word horizontal coordinates. Native world logic
ticks advance those small owned states; presentation applies their quantized
offsets to the original or replacement material, without changing the source
texture or consuming RNG. Material keys retain the image coordinates so identical
artwork at different VRAM destinations can move independently. The existing
source-C arithmetic oracle also covers non-power-of-two rectangles and negative
and overflowing accumulators. No TAS allocation or batched-state machinery is
imported. This adds no gameplay setting or graphical preset override; existing
water presentation and demo controls retain their meanings.

Imported water uses the source ACM water bit `0x0004`; `0x0008` is wooden
planking and must remain dry. `game_types.h` and `MOTION.C::SwimCheck` distinguish
these from the overloaded airborne bit on T1's per-character map copy. Surveys
of exposed water samples across all seven water-bearing templates found no
authored floor below their surfaces. The optional T2 mode therefore adds MCD
bottom nodes with material `0x300`, retaining each original water rectangle,
slope and hole mask, and checking its exposed ACM row before returning a bottom.
Original ACM data and scenery meshes remain unchanged. No seabed artwork is
invented or copied. The 4,000-game-unit default is an optional-mode design choice,
configurable through `--water-depth` (0 disables it), not an extracted T1 depth.
Depths remain below T2's signed 16-bit depth-difference limit. T2's existing
shallow/wading/swimming classification, diving controls, breath and collision
responses are unchanged; recorded native movement and swimming comparisons
remain their algorithm reference. This is a gameplay setting, independent of
Original/Modern graphical presets and their water demos.

Imported pickups share the port's `ITEM.C::RestoreItemLayout` floor resolver,
including its four fallback offsets, strict 1,000-unit acceptance test and probe
order. All 33 authored layouts contain only medicine, grenades and smoke bombs;
these map to T2 inventory/model IDs 1, 6 and 10. Their placed, unlit items reuse
native resting-item settlement and pickup contacts, animation eligibility,
inventory arithmetic, selection, sound and HUD notifications. The optional-mode
mapping and scene-item wrapper are new code. T1's billboard presentation and
ten-tick transfer controller are not imported into the native T2 simulation.
Placed supplies use the resting grenade's 400-unit contact extents. Presentation
aligns the native models' lowest vertices with the floor, since their original
hand attachment origins can bury them. The existing native item meshes and
replacement identities supply presentation, independently of graphical presets.
No item placement data is checked in.

The portable imported-mission director reuses the existing `STAGE.C` event
interpreter and `CHRANIM.C` cinematic runner. The constructed original roster
supplies stable actor identities, including initially inactive bosses and
secondary bodies; construction-only actors are not duplicated. Nobles and
scene props stay in the original cinematic cast. Native T2 retains interactive
movement, combat, AI, inventory and health. Positive script health thresholds
are scaled to the counterpart's maximum HP with integer division; death-status
and player-attack gates still use the original event predicates.

Only cinematic ticks run the original actor and camera controllers. Native gameplay
pauses until the authored scene and audio tail finish; affected actors then
receive the resulting placement, visibility, health and weapon state. Native
motions, collision probes and cameras resume at that boundary. The shared RNG
continues through the scene; live T2 animation phases never index T1 clips.
Script-hidden actors are excluded from distance activation and the optional
all-active override. Source population adjustments exclude scripted duplicate
boss phases. A scripted native objective waits for original success/death
events, then uses native ending/results machinery. Snapshot fixtures serialize
the director and native world together; this does not yet add a native F1 save
format.

Native gameplay also runs the existing scalar `EFFECT.C`/`MISC.C` ambient
callbacks after T2's update, sharing its RNG and gameplay clock. Fire, puff,
snowfall, decorative sprite, bonfire and sound callbacks retain their original
order, pauses, emission schedules and off-screen RNG consumption. The original
door/pitfall callbacks and texture-scroll advancement are excluded here because
the native World owns those mechanisms; reserved scroll slots stay occupied.
Source effects continue through the original cinematic runner, including retail
clock restoration at event handoff. No extra source actor, AI or item update is
introduced. Original sound-bank cues use the current native listener; cinematic
audio still uses its original listener and XA tracks.

The shared source sprite renderer supplies world-space billboards for the native
presented camera, so their positions and depth follow native scenery under every
preset. Retained materials preserve image identities
across the T1/T2 VRAM switch, and enter the native particle/HUD depth ordering.
Existing fire and transient-light discovery is reused; replacement weather hides
original snow. Source routines and sprite scaling were rechecked against the
read-only sibling `MISC.C`, research `misc.rs` and viewer `effects.rs` (hashes below).
The adapter is new scalar orchestration over existing owned state, not an imported
research simulation architecture. No retail asset data is added to Git.

Both native hosts construct a fresh original Game from the selected stage,
layout, story and language on start/retry. Shared Gaisen mesh/effect/caption
rendering presents its cinematics; the native renderer retains its own door and
pitfall transforms, avoiding closed duplicate scenery. Source scroll accumulators
and VRAM copies follow the imported stage phase across the handoff. T1 sound cues
carry their own bank; XA dialogue and music use the existing cancellable disc
loader and resume at the source tick after acceleration. T2 input, mission time
and simulation pause through the original cinematic tail. Original scenes keep
their authored cast; Tatsumaru uses Rikimaru's story.

Initial T1 pickup instances are retired in the imported director after their
placements have been transferred to T2. Removal uses the same collision cleanup
as the existing scalar `Items::dispose` pickup branch; later cinematic item
requests remain available. The shared native loose-item draw path freezes native
props throughout original scenes, including parented arrows. Flame sprites keep
detached T2 artwork when source cinematics select T1 VRAM. Item simulation,
collection and inventory remain native. The sibling `ITEM.C`, research `items.rs`
and viewer `world_items.rs` disposal/ownership paths were rechecked read-only.

Native particle presentation also reuses the existing draw path during imported
scenes. Source sprites, points, ribbons and surface quads are reprojected through
the cinematic camera without stepping the native effects pool. Detached sprite
materials retain source texture identities and the shared Original HD blood
refinement; sprite edge coordinates and HD center coordinates retain their
respective sampling rules. Particle lights use the same frozen native emitter
frame. Original cinematic overlays remain in front. No native particle algorithm,
RNG schedule or gameplay timing is changed.

Read-only references rechecked for this adapter:

| Repository | File | Working-tree SHA-256 |
| --- | --- | --- |
| `tenchu-decomp` | `src/main.exe/CONFLICT.C` | `1a154bd6647260b35cd0af5d38c7c42cd85490e2cd12c92340d2b7095eceeee9` |
| `tenchu-viewer` | `src/collision.rs` | `738fcee9ad44e304ddfb017eb4633e0b6b1ef788bff2f552d5f7012c7e20ffa1` |
| `tenchu-decomp-glitch-research` | `tools/tenchu-sim/native/terrain.c` | `75be1d3e10ccc68ddd8da17d508ecd500bf5fbb044971259bd2862908a1bb18c` |
| `tenchu-decomp` | `src/main.exe/MISC.C` | `6460e4ee09a9c4764b9842013ecacaa5abf0551c8729357a9e18ba2de9ef4455` |
| `tenchu-viewer` | `src/doors.rs` | `cbce5960352c61e09f65783ced7e12222329c1b0d4620aea1dcf2ac156381ed0` |
| `tenchu-decomp-glitch-research` | `tools/tenchu-sim/src/misc.rs` | `270e0d5c5b8a71ae29a625acce5e9e594bef984db25e532b61270b7d69776d66` |
| `tenchu-decomp` | `src/main.exe/EFFECT.C` | `a50b850d80090eda8cc39770d9d3026dc6888936eb2b1324d6c2821348d4da17` |
| `tenchu-decomp-glitch-research` | `tools/tenchu-sim/src/effects.rs` | `2ea6b3ddc3a00760d8c7f9f44d306649fd32d25fb8990c9e9b10f8096f6a88a4` |
| `tenchu-viewer` | `src/renderer.rs` | `aa50e228ffe51c24af55a29d9fd7eec5bdfc79912db0c3aa8efba9a5d8e2d092` |
| `tenchu-viewer` | `src/effects.rs` | `5ed301115352dc99e18741d6ee56274f9c1a8d5c1a892f9e336269488b254c48` |
| `tenchu-decomp` | `src/main.exe/game_types.h` | `556374b199511fc9889eb560c7ed04db694362674c6a2071ed9fc095e55385f3` |
| `tenchu-decomp` | `src/main.exe/MOTION.C` | `7d5cddc279921e20a9e1e0066370d08b1f0dd8e81a2b047d46e0995ef5df7a82` |
| `tenchu-decomp` | `src/main.exe/ITEM.C` | `fd5a6d31ef3e5628d792a4f05604d7e40ff588663c339651858e161bee57e78a` |
| `tenchu-decomp-glitch-research` | `tools/tenchu-sim/src/items/rolling.rs` | `aaceee4bfbc8aeb7a5dde8b1c5caaa20c6a68c670f2e5ebcc9da448a81b62365` |
| `tenchu-viewer` | `src/world_items.rs` | `bf112a0dceb2c4d75fa6e54d6eb83f6721f7ebde5ab71a780aa16c8271526bd8` |
| `tenchu-decomp-glitch-research` | `tools/tenchu-sim/src/items.rs` | `cb7f3506016645724a7f30592114f74fc29c2121beefb71ac21c0f392c722837` |
| `tenchu-decomp` | `src/main.exe/STAGE.C` | `dc1573257be1b02eeaaa96cd1e3c6ce8b952da3dbd4a122e669a29e4d819a391` |
| `tenchu-decomp` | `src/main.exe/CHRANIM.C` | `5e8c2a7548b441bdb68b16b54b7ac2fb6c9dd5f791868295d625c3fb2297c825` |
| `tenchu-decomp-glitch-research` | `tools/tenchu-sim/src/stage.rs` | `3c2078b66fbb1c5d48a105d13a04ebf899a27811449e94e8fbb3e58fe52655bc` |
| `tenchu-viewer` | `src/scene.rs` | `7de326a13573430e02478bddadacdde14371b8f24566efa20f831d450a525c4c` |

## Asset, scalar and renderer checkpoint (2026-10-20)

The asset decoders and texture shader adapt the viewer’s format knowledge.
Scalar math, motion, input and terrain follow the matching routines and the
research model’s regression cases. No batched simulator code is included.

`~/programming/tenchu-viewer` at `677cdc1f37710eec17b0479e7714dc3be09f2003`:

| File | Working-tree SHA-256 |
| --- | --- |
| `src/mesh.rs` | `753ebe63e612c8a1f5b90c3ba7049688b28fdcd97e0567a06c4a270aa766da15` |
| `src/motion.rs` | `124849546ac1135c963f6e9cd6c1e2077d06b2aecc6315d9a3c491ca411949a7` |
| `src/collision.rs` | `738fcee9ad44e304ddfb017eb4633e0b6b1ef788bff2f552d5f7012c7e20ffa1` |
| `src/scene.rs` | `7de326a13573430e02478bddadacdde14371b8f24566efa20f831d450a525c4c` |
| `src/renderer.rs` | `aa50e228ffe51c24af55a29d9fd7eec5bdfc79912db0c3aa8efba9a5d8e2d092` |

`~/programming/tenchu-decomp-glitch-research` at `9ac830e2234f1217daa096198cebadd3f80c0b02`:

| File | Working-tree SHA-256 |
| --- | --- |
| `tools/tenchu-sim/src/geometry.rs` | `a2b03900a979336300d77f47ad4fc2ebdae8f9817577107c8fb04d188889ce13` |
| `tools/tenchu-sim/src/spline.rs` | `e275c72aada8c2bd5bff0303c90e74c3cc3b0e10badb597e2b40cbc8a1972fe0` |
| `tools/tenchu-sim/src/command.rs` | `387a8aa2c254f0cebb023749d15d2316ad742c54e4dfc0a682d4b59b804eed54` |
| `tools/tenchu-sim/src/random.rs` | `3990b504daf0099284e96b6dc515e693bfe9492fbd979503595bb83b92f430ab` |
| `tools/tenchu-sim/src/terrain.rs` | `4098c4db4323e2ca04f6f011af855e16746095dcf81386b0cb64744f53cdd47f` |

`~/programming/tenchu-decomp` at `cd3a505559bc748ba7be0082ccea58c1d4908407`:

| File | Working-tree SHA-256 |
| --- | --- |
| `src/main.exe/ACTION.C` | `8599e6f2b0c7c15723d3c5f82fa6823f0b1f53e896b4ff83a4bc8e1fb927f8cd` |
| `src/main.exe/APPEAR.C` | `6626d5d5491a74dd826fa6a6e9fb0599b3ba8b5846e2e7377ef1b0a3e79ef86b` |
| `src/main.exe/STAGE.C` | `dc1573257be1b02eeaaa96cd1e3c6ce8b952da3dbd4a122e669a29e4d819a391` |

## Native inspection tools (2026-10-20)

`~/programming/tenchu-viewer`, revision
`677cdc1f37710eec17b0479e7714dc3be09f2003`, supplied the inspection reference:
ACM quarter-cell masks, slope surfaces and terrain colors; ConflictObject body
and attack boxes; standing/crouching sight envelopes; event zones, patrol paths,
free camera and picking. Its working tree contains unrelated research; the exact
consulted files, including the modified `web.rs`, are identified below.

| Source | SHA-256 |
| --- | --- |
| `src/collision.rs` | `738fcee9ad44e304ddfb017eb4633e0b6b1ef788bff2f552d5f7012c7e20ffa1` |
| `src/sight.rs` | `7a959df4291d24d72a686ee3d5091ceb9d8cde0b4ab68048409d414beb9841d6` |
| `src/spatial.rs` | `360d6bccc19b0511468af813a5adb55d302ceeb6698690b9eea2582f606e3f44` |
| `src/web.rs` | `046e76fb1fbe8e6bff9e42dd0e3016e7ea5a8c1938efffc85f1f3b1969c3f79d` |

The port adapts these ideas to owned live state without the emulator bridge.
Terrain picks use original integer `node_level` after triangle intersection.
Free-camera models derive from cloned poses; all overlays borrow the game
immutably. The original gameplay camera, visibility/packet accounting and
render-derived gameplay state continue to update normally. Sight bounds show
calm-state distance/angle limits, not an occlusion solution. The optional sight
multiplier changes distance thresholds only; the original C oracle still checks
100% behavior. Teleport is an explicit gameplay edit with pose/contact refresh,
not a claimed original function.
| `src/main.exe/PADCMD.C` | `570e8ab66ddfe86b6a69271093c0c3ba187304985c252ee79bfa3a459d415f78` |
| `src/main.exe/CONFLICT.C` | `4fd248c53cd709febd10f8f748dabe32e7844f1b5b91ee845343f57a7b7df4c0` |
| `src/main.exe/game_types.h` | `27e346901f78a9664385cd4110ca089dd45fc9b5ac8d6e883cacd08ed2e1cb07` |
| `include/psxsdk/libetc.h` | `2d8dd8ba91ba482f6eaf7eff9270853c737f0f5729289b44c7f5b8a131b61e3c` |

## Scalar movement and desktop input (2026-10-20)

Movement was rewritten as ordinary owned actor state, following these matching
C routines and the research model’s source-order regression evidence. The native
window, CLI replay and fixed-step host integration are new code.

`~/programming/tenchu-decomp` at the revision above:

| File | Working-tree SHA-256 |
| --- | --- |
| `src/main.exe/HUMAN.C` | `9138dbd55667b99dec7b7703ac58a6325dc70654bda3f0612b2af33340892158` |
| `src/main.exe/MOTION.C` | `7d5cddc279921e20a9e1e0066370d08b1f0dd8e81a2b047d46e0995ef5df7a82` |
| `src/main.exe/EFFECT.C` | `a50b850d80090eda8cc39770d9d3026dc6888936eb2b1324d6c2821348d4da17` |
| `src/main.exe/humanoid.h` | `e10827d154b8a55e40e4a740ef8225fe2f0ea742586fc80a5df520a5977b9022` |
| `src/main.exe/tuning.h` | `d24d0528aafd617a572eb1201edb3518d8ff497adaae82e44a9695e7c4d7897e` |

`~/programming/tenchu-decomp-glitch-research` at the revision above:

| File | Working-tree SHA-256 |
| --- | --- |
| `tools/tenchu-sim/src/body.rs` | `980adfaefcbe33af67fb5b36b881f5f747bedbed2d70b04e1eaccf398267dac4` |
| `tools/tenchu-sim/src/ground.rs` | `79df01195397c37371ce07dbebb1af0e7cd5d5efa34ec053f4c1b23bd0a86559` |
| `tools/tenchu-sim/src/locomotion.rs` | `f16dbc13959c5788dbd6aa8b82733fac09875bc590f6e5fa20752c65efd402b3` |
| `tools/tenchu-sim/src/hang.rs` | `80d92736fa26d2b6209e3b0c652759f8a8bcebaea6872078108fcf523ddf2bea` |
| `tools/tenchu-sim/src/crouch.rs` | `6e4160e91edeac53a19b4ebac567ce430aa30a28e576d27cf80dc4fb53ecc988` |
| `tools/tenchu-sim/src/effects.rs` | `7d6de4c9a97f8f50f1e8bf8b09ca698f94525b716ffbfe9815777679fd046a6b` |
| `tools/tenchu-sim/src/controller.rs` | `adaf0e5d7c8c46616fe9eba793d898f626064739cbbb3900b7b141782d30ac7b` |

## Coordinate caches and ordered contacts (2026-10-20)

The scalar scene/cache walk follows the SDK behavior documented and tested in
`tools/tenchu-sim/src/geometry.rs` above. The collision pool and body resolver
follow the matching `CONFLICT.C` and `HUMAN.C`, including retained tail slots.
Model construction and draw visits also reference this file in `tenchu-decomp`:

| File | Working-tree SHA-256 |
| --- | --- |
| `src/main.exe/3DCTRL.C` | `1175982b0890852071a4b0f581ab637b24258d9fe2153b94d958d0edd337c45a` |

## Source camera and view transform (2026-10-20)

The camera uses scalar owned state and tables read from the supported executable.
Terrain rays also follow `EFFECT.C` above; head tracking follows `HUMAN.C`.
The SDK view transform was checked against generated retail assembly and one
private capture. Smoothing has a private-fixture comparison against matching C;
neither the C nor captured RAM is needed by the game.

| Repository | File | Working-tree SHA-256 |
| --- | --- | --- |
| `tenchu-decomp` (revision above) | `src/main.exe/CAMERA.C` | `759da5c93aaa780ec4dc113bc0b49b18eeee7bc27f63c4b2024a5b520b4c5e86` |
| `tenchu-decomp` (generated retail assembly) | `.shake/gen/main.exe/asm/SDK_TEXT_55714.s` | `85568476bf02dc47e015f0fd7f90e9b3909e5009f326f190090561bd5e35ccc8` |
| `tenchu-decomp-glitch-research` (revision above) | `tools/tenchu-sim/src/camera.rs` | `e7a0277b94ad4d9d98853f364ea0816b1a1b85a6cb0c6af6955d9344b455c34d` |

Weapon metadata, attachment construction and equipment swaps follow
`APPEAR.C` and `game_types.h` already recorded above. Weapon geometry uses the
same checked TMD reader as the original character models.

## Stage roster construction (2026-10-20)

Construction, layout installation and story ordering follow `WORLD.C`,
`STAGE.C`, `APPEAR.C` and `HUMAN.C` recorded above. Patrol control retains
`ControlTraceLine`'s narrow counters and direction fold. Additional matching
sources at the same decomp revision:

| File | Working-tree SHA-256 | Use |
| --- | --- | --- |
| `src/main.exe/ITEM.C` | `fd5a6d31ef3e5628d792a4f05604d7e40ff588663c339651858e161bee57e78a` | Temporary dog/disguise construction |
| `src/main.exe/THINK.C` | `65ddde563a175579f83c1f26e00cd63848b9abe2fb82a326097a42a7d987b23a` | Think-program selection |
| `src/main.exe/CHRANIM.C` | `5e8c2a7548b441bdb68b16b54b7ac2fb6c9dd5f791868295d625c3fb2297c825` | Identifying CVA-mutated homes excluded from the roster fixture check |

## Visibility and sight checks (2026-10-20)

`3DCTRL.C`, `HUMAN.C` and `CONFLICT.C` above define root clipping, sight guards
and terrain passage. These research files supplied scalar arithmetic and
regression evidence; the new runtime has no parallel projection/continuation
machinery. Revisions are the ones recorded above.

| File in `tenchu-decomp-glitch-research` | Working-tree SHA-256 |
| --- | --- |
| `tools/tenchu-sim/src/projection.rs` | `f6c4385b5317290e3bba067f1275421784bc1b306cac3c1f576df722c0c27b7e` |
| `tools/tenchu-sim/src/allocation.rs` | `2fa9018eb96dc7c427dc8b1177120e6d2d6a2c0ca7722e63f58ae51ff364ed7b` |
| `tools/tenchu-sim/src/sensing.rs` | `c9f2ffba7d2d73d7c589316941213398ba3e5824d3a7a1aa1a0ae23265a569f6` |
| `tools/tenchu-sim/native/sensing.c` | `d46bf244fbf33a085e24324041b26b3a9a4fed49d992664e743cf5d20c8ca73c` |

## Scalar AI and ordered actor control (2026-10-20)

Controllers follow `THINK.C`, `HUMAN.C`, `APPEAR.C` and `tuning.h` recorded
above. The reinforcement type table is read from `MAIN.EXE` at `0x80089e14`.
Research code clarified the freed-caller continuation and test-oracle boundary;
no batched actor storage or source-C runtime code was imported. The combat oracle
extracts actual decision bodies and supplies native test structs/side effects.

Optional bulk-call placement (#77, 2026-11-12) is a PC extension. Original
`HUMAN.C` pushes by width/8 for each overlapping body, after terrain contact;
creating 32 guards at one position amplified those source pushes and stranded
recruits beyond collision ground. The fix leaves source collision, AI and
single-guard placement intact. Larger optional groups search separate nearby
positions using the existing source floor/vector probes, terrain cover rays and
solid-object collision boxes. A clear ground approach connects each position to
the caller; bodies cannot overlap at creation. Search consumes no additional RNG,
and stops when nearby covered space or population capacity runs out. This is
not a replacement pathfinder or a change to native T2 reinforcement code.

| Repository | File | Working-tree SHA-256 |
| --- | --- | --- |
| `tenchu-decomp` | `src/main.exe/item.h` | `99109f2c30cc5b661e52225d14d14da287dc48045246e8657b9d29eefee0017c` |
| `tenchu-decomp` | `src/main.exe/sound.h` | `405f3e09c98bcdea57852ec640f1249975e27f9bf44edf242084c2ef1e36159b` |
| `tenchu-decomp-glitch-research` | `tools/tenchu-sim/src/ai.rs` | `c2f07eede86335dfb3047dd641eb42e90cc17ceb156e05325f05311091341439` |
| `tenchu-decomp-glitch-research` | `tools/tenchu-sim/src/birth/replacement.rs` | `ebf4c3fc4f247284af7b3aae621ca21e44b18f3bf9df665c636f4c43afc0aaec` |
| `tenchu-decomp-glitch-research` | `tools/tenchu-sim/native/ai.c` | `8c783ef32ee1cc58fff24227118fdb84fc42f0df3ebcb0a277813599cf8429f2` |

Shared effect allocation, `DrawShadow`, splashes, droplets and attached flashes
follow `EFFECT.C` above and this layout/allocator header at the same revision:

| File in `tenchu-decomp` | Working-tree SHA-256 |
| --- | --- |
| `src/main.exe/effect.h` | `b274c297c776620cfa28ef26a0d0f3637f233e9fb3317a5d76ffd18a932c94f5` |


## Activation and logical drawing workload (2026-10-20)

`WORLD.C`, `3DCTRL.C`, `HUMAN.C` and `EFFECT.C` above define the activation
period, previous sampled budget, construction order and drawing side effects.
The scalar reference sections of the research counters supplied the integer
geometry algorithms; no SIMD slabs, search bounds, imported-RAM runtime or GPU
timing/rasterizer was adopted. Optional tests use matching activation C and a
separate BizHawk/Mednafen GTE executable; neither is part of the runtime.

| Repository | File | Working-tree SHA-256 |
| --- | --- | --- |
| `tenchu-decomp` | `src/main.exe/IMAGES.C` | `4ad4a53038c560c889c0057b6c1b7d3903da2585dbbd0e86682af24e94d71799` |
| `tenchu-decomp` | `src/main.exe/model.h` | `1a390b1d673df773a43dcfb58e341af9d3f99c5a5a9135ec450c358d4bd59c00` |
| `tenchu-decomp-glitch-research` | `tools/tenchu-sim/src/construction.rs` | `8ffca448d7c39a8edc3864fff5ee418438cc42a2309fdfecd695573d6790651d` |
| `tenchu-decomp-glitch-research` | `tools/tenchu-sim/src/render.rs` | `3a98f8aca8602071ae4e5908e8c29ad7743be32fcbf9bfe0d65add6d670d2e34` |
| `tenchu-decomp-glitch-research` | `tools/tenchu-sim/src/near_packets.rs` | `bbd545b68642dd4159bd05a76c9af5f3193f71d9b3c29728a15e5c0aefff5786` |
| `tenchu-decomp-glitch-research` | `tools/tenchu-sim/src/sprite_packets.rs` | `2b70e70d368cd98a43aaefdf827da6186c486a32c9a00ae461c6808981cf9e65` |
| `tenchu-decomp-glitch-research` | `tools/tenchu-sim/native/gte_oracle.cpp` | `11b23899158103d574de865abbbd388bd4f8ec851cb4fa33d4700f8454639ee5` |


## Melee, damage and death (2026-10-20)

The scalar attack, guard, damage and death paths follow `MOTION.C`, `HUMAN.C`,
`THINK.C`, `CONFLICT.C`, `EFFECT.C` and the headers recorded above, at the same
working-tree hashes. Stealth death event lists are read from the executable's
`DeadEvents` pointer table at `0x80086b0c`. Blood/gore, impacts, blood pools and
weapon trails retain the source RNG, shared-pool and coordinate visits.

The optional damage comparison extracts the original DamageControl and
cleanup/scoring helpers at test time. Its native test shim supplies open terrain,
real-disc motion descriptors, arithmetic movement and effect-call RNG costs.
It checks decisions and ordering, not complete native SDK/rendering equivalence.
No matching C, executable tables or disc assets are bundled in the runtime.


Effect presentation reads all 62 entries of `IMAGE/IMAGES.ARC` after stage and
character texture uploads, following `START.C`, `IMAGES.C` and `EFFECT.C` above.
The wgpu vertex/batch conversion is new code; it reads prepared core graphics.
Additional decomp headers at the revision above:

| File | Working-tree SHA-256 |
| --- | --- |
| `src/main.exe/main.exe.h` | `511108e5103d791e0457cfbf209efa4dd59f95c8a475edea11a7370ff422d7df` |
| `src/main.exe/images.h` | `415c9dfb272a098b396451fd26f639b32c9f4b9e167d7f40ac1b416d712de1ca` |

## Scalar dropped items and pickups (2026-10-20)

The owned 30-slot item pool, rolling physics, layout placement, inventory drops
and pickup transfer follow the matching C, including allocation and update order.
The research implementation informed edge cases; its slot bytes, imported state
and batched storage were not reused. Original-C tests use recorded terrain
responses to isolate item arithmetic and branching.

| Repository | File | Working-tree SHA-256 |
| --- | --- | --- |
| `tenchu-decomp` (revision above) | `src/main.exe/ITEM.C` | `fd5a6d31ef3e5628d792a4f05604d7e40ff588663c339651858e161bee57e78a` |
| `tenchu-decomp` (revision above) | `src/main.exe/item.h` | `99109f2c30cc5b661e52225d14d14da287dc48045246e8657b9d29eefee0017c` |
| `tenchu-decomp` (revision above) | `src/main.exe/INFOVIEW.C` | `e4aef1960f32907c3217bbdb3552204f99693124261ede8e9aaa3b6deba15af0` |
| `tenchu-decomp` (revision above) | `src/main.exe/3DCTRL.C` | `1175982b0890852071a4b0f581ab637b24258d9fe2153b94d958d0edd337c45a` |
| `tenchu-decomp` (revision above) | `src/main.exe/layout_save.h` | `31531d6c0942c77ebe82132f7f86de543178bd6ae6b51119d8b676ea346cd8b9` |
| `tenchu-decomp-glitch-research` (revision above) | `tools/tenchu-sim/src/items/rolling.rs` | `c780da63cacd9f2ccf4b6ef6fd1d78871cb948bf0a90d23d2d05a6dbce147665` |

Stage loading restores the shared image archive after the stage/common/player
texture packs, matching `CreateStage` → `InitializeImage`. Loading it only at
startup lets the stage pack overwrite item-icon texels and palettes.

`tenchu-decomp` (revision above), `src/main.exe/IMAGES.C`: `4ad4a53038c560c889c0057b6c1b7d3903da2585dbbd0e86682af24e94d71799`.

## Scalar projectiles and item damage (2026-10-20)

Flight arcs, targeting, arrows, gunshots, shuriken, item damage, ranged animations
and scatter particles follow `ITEM.C`, `MOTION.C`, `EFFECT.C` and headers at the
hashes recorded above. Bow timing is read from `0x80097714` in the executable.
The ordinary scalar implementation owns projectile state alongside the existing
item pool. Runtime code does not execute original instructions or depend on C.

The optional XYZ-rotation comparison executes only the retail SDK RotMatrix
instruction range in the existing test oracle. This supplements the source-C
flight/damage checks and ordinary-tick ranged scenarios.

| Repository | File | Working-tree SHA-256 |
| --- | --- | --- |
| `tenchu-decomp-glitch-research` (revision above) | `tools/tenchu-sim/native/sdk_rotation_oracle.py` | `9f1fe49761cf8119b26b839380732ea542046eebcef7178c83ca142075420bdf` |

## Inventory and HUD (2026-10-20)

`INFOVIEW.C`, `START.C`, `game_types.h` and `main.exe.h` at the hashes above
define item selection order, reserved-slot behavior, life-bar allocation and
expiry, proximity feedback and the fallback launch loadout. Life-bar style
parameters and image IDs come from `0x8008e414` and `0x8008e4b4` in `MAIN.EXE`.
The HUD owns scalar state and prepared sprites; presentation cannot advance it.

## Player aiming and consumable items (2026-10-20)

`MOTION.C`/`ITEM.C` supply quick/aimed shuriken, cancellation/refunds,
interruption drops, caltrop scatter/arming and medicine animation/healing.
`THINK.C` supplies enemy medicine requests. The working-tree hashes above still
apply. Item cleanup can access the actor currently executing control as well as
the roster, preserving immediate owner-flag writes during pool eviction.
Shared icon scales and reused item rotations remain live scalar state.

## Grappling and cable effects (2026-10-20)

`ActKAGI`, `ProcKaginawa`, `ReqItemUse`, `SetFlyWire`, `DrawFlyWire` and
`SetWire` in the matching files above govern aim/release, camera, motion masks,
pull/contact transitions, cable RNG and integer curve sampling. The runtime uses
ordinary scalar actor/item/effect state. The original empty-curve hook draw uses
undefined stack coordinates; the port explicitly omits that draw.

Additional behavioral references in the research repository at the revision above:

| File | Working-tree SHA-256 |
| --- | --- |
| `tools/tenchu-sim/src/grapple.rs` | `b3f7b34a5b1baa42201c02929355a9f040cb37843e0a827ea058222de9541a87` |
| `tools/tenchu-sim/src/wire_packets.rs` | `e67a1e26aeceb714f88bd0adbc4af080f84146c41ecd09cbf49c935feceef05b` |

The new private test extracts the actual C hook setup/update routines. It compares
2,048 flights with supplied SDK square-root results and draw/sound/particle stubs.
No sibling source or C toolchain is required by the game.

## Smoke bombs, grenades and mines (2026-10-20)

The matching `ITEM.C` routines `ProcItemSmoke`, `ProcItemFire`, `ProcItemJirai`,
`FindItemTarget` and their request functions define throws, filters, timers,
collision changes, dud recovery and refunds. `EFFECT.C` defines the new smoke,
explosion and ember requests and updates. These are the same working-tree
versions hashed above. Shared scalar helpers retain request/update ordering;
there is no source-C runtime dependency.

A private comparison extracts `DrawSmoke`, `DrawExplosion` and `DrawHinoko`
from the actual source and checks 384 complete particle lifetimes, including
RNG, velocity, scale, color, sprite choice and disposal. Coordinate/graphics
submission is stubbed in that comparison. Controlled gameplay and window checks
exercise actual item use and rendering separately.

## Swimming and water transitions (2026-10-20)

`SwimCheck`, `ActSWIM`, `FallCheck` and body visibility in the matching
`MOTION.C` above supply entry/exit, motion and camera changes, steering, RNG,
attack cleanup and hook interaction. The runtime uses scalar actor state and
the existing ordered effects pool. Additional behavioral reference at the
recorded research revision:

| Repository | File | Working-tree SHA-256 |
| --- | --- | --- |
| `tenchu-decomp-glitch-research` | `tools/tenchu-sim/src/swim.rs` | `3ebfca456308dc54e65f1e7cf695f19e13ba7f4de41e85a10b2e864cda2cb5c1` |

Private-disc tests exercise both players through water input, hook cancellation
and shore exit, and a non-swimmer through drowning/collision removal. Targeted
checks cover entry splash RNG, one-time cleanup and falling attack cancellation.
These scenarios do not establish complete mission or water-presentation parity.

## Wall hugging and corner throws (2026-10-20)

`StickonCheck`/`ActSTICKON` in the matching `MOTION.C` above govern entry,
shared static pose-key edits, alignment, sliding, rolls and delayed throws.
`ACTION.C` defines motion update/hold behavior. `ITEM.C` supplies the raw
caltrop, grenade and smoke requests, now shared with ordinary item use. The
empty `ActCEILHANG` dispatch remains empty.

| Repository | File | Working-tree SHA-256 |
| --- | --- | --- |
| `tenchu-decomp-glitch-research` | `tools/tenchu-sim/src/wallstick.rs` | `6f2e224a48c642b6061007b3f053544f394b84d34f89f71648d5cfa32c14440f` |

The research implementation supplied behavioral context, not storage or copied
architecture. Matching C takes precedence, including `UpdateMotion`'s same-ID
early return. Mission data is owned and mutable by game control so edits to the
wall clip persist across users/re-entry. A private-disc check confirms the
modified tracks have distinct storage in the original Rikimaru and Ayame AMDs.

Retail wall sliding dereferences a null map at RAM `0x0000000c` when a probe
fails. Its vector byte is zero in the available retail capture. The port uses
`RefrectVector[0]` explicitly here; it neither reads a native null pointer nor
requires BIOS/RAM emulation. This behavior is checked for both advancing away
from the wall and reverting a sideways slide. Different low-RAM contents are
not part of this claim.

## Poisoned food and lure cleanup (2026-10-20)

`ProcItemDokudango`, `ReqItemDokudango`, `FindItemTarget`,
`restore_dokudango_target` and `apply_dokudango_reaction` in `ITEM.C` above
supply rolling, search order, owner recovery, AI redirection, eating, interrupted
drops and poison expiry. `MOTION.C` supplies the return-to-normal behavior.
The source stores a function pointer for the original AI; the scalar port uses
`Option<u8>` so program index zero remains distinct from no saved callback.

| Repository | File | Working-tree SHA-256 |
| --- | --- | --- |
| `tenchu-decomp-glitch-research` | `tools/tenchu-sim/src/items/poison.rs` | `893c917374d28d9c4d220ce54dd7656578c677028f2516ec0e89403813bffdd9` |

The research file is a behavioral reference only. Private-disc scenarios exercise
ordinary input, enemy following, eating, reaction/expiry, interrupted-drop RNG,
cleanup, and the source search-order quirk that can suppress owner recovery.

## Stage event and cinematic assets (2026-10-20)

`CHRANIM.C`, `STAGE.C` and their recovered structures define the ESD event
records and CAD command stream. The parser retains the original byte offsets
for subtitle strings and loads the chosen character's localized script. These
are the matching decompilation working-tree versions at the revision above:

| File | Working-tree SHA-256 |
| --- | --- |
| `src/main.exe/CHRANIM.C` | `5e8c2a7548b441bdb68b16b54b7ac2fb6c9dd5f791868295d625c3fb2297c825` |
| `src/main.exe/STAGE.C` | `dc1573257be1b02eeaaa96cd1e3c6ce8b952da3dbd4a122e669a29e4d819a391` |

The private-disc check decodes all 88 stage/character/language CAD files (502
sequences, 15,689 commands), checks event successors, and decodes all subtitle
strings without replacement characters. Synthetic tests cover truncated records,
signed fields, sentinel sizes and out-of-bounds text. No retail script bytes are
stored in the repository.

## Event execution, cinematics, fades and subtitles (2026-10-20)

The `STAGE.C` and `CHRANIM.C` versions above govern routing, cached targets,
clock restoration, CVA motion ownership, actor placement, camera cuts/pans,
cumulative waits and end cleanup. `MOTION.C` supplies guarded motion updates and
the global cinematic damage gate. `PADCMD.C`/`CHRANIM.C` show that controller
sampling stays at the entry poll during CVA; an item clearing ActionHalt does not
refresh that sample. `EFFECT.C` supplies fade allocation and clock
arithmetic. `CAMERA.C` and `WORLD.C` confirm that normal and cinematic control
share `ViewInfo`; the port keeps a separate immutable view of the rendered frame,
not a separate normal-camera position. Source score packing and rank computation
are used for training's sequence selection and subsequent results work.

Additional matching source files at the decompilation revision above:

| File | Working-tree SHA-256 |
| --- | --- |
| `src/main.exe/draw_glyph_.c` | `b53f92efcc7181b741888788edc10be93ca4a9f7e8b10620bf811e7fb39d9dd6` |
| `src/main.exe/telop_text_width_.c` | `ff94949d90d52753b09ac4f2cfaa23e3fc1dd88a12c835c8eaec836422fbf047` |
| `src/main.exe/draw_telop_line_.c` | `77fa51787c93e7595d353eb9ad885ce2b7ae55048c96a4cc825fd964db95eb92` |
| `src/main.exe/initialise_font.c` | `13bc65c8f9a759d9494b96b3eafcaeccd9716b699ca8c048f21fb10dbd2e2373` |
| `src/main.exe/SetupTelop.c` | `cf3b80b2a8fda7c57f5138d89de6473214abc7fbcc36c5bc4fb6c043efc041c8` |

Latin glyph pixels and widths come from the supplied disc/executable. The Shift-JIS
KROM rasterization path is identified but not implemented; no BIOS font is copied.
Widescreen bars/fades extend to the host viewport. The source's intentional
one-second post-music hold preserves a frozen world independently of host refresh.
CD startup latency and PS1 frame-cost stalls are not simulated.

Private source-C harnesses compare event routing/death returns (with a controlled
CVA callback), camera cuts/pans (with supplied SDK square-root/direction results),
fade state/colors and score components. Separate live-world Mission 1 script and
window checks cover integration. A campaign diagnostic attempts all 126 English
sequence entries in isolation, including source-defined early returns. This evidence does not establish complete
campaign, audio or uninterrupted retail-gameplay parity.

## Results, records and inventory rules (2026-10-20)

The portable progression state follows the original stage-end bookkeeping,
per-character stock and per-layout score records. Training uses its separate
five-entry grade/time leaderboard and prize path. Original byte overflow,
locked/infinite markers, random award retries and leftover-item ordering remain
intact. Shop limits and stage prizes are read from the supplied executable.

| File | Working-tree SHA-256 |
| --- | --- |
| `src/main.exe/StageEndScreen.c` | `20251d89fe30220963dcb11471b2bd6e7908d5a7893a7c8eeb7f05ba70b3e5c0` |
| `src/main.exe/award_stage_items_.c` | `ad8bce152cc5a32036d932f31207c2bc3349e29dcf8c5e176de5540391cf308f` |
| `src/main.exe/mission_score_screen.c` | `e3b8ab0e195477eae678e0e2cb099409ef3c11556b8217279b0f7bcc408689e8` |
| `src/main.exe/BriefingAndInventorySelectionScreen.c` | `bab7073d72addfc57e69a789e42650a64cdf27bca3efa4588fdfb8fbc16a7d66` |
| `src/main.exe/START.C` | `41eb63500c09fa33d8938a9e8acc541789038d9df8971c3ee14e5d835f2591e3` |
| `src/main.exe/game_over_screen_.c` | `7e292e6ea605fa1b6ac809b4628094d807565765af7884c4f9abbcb7590b1005` |
| `src/main.exe/clamp_shop_stock_.c` | `6ff4e219bc87507b533af959b5e05c20ae595d089e3d4c653483bbb0307a35e5` |

An independent C harness checks 2,048 reward/leftover cases and exact RNG state.
Portable integration tests cover best-record ties, unplayed-layout preference,
character isolation, training ranking, loadout limits and stock retained on retry.
The original score oracle still passes after moving score calculation onto the
packed record. This commit supplies rules; host screens and saves follow.

## Campaign host and portable saves (2026-10-20)

The host uses the progression rules above and replaces memory-card UI with a
portable checked save and atomic native file replacement. Menu graphics/timing
are intentionally simple. The stage loader retains all three layout candidates
for random selection, then chooses at WORLD.C's original boundary after player
and helper construction. APPEAR.C defines armour model substitutions, consumption
of the carried armour, and the already ported damage flag. 3DCTRL.C documents the
original VSync-derived startup seed; the PC host instead has an explicit,
repeatable seed lifecycle independent of menu/display duration.

| File | Working-tree SHA-256 |
| --- | --- |
| `src/main.exe/APPEAR.C` | `6626d5d5491a74dd826fa6a6e9fb0599b3ba8b5846e2e7377ef1b0a3e79ef86b` |
| `src/main.exe/WORLD.C` | `f7999b02640fcdaecc8ee005941e3b7afb4108fbe598df6b8d8c8c19581e460f` |
| `src/main.exe/3DCTRL.C` | `1175982b0890852071a4b0f581ab637b24258d9fe2153b94d958d0edd337c45a` |

Campaign tests inject terminal outcomes to test result/retry/advance/persistence;
they do not claim to beat the missions. Separate existing event tests exercise
actual authored event chains. Original-disc checks load both characters' armour
variants and random layouts; private cadence and roster checks remain passing.

## Original sound assets and XA streams (2026-10-20)

The VAB parser, SPU/XA ADPCM decoders and cue resolver are new portable Rust.
The sound bank, note, channel and cue choices follow the decompilation at
`cd3a505559bc748ba7be0082ccea58c1d4908407`, including these working-tree files:

| File | Working-tree SHA-256 |
| --- | --- |
| `src/main.exe/AUDIO.C` | `cfef41d067b7d1099e5d64cfc4fcced2d4c0c8f85479ae79f8f482fe6f3537cc` |
| `src/main.exe/SEMNG.C` | `2acf89e99c288fa90d767245eda9c888f4ae9ea95688f332fadc0fbb02f32a10` |
| `src/main.exe/IMAGES.C` | `4ad4a53038c560c889c0057b6c1b7d3903da2585dbbd0e86682af24e94d71799` |
| `src/main.exe/OPAUDIO.C` | `8365aa533aba84ba110af4decfb66f65a806a8deade3c0de2c9f20d76e0ada64` |
| `src/main.exe/sound.h` | `405f3e09c98bcdea57852ec640f1249975e27f9bf44edf242084c2ef1e36159b` |
| `src/main.exe/music.h` | `ba4db842b2a1200f95750fabb18747bf54ed235d756640a364261a337345bccc` |

Format references: [PSX-SPX SPU](https://psx-spx.consoledev.net/soundprocessingunitspu/)
and [CD-ROM XA](https://psx-spx.consoledev.net/cdromformat/). No emulator source or
runtime is imported. The portable reader retains the raw Form 2 payload, checks
duplicated subheaders and selects the original file/channel. Cue offsets use
the game's double-speed CD conversion. Language-specific dialogue, shared
fallbacks and Japanese silent entries come from the supplied executable.

Private checks decode 104 non-trial VAB banks (9,139 samples), all 88 localized
stage bank selections and 419 distinct XA cues (399,853,440 stereo frames).
Another check compares 10,604,160 decoded samples across music and four dialogue
languages with [FFmpeg](https://github.com/FFmpeg/FFmpeg) 8.1.2. FFmpeg is a
test-only external oracle, not a runtime dependency. Synthetic checks cover
ADPCM saturation/loops, mono/stereo unit order, eight-bit units and raw sectors
with CUE pregaps. These checks establish decoding, not completed audio playback.

## Portable mixing and desktop playback (2026-10-20)

`tenchu-audio` mixes decoded samples independently of game state, clocks and
device APIs. It retains the 24-voice replacement cycle, bank/program/tone gains,
note 36 relative to each sample's tuning, loop boundaries and ADS envelope
progression at 44.1 kHz. Output uses linear resampling at the device rate. SPU
register emulation, reverb, Gaussian interpolation and CD seek timing are outside
this implementation. The desktop boundary uses [CPAL 0.18.2](https://docs.rs/cpal/0.18.2/cpal/),
with Nix providing ALSA development libraries and portable Rust dependencies.

The spatial conversion follows `SEMNG.C::SoundEx` and `AUDIO.C::PlaySE`, including
the player run-step attenuation, original angle folding and packed direction/pan
arithmetic. Program selection follows `APPEAR.C`'s stage appearance table.
`MOTION.C` supplies restored walk/run/wood/turn/crouch footsteps, dashes, landing,
ledge and jump sounds. Actor requests retain emitter position and listener pose
at their source call. Positional effects still sample the listener after the
completed logic tick, when both queues are presented with actor requests first.
Sub-tick SPU ordering is not claimed. Voice categories are suppressed during
cinematics and suspension.

The host dispatches every completed tick, including catch-up ticks. XA decoding
runs on a separate file-owning worker with cancellation and a 64 MiB cache; it
does not stall or advance gameplay. Pausing/focus loss freezes mixer playback.
Private C comparisons cover 4,096 spatial cases with supplied SDK math results.
Portable tests cover sample order across buffer sizes, pause/resume, loop/expiry,
voice replacement and envelopes. An asynchronous replacement test rejects stale
XA completions. Both characters' localized Mission 2 openings return to the
authored background cue. Isolated window captures exercise music/effects and
French dialogue, without sending sound to the user's desktop speakers.


## Environmental construction and fixed-tick updates (2026-10-20)

New scalar `misc` state follows `MISC.C`: source construction ordering, the
200-object limit, activation/deactivation before all active callbacks, door and
pitfall collisions/hinges, shared template coordinates, fire/puff/bonfire/snow
producers and ambient schedules. Asset tables and scrolling TIM names come from
the user executable. The persistent texture-scroll effect and snow particle
follow `EFFECT.C`; `3DCTRL.C` supplies model/sprite initialization and drawing.

| File | Working-tree SHA-256 |
| --- | --- |
| `src/main.exe/MISC.C` | `6b46b6d6ac8ae87c9871b3109fedd47172f5f0fa25476aaf873c3e41a894a19c` |
| `src/main.exe/misc.h` | `0579a437b71549205a5b0a70b7504ec17d794b41cd7086bba2c77eaf6f7f158e` |
| `src/main.exe/EFFECT.C` | `a50b850d80090eda8cc39770d9d3026dc6888936eb2b1324d6c2821348d4da17` |
| `src/main.exe/3DCTRL.C` | `1175982b0890852071a4b0f581ab637b24258d9fe2153b94d958d0edd337c45a` |
| `src/main.exe/CONFLICT.C` | `4fd248c53cd709febd10f8f748dabe32e7844f1b5b91ee845343f57a7b7df4c0` |
| `src/main.exe/AfsGetEntry.c` | `27ca3bd6f9e4c713185a67fff8a7b9baf3994340511ee2faf686d48c2c2b0f0c` |

The research model's `misc/door_underflow.rs` establishes that an exhausted
collision index aliases `systemAFS.maxElementArea` and two 24-bit ordering-table
links. The owner alias is not the door sentinel on this disc. The port proves a
single opening direction over all possible link values, by bounding the original
atan table quotient for positive coordinate ranges. All 43 authored doors pass.
It diagnoses unsupported oblique/out-of-range overrides instead of silently
substituting a direction. This is a bounded gameplay proof, not a GPU/memory model.

Research references at `9ac830e2234f1217daa096198cebadd3f80c0b02` (working-tree
content hashes; no imported RAM storage or simulation batching):

| File | Working-tree SHA-256 |
| --- | --- |
| `tools/tenchu-sim/src/misc/door_underflow.rs` | `fc4966d7d64e9e7589a6dc75d0a38e41429a7c34e08650ca7906a5a65c87b0d4` |
| `tools/tenchu-sim/src/misc.rs` | `e72556f510b8909c9592fa9c88cac90f2bc825a2d755f714d8f3d28e26db2fb8` |
| `tools/tenchu-sim/src/effects/snow.rs` | `a393686aa21eba156eef7d573f8cfe2a5342ad1cdd95210c7b4919287b925d37` |

Original-C tests cover 4,096 emitter cases using previously verified particle RNG
cost stubs; 4,096 hinged-object cases with supplied SDK angle results; 2,048 snow
trajectories with flat terrain and omitted projection; and 40,960 scroll updates
with graphics submission stubbed. Separate checks cover activation/resume,
persistent effect allocation, overflow snow and texture pixels/palettes. Cadence
snapshots now include misc state and texture revision. Relocated native-window
starts exercise door opening, swimming over water textures, snow and flames;
they do not establish completed missions or continuous retail parity.


## Napalm and fire attacks (2026-10-20)

`ITEM.C::ReqItemUse`, `ProcItemNapalm`, `ReqItemKaengeki` and
`ProcItemKaengeki` supply allocation, arithmetic, collision, rendering and cast
ordering. `EFFECT.C::SpawnNapalmDamage` and the Manji branch of
`MOTION.C::ActATTACK` supply the two additional producers. Their source hashes
are recorded above. Runtime code uses typed scalar item fields and ordinary
scene/effect state, without RAM or batch storage.

Research references at the recorded research revision:

| File | Working-tree SHA-256 |
| --- | --- |
| `tools/tenchu-sim/src/items/napalm.rs` | `fa2fb97a75afb6008cb71fd5da33e04be7c51b9b688e84b03bf36f8af728714e` |
| `tools/tenchu-sim/src/items/breath.rs` | `7b71390084ffc3496dd4fcea10b174bb0d2fc9f97ae67011ebc91a439ed461d2` |

Private differential checks extract the actual C callbacks: 4,096 napalm cases
with recorded terrain responses and stubbed projection, and 3,072 fire-breath
cases with previously verified motion/rotation calls stubbed. Additional checks
cover full-pool even-tick rejection, both playable casts, a Manji attack and the
retail lava-floor emitter through ordinary updates. Native QA uses temporary
loadout/position setup only; those hooks are not part of the committed runtime.


## Mesh visibility and transparency (2026-10-20)

The existing TMD decoder provides primitive winding, double-sided flags, texture
STP and texture-page blend modes. The host now uses those fields for stage,
placement, character and weapon faces as well as effects. This is a modern
GPU depth-buffer renderer: no ordering-table addresses, raster warping or PS1
frame-cost emulation. Logical packet counting remains in the core unchanged.
An offscreen GPU regression verifies positive source-screen winding, reversed
and double-sided faces, opaque/transparent texels, STP black and all four
original blend equations. Shared face traversal keeps opaque and transparent
passes consistent. Native screenshots cover Mission 1 fire breath, Mission 4
scenery and a relocated final-stage lava start.


## Sleeping gas (2026-10-20)

`ITEM.C::ReqItemUse`, `ReqItemNemuri` and `ProcItemNemuri` provide the cast,
release, moving soft collision, RNG/effect calls, state changes and cleanup.
Existing `THINK.C::Think1sleep` control is selected by the item. Motion entry
uses the original direct `SetNowMotion` rules rather than the guarded medicine
and fire-breath entry blocks. The shared `param_napalm` velocity/count layout is
represented by the same small owned Rust record for both moving sprite items.

Research reference (revision recorded above):

| File | Working-tree SHA-256 |
| --- | --- |
| `tools/tenchu-sim/src/items/sleep.rs` | `c89c230e1c622c6ca3a237094b394929a649239b9f2a4373e8decf5f307b8f21` |

The differential test extracts the original C callback and exercises 4,096
flight/contact cases, with supplied sine/terrain values and stubbed, separately
verified particle RNG costs and projection. Integration checks cover both player
throws and a sleeping guard, plus cache preservation and interruption cleanup.


## Lure flute and resurrection leaves (2026-10-20)

`ITEM.C::ProcItemManebue`, `ReqItemManebue`, `ProcItemKawarimi` and
`ReqItemKawarimi` define initialization, the thirty-tick flute flag and
thirty-one recovery-particle bursts. `MOTION.C::DamageControl` defines leaf
consumption and health restoration after damage feedback, with launch, swimming
and scripted-motion exceptions. The flute uses the existing source AI response
to `active_item == 18`; its forced-disposal flag leak is retained. Medicine and
resurrection share the identical particle loop with different original colors.

Research references (revision recorded above):

| File | Working-tree SHA-256 |
| --- | --- |
| `tools/tenchu-sim/src/items/flute.rs` | `c59c3e5f6ff595ea42495a9461074ecc4f367180385a21263b518a50129e51c7` |
| `tools/tenchu-sim/src/items/leaf.rs` | `65d31e97c4544ebeb0ad0591c304b8701ccbb756ee3afd6274ca2d2673160536` |

Differential checks extract both item callbacks and the original damage tail.
The callback comparison includes all emitted particle fields and RNG; the damage
comparison stubs item requests and final motion entry while retaining their
stock/script guards. Controlled gameplay checks exercise actual lethal arrows,
revival effects, local flute sound and forced eviction.


## Original map overlay and UI ordering (2026-10-20)

`INFOVIEW.C::ResetInfoview` and `PutMap` define the per-stage `CHIZU.TIM`,
slide state, ghost image, subtractive backdrop and local opening cue.
`ITEM.C::draw_map_items_` provides the divided/rotated world transform and
owner/type filtering; `EFFECT.C::DrawTargetS` supplies the crossed line markers,
including reversed RGB byte extraction. `MapPlacement` comes from the supported
executable at `0x8008e50c`, using the sixteen-byte `MapPlacementType` structure.
These source files and their current hashes are already recorded above.

`START.C` orders `DoInfoViewProc` before `DoMiscProc`; `CHRANIM.C::CVArun`
orders `DrawTelop` after `DoMiscProc`. The scalar update now distinguishes those
orders explicitly. No map texture, executable table or retail RAM is embedded.
The differential test compiles all three original map callbacks with supplied
trigonometric values and SDK submission collectors. Native presentation uses
thin modern GPU quads for the original one-pixel lines.


## Diagonal terrain probes (2026-10-20)

`CONFLICT.C::GetAreaMapVector` uses `direction` at executable address
`0x800867d4`: `[-1,-1], [1,-1], [-1,1], [1,1]`. These diagonals and their bit
order are required by `RefrectVector`/`RefrectMove` in actor, item and camera
responses. The first port's compass offsets were an implementation error;
the research model already reads the original table correctly. The source,
symbol-file and research-terrain hashes recorded above are unchanged.

The new differential check extracts the C movement probe, supplies the retail
direction table, and records five source-ordered terrain query responses from
actual mission geometry. It compares returned fields, cursor state and query
coordinates/modes. Terrain lookup itself is the supplied boundary of this check.
A separate ordinary-input integration test exercises the straight-wall trap
found during Mission 1 exploration, with both player characters.

The checked-in `crates/tenchu-pc/tests/data/mission1-rikimaru.inputs` was authored
through exploration in this port after that fix. It contains only controller
durations/masks, not retail recordings or game data. Its completion regression
uses ordinary new-game stock and actions; it is not a retail parity oracle.

## Colored rice (2026-10-20)

`ITEM.C::ProcItemGoshikimai`, `ReqItemGoshikimai` and its `ReqItemUse` branch
define the scalar planting callback and raw rotated release vector.
`MOTION.C::ActSTATE` and `game_types.h` establish the deliberate status 8
override and hand index 13. Using the animation's usual status 15 would enter
`ActITEM` and wrongly emit a mine at frame 5. The existing source hashes are
unchanged; the research `tools/tenchu-sim/src/items/rice.rs` reference has SHA-256
`0b74f40161ced0bf0bf9905d85780f246c5e87863b883aaf712002e6fca62b0b`.
The shared initializer now also applies `item.h::INITIALIZE_ITEM_FROM_REQUEST`'s
coordinate rotation refresh for every item, including reused slots; the stored
world matrix remains untouched while its validity flag is cleared.

Integration tests cover both characters, the persistent owner/map marker,
recollection, interrupted-cast restart and freeing the cast before allocating
its drop in a full pool. These are behavior regressions, not a new extracted-C
comparison or retail-state parity claim.

## Eight-shot shuriken (2026-10-20)

`ITEM.C::ReqItemHappou`, `ProcItemHappou`, `SetupFly` and `SearchItemTarget2`
define the eight-shot request, aim jitter, flight, trails, delayed hitboxes and
different humanoid/terrain impact behavior. The model is archive asset 28.
`MOTION.C::DamageControl` already supplies its thirty-point damage. The source
hashes recorded above are unchanged. The research reference
`tools/tenchu-sim/src/items/darts.rs` has SHA-256
`5493c40b19a220574da504ad1cca00776295e4afe86f800bac4464b660819a90`.

The request comparison extracts the actual C request, curve setup and initializer/
allocation macros. It supplies recorded target coordinates and SDK distances,
then checks the C aim angles through the native target lookup. Motion entry,
coordinate calculation, trail allocation and sound submission are stubbed at
their request boundaries; existing arithmetic/flight tests cover the shared
helpers. Integration checks exercise arming, actual damage, continued flight
after a humanoid hit and final terrain disposal.

## Speed scroll (2026-10-20)

`ITEM.C::ProcItemShinsoku` and `ReqItemShinsoku` define casting, the 75-tick boost,
terrain probes, trails, steering, cancellation and interruption refunds.
`EFFECT.C::RotateVectorS` uses the SDK's signed-short matrix result; steering
therefore clamps the transformed short vector. `MODEL_POSITION` aliases the
actor's position, while direct coordinate writes preserve the cached world matrix
and validity flag. `MOTION.C::ActITEM` already holds the finished cast animation.
The recorded source and tuning hashes are unchanged. The research reference
`tools/tenchu-sim/src/items/speed.rs` has SHA-256
`49b93440f71f8da3ae884652e9c6ced15d4a16cbc434112ee0fbe3be701e5502`.

The focused checks exercise ordinary casts for both characters and controlled
terrain/cache/interruption boundaries. They do not add a new extracted-C oracle
for this callback. Existing matrix, camera, terrain and particle comparisons
cover its shared helper boundaries.

## Protection charm (2026-10-20)

`ITEM.C::ProcItemGosin`, `ReqItemGosin`, `item.h::param_gosin`, `tuning.h` and
`effect.h` define the cast, unsigned sixteen-bit timer, attached pulse, refund
and unconditional active-item cleanup. Existing combat damage logic consumes
the active-item flag. The recorded source hashes are unchanged; the research
`tools/tenchu-sim/src/items/charm.rs` reference has SHA-256
`7853b2ff6872d04c04fc1b501714d71e26ff9fa4150bced4cc57d10256afd54b`.

An extracted-C callback check exercises active-phase timer edges and disposal,
including an unrelated active item. It compares RNG and every emitted pulse
field/parent; effect allocation is stubbed at the request boundary. Casting
and interrupted refunds are separate behavioral integration checks, not new
retail trace comparisons.

## Decoy doll (2026-10-20)

`ITEM.C::ReqItemNingyo` and `ProcItemNingyo`, `item.h::param_ningyo` and the
existing tuning constants define rolling, growth, target changes, collision,
the three-doll cap and cleanup. Model archive asset 27 is drawn through the
existing item mesh path. The original camera owner is assigned once per stage
in `WORLD.C`; the scalar request retains that player ID for target restoration.
The research `tools/tenchu-sim/src/items/decoy.rs` reference has SHA-256
`583e2d6fd26041656988e09f53441b3878e1c05f2cd6525b33e39c25d5d7f77f`.
The existing source and header hashes are unchanged.

Behavior checks cover ordinary throws and growth for both characters, target
eligibility/restoration, consumed contacts on retarget ticks, knockback edges,
fourth-hit break, overflow refunds and water cleanup. They add no new full C
callback or retail replay comparison; rolling, collisions, matrices and effects
use the shared previously checked routines.

## Disguise (2026-10-20)

`ITEM.C::create_ninken_character_`, `ProcItemHenshin`, `ReqItemHenshin`,
`item.h::CaptureHenshinModel` and `ApplyHenshinModel` define the two stage
snapshots, fifteen signed-short offsets, root-motion scale, casting, shared
600-tick timer, replacement and restoration. Existing `THINK.C` ports already
consume active item 11 and the negative alert timer. Recorded source hashes
are unchanged. The research `tools/tenchu-sim/src/items/disguise.rs` reference
has SHA-256 `be333adcff687760a341b17185271787e09b7a8d813283b4094b4fe0857f60a2`.

The port keeps actor identity and gameplay definitions separate from the chosen
body mesh. Model application preserves parent links, rotation matrices and
coordinate-cache validity; the animation state receives the same offsets and
scale. Rendering captures the chosen mesh at the existing body draw boundary.
Ninety-six extracted-C snapshot cases check signed-short offset truncation and
height; additional checks cover cache preservation, both players' cast/movement/
expiry, interruption, replacement, forced eviction and attack/damage/death
boundaries. These checks do not establish full retail replay parity.

## Ninja dog (2026-10-20)

`ITEM.C::ReqItemNinken`, `ProcItemNinken`, `create_ninken_character_`,
`HUMAN.C::GetNearestHumanoid`, the shared motion/weapon helpers and the recorded
item/tuning headers define summoning, the 1,800-tick lifetime, target changes and
parking. The research `tools/tenchu-sim/src/items/dog.rs` reference has SHA-256
`413c7e457236be57ab43f87d257e148cda790debadfb23d5d54c26bff3aaf7fd`.
The matching C hashes remain unchanged (`HUMAN.C`:
`9138dbd55667b99dec7b7703ac58a6325dc70654bda3f0612b2af33340892158`).

The stage retains the original dog slot reference across layout removal and
recreates the actor on demand under the source's two existence checks. Ordinary
input checks cover both players, landing attacks, expiry and reuse. Controlled
checks cover target filters/status gates, repeated idle sheathing, occupied-dog
retries, disposal-before-refund allocation and inventory cleanup. These are
behavioral checks using shared verified helpers, not a new full C callback or
retail trace comparison. A dangling summon reference to an already freed actor
produces an explicit diagnostic rather than reading freed memory.

## Lightning (2026-10-20)

`MOTION.C::launch_lightning_bolt_` and its four attack branches,
`ITEM.C::ReqItemLightningBolt`, `ProcItemLightningBolt`, `ReqItemUse`, and
`EFFECT.C::SetLightningI` define launch timing, rotation, repeated target lookup,
postdecrement lifetime, collision, particles and line generation. Their recorded
hashes are unchanged. The research reference `tools/tenchu-sim/src/items/lightning.rs`
has SHA-256 `9371073d6002eb0387c2ac685a04996412921fea87ce5bb71567df1c91e2bbee`.

Ninety-six extracted-C segment-generation cases compare coordinates and RNG with
the scalar loop, including sub-segment lengths and distance rescaling. SDK square
roots are supplied to C; its generated points are projected through the existing
separately checked native projection in both forward and reversed views. This
does not independently revalidate the SDK projection. No persistent effect slot
is allocated for bolt lines; visible segments contribute their original 20 bytes
to activation accounting, and hidden segments still consume jitter/branch RNG.
Native rendering shares the existing screen-line geometry with grappling cables,
using the bolt's source color and additive blend.

Ordinary-tick controlled fights exercise all four attacks against both characters.
A callback check covers suspended-target inclusion, clock-driven re-aiming,
persistent hitboxes between strikes, the final zero-count callback, forced disposal
and player-local casting sound. These are focused behavior checks rather than a
complete final-boss encounter or full retail replay comparison.

## Debug teleport and vector normalization (2026-10-20)

`ITEM.C::ProcItemTeleport`/`ReqItemUse` and
`CAMERA.C::SnapCameraTargetVector` define the original debug item, its camera-owner
movement, short ray, range check and raw translation write. `CAMERA.C` has SHA-256
`759da5c93aaa780ec4dc113bc0b49b18eeee7bc27f63c4b2024a5b520b4c5e86`.
`game_types.h` identifies item 24 as the debug menu's "the world"; normal equipment
selection remains unchanged.

The scalar `VectorNormalSS` implementation follows retail instructions at
`0x80077b04`–`0x80077bf0`, with the lookup based at `0x80090a2c`, including accesses
before that table for zero/overflowing squared lengths. The verified user
executable supplies the table at load time. `tools/sdk_normal_oracle.py` executes
only this original SDK instruction range and its two GTE commands for tests;
it is not part of the runtime. Its small interpreter structure was adapted from
the previously recorded research `native/sdk_rotation_oracle.py` reference.
No retail instructions, tables or captured RAM are bundled in the repository.

The 1,031-vector corpus compares the actual SDK result, including short extremes,
zero, signed overflow and variable-shift behavior. Teleport checks cover the
127-unit step produced for a 2,000-unit axial reference, passage/no-hit fallback,
quantized range acceptance, movement of the camera owner rather than item owner,
untouched coordinate caches, held sight and forced-disposal camera behavior.
The reticle drawing is shared with the existing hook and aimed shuriken paths.

## Native distance fog (2026-10-20)

`3DCTRL.C::InitGraphicsSystem` initializes the black far color, projection 300,
depth-cue slope `-0x7ef4` and offset `0x2f282e0`; `EndDrawing` clears to that black.
`drawzGT4` at `0x8005e658` applies the GTE depth cue to the original vertex colors.
The renderer uses the corresponding continuous camera-forward curve, sharing the
constants already used by scalar projection. It evaluates fog per fragment,
preserving modern perspective interpolation rather than copying original
per-polygon cue selection/quantization. HUD and sprite graphics remain separate;
plain shadow meshes are not fogged and the hook retains its selected drawing bank.
No host-renderer calculation changes logical packet counters or game state.

| Source | Working-tree SHA-256 |
| --- | --- |
| `tenchu-decomp/src/main.exe/3DCTRL.C` | `1175982b0890852071a4b0f581ab637b24258d9fe2153b94d958d0edd337c45a` |
| `tenchu-decomp/.shake/gen/main.exe/asm/nonmatchings/drawzGT4/drawzGT4.s` | `43aff0b0349765d41ea33a452aa7a218a4940f86971675f80ba7c1301a491df9` |
| `tenchu-viewer/src/fog.rs` (continuous curve reference) | `91412f619eb8b9365a3c70330d66b24aebbc9a0ae8630391bdc4e643e009dced` |

An asset audit across eleven stages and both character selections finds baked
vertex colors throughout, with one lit primitive in stage 9's actor `0x8b`, part 13.
The original `DrawTMD` stops at a lit primitive; the native opaque/transparent
builders now share that traversal rule. Its assembly listing at
`tenchu-decomp/.shake/gen/main.exe/asm/nonmatchings/DrawTMD/DrawTMD.s` has SHA-256
`305bc9883166ec07b69d4f81272c7d59c8e77ec523b5491ad0aaecb3c0586320`.
A private-disc regression preserves ANI's seven triangles and three quads,
omitting the final lit triangle and any subsequently appended faces. The logical
packet counter already had this stop rule. The audit reads private disc data and stores no game assets
in the repository. GPU checks cover near/far depths, translated/rotated cameras,
texture transparency/blending and unfogged screen graphics.

`MOTION.C::ActHANG` retains an independent height counter while `HangCheck`
adjusts the actor position. The scalar release loop was corrected after an
ordinary Mission 6 guard reached its diagnostic limit. The original executable
at `0x800247b8` loads the counter into `s0`; `0x800247c0` increments it by 100,
and the call's delay slot stores it before `HangCheck`, without reloading the
adjusted height. `HangCheck` also excludes `ACTIVE_ITEM_DISGUISE`; that guard is
now retained. The `MOTION.C` hash remains
`7d5cddc279921e20a9e1e0066370d08b1f0dd8e81a2b047d46e0995ef5df7a82`.
A private 144-case oracle compiles both original functions over a synthetic
two-level ledge, stubbing cardinal movement and terrain queries with the same
fixed geometry used by Rust. It compares release positions, results, motion
requests and velocity across dimensions, disguise and beast guards. This is an
isolated source comparison; the separate Mission 6 input regression covers the
originally failing guard within ordinary gameplay.


## Japanese subtitle rendering (2026-10-20)

`SetupTelop.c`, `telop_text_width_.c` and `draw_telop_line_.c` above define the
Shift-JIS detection, sixteen-character cap, fifteen-row strip at (768, 496),
outline and width-minus-one quad. The custom star is read from the supplied
executable at `0x8008f078`. The port now includes the original forty-byte textured
quad contribution in logical drawing costs. The prepared caption follows the
existing DrawTelop/CVA update order and stays cached between text changes.

The replacement glyphs come from GNU Unifont JP 16.0.04 under SIL OFL 1.1.
[Font provenance, conversion and license](crates/tenchu-assets/data/japanese-font/README.md)
are bundled with the bitmap and installed by Nix. Glyph shapes replace the BIOS
KROM; neither BIOS data nor a system font package is needed. All Japanese CAD
captions fit the bundled Shift-JIS glyph set. This is presentation substitution,
not a claim of pixel-identical console fonts.

## Continuous Castle-start comparison (2026-10-20)

`CAMERA.C::CameraType1` selects the swimming pose for `STAT_SWIM` (3), not
`STAT_CEILHANG` (13). `jt_init4` sets the adaptive drawing depth to `0x25a` and
both extents to `0x200`; the on-disc SDK globals precede that initialization.
These corrections were checked against `tenchu-decomp` revision
`47c1ee292a779704865963636fe5672b1f9455fb`, with these source SHA-256 hashes:

| Source | SHA-256 |
| --- | --- |
| `src/main.exe/CAMERA.C` | `759da5c93aaa780ec4dc113bc0b49b18eeee7bc27f63c4b2024a5b520b4c5e86` |
| `src/main.exe/jt_init4.c` | `6de1321f2d6b6f0a77a7c8cfcb0f5ebab176b15a8d743b3e194e2b248c195e20` |

The private `tenchu-castle-approach-validation-20260925` corpus supplies seven
hash-bound original recordings. The core test documents their precise horizons
and initial loading-pose and ambient-deadline alignment. It runs disc-constructed scalar
worlds with no subsequent state refresh and compares exact drawing totals in
addition to gameplay state. Neither captures nor the research runtime are
included in the port. The research allocation report helped localize the
subdivision mismatch; the original startup code establishes the correct values.

`MOTION.C::INSERT_WEAPON_CONFLICT` copies the complete `WeaponDB.confp`
SVECTOR, including its radius in `pad`, into the collision offset. That word
is the contact count until the next `ComputeAllConflict` pass. The longer
`wall-grapple-long.trace` exposed this difference at clock 1,254; all 4,000
updates match after preserving the assignment. Its SHA-256 is
`9486c05b11149c82acd093231bf4ae5d6e89e22f6586499e3a64b84331555859`.
`MISC.C::proc_misc_sound_` initializes deadlines from the pre-loading GameClock;
`STAGE.C::StartStageSequence` later resets the clock. The fixture retains 644,
which is supplied only to the test's initial conditions. Source hashes:

| Source | SHA-256 |
| --- | --- |
| `src/main.exe/MOTION.C` | `7d5cddc279921e20a9e1e0066370d08b1f0dd8e81a2b047d46e0995ef5df7a82` |
| `src/main.exe/MISC.C` | `6b46b6d6ac8ae87c9871b3109fedd47172f5f0fa25476aaf873c3e41a894a19c` |
| `src/main.exe/STAGE.C` | `dc1573257be1b02eeaaa96cd1e3c6ce8b952da3dbd4a122e669a29e4d819a391` |

## Original menu and ending (2026-10-21)

The matching MENU/ENDING decompilation at `~/programming/tenchu-decomp`,
revision `7e13c76e48a79ef8b187a838867670a945b789bd`, supplies the screen flow, archive indices,
positions, animation registrations, caption/voice scheduling and skip rules.
These are rewritten as owned Rust state and image composition. Disc movies
use the Nix-provided FFmpeg MDEC decoder at the native host boundary; XA and
VAB audio use the existing portable decoders. No SDK, emulator, sibling source
or extracted assets are required at runtime. Native saves replace memory cards.

| Consulted source | SHA-256 |
| --- | --- |
| `src/menu.exe/MAIN.C` | `5059dfd34680441e385b92cf187fb19e00764cdd02f5298b612afee5d65fdbf3` |
| `src/menu.exe/TITLE.C` | `c6a0f380051d0857c4671041f5ad10192c88c44842c2750d5f431bae65fa5cd6` |
| `src/menu.exe/TITLEMESH.C` | `8953014a46e45a8273a72bfbff4a556f46d1d3207d2d7a6c05502d8d73dd644a` |
| `src/menu.exe/CHARACTER.C` | `3ff34ca92a9aff208bc6383025a284f2954ae4219f3fc5fcfea08c5c670613a8` |
| `src/menu.exe/MISSION.C` | `e0d49f8827cf1f3429b96a76bbc099cf271c81322ce640d022d7398c1a29680f` |
| `src/menu.exe/OPTIONS.C` | `5313a6fbe64a3607230ee00da7ae0e575687245719dc375c4e1f29d73619950c` |
| `src/menu.exe/ACTION.C` | `33ce7904c2e31aa6cc98dd4de8e62f6578e84440c9a981bac1d6a60f8637285c` |
| `src/menu.exe/3DCTRL.C` | `1fa4a4b185d1f9bf9776fcd7c82bcda6a3460620ea4a6e120880f5fcecc64e60` |
| `src/menu.exe/OPMOVIE.C` | `9548653c76340a5e00e8b782d6835bfbccf0251dcc0f7cd5baf86d5907524e48` |
| `src/menu.exe/AUDIO.C` | `ac7678fe77676f9d9ddf3fec2042a89663f012ea44c332d901ab1b9befe0f26b` |
| `src/menu.exe/SEMNG.C` | `50d497dccc40cde4eecfbca7627efc9df228d0c3033999c855b94783790cca55` |
| `src/menu.exe/persistent.h` | `90a102bc17a8e77e59cabc4cc95ae6f0927ca1ad3833acb29a2b72dd184d6b4b` |
| `src/ending.exe/MAIN.C` | `9eb229c838e98cf7dafacb431d9cc0e473874719e7a004ff629c2551c56ae62f` |
| `src/ending.exe/SUBTITLE.C` | `b206a40f12dee52f3b1f3bb88f424efd34ff47c33049b22363394abdd97e7198` |
| `src/ending.exe/RESULTS.C` | `560d0fa8f915bca27db74e395c14b9166ccee2c0e48fa03df9ae1064a620389a` |
| `config/symbols.menu.exe.txt` | `c35e2755cdaa0e6a0e2e0276883f281ac292aecc19e10ded06505eb945f9a8b2` |
| `src/main.exe/PADCMD.C` | `e113fecf2c20e8e26140153569eeb9a746ef57f3ded1b4bb6b83fb36d117c7d0` |
| `src/main.exe/MOTION.C` | `7d5cddc279921e20a9e1e0066370d08b1f0dd8e81a2b047d46e0995ef5df7a82` |
| `src/main.exe/tuning.h` | `d24d0528aafd617a572eb1201edb3518d8ff497adaae82e44a9695e7c4d7897e` |
| `src/main.exe/main.exe.h` | `28ef0d40cd65e3815173ffe8a52a9daea57f44c0e226029a61ba6fd521656206` |

The original vibration option now controls native gamepad feedback. MOTION's
attack, landing, swimming, ledge, damage and authored stealth-death cues are
presentation events; the host filters for the player and sends finite effects
through gilrs. PadProc's envelope advances twice per 60 Hz callback. Its attack
and release durations are adapted to the host driver's timing resolution;
motor hardware behavior is not emulated. The original-C damage comparison also
checks the final vibration request without changing gameplay state or RNG.


## Browser host (2026-10-22)

Original Rust game/asset/frontend code is shared with native builds. Browser
platform adapters use [winit's Web API](https://docs.rs/winit/0.30.12/winit/platform/web/index.html),
[WebGPU](https://www.w3.org/TR/2026/CRD-webgpu-20260521/), wasm-bindgen and CPAL's
Web Audio backend. The native preparation tool uses the existing XA decoder
and pinned FFmpeg to encode Opus audio and VP9 movies; caption/voice timing still
uses the original disc commands. Sparse immutable disc pages are this port's
implementation, not an emulator or a copy of the parallel TAS execution model.
[Chromium's GPU testing notes](https://chromium.googlesource.com/chromium/src/%2B/HEAD/docs/gpu/using-gpu-hardware-in-headless-chrome.md)
informed browser validation; headed Chromium under an isolated X server was
used because this machine's headless compositor did not capture WebGPU reliably.

The WebGL2 fallback follows wgpu 24's
[adapter detection helper](https://docs.rs/wgpu/24.0.5/wgpu/util/fn.new_instance_with_webgpu_detection.html)
and downlevel limits. Its published `wgpu-hal-24.0.4/src/gles/mod.rs`
`Texture::get_info_from_desc` explains the square/multiple-of-six cubemap
heuristic; padding array textures avoids that inference without vendoring the
dependency. Metadata texture access and the host selector are new port code.
That backend's `ProgramCacheKey` also omits pipeline override constants;
specialized scene shaders use distinct modules so toggling effects cannot reuse
a program compiled with different feature values.
Its depth textures retain default filtering when fetched without a sampler.
Post-processing now supplies an explicit nearest sampler for non-MSAA depth;
this avoids incomplete textures returning zero under
[WebGL2's texel-fetch rules](https://registry.khronos.org/webgl/specs/latest/2.0/).
[Mozilla's experimental-feature documentation](https://developer.mozilla.org/en-US/docs/Mozilla/Firefox/Experimental_features)
identifies the `dom.webgpu.enabled` preference; enabling it is not required for
the WebGL2 backend.

Firefox presentation profiling used ordinary Wayland windows on a 60 Hz display,
GL completion waits, a diagnostic run that omitted presentation, and Mozilla's
[native profiler](https://firefox-source-docs.mozilla.org/tools/profiler/code-overview.html).
Firefox 147's `about:support` reports `DMABUF_WEBGL` blocked on this NVIDIA driver.
[Bug 1924578](https://bugzilla.mozilla.org/show_bug.cgi?id=1924578) records the
reason for that block; [bug 1981326](https://bugzilla.mozilla.org/show_bug.cgi?id=1981326)
allows newer NVIDIA drivers on Nightly only. An isolated Nix-packaged Nightly 160
test reached 60 FPS with interpolation at the same full resolution where 147
release measured about 24 FPS; a 3840×2160 fullscreen run also maintained 60 FPS
while moving the camera. Skipping the final blit was a diagnostic only and
is not an optimization: it stops displaying new images. Runtime changes instead
retain genuinely unchanged browser frames and cache unchanged egui shapes.

A captured Firefox content-process stack during an intermittent startup hang
stopped in `AudioContext_Binding::get_outputLatency`, waiting for synchronous
`audioipc2`/cubeb IPC. CPAL 0.18.2's Web Audio backend reads this property for each
buffer's callback timestamp; this port ignores that timestamp. The game output
context supplies zero for that unused estimate, without altering its audio clock,
buffer scheduling, movie context or the browser's global API. Browser tests check
that the hardware getter is never called and non-silent PCM is still scheduled.


## Surface relief (2026-10-22)

The new height inference, mip gradients and WGSL implementation are written for
this port. The bounded ray/height intersection and distance transition follow
the general method described by Natalya Tatarchuk in
[Practical Parallax Occlusion Mapping (SIGGRAPH 2006)](https://www.realtimerendering.com/advances/s2006/Chapter5-Parallax_Occlusion_Mapping_for_detailed_surface_rendering.pdf).
This implementation does not add the paper's geometric silhouettes or
light-ray self-shadowing. Brightness is explicitly treated as an estimate;
authored per-texture height maps override it without modifying the game models.
Actual disc roof/wood textures are used only in private validation captures.
Their identifiers in the diagnostic test select views and do not select runtime
material behavior.

## Native T2 optional walking (2026-11-11)

Optional walking reuses the shared PC Walk binding,
stick deadzone/threshold hysteresis and input suppression. The JP registry's
ninja/kunoichi action `3` selects clips `638`/`683` at original speeds `38`/`31`.
Clips are loaded from the user's T2 disc with the existing motion collector;
no Gaisen animation or game data is bundled. The scalar native motion driver
selects the walk clip only for the player's forward actions `3`/`0x103` and
restores the active moveset's registration when walking is released or disabled.
Native turning, movement/collision, footsteps and committed actions retain their
existing controllers (`800238a4` normal, `80023f98` ready). Default mode bypasses
the adapter. This is an optional gameplay edit, separate from graphical presets.
The sibling research, decompilation and viewer repositories were searched and
left unchanged; no new code was imported from them. Private resource surveys,
source comparisons and integration checks are under `private/two-releases-20261110`.

## Native T2 optional sheathing (2026-11-11)

Manual draw/stow reuses the active registry's actions `0x700`/`0x701` and the
existing JP special controller at `80028704`, including authored weapon-event
frames, zero-duration transitions and sound eligibility. Requests use the shared
PC binding and are latched independently of rendering. Mission locks, scripts,
damage, water transitions and committed actions retain precedence. No animation,
event table or sound bank is substituted for the selected moveset.

The optional stowed speed/detection/damage settings reuse the shared F1 ranges
and scalar arithmetic. Speed scales the selected forward/backward motion before
the existing velocity transform; visibility scales direct player sight, including
bait observers, while corpse sight keeps the global range. Health damage is scaled
at the native hit resolver without changing the source power used for recoil or
knockdown. God mode, resurrection, falling and ongoing poison retain their source
paths. JP injury recovery (`8002ba28`) already retains the weapon state, so the
T1-specific Stay Sheathed option is explained rather than applied as a no-op.
The sibling research, decompilation and viewer repositories were searched read-only;
no new code was imported. Shared sheathing demo and graphical presets were reviewed:
this remains an optional gameplay edit; native demo sequencing is still separate.

## Native T2 optional unarmed styles (2026-11-11)

These styles reuse the existing Gaisen Onikage
loader (`HUMAN/MOTION/STAGE4.AMD`, kind `0x87`) and FIST contact table. Scalar
Gaisen-to-native clip and hit-table conversion is shared with the model override
path; Onikage clips use the separate `0x6000 + source ID` range so changing an
armed moveset cannot discard them. Action aliases keep their own combo metadata.
Tatsumaru uses JP kind 2's original grounded registrations, native clips, attack
table bone masks and weapon-part contact volumes. The existing native sequence
controller retains its combo and intentional-turn rules; recovery uses Tatsumaru's
combat stance as the reference. Blade attachment swaps and blade ribbons are
omitted during these optional unarmed attacks. Weapon-blood attribution and
swing spray require drawn blades, while existing stowed coatings are retained.

Only the interactive player attack-entry boundary enables the optional clip
selection. Scripted, airborne, wall and stealth actions retain the native path.
An active attack retains its resources after disabling or changing the preference;
the replacement is loaded after recovery. The existing snapshot/rewind machinery
captures that state and its disc resources. No sibling research, decompilation or
viewer repository was modified and no code was imported from them. The shared
Sheathing demo already enables unarmed attacks; native demo sequencing and portable
unarmed import/export remain outstanding. Graphical presets are unchanged.

## Optional effects and geometry refinement (2026-10-24)

Mission 4 ground-blood fix (#65, 2026-11-11): the reported Gaisen stage9 position
`(-49197,8000,2251)` lies on an unlit blended TMD quad (mode`0x3f`, flags`1`).
The ordinary opaque stage mesh excludes that quad, although the effects pass
renders its opaque texture pixels. Presentation surface queries now reuse the
existing full shadow-caster traversal, with fog retained for projected stains.
The renderer establishes opaque effect color/depth before retained decals and
draws blended fragments afterward. Core terrain, effect lifetimes and RNG are
unchanged; no mission-specific surface or gameplay workaround was added.
`tenchu-decomp/src/main.exe/EFFECT.C::DrawBlood`, the corresponding research-tree
source and `DrawTMD.s` confirm source contact/lifetime and primitive traversal;
`tenchu-viewer/src/mesh.rs` and `effects.rs` supply the existing geometry/sprite
reference. These sibling repositories were only read; no code was imported.
Private route fixtures cover original and prepared meshes, three retained styles,
wound drops and five actual positions; GPU checks cover opaque/blended terrain,
cutouts, foreground occlusion and postprocessing. Captures remain outside Git.

Persistent stains, surface queries, weather particles/coatings, the sky clock,
water shading/curves and secondary-motion springs are new presentation code for
this port. They consume original game state without changing core simulation.
Character and shrub subdivision uses the general Loop subdivision rules described
in [Charles Loop's thesis](https://www.microsoft.com/en-us/research/publication/smooth-subdivision-surfaces-based-on-triangles/),
with local displacement bounds and pinned open/nonmanifold edges for these assets.
Connected foliage layers preserve source UV/material boundaries.

`data/water.json`, `data/vegetation.json` and `data/motion.json` record explicit
classifications and reviewed player regions from the user's disc. Fingerprints
identify source assets; no texture pixels, models or captured game memory are
included in those metadata files. The existing private campaign HD artwork is
reused without new image generation. Original/HD scene reviews, recorded combat
checks and browser results are under the ignored `private/effects-review` folder.

Native T2 vegetation support (2026-11-11) reuses this port's scalar canopy,
foliage refinement, movement scatter and footprint code. The shared step tracker
accepts native actor roots, positions and terrain probes; source simulation,
collision and RNG are untouched. Additional `data/vegetation.json` fingerprints
classify original T2 foliage, grass, bamboo and trunks reviewed from the user's
EU/JP discs. Only identifiers and classifications are included. Private texture
surveys and native map/render checks are under
`private/two-releases-20261110/native-vegetation`.

T2's original texture loader enables palette blending at `80017600`. Foliage
geometry sampling uses the retained authored cutout before that operation;
displayed texture pixels keep the source blend class. Native canopy placements
follow static phases and current object poses, including falling trees and
stumps. Weather/contact effects advance on source updates in both native hosts,
with GPU uploads left to presentation. Snow tracks on imported geometry sample
its bound texture, since that terrain need not reside in the active source VRAM.
No code was imported from or changed in the sibling research, decompilation or
viewer repositories for this adapter.

## Runtime texture recipes (2026-10-28)

Portable Rust recipes reconstruct mixed HD textures from the user's disc and
shipped generated layers at menu/mission load. Integer compositing and resampling
rounding follow Pillow/PIL; [the compatibility notice](crates/tenchu-pc/data/image-compat/README.md)
records the exact source files and MIT-CMU license. Synthetic golden tests and
private accepted-pack comparisons verify the result. No Python, Pillow, network
image generator or interpreter is needed by the game, including its WASM build.

## Retail mission preparation and results presentation (2026-10-30)

The narrated briefing, item-shop grid and ordinary/training score screens use
MAIN.EXE's localized asset pointers, narration cues, scrolling tables and item
positions. The UI reuses the stock/reward/record rules above. Rendering, input
adaptation and asynchronous audio integration are new portable Rust; no images
or narration are embedded. Japanese Ayame's castle/final briefings retain their
separate narration cues. The existing ending presentation remains after credits.

Reference: `~/programming/tenchu-decomp` at
`bd843abe11d555ca8c584b8b72537bb5efe2c773` (working-tree file hashes below).

| File | Working-tree SHA-256 |
| --- | --- |
| `src/main.exe/briefing_screen_.c` | `09fa08cc5cf0d745d2b75e2265c9cd890b6756b795c1ec883dc1aeaaa32f1d7f` |
| `src/main.exe/BriefingAndInventorySelectionScreen.c` | `bab7073d72addfc57e69a789e42650a64cdf27bca3efa4588fdfb8fbc16a7d66` |
| `src/main.exe/StageEndScreen.c` | `20251d89fe30220963dcb11471b2bd6e7908d5a7893a7c8eeb7f05ba70b3e5c0` |
| `src/main.exe/mission_score_screen.c` | `e3b8ab0e195477eae678e0e2cb099409ef3c11556b8217279b0f7bcc408689e8` |
| `src/main.exe/INFOVIEW.C` | `e4aef1960f32907c3217bbdb3552204f99693124261ede8e9aaa3b6deba15af0` |
| `config/symbols.main.exe.txt` | `2e72575d7c08c455a1212ce9b461ac84d51107c5e043b13b03c39fea6510ebd8` |

## TRIAL mission resources and terrain (2026-10-31)

`~/programming/tenchu-decomp` at `6421c970e3eaf24b19462e785ebcbfcd5bc070a7`:

| Source | SHA-256 | Use |
| --- | --- | --- |
| `src/trial.exe/mission.h` | `fdfa11e1dcee4eb079ffe400ee658574427f150735c15bc48ddc219f541adebc` | Mission records, tile map and patrol serialization |
| `src/trial.exe/MEMCARD.C` | `05d0acd6dc281dc6eef830aea5cc9d5b422bd2b401003ad3166d9433c71a2755` | Mission checksum; excludes time records |
| `src/trial.exe/BuildTrialCollisionMap.c` | `844ff8a04c6bc7140d95866a22b3bec8c084375ac642bbc8d2ddd2c4061baa22` | Collision surfaces, masks and merging |
| `src/trial.exe/BuildTrialTerrainModel.c` | `988db9e146df865cfd02775e035151d7e02809f7a4281937e98ea6097dbbf3d2` | Exposed faces, corner shading and ornament placement |

The accompanying `GetTrialTerrainHeight`, `FindOrAddTrialTerrainVertex`,
`SetupTrialTerrainPrimitive`, `UpdateTrialTerrainChunks`, `LoadTrialEditorTheme`,
`EDITORUTIL.C`, `MENULIST.C` and `SetupTrialObjectivePlacements` specify geometry
and mission initialization. The implementation uses owned Rust structures and
checked input; it does not reproduce out-of-bounds editor reads. Character,
motion and face tables are read from the user's verified TRIAL.EXE (SHA-256
`f236f35ad8d4bed8c70f6cc1e69b62e7dfd27469e6bf1a838aa65932335d7230`).
No original tables, models, missions or textures are embedded in the source.

The trial runtime follows `SetupTrialMission`, `RunTrialMission`,
`ActivateTrialHumans`, `InitTrialTrapMap`, `UpdateTrialArrowTraps`,
`UpdateTrialCollapsingFloors`, `DrawTrialMissionTimer`, `DrawTrialEnemyCandles`,
`APPEAR.C` and `SEMNG.C` at the same revision. It shares the scalar actor, item,
collision and audio engines with campaign play, with separate trial timing,
objectives and activation. TRIAL weapon/motion/death-event tables and the older
FLOWER.MAD revision are loaded from the disc.

The editor uses `RunMissionEditor`, `EDITORUTIL.C`, `EditTrialMission`,
`MENULIST.C`, `MEMCARD.C` and `SetupTrialObjectivePlacements` as the behavior and
file-format specification. The host uses a native/browser egui interface and
ordinary owned missions, rather than emulating memory cards or the original
screen layout. Imported file bounds, supporting tiles and adjacent patrol
segments are checked before edits are accepted. All sixteen challenges are
available without the original unlock gate. Campaign saves remain independent.

The modern editor shares these same authoring rules through
`tenchu-assets/src/trial/editing.rs` (2026-11-13 extraction from the existing
port). Ground support, pit covers, source-facing ramp connections, wait units
and obstructed-route truncation remain common to both interfaces. No new
sibling-repository code or game data was imported for this extraction.

Validation includes decoding/encoding every disc preset, geometry and collision
for every theme, both heroes through all presets and five outcomes, arrow and
collapsing-floor traps, all-theme combat/audio, editor undo and save roundtrips,
and host return without campaign mutation. These source-backed tests and native/
browser playtests do not claim exhaustive TRIAL emulator parity.

### Optional player death variety

The presentation-only alternate deaths select NINJAB's `MOT_DEAD` and KUNOITI's
`MOT_DEAD_ALT` from the user's MAIN character registrations and `STAGE2.AMD`.
Both use the protagonists' fifteen-part hierarchy; KUNOITI's normal death is
already Ayame's motion. The shorter collapses hold their final poses while the
original simulation completes its death sequence. No original animation data
is embedded, and the selector never advances gameplay RNG.

### Optional guard behavior profiles

`tenchu-core::ai::profiles` implements the opt-in proposal in issue #58; it is
new gameplay, not a claim about differences between PlayStation editions.
Profiles reuse the scalar `THINK.C`-derived controllers above for patrol, watch,
trace, attack cooldown/combo inputs, evasion and covered reinforcement calls.
The original transition, sight and collision engines remain authoritative.
Disabled profiles take the original dispatch path without assignment RNG or AI
state resets. No code, motion tables or assets from another game are imported.

The native T2 adapter in `tenchu2::ai::profiles` and `world::profiles` uses the
same deterministic assignment and optional combat policies, with JP weapon
reach, combo timing, dodge clips, patrol/lookout dispatch and fleeing. Native
flankers attempt one aligned sidestep per 90-tick cycle, outside an existing
dodge, leaving time to turn and land native attacks. Native perception,
steering, motion and damage still execute in the existing scalar controllers. The JP registry and AI-enabled flag delimit ordinary guards;
campaign targets, controller-driven actors and imported T1 story bindings are
protected. There is no T1 patrol-loop quick-turn command in the native patrol
controller, so that particular setting is explained as inapplicable.

`tenchu2::world::reinforcements` is an optional extension, not restored T2 AI.
It reuses this port's bounded T1 aid policy (16,500-unit separation, covered
feet/middle/head, one call per alert and nonrecursive recruits) and native actor
placement, terrain probes and weapon drawing. Long sight lines are split into
native segments before converting their displacement to signed 16-bit values.
Witnesses use native standing notice range, a facing cone and terrain sight.
Calls retain the caller's loaded definition and voice; no asset data is embedded.
The reference audit reread `tenchu-decomp/src/main.exe/THINK.C`, the research
repository's scalar patrol reference and the viewer's sight envelopes. Those
T1 references do not establish native T2 behavior; no sibling code was imported
or changed. Original native behavior/runtime instruction comparisons and the
existing BizHawk input/draw-skip recording remain the default-path checks.

## Optional native T2 paired terrain tolerance

The optional `tenchu2::world::stealth_terrain` policy (#163) is a new bounded
gameplay extension. Native `control/entry.rs`, `control/stealth.rs`,
`control/death.rs` and `physics.rs` retain their source algorithms. The wrapper
reuses native eligibility after bounded dry-ground alignment, and corrects
modest floor/blocked displacement between native physics and paired control.
It reuses `StealthSession::origin`; no new checkpoint layout or asset is needed.
The control is rehydrated from the host's JSON preferences. Disabled behavior
does not enter the wrapper. Read-only review of the T1 research scalar
`tools/tenchu-sim/src/stealth.rs`, Gaisen `MOTION.C` and the viewer's `motion.rs`
confirmed that paired motion, physics and interruption remain distinct; these
references do not establish T2 behavior, and no sibling architecture was copied.
Native entry/death references are `tenchu-2-decomp`'s shared `actor_attack.inc`
and `actor_death.inc` at the revision below, with the existing JP instruction
oracles retained for the default path.

## Native T2 blood fade masks

The optional shared temporary-blood timer (#166) is a presentation extension.
It reuses T1's existing landed-blood samples and native T2's recorded contact
history. A timestamped fade event preserves the native logic tick even when
presentation skips frames. Existing serialized enum tags and Blood checkpoint
fields remain in place; new timed variants are appended and preferences remain
JSON with a default-zero field. Timed marks use the existing dynamic geometry
and bounded storage, while unprojected T1 splats keep their camera-facing shape.
The source lifetimes, effect slots, random draws and update routines are not
changed. There is no new game asset or imported runtime architecture.

Read-only `tenchu-2-decomp` revision
`f752d7986a2d1fc7438c3ad69a0b5c4c4d52a35c`,
`effect_init.c`, `blood_ground.c`, `blood_wall.c`, `blood_water.c`,
`blood_pool_draw.c`, `blood_submerged.c` and `gpu_packets.c`, specifies effect
image 5's CLUT for the reverse-subtract blood pass. The image page and UVs stay
those of the blood artwork. Both draw calls prepend to the same PS1 ordering
table entry, so the mask draws before the additive red pass. The presentation
adapter now resolves this palette and ordering for each pair; source effect
updates and their submission-order frame records are unchanged. Owned-disc GPU
captures reproduce #165 before the correction and verify gradual fading after
it. No image, palette, executable or captured frame is included in Git.

## Optional Stealth Assassins dismemberment

The user-supplied USA Rev 1 `MAIN.EXE` (SHA-256
`8ae3cbddd4b110ca5e4b6a4e7d3dd7ed6c649dbea7b92cceb218563662a2708b`),
ActDEAD at `0x80025d10`–`0x80026a38`, specifies the optional selection and
severed-part movement in `tenchu-core/src/game/dismemberment.rs` and
`actor/death/dismemberment.rs`. Inspected locally with Capstone; no executable,
model or animation data is included. Existing Gaisen models supply the parts.
See [cross-version research](docs/cross-version-research.md) for regional
probabilities, timing and asset comparisons.

The optional Rikimaru/Kataoka execution sequence uses locally compared
`ANIM/STAGE11R.CAD` from USA Rev 1 and PAL SA. Their non-caption commands match;
sequences 20 and 100 differ from Gaisen in actor placement, execution framing
and scripted blood. `game/cinematic/execution.rs` applies those differences to
the user's Gaisen command stream, converting camera coordinates by ten and
retaining each language's captions, waits and music. No CAD, dialogue or sound
data is included. Disc-backed validation compares the complete on/off caption
and music schedules in English, French, Italian and Japanese, and resumes a
serialized state during the execution.

The optional native T2 adapter in `tenchu2/dismemberment.rs` reuses these settings,
RNG rolls, part state, initial velocities, integer gravity/bounce order and
resting poses. This is a port extension, not a native T2 mechanic. It maps head
and forearms through the existing T2 bone mapping, uses the first authored rear
kill blood event and frame5 of eligible fatal hit/recovery motions, and queries
T2 terrain without changing the actor's terrain cursor. Mesh support retains
SA's STEP_DOWN offset, height rejection and two-unit floor margin; wall deflection
uses T2's native escape table. T2's original blood/audio cues remain in place;
extra bleeding uses the shared presentation emitter. Imported T1 execution uses
the existing Gaisen director and SA command adapter above. The three sibling
research/decomp/viewer repositories were searched read-only; no additional code
or asset data was imported.

The 2026-12-03 regional audit used owned European SLES-02452 `GAME.EXE`, SHA-256
`55151e486984c1794ce4f48ab7e91b2d3a5b1abeb7a30ab8d1b326b2606d5422`.
The 4,032-byte ordinary/paired death handler at `0x8002b820`, SHA-256
`b5fabd638e82a33c2cc8e36261668ae6950b9740e4a9250d6a6a00c2dd540177`,
was checked against the existing local Ghidra extraction and the read-only
decomp's disc parser. This handler contains no additional limb-selection or
model-part detach branch. Its RNG calls serve corpse/water effects and interrupted
paired-death motion/voice selection. This scoped audit does not establish every
regional difference or unmodified USA behavior. Existing configurable native T2
head/forearm removal remains the SA-based extension described above; no new
European mechanic or game asset was imported.

The four extra native T2 execution head chances (#164) follow the variants named
by Pretty_Criticism_154 in the [USA cheat showcase](https://www.reddit.com/r/tenchu/comments/1y9n6d0/my_tenchu_2_100_decapitationsdismemberments_cheats/)
(read 2026-12-03): Rikimaru left, Ayame falling, Tatsumaru left and Tatsumaru front.
The owned Japanese DATAMNG event tables match the read-only `tenchu-2-decomp`
`src/game/datamng.bin/stealth_events.c` at
`6f9cc1537dd597912ab58d9a8aeb2031835cd5ac`. The first three have joint 2 blood
events at frames 20, 11 and 33. Tatsumaru front has attacker cue 14 at frame 105,
followed by victim voices 23/24 at frames 148/169. The extension uses these events
and the existing detached-head math, keeping all original events. It does not copy the
cheat's code patches, focus event or deleted voice row. A constant 0x2598 relocation
suggests correspondence with the published USA addresses, but no owned USA
binary was available to verify that inference; this is not a regional-parity
claim. The active native paired hero/style chooses the option, independent of
appearance and imported combat movesets, which retain host paired registrations.
The T1 research scalar stealth model, Gaisen `MOTION.C` and viewer motion parser
were reread as boundary references; they do not establish T2 events, and none of
their code or assets was copied. New chances live in host JSON preferences and
transient native controls, leaving positional core checkpoint layouts unchanged.

## Optional Tatsumaru moves (2026-11-07)

Local analysis of Tenchu 2 Europe SLES-02452, GAME.EXE SHA-256
`55151e486984c1794ce4f48ab7e91b2d3a5b1abeb7a30ab8d1b326b2606d5422`:

- Resource name hashing at `0x800154c0` and VOLUME directory/file records;
  `o:\cdimage\game\cab\game\T_00.cab` contains `t_00.mot`.
- Motion relocation at `0x8001a488..0x8001a578`, lookup at
  `0x8001a588..0x8001a660`, and root-height scaling at
  `0x8001af9c..0x8001b024`. Sparse xyz/time keys are compatible with the existing
  Hermite sampler after remapping T2's interleaved arm/hand/leg bone order.
- Tatsumaru action/clip registrations in `datamng.bin` at file offset `0x2af4`.
  The normal combo is `0x900 → 0x901 → 0x904 → 0x905 → 0x906`, using clips
  `0xb8, 0xb9, 0xba, 0xbb, 0x4bf`; the transitions are at
  `0x8002a148..0x8002a16c` and `0x8002a358..0x8002a384`. Actions `0x902/0x903`
  (clips `0x4bd/0x4be`) are the directional second-strike variants, not the
  third/fourth attacks. Both variants continue into `0x904`. Root tracks remain
  unchanged. The extra final strike uses a port-only action ID.
- Grounded attack selection at `0x80022e8c..0x80022ef8` supplies the right/left
  strikes (`0x907/0x90a`), dash lunge (`0x910`), back strike (`0x913`) and
  crouched strike (`0x914`). Gaisen's backward lunge uses the back strike;
  unsupported Gaisen side-combo continuations are disabled for this moveset.
- `weapon/atktbl.dat` stores 16-byte rows: clip, power, steering, combo, start/end,
  ribbon timing and the striking-part bitmask. `ActAttack` at
  `0x80029924..0x8002aef8` starts/ends hits at row bytes 5/6;
  `0x8001f604..0x8001f794` enables the parts selected by the mask at byte 12.

This is a port-side combat option using the user's imported animation and timing
resources, not a Tenchu 2 simulation. Gaisen supplies collision/reactions and
input chaining; its fist sphere is centered on each selected hand or foot.
PAL's movement-speed 6/5 correction is omitted at the port's nominal 30 Hz.
No T2 motion, model, texture, audio, executable or extracted pack is checked in.

## Experimental Tenchu 2 scenery (2026-11-07)

The same user-supplied Europe GAME.EXE identified above was inspected locally
with Capstone. `tenchu-assets/src/tenchu2/` reads the user's VOLUME resources;
no executable tables, extracted models, textures or captures are included.

- MSD cell coordinates and map-4 vertical spacing: `0x80046800..0x800468cc`,
  loading at `0x800472f8..0x800473b4`. Cells use X/Z/Y ordering; MCD uses Z/X.
- MDL relocation and global vertex identities: `0x800180f4..0x8001830c`.
  Scenery has one root, eight-byte vertices and 28-byte indexed textured faces.
  `0x80018f98` onward supplies corner intensity indices and blend-mode handling.
  Opaque texture regions clear the blend flag when no texel uses PS1 STP.
- MCD cell loading at `0x8002cc94`; floor query at `0x8002cd88..0x8002d2e0`.
  The adapter keeps exclusive bounds, division masks and the two slope formulas.
  The grid query also preserves source list order, the `0x100` blocked material
  (`attribute & 0xf00`), and the terminating masked holes on flat `0xc000 == 0`
  entries. Gaisen's own ACM query remains separate. Verified 57,500 queries over
  all 23 populated maps against this executable routine running in Unicorn,
  including 20,949 blocked results. This tests the floor routine, not the whole
  Tenchu 2 movement/AI simulation. Other material flags remain sandbox limitations.
- OSD placement at `0x8004ef08..0x8004ef28` supplies pitch/yaw. Type-zero objects
  dispatch procedural effects (`0x8004e9c0`, including indices 16/17), rather than
  indexing mapOBJ.arc; these and scripted effects are counted but not imported.
- LAY actor positions and patrol points: `0x8002ea84..0x8002eeac`. Sequence
  descriptors at `0x80082bec`, read by `0x80060c04..0x80060c60`, map each layout
  to its scenery. GAME.EXE is hash-checked before reading this table.

`tenchu-pc::tenchu2` is a new, explicitly approximate gameplay adapter: Gaisen
heroes and optional guards explore imported scenery, with separate texture
storage. It does not reproduce T2 AI, scripts, water, hazards or mission outcomes.
Source-formula collision tests and native play checks are not emulator parity.
See [usage and boundaries](docs/tenchu2-sandbox.md).

The route-less guard correction (#98, 2026-11-12) changes only this adapter's
choice of existing Gaisen AI. `main.exe/THINK.C::Think1trace` turns toward the
target for the first 29 updates of its counter cycle even without detection;
assigning it to every imported slot caused stationary guards to follow an unseen
player's bearing. Slots without a route now select `Think1watch`, as Gaisen's
existing actor-placement tool already does. Patrollers retain `Think1trace`, and
body replacement retains this distinction. Both source routines are unchanged.
The read-only TAS `environment.rs` survey identifies the corresponding live
actor/brain fields; the viewer retains authored placements and has no live AI.
No code was imported from either project for this correction.
The health audit (#99) reads the Gaisen descriptor table at `0x80088a8c` and
checks the imported actors and real damage/HUD path; imported bodies do not
replace the selected controller's health or Gaisen's unalerted kill rule.

### Tenchu 2 character models (2026-11-07)

The optional importer reads the user's SLES-02452 disc. Its `datamng.bin`
(SHA-256 `089bdad062d085d8692399c9379bfb62633d81ac17c75c49543aae3ec5ff5773`)
is loaded at `0x800ce598`; the character descriptors at file offset `0x6958`
have 24-byte rows containing kind, model-name and motion-registry pointers.
These supply 78 distinct models; the executable's actor resource names also
identify `rikia`, `ayamea` and `tatua` alternate costumes. The importer reads
MDL/ARC pairs under `o:\cdimage\game\actor`, retaining global vertex identities
and each vertex's source joint across faces. It maps the fifteen body joints to
Gaisen's order, attaching additional accessory joints to their nearest supported
ancestor. Source idle tracks are read from the character-specific motion CABs;
Gaisen gameplay and weapons remain in use outside the separate Tatsumaru import.
No source models, textures, animations or executable bytes are distributed.

For dismemberment, vertices on detached meshes follow the detached part rigidly;
vertices belonging to the corpse keep the missing joint's attached animation
transform. This separates the two sides of source joint seams without changing
Gaisen's severing decisions, animation, or detached-part physics. Disc-backed
regressions move heads and both arms away from eight imported bodies and verify
that neither side stretches across the gap or mutates gameplay state.

Sandbox voice selection is a presentation adaptation: imported female bodies
use Gaisen's KUNOITI combat bank, and imported Ayame/Rikimaru use their Gaisen
hero banks. Donor programs are resolved from Gaisen's appearance tables rather
than assuming a fixed mission slot. This does not import Tenchu 2 voice events
or change the selected Gaisen guard AI.

### Tenchu 2 sandbox music (2026-11-07)

The hash-checked Europe GAME.EXE supplies the music archive name at `0x8001323c`
and the eight-byte cue table at `0x8007f354`. XA setup (`0x80016ae0`), cue lookup
(`0x80016bac`) and the loop callback (`0x80016ec0..0x80016ed0`) establish the
row format: cue ID, repeat flag, XA channel, BCD start and end times. Times use
150 sectors per second; XA file number is 1. There are 19 entries, mixing songs,
short cues and character voices. Eight full-length themes use IDs 1–3 and 9–13;
their decoded lengths range from 55.79 to 93.65 seconds. The selector names their
menu, battle and editor roles, keeping short cues and voices out of the repeating
sandbox playlist. The existing XA decoder reads their timing/channel from the
user's executable, not a bundled audio catalogue.

**The repeat flag does not identify all background music.** MENU.EXE's sound-test
lookup at `0x8010ba8c..0x8010baa4` exposes nine cues, including IDs 9 and 11–13
whose repeat flags are zero. TRIAL.EXE initially selects the editor's scenery
theme at `0x80050ea0..0x80050ebc`. Its update at `0x80052170..0x800521cc` checks
for completed XA playback and starts the same song again: the theme index at
`0x8008972e` indexes a halfword table at `0x8008024c`, selecting IDs 11, 12 or 13.
The initial three-song importer incorrectly discarded these higher-level loops.

The optional sandbox selector repeats one chosen track; it neither cycles the
whole catalogue nor claims retail story/boss cue scheduling. Event narration
uses separate archives (GAME.EXE `0x80061870..0x80061888`; event.bin loaded at
`0x800ce598`, file offsets `0xb24..0xb34`), and movies have their own audio. Eight
sandbox themes therefore do not represent the entire game's soundtrack. The
disc-backed playback test decodes every choice and checks distinct non-silent
audio, pause/save/retry and return to Gaisen. Decoding and playback use the user's
disc at runtime. No XA data, decoded audio or extracted tables are distributed.

### Tenchu 2 retail stage ambience (2026-11-07)

A further audit and actual SLPS-03040 play in BizHawk/Nymashock found the missing
background layer. GAME.EXE schedules per-map VAB samples independently of XA:
Europe `0x800648f8..0x80064b50`, Japan `0x80066008..0x80066240`. The interval
tables are at `0x80083d24` and `0x80085c78`. Positive intervals repeat tone 10,
negative intervals try it with probability 1/10 once per second, and zero skips
the layer. Other updates have a 1/(10 × nominal tick rate) chance of tones 11/12,
with a random 0–3 semitone reduction. Japan's ship maps 21/23 instead have a
one-third chance of tone 15 and otherwise unshifted tones 11/12. PAL converts
the table by integer `value * 5 / 6`, including truncating negative entries to
zero; Japan also changes map 14's interval. The importer retains these edition
differences rather than silently giving them the same soundscape.

The bank loader (Europe `0x800167ec`, Japan `0x80016834`) reads
`o:\cdimage\game\sound/{hero}_E_{map:02}.vab` in **both** editions. Ambient sounds
are program 2, tones 10–12/15. Their samples and tone metadata match across the
three heroes' banks in every map of each supported edition. Reserved SPU voices
0/1 alternate the main sample; 2/3 alternate variations. The port reads that
program from the user's R bank and keeps four independent ambient voices, so
Gaisen effects neither overwrite it nor inherit Tenchu 2 sound IDs. The existing
ADPCM/envelope/pitch code is shared. Scheduling uses a presentation-only RNG;
this is source-derived background audio, not full T2 gameplay/RNG parity.

Verification used recorded controller input from boot, with no RAM writes or
injected state: one-minute stationary captures in Japanese training (map 0),
bandit mission (map 2) and Tengu mission (map 9), plus ordinary movement. XA is
idle in those quiet captures. Sample correlation identifies each map's VAB
background cues and the pitch-shifted Tengu variations. Moving into alert starts
the short XA cue 6. Private input/RAM/audio evidence is kept outside Git. These
captures do not prove every mission's event/boss music schedule. The source
mission loop still selects boss cues 9/10 and alert stingers separately; those
and event/cutscene audio remain distinct from a sandbox music override.

### Sword sheathing correction (2026-11-07)

Gaisen's NINJAA (`0x20`) uses weapon 10 (claws), while NINJAB (`0x21`)
uses weapon 28 (ninja sword), also identified by the original `game_types.h`
in `tenchu-decomp`. Rikimaru's optional imported transitions now use NINJAB's
draw clip 258 and sheath clip 265 from `HUMAN/MOTION/STAGE2.AMD`, with that
actor's sound bank. Ayame continues to use KUNOITI (`0x22`). The optional
stay-sheathed injury recovery is a port feature; its default retains the source
automatic draw. Disc-backed tests exercise incoming damage, recovery and
subsequent movement for both heroes and both weapon states.

### Japanese Tenchu 2 import (2026-11-07)

The user's SLPS-03040 disc has the same container/geometry/layout structures as
SLES-02452, with different identifiers and relocated tables. The importer checks
the edition and executable/module hashes before using addresses:

| Resource | Europe | Japan |
|---|---|---|
| VOLUME.DAT identifier | `a0704707` | `a0a28433` |
| GAME.EXE SHA-256 | `55151e486984c1794ce4f48ab7e91b2d3a5b1abeb7a30ab8d1b326b2606d5422` | `3bbc636c1d18dba2827b61dab84ae247218d7073eab7482ce382d15402dd829b` |
| datamng.bin SHA-256 | `089bdad062d085d8692399c9379bfb62633d81ac17c75c49543aae3ec5ff5773` | `e4c5075b7757c1649077c159bcae06f8c22935a23720c967a273511a021e281b` |
| Data module base / character table offset | `800ce598` / `6958` | `800d0610` / `6ed4` |
| Gameplay sequence descriptors | `80082bec` | `80084b2c` |
| Music path / cue table | `8001323c` / `8007f354` | `80013260` / `80081244` |

JP has 23 nonempty ordinary map resources and 56 gameplay layouts, all read
through the shared sandbox adapter. Its music table points to MUSIC_J.XA. Its
78 character descriptors plus five named alternate/masked resource variants
supply 83 selectable bodies. `tatua_m` and `tatu2_m`, named alongside the other
costumes in GAME.EXE, were missing from the initial Europe catalogue too.
Editor-built stages use separate TRIAL resources and are not ordinary MSD/LAY
maps; these and the campaign scripts remain outside the scenery sandbox.

The Japanese `atktbl.dat` differs from Europe in several timings, and clip
`0xbd` uses two contact bits (`0x820`, both hands) rather than Europe's `0x20`.
The optional Tatsumaru importer reads both contacts and the edition's original
hit windows. Existing one-contact `.t2moves` files remain readable. These are
Gaisen combat adaptations, not a Tenchu 2 AI/combat port. All retail data remains
on the user's disc or in their local extraction cache.

Motion selection at Europe GAME.EXE `0x8001a8b4..0x8001a8c0` negates the
16-bit blend duration at MOT header offset 6 before storing the animation
clock. Gaisen's Clip already stores a signed starting clock. The importer now
converts that sign; copying positive values had skipped the frame-one attack
setup and early hit frames for non-combo attacks. The adapter also normalizes
positive blend durations from earlier personal `.t2moves` exports.

Tatsumaru's attack recovery uses the resting hip yaw from his source idle clip
`0xa2`, rather than the borrowed Gaisen stance. Both supported discs store 450
there; the Gaisen Ninja B/Kunoichi stance stores -266. Comparing attack endpoints
with that unrelated stance added 716 angle units of rotation. The adapter keeps
the source endpoint-minus-rest delta (including intentional turning strikes),
then resets the pose to the destination stance. Legacy moveset exports recover
the same resting angle from the first attack's initial hip key. Disc-backed
checks cover all twelve attacks, both player skeletons and both disc editions.

### Native Tenchu 2 actor and motion catalogues (2026-11-08)

`tenchu-assets::tenchu2::{registry,motions}` reads each verified edition's
DATAMNG and all three heroes' gameplay MOT bundles from the user's disc.
Actor identity remains per kind: 130 definitions share 78 model names, with
separate weapon and motion registrations. These readers do not imply that
Tenchu 2 actor controllers or campaign progression have been ported.

Source routines inspected from the exact EU/JP GAME.EXE binaries listed above:
EU `8001a484` / JP `8001a534` relocate MOT tracks and install common motions;
EU `8001a588`, `8001a774` / JP `8001a638`, `8001a824` resolve character-local
registrations before common registrations and negate the initial blend duration.
EU `8001b4fc` / JP `8001b5ac` construct actors from the 24-byte definitions.
The reader preserves signed 16-bit motion speeds and every source joint, without
forcing them into Gaisen's signed-byte speeds or fifteen-part skeleton. Only
model-picker previews use the existing Gaisen bone mapping.

Independent private MIPS execution checked 3,063 EU and 3,025 JP motion selections,
including local overrides, common fallbacks and missing actions. The comparison
hook is `TENCHU2_MOTION_ORACLE`; traces and source data stay outside Git. All 72
campaign motion bundles per edition were decoded and duplicate clip IDs checked
for identical tracks. EU supplies 1,208 distinct clips and JP 1,191; JP's campaign
bundles omit nineteen horse/hawk/crow clips still named in its actor registry.
Those missing resources must not be silently relabelled as Gaisen motions or
replaced by another edition when native T2 behavior is requested.

The native rig reader retains all MDL joints; the older fifteen-joint projection
remains available for Gaisen model swaps. `tenchu-core::tenchu2::motion` follows
EU `8001a774`–`8001b4fc` / JP `8001a824`–`8001b5ac` for selection, blending,
partial-body overlays, held poses and logical advancement without posing. It
shares the verified GTE Hermite evaluation with Gaisen, reading each edition's
basis from its executable. An overlay preserves the original timeline and clip
header but replaces selected tracks; the source also replaces the last joint
regardless of the overlay mask.

Private MIPS execution compared 13,385 EU and 13,213 JP pose states across every
campaign clip, including masks, blending, restarts, loops and skipped poses.
The oracle supplies COP2 MVMVA arithmetic and stubs matrix publication only;
selection, tangent calculation, track sampling and state advancement execute
the original instructions. `TENCHU2_POSE_ORACLE` reads those private traces.

Weapon attachments come from EU `8007ff2c` / JP `80081e5c` and their hit timing
from `game/weapon/atktbl.dat`: 152 parts in 58 weapon groups, 231 attack records.
EU `8001b4fc`, `8001f358`, `8001f604` / corresponding JP routines establish
model slots, joint anchors, hit spheres and attack masks. Native skeleton checks
cover every registered actor's weapon joints in both editions. These facilities
are the native animation/combat foundation; game actor controllers remain a
separate unfinished port.

EU gameplay additionally calls DATAMNG `800cf848` from `80063388` after actors
are loaded. It scales clip durations and key times by 5/6, compacts coincident
keys, and retimes attack windows (including the special one-tick start offset).
The raw readers remain usable at 30 Hz for imports; `at_gameplay_rate` applies
this conversion when running native EU gameplay at 25 Hz. JP retains its source
30 Hz data. Blends and stored speeds are unchanged by this routine; EU's actor
velocity helper applies its separate 6/5 speed adjustment. Private execution of
the actual conversion routine matches all 1,208 EU clips and 231 attack windows
(`TENCHU2_PAL_ORACLE`).

Native command input follows EU `80016348`, `80016410`, `800164ec` / JP
`80016390`, `80016458`, `80016534`, with command tables read independently from
each executable. Its seven-entry history expires on the eighth repeated/released
update; AI command injection goes through that same history. Private MIPS traces
check 77,545 transitions per edition, including command consumption, injection,
release and signed timer wrap (`TENCHU2_INPUT_ORACLE`).

Actor definitions also retain sight penalties and combat skill. DATAMNG's
per-map/per-hero cast lists (EU `800d5cb8`, JP `800d82ac`) determine which layout
slots the source spawns; layouts preserve those slots and their packed AI
assignments. Typed AI assignments follow EU `8002eeb0` / JP `8002fb20`, including
the map/difficulty-dependent sleeping-sentry RNG call. Independent execution of
both original routines matches 31,104 assignments per edition, preserving RNG
state and the untouched non-idle programs when assigning a controller directly
(`TENCHU2_AI_ORACLE`). All campaign layouts' selected actors resolve to native
definitions and supported assignments. This is configuration, not the completed
Tenchu 2 AI update loop.

Native actor motion transitions follow EU `8001ee98`, `8001effc`, `8001f0f8`,
`8001f1c8`, `8001f218` / JP `8001f304`, `8001f468`, `8001f564`, `8001f5d8`,
`8001f628`. These retain unsupported-action fallback, attack-contact cleanup,
early motion overlays, root-motion recovery and the independent vertical
velocity. Source execution matches 12,288 EU and 12,132 JP transition/overlay
cases (`TENCHU2_ACTOR_ORACLE`); animation tangent initialization and effect
destruction are stubbed in this controller-level oracle and covered separately
by the pose checks and contact-cleanup assertions.

Actor sizes use native joint positions and source type-specific rules, not the
Gaisen hero skeleton. The original bound routine and size-selection instructions
from the actor constructor match all 130 definitions in both editions
(`TENCHU2_DIMENSIONS_ORACLE`); only collision-slot allocation is stubbed.
Native math reads each edition's PsyQ tables: 75,549 original-instruction
trigonometry, angle and square-root cases per edition match the shared scalar
math implementation (`TENCHU2_MATH_ORACLE`). The actor control foundation remains
separate from the still-incomplete native AI, collision update and campaign loop.

Native sentry turning and route following follow EU `80031ed4`, `800316a4`
/ JP `80032b54`, `800322ac`. Route construction follows EU `800388a4`, including
the return-to-home waypoint. JP pauses these behaviors during action `707` and
can randomly request it while waiting or patrolling; EU omits those RNG calls.
Source execution matches 320,000 sentry updates and 100,000 patrol updates per
edition (`TENCHU2_SENTRY_ORACLE`, `TENCHU2_PATROL_ORACLE`), including obstacle
responses, terrain probes, route timers and RNG state. Only the motion-request
helper is stubbed in these checks; actor transition semantics are checked above.

Wandering follows EU `80032014` / JP `80032cfc`, steering EU `8003126c` /
JP `80031e74`, and timed input overrides the block at EU `80030600` /
JP `8003113c`. The native port preserves the original signed-counter packing
and the JP-only random idle action. Independent instruction traces match
60,000 wandering, steering and override cases per edition
(`TENCHU2_IDLE_ORACLE`), including negative turn rates and counter wrap.

Native terrain retains the MCD materials, height indices and source surface
cache. Queries follow EU `8002cd88` / JP `8002d960`; passage checks follow EU
`8002da30` / JP `8002e654`. JP bypasses cached surfaces for ray steps smaller
than 128 in both horizontal axes, unlike EU. Private original-instruction
checks cover 46,000 floor queries and 11,500 passage checks in each edition,
across all 23 maps (`TENCHU2_TERRAIN_ORACLE`), comparing returned positions,
surface identity, material and cache state. The only supplied instructions are
the SDK's COP2 arithmetic. Gaisen's sandbox conversion remains separate.

Native target perception follows EU `80030c08` / JP `80031748`. JP uses narrower
standing/crouched cones, higher eye rays, skips checks while the observer hangs
from a ledge, and gives archers separate vertical and recognition-distance
rules. Both retain staggered 32-tick checks, target-state exclusions, cover
range changes and remembered target positions. Original execution matches
34,500 cases per edition across all maps (`TENCHU2_SIGHT_ORACLE`). That oracle
executes the actual terrain rays and supplies only SDK COP2 arithmetic and a
controlled return from the nearby-object query; object-query scheduling and the
outer alert/AI loop are not covered by this component check.

Native body terrain probes follow EU `8002d2f8` / JP `8002ded0`. Surface
transition rules, corner ordering, wall angles and escape directions are read
from each executable (EU `8008164c`, JP `8008357c`). Probes preserve the previous
surface category, water exclusions, step checks and asymmetric height masks.
The terrain oracle additionally checks 17,250 four-corner probes per edition
across all maps, including retained cache state and both query options.

Native object/body/weapon overlap tracking follows EU `8002dc88`–`8002e294` /
JP `8002e8f8`–`8002ef04`. It preserves deferred removal, tail compaction,
same-owner exclusions, disabled slots' retained contacts, signed contact deltas
and the 64-tick nearby-cover query. Private instruction execution matches 6,000
collision updates and 107,806 contact-iteration/cover checks in each edition
(`TENCHU2_CONTACT_ORACLE`), including explicit contact lookup, rotated local
offsets, full capacity and arithmetic edges. That oracle supplies world matrices
and SDK transformation at their boundary; collision and cover run original code.
The optional native Keep all enemies active experiment expands collision storage
using ordered contact indices. Without that experiment, the original 64-slot
allocation guard remains, including its check before an existing slot is returned
(JP `8002e8f8`, EU `8002dc88`). Expanded storage remains available until area reload
because disabled contacts may retain tail indices after activation returns to normal.

Terrain movement follows the first part of EU `8001cfb0` / JP `8001d1d8`:
safe-position recovery, source gravity, water depth, ceiling/step response,
wall turning and root-motion suppression. JP retains its additional long-fall
death check. Private original execution matches 17,250 updates per edition
across all maps (`TENCHU2_PHYSICS_ORACLE`), including probe/cache state, velocity,
turning, water and death outcomes. The oracle runs native terrain queries and
speed calculations, supplies posed-root positions and surface-effect lookup,
and suppresses object contacts/audio/scoring to isolate terrain movement.

The remainder of those movement routines supplies actor/prop contact response,
weapon-hit selection and prop standing. JP additionally propagates certain
knockback reactions between actors; its reuse of the prop-response flag for a
knockback angle is retained. Private original-code comparisons match 20,000
ordered contact-response sequences per edition (`TENCHU2_BODY_ORACLE`), including
1,323 JP knockbacks, RNG, damage, motion requests and velocity changes. Terrain
and contact enumeration execute original code; the oracle supplies an ordered
contact set and stubs motion selection/audio, checked independently above.

Native weapon and body registration follows EU `8001e774`, `8001f358`,
`8001f604`, `8001f798` / JP `8001eb44`, `8001f768`, `8001fa14`, `8001fba8`.
Full-joint bindings retain attachment-slot swaps, the separate held/drawn flags,
attack bone masks, deferred collider removal and trail cleanup. Source execution
matches 23,530 operations per edition across all 130 actor definitions
(`TENCHU2_WEAPON_ORACLE`). The oracle runs the original allocator/compactor and
weapon helpers with source weapon/attack tables, supplying SDK transforms and
audio/effect destruction at their boundaries. Per-actor rig/weapon-joint validity
is checked independently against actual model assets as described above.

Native status interrupts follow EU `8001f914` / JP `8001fd24`; target selection
follows EU `8001c364` / JP `8001c4c8`. Both preserve source actor filtering,
target order, signed distance arithmetic, poison damage and RNG consumption,
and animal/boss reaction overrides. Original instruction checks match 18,000
status updates and 6,000 target queries per edition (`TENCHU2_CONTROL_STATUS_ORACLE`,
`TENCHU2_TARGET_ORACLE`). Scoring, audio, health-bar and vibration calls are
captured at their boundaries; the SDK square-root instructions run with supplied
COP2 leading-bit arithmetic. These components do not constitute a complete
native combat controller or campaign. The controller fixture has its own variable;
`TENCHU2_STATUS_ORACLE` selects the separate AI alert/radar fixture below.

Jump entry follows EU `800226f0` / JP `80022de4`; attack entry follows EU
`80022950` / JP `80023010`. These retain motion fallback, directional/airborne
selection, stealth-kill angle and victim restrictions, JP's backward-dodge
attack rule, and edition-specific jump speeds/voices. Original instruction
execution matches 15,600 jump / 31,200 attack cases in EU and 15,240 / 30,480
in JP (`TENCHU2_JUMP_ENTRY_ORACLE`, `TENCHU2_ATTACK_ENTRY_ORACLE`). The JP
comparison excludes the three animal definitions with unavailable campaign
clips. Motion selection, input consumption and velocity run original code;
root publication, candidate lookup and audio are isolated, and the stealth
path stops before victim/world mutation. The full attack timeline, damage and
campaign integration remain separate work.

The airborne controller follows EU `8002771c` / JP `800280cc`, preserving
animation-driven vertical speed, air steering, wall kicks, ceiling cancellation,
steep-slope stopping and somersault landing orientation. Actual terrain/probe
instructions match 13,800 updates per edition across all 23 maps
(`TENCHU2_JUMP_ORACLE`), including scratch/cache state. Motion changes and attack
entry are supplied at their independently checked boundaries; audio/rumble calls
are recorded. PAL acceleration, steering limits, rebound speed and voice differ
from JP and are kept separate.

Per-clip attack sequences follow the action switches in EU `80029924` / JP
`8002a450`: directional combos, attachment grips, bow/gun/ice attack cues,
landing attacks, backward turns and recoil damping. Source instruction blocks
match 30,867 EU and 30,744 JP steps over all 281/280 registered attack/clip
pairs (`TENCHU2_SEQUENCE_ORACLE`), with PAL attack windows converted as above.
The oracle captures ordered calls and attachment visibility while supplying
projectile creation, sound, dust/splash, steering and death-dispatch boundaries.
Projectile simulation, contact resolution and the enclosing attack controller
are not established by this timing check.

Native root recovery follows EU `8001f1c8`, `8001f218` / JP `8001f5d8`,
`8001f628`, querying published joint coordinates instead of recomputing their
rotations. It shares the source-compatible scene cache: translation writes do
not invalidate matrices, and recovery reads filtered controller input rather
than the raw pad. Original SDK `GsGetLw`, matrix composition and recovery code
match 7,000 mixed coordinate/cache/recovery operations per edition
(`TENCHU2_SCENE_ORACLE`). Only COP2 arithmetic is supplied in that oracle.
Jump/attack-entry comparisons also verify when root queries occur.

The enclosing ordinary-attack paths in EU `80029924` / JP `8002a450` now
retain status interruption, attack-table selection, target steering, contact
windows, weapon parries, trail lifetime and root/yaw recovery. Source execution
matches 30,000 EU and 29,400 JP updates across all 100/98 definitions with
registered attack clips, including 271/250 parries (`TENCHU2_ATTACK_ORACLE`).
This oracle bypasses the independently checked per-clip sequence switch, supplies
target/root queries, and records audio/effect calls; selection, motion changes,
collision iteration and RNG execute original instructions. Paired stealth kills,
damage, projectile simulation and world orchestration remain separate work.

Standing/ready movement follows EU `80023198`, `80023750` / JP `800238a4`,
`80023f98`. Shared movement retains the distinctions between drawn and sheathed
walking, guard/dodge input, carry-state turns, character-specific sheathing,
footsteps and command consumption. JP-only random footsteps and hidden-stage
triggers remain edition-specific. Original execution matches 40,000 updates per
edition over all 130 definitions (`TENCHU2_STANDING_ORACLE`). The oracle supplies
ledge/attack/jump/item dispatch and audio/effects, while status, commands, turning,
velocity and recovery execute original code; nested jump dispatch deliberately
changes motion state to check subsequent control flow. Native terrain entry,
loot/carry targeting and world event integration remain separate boundaries.

Crouching, rolls, corpse searches, body-carry eligibility and wall entry follow
EU `800241c8`, `8001fd40`, `80022108` / JP `80024b40`, `80020150`,
`800227d8`. Loot retains the source byte arithmetic and unlock checks; JP alone
exempts item 15 from the unlock check. Carrying requires a settled corpse with
its joints attached and no blocked/uneven/water contact. Original execution
matches 20,700 checks per edition across all 23 maps (`TENCHU2_CROUCH_ORACLE`),
including inventory transfers, terrain/cache state, command history and filtered
input. The oracle supplies nearest-body/root queries and attack/item entry while
recording sound, pickup and vibration calls. World target links, HUD pickup
notifications and item use remain integration work.

Ledge entry, hanging, sideways movement, dropping and climbing follow EU
`80021924`, `80025780` / JP `80021f5c`, `80026100`. The port retains the
source's three-point ledge probes, diagonal fallback, slope restrictions and
source-specific PAL/JP climb timing. JP's map-23 secret remains an explicit
world-event cue. Original execution matches 32,200 cases per edition over all
23 maps (`TENCHU2_LEDGE_ORACLE`), including 73 successful entry checks and
33 EU / 42 JP new grabs. Terrain, movement, input filtering and motion selection
run the original instructions; animation tangent setup, audio/rumble and root
publication are isolated at their previously checked boundaries. The ledge
material table at EU `80081600` / JP `80083530` is identical to each edition's
body-probe transition table, so both use the same parsed rules.

Native inventory consumption and item-use entry follow EU `80054a88`,
`80022f40` / JP `80051aec`, `8002364c`. Inventory IDs are bounded disc-resource
indices, separate from action states. Grapple use preserves its count; other
uses consume stock before motion selection, including source refunds and the
moving shuriken/caltrop overlay. JP item 15 uses a different action from EU.
Original execution matches 26,000 EU / 25,400 JP calls over 130/127 actor
definitions (`TENCHU2_ITEM_ENTRY_ORACLE`). The unavailable JP animal clips are
excluded as above. Consumption, selection, overlays and velocity execute source
instructions; tangent initialization and audio remain isolated. Projectile and
item-effect simulation are separate unfinished work.

Wall alignment, sideways movement, peeking and item throws follow EU `80024ac0`
/ JP `80025440`. Shared animation-key adjustments are retained, as are camera
dependent exits, item consumption/refunds and the horizontal-velocity helper's
preservation of vertical speed. Original execution matches 18,400 updates per
edition over all 23 maps (`TENCHU2_WALL_ORACLE`), including 2,488 EU / 1,912 JP
motion-key changes and 300/383 throws. Terrain, inventory, commands and motion
selection execute original instructions; animation tangent setup, audio, root
publication and projectile creation are controlled boundaries. World integration
and projectile simulation remain separate work.

Weapon draw/sheath, falling, landing and taunt controllers follow EU `80027d54`
/ JP `80028704`; terrain pitch alignment follows EU `8002c7e0` / JP
`8002d354`. Draw/sheath frames are read from each disc's character module and
PAL-scaled as in `800cf848`. Original execution matches 23,000 updates per
edition across all 23 maps (`TENCHU2_SPECIAL_ORACLE`), including 191 EU / 201 JP
weapon transitions, 823/862 floor alignments and 60 JP-only damage changes.
The oracle executes PAL timing conversion, terrain, selection and RNG while
supplying published joint positions and recording weapon, attack, projectile
and audio callbacks. Those callbacks still require native-world integration.

Swimming follows EU `80025c64` / JP `800265e4`: wading, surface/underwater
steering, stroke history, diving, shore exits, breathing tubes, air refills and
waterborne grapple input. Native terrain and original controller execution match
23,000 updates per edition (`TENCHU2_SWIMMING_ORACLE`), including 204 EU / 202 JP
grapple launches, 1,072/1,065 shore-climb requests and 87/84 air refills. The
oracle supplies audio, projectile state, weapon changes and published root/bounds
queries, and emulates the SDK square-root leading-bit operation. Splash effects
receive the shared RNG so their later implementation can retain source call
order. The swim-corner tables at EU `8008162c` / JP `8008355c` are identical to
the existing probe corners. Initial breath follows EU `8001b4fc`; air refills
follow EU `80058834` / JP `80055a7c`. Full native-world integration remains open.

Native item aiming and release controllers follow EU `800286b4` / JP
`800290d4`. These preserve throwable release frames, aiming/cancel refunds,
grapple flight/attachment/release transitions, health item effects, held models,
NPC target normalization and JP's map-18 reward. Original instructions match
52,000 EU / 50,800 JP updates (`TENCHU2_ITEM_CONTROL_ORACLE`), including
2,318/6,115 uses and 83/4,036 healing effects. SDK VectorNormal executes with
its GTE signed-short inputs; the existing short normalizer shares that arithmetic.
The oracle records projectile creation, grapple state, published root and audio
at explicit boundaries; actual projectiles/effects and native world integration
remain unfinished. Swimming regressions still match both editions.

Hit reactions and knockdown recovery follow EU `8002aef8` / JP `8002ba28`.
Source execution matches 52,000 EU / 50,800 JP updates over 130/127 actor
registrations (`TENCHU2_HURT_ORACLE`), including 1,234/1,001 blood cues and
555/542 transitions into death handling. Knockback, water reactions, affliction
recovery, signed timers, HP-dependent get-up delays and JP's long-fall behavior
are retained. Selection, velocity and RNG execute source instructions; audio,
particles, death dispatch and previously verified floor alignment are controlled
boundaries. Weapon mode 3 removes weapon contacts without toggling or swapping
attachments; expanded weapon tests match 23,920 operations per edition.

Death, body carrying and stealth-event playback follow EU `8002b820` / JP
`8002c394`. The character module supplies all three heroes' seven event sequences;
PAL frame conversion follows `800cf848`, including shared Tatsumaru tables.
Source execution matches 27,600 updates per edition over all 23 maps
(`TENCHU2_DEATH_ORACLE`): 1,385/1,396 carrying updates, 2,702/2,683 stealth events
and 4,022/4,023 corpse completions. Original terrain, motion selection, velocity
and RNG execute; joint positions, collision mutations, floor alignment, particles
and audio are recorded boundaries. Dropping, water movement, corpse dimensions,
weapon events and interrupted kills retain source ordering. Paired-stealth setup,
actual effects and native-world integration remain unfinished.

Hit resolution follows EU `8001feac` / JP `800202bc`, including the original
terrain ray, parry selection, armor/skill adjustments, contact disabling,
projectile afflictions, resurrection and death transitions. Each edition matches
41,400 original-code updates over all 23 maps (`TENCHU2_DAMAGE_ORACLE`): 232/292
parries, 5,710/5,636 lethal hits and 2,305/2,311 resurrection dispatches. JP keeps
its distinct guarding odds, knockback, projectile immunity, burning reset and
map-19 inventory reward. Selection, terrain, direction, velocity and RNG execute
original instructions. Published roots, contact displacement, motion advancement,
weapon/effect/audio operations and score dispatch are controlled boundaries.
The passive resurrection count at actor offset `0x164` also becomes the searched
marker on corpses; the earlier boolean representation is now a byte. Both
20,700-case corpse-search regressions still pass. Actual effect/projectile and
world integration remain separate work.

Paired stealth setup follows the remainder of EU `80022950` / JP `80023010`;
attacker interruption/completion follows the first branch of `80029924` /
`8002a450`. Victims use the attacking hero's registered paired clip, not their own
ordinary death clip. Raw PAL victim speed, conditional first-voice omission,
penalty correction, JP story damage, cancellation position and final root-yaw
recovery are preserved. Original execution matches 5,180 EU / 5,176 JP complete
starts and 12,600 attacker updates per edition (`TENCHU2_STEALTH_ORACLE`,
`TENCHU2_STEALTH_UPDATE_ORACLE`), including 10,282/10,287 interruptions and
7,187/7,177 completions. Selection, normal recovery and velocity execute source
instructions; published roots, weapons, contacts, audio, score and screen tint
remain controlled boundaries. These controllers still need native-world wiring.

Sleeping guards follow EU `8003241c` / JP `80033168`; corpse perception follows
`80032648` / `80033394`. Original execution matches 26,000 EU / 25,400 JP sleep
updates (`TENCHU2_SLEEP_ORACLE`), including 2,617/2,555 sleeping and 3,770/3,664
waking results. Selection, velocity and sentry RNG execute original instructions.
Corpse scans match 32,200 cases per edition across all 23 maps
(`TENCHU2_CORPSE_ORACLE`), including 289/268 discoveries and terrain-cache state.
Discovery returns the witness; alert/audio, observer-state reset and corpse marking
belong to the unfinished world dispatcher. Shared short-vector ray stepping also
passes both editions' existing sight and damage comparisons. These checks do not
yet demonstrate a playable native T2 mission.

Combat-combo continuation, combat-item selection and ranged decisions follow EU
`80034998`, `80034acc`, `80037040` and JP `80035740`, `80035874`, `80037e70`.
Difficulty probabilities and spacing tables are read from the selected disc.
Each edition matches 36,000 original-code decisions (`TENCHU2_COMBAT_ORACLE`),
including 968/1,519 item selections and 3,986/3,985 attack inputs. Source RNG,
steering, command selection and attack tables execute directly. JP retains its
extra item-15 healing check and reduced firing odds against swimming targets.
Melee programs, enclosing perception/dispatch and native-world integration remain
unfinished; this does not enable a native T2 gameplay mode yet.

Blade-fighter decisions follow EU `80034dbc` / JP `80035c28`, with target-offset
approach from `80031460` / `80032068`. Each edition matches 40,000 source decisions
(`TENCHU2_BLADE_ORACLE`), including 617/674 item selections, 4,770/4,621 attack
inputs and 40/41 taunts. RNG, steering, command-pad history and offset arithmetic
execute original instructions; taunt selection is recorded at the previously
verified motion-controller boundary. JP's different counterattack condition is
preserved. Ranged/combo/item regression checks still pass for both editions.
Native world dispatch and the remaining AI programs are not connected yet.

Heavy-weapon and unarmed decisions follow EU `800366f4` / `80035af4` and JP
`80037538` / `8003694c`; dogs use `80037484` / `800382e8`. Each program matches
40,000 original-code decisions per edition (`TENCHU2_HEAVY_ORACLE`,
`TENCHU2_UNARMED_ORACLE`, `TENCHU2_DOG_ORACLE`). Heavy fighters produce 3,423/3,158
attack inputs and 643/685 item selections; unarmed fighters produce 5,534/5,415
attacks and 444/459 items; dogs produce 2,451 attacks in each edition. Short-range
spacing, counterattacks, boss-specific moves, command-pad changes and wrapped
counters retain source order. Shared melee helpers also pass the existing blade
comparisons. Motion-change requests remain recorded boundaries; enclosing AI and
native-world integration still need implementation.

Optional native T2 perception edits (2026-11-11) reuse the port's existing
Gaisen `ai/evasion.rs` and `actor/death.rs` rules: a 30-tick per-enemy shuriken
reaction limit, range/facing/clear-sight gates, and an additional eye-to-animated-
corpse ray. The T2 adapter uses native `0x113`/`0x114` sidesteps, native terrain
segments and the active shuriken aim direction (including first-person aim).
It does not replace source throw-time random evasion or the original corpse
scan/ray at JP `80033394`. These are off-by-default port options, not retail
behavior. Cooldowns live in ordinary per-actor behavior state and serialize with
the world; no batched/TAS machinery was imported.

Read-only sibling review: both `tenchu-decomp*/src/main.exe/THINK.C` copies retain
T1's global `AttackActionCount`, and the glitch-research `Think3chase` shows its
shared cooldown update. The viewer's `src/actors.rs` poses artwork at authored
positions and supplies no native T2 AI policy. The existing source-verified T2
`Fighter` keeps its delay per actor, so F1 explains that Independent enemy attacks
is already native behavior rather than adding a no-op setting. No sibling code
or copyrighted data was imported or modified for these adapters.

Combat dispatch, cautious approach, home defense and flanking follow EU
`80033a98`, `80033bcc`, `80034354`, `80034740` and JP `80034840`, `80034974`,
`800350fc`, `800354e8`. Each edition matches 120,000 source decisions
(`TENCHU2_TACTICS_ORACLE`), including 1,222/1,367 item selections and 6,825/6,620
attack inputs. Weapon-specific strategies run through typed fighter state;
attack cooldowns, repeated-button suppression, home-return counters, approach
positions and the global rotation phase are preserved. RNG, SDK square root,
steering, command input and nested combat programs execute original instructions.
Motion changes are synchronous callbacks, recorded separately in these comparisons
so the already verified selection controller can be applied at the correct point.
Outer perception, search transitions and native-world wiring remain unfinished.

Watching, investigating, fleeing, confused attacks and corpse investigation follow
EU `80033230`, `800333f4`, `800337e8`, `80033948`, `800334f0` and JP `80033fd8`,
`8003419c`, `80034590`, `800346f0`, `80034298`. Each edition matches 100,000 source
decisions (`TENCHU2_ALERT_ORACLE`), including 2,896 corpse reports and 4,191 item
inputs. Source RNG, steering, sentry and combat-combo routines execute directly;
motion selection, alert propagation and voice playback are recorded synchronous
boundaries. The shared watch/throw phase, forced turns and corpse-home updates
retain source ordering. Lost-target searches, enclosing perception and native-world
integration remain unfinished.

Lost-target traversal follows EU `8002d5fc` / JP `8002e1d4`, distinct from ordinary
sight-ray stepping. It retains cell-boundary skips, material transitions, cursor
invalidation and JP's small-step cache bypass. Source execution matches 11,500
traversals per edition across all 23 maps, alongside 46,000 floor queries, 11,500
ordinary rays and 17,250 movement probes (`TENCHU2_TERRAIN_ORACLE`). Normalization
and square-root SDK instructions execute with the original GTE arithmetic.

Lost-target waiting and pursuit follow EU `80037598` / `800379e0` and JP
`800383fc` / `80038844`. Each edition matches 41,400 original-code decisions
across all 23 maps (`TENCHU2_SEARCH_ORACLE`), including 367/369 detours and
2,291/2,304 completed searches. Following, looking and waiting use typed states;
original RNG, terrain, SDK math and steering execute directly in the comparisons.
Motion requests are recorded boundaries. JP's shorter pursuit timeout, immediate
facing changes, forced movement, cached perception flags and terrain-cursor state
are preserved. These components still require enclosing AI/world integration.

Guard navigation follows the terrain samples at EU `8002f994..8002fb04` / JP
`8003a2ac` and movement constraints at EU `800305e8..800309d4` / JP
`80031124..80031518`. Original instruction execution matches 13,800 terrain
samples and 23,000 movement decisions per edition over all 23 maps
(`TENCHU2_NAVIGATION_ORACLE`), including 508/500 jump inputs. Alternating forward/
side probes, forced-turn expiration, ledge movement, step jumping and water/drop
avoidance retain source arithmetic and RNG order. Terrain, trigonometry and RNG
execute original instructions; entry registers supply the preceding AI decision.

Shared alerts, radar conversion and guards' post-victory reactions follow EU
`80030a34`, `80030a7c`, `800315fc`, `80031cac` and JP `80031574`, `800315bc`,
`80032204`, `8003292c`. Alert durations load from each executable. The timer and
script/alert visibility branches of the enclosing AI are also preserved,
including retaining the shared position when a positive timer reaches zero.
Each edition matches 60,000 source executions (`TENCHU2_STATUS_ORACLE`), covering
timer boundaries, all difficulty levels, radar thresholds and victory phases.
Motion requests are recorded at the selection boundary; native-world dispatch
remains unfinished.

Enclosing guard-perception transitions follow EU `8002f8cc..80030600` and JP
`80030524..8003113c`. Each edition matches 40,000 original-code transitions
(`TENCHU2_PERCEPTION_ORACLE`), including 296 player-spotted events. Calm,
suspicious, fighting and searching transitions preserve routine dispatch, reset
and memory semantics, radar/alert updates, motion/voice requests and input
suppression. EU/JP recognition differs in voice RNG and missing-animation
handling. Program results and motion/voice calls are controlled boundaries;
source alert timers, steering, command input and RNG execute directly. This
verifies transition policy, not yet a complete native AI tick or mission.

Outer AI entry follows EU `8002f074..8002f8cc` and JP `8002fce4..80030524`,
including the early-return paths through pad updates. Each edition matches
50,000 original-code cases (`TENCHU2_ENTRY_ORACLE`): 10,909 EU / 9,678 JP reach
normal perception. Ally target changes, hurt/corpse handling, recovery from
confusion, medicine selection, direct input, radar reset and alert expiry retain
source ordering. Nested behavior, target lookup, sight and motion calls are
recorded boundaries. JP's additional 1000-unit direct-input terrain samples also
match original code over all 23 maps, alongside the 1500-unit guard samples and
movement-constraint comparisons. Native behavior-state/world wiring remains.

Persistent behavior dispatch now connects the perception transitions to the
actual idle, patrol, combat, search and corpse programs. Each edition matches
48,000 decisions in 80 continuous 600-step sequences
(`TENCHU2_BEHAVIOR_ORACLE`), including 50/53 item inputs and 144/136 attacks.
The patrol wrapper follows EU `80032b04` / JP `80033850`; awareness resets
preserve waypoint index/wait, while clearing the shared turn counter. Sleep
motion changes execute synchronously. Original nested routines, terrain and RNG
run in the comparison; sight inputs, motion selection and voices remain
controlled boundaries. These sequences cover ordinary perception transitions,
not arbitrary scripted reassignment between stateful programs or complete AI
ticks. Native world, effects and campaign integration are still unfinished.

Complete AI dispatch now joins entry, sight, persistent behavior and final
navigation, with synchronous corpse-witness updates and shared regional state.
EU `8002f074` and JP `8002fce4` each match 48,000 full actor-AI calls in 40
four-actor sequences across five maps (`TENCHU2_RUNTIME_ORACLE`). The comparison
executes original target selection, sight rays, corpse scans, behavior, terrain,
pad history and RNG; it checks every actor and the shared alert/radar after each
round. Controller sampling, motion changes and voices remain explicit boundaries;
movement/postures are controlled inputs. Native rendering, actor controllers,
effects and campaign still need to be joined into a playable runtime.

Native AI now follows the Japanese executable only, following the revised project
scope. Regional AI branches have been removed, and native combat-rule loading
requires the JP disc rather than mixing EU tables with JP behavior. The source
addresses and dual-edition measurements above document the earlier research;
they are not a commitment to support European gameplay. European maps, models,
motions and other asset imports remain supported separately. After the change,
JP comparisons still pass 48,000 complete actor-AI calls, 48,000 persistent
behavior steps, sight checks and terrain queries across all 23 maps. Formatting,
strict workspace Clippy and the portable wasm core build pass.

Native actor control and physics now likewise use only JP behavior: PAL speed/
frame conversions and European damage/item branches have been removed from the
core. Actor construction requires Japanese definitions, while shared EU motion,
model and map decoders remain intact for resource imports. The JP movement,
controller, damage, paired-stealth and attack-timeline comparisons all pass after
this simplification (19 focused tests), along with strict Clippy, formatting and
wasm core compilation. This remains internal integration work, not a playable
native T2 campaign.

The JP outer controller follows `8001ee58`, with falling entry at `80021de8`
and water entry at `80022998`. It preserves damage/fall/water precedence, early
water transitions, breathing/drowning, camera input suppression, item selection
and final motion requests. It matches 24,000 source calls
(`TENCHU2_DISPATCH_ORACLE`), including 16,277 action transitions and 135 drowning
ticks. The comparison records state-controller, motion-selection and effect calls
as synchronous boundaries; their integration into a complete actor tick remains.
Fmt, strict workspace Clippy and wasm core checks pass. EU resource compatibility
also passes: every model's rig/textures/idle decodes, and both Gaisen heroes can
move through all 23 imported maps, including snapshot/restore comparisons.

Native JP world creation follows `8001b5ac` (actors/weapon attachments),
`8002f6f4` (hero/cast filtering), `80039358` (layout actor initialization), and
`8001bcd4` (NPC inventories). Loot parameters and item slots come from the user's
JP executable/module; no table bytes or models are distributed. Inventory/RNG
results match 13,000 original-code calls over all 130 actor kinds
(`TENCHU2_LOOT_ORACLE`). All 56 gameplay layouts create their source cast with
native skeletons, body/weapon collision and serializable world state. These are
initialization checks; continuous controller/effect/campaign integration remains.

The world now joins terrain/body movement and AI to the shared actor, scene and
collision state. Its post-controller update follows JP `8001cbb8`: travel/action
effort, offscreen motion policy, visible flags, foot probes and head tracking.
The post-controller behavior matches 10,000 source cases
(`TENCHU2_ACTOR_TAIL_ORACLE`); movement, controls, pose evaluation and spatial
queries are explicit fixture boundaries in this particular comparison. The
existing 24,000 outer-control comparisons still pass after allowing state
controllers to edit shared wall-hug motion keys. This does not yet establish
complete native mission playback.

Native mission startup also reads stage view distances from the executable's
24-entry stage table (JP `80083950`, EU resource table `80081a20`) and loads
`game/weapon/weapon.arc`. JP `80064a34` selects late-story Rikimaru's weapon and
Tatsumaru's map-dependent models; native assets now follow those selections.
All 56 gameplay layouts initialize with these sequence-specific resources.

The native world controller now connects JP locomotion, weapon drawing, attack
contacts and paired stealth entry to its live rigs and other actors. World calls
reuse the verified state routines, with synchronous geometry/contact changes and
explicit event callbacks for effects still to be integrated. Item cycling follows
`800518cc` / `800517c8`, including the passive resurrection slot. Model bounds
follow `8002f11c` and are retained at initialization rather than recomputed every
tick. Continuous movement/draw/attack input sequences pass for all three heroes,
including exact snapshot continuation of world state and emitted events; effect
callbacks are recorded boundaries in that check. Actor, wall, attack, dispatch,
world-setup and wasm checks also pass. Swimming, item, injury/death drivers and
concrete effects/campaign integration remain unfinished.

The remaining JP state controllers now connect to world state: swimming, items,
damage, hurt and death. Contact owners receive hit pause/health updates;
paired deaths restore body collision and advance their source effect sequence;
corpse carrying uses the player's actual rig. Kill counters and script-reset
rules follow `8002d4f8`; alert reset/raise follows `80031574` / `800315bc`.
Terrain-query policy survives movement into the controller pass. Concrete effect
and projectile spawning remains an explicit synchronous callback boundary.
World integration checks exercise a complete paired kill/corpse transition,
weapon damage, medicine consumption/healing, and drowning. Source checks still
pass 27,600 death updates, 41,400 damage updates and 24,000 outer controls, plus
world setup/continuation, strict Clippy, formatting and wasm core compilation.
These checks do not establish full campaign or ordinary-play parity.

Native JP actor activation follows `GAME.EXE` `8001e318`, including its two-ended
live/dead partition, initial active-count accounting, camera annulus, offscreen
budget retirement, home/patrol resets and collision/weapon restoration. Initial
sleeping follows `80064a34`; horizontal distance follows `8002f428`. A caller
supplies the 4–8 actor budget as a simulation input; native render time never
substitutes for the original hardware-cost measurement. A private original-code
oracle checks 1,000 twelve-actor cases, including vertical and distance boundaries,
visibility, dead actors, exemptions and non-update ticks. This still does not
expose native T2 campaign play.

The native JP actor loop now joins `8001c8f0` / `8001cbb8`: active actors run
movement/contact resolution, fall-death credit and cues, AI, state controls, then
animation/visibility/foot/head updates in source order. Water avoidance is cleared
between movement and AI. Effects and visibility are explicit caller boundaries;
AI voices are delivered before controls. A disc-backed integration check runs all
56 campaign casts for 180 updates each with movement, attacks and jumps. This
checks the joined actor logic, not complete items, camera, effects or campaigns.

JP scene resource selection follows `8004ce78`: sequence/hidden-scene variants
choose the matching OSD and object archive, while retaining the base terrain and
texture archive. The OSD reader retains model bounds, static/procedural placements,
interactive objects and trigger records. Disc checks cover 41 distinct JP scene
variants (2,692 interactive objects, 413 triggers, 623 static effects), with all
56 campaign casts still passing continuous actor updates. The imported Gaisen
collision adapter passes 57,500 original-code floor queries across all 23 EU maps,
including 20,949 blocked queries. Its obsolete nearest-surface-only test was
removed because that expectation ignored ordered blockers and masked holes.
Native object behavior and campaign rendering remain to be connected.

Native JP object state follows `8004ce78` / `8004dea0`; contacts and trigger
updates follow `8004e124`, `8005e1b8`, and `8005d78c`. This includes sliding/paired
doors, breakable scenery, hazard contacts, collapsing platforms, rolling rocks
and projectile trap cooldowns. Surface activation now runs during the actor's
movement pass. Mutable terrain lives in serialized world state rather than shared
assets; scenery initialization consumes the source static-effect phase RNG after
actor inventories. Shared object alerts update the native AI state.

Private JP executable comparisons pass 10,000 surface/trigger cases and 6,000
contact cases (`TENCHU2_OBJECTS_ORACLE`, `TENCHU2_OBJECT_CONTACTS_ORACLE`). They
record projectile, explosion, pickup, debris, audio and vibration creation as
explicit boundaries; they do not prove those effects are implemented. The world
check exercises opening a sliding door, destroying a collapsing floor and exact
snapshot continuation midway through the collapse. All 56 casts still complete
continuous actor updates; movement, body response, actor-tail and player-control
regressions pass, with strict Clippy/fmt and wasm core compilation. View-driven
object activation/rendering, the special falling prop, concrete effects/items,
camera and campaign integration remain unfinished.

Native JP camera state and terrain queries follow `8005e858`–`80061a1c`:
follow/aim/swim/wall/stealth/death modes, source pose tables, ceiling and wall
avoidance, smoothing history, snapshot state and underwater audio selection.
Tables are read from the user's JP executable. The camera shares the existing
scalar smoothing and view-matrix arithmetic where the algorithms agree; its
vector-length scaling retains T2's different threshold and signed shifts. The
item controller's reset field is camera yaw (`8008ebce`), not pitch.

Private original-instruction checks pass 5,520 camera updates on all 23 maps,
including terrain state and RNG (`TENCHU2_CAMERA_ORACLE`), and 2,000 complete SDK
view matrices including roll (`TENCHU2_CAMERA_VIEW_ORACLE`). SDK setup initializes
both identity matrices; no game resources are committed. All 56 campaign casts
run with the camera and activation together, and the three-hero control check
includes exact saved-camera continuation. Concrete visibility, object rendering,
effects/items and campaign presentation remain integration work; this is not a
claim that native JP missions are playable yet.

Native JP visibility now follows `80018030`, `8004f168`, `8004fb80` and
`80050db8`: actor projection/depth, scenery height and camera-direction gates,
static effect cones, interactive-object collision activation/removal and clocks.
MSD cell identity and the model half-height from `8004ce78` are retained. Assets
are resident in native memory; empty-cell fallback is preserved, but PS1 CD load
latency is not simulated. Actor visibility is computed after publishing its root
transform and before advancing its pose, rather than supplied by a test callback.

Private original-instruction checks cover 12,000 actor projections and 4,000
scenery passes with 20 placements each (`TENCHU2_ACTOR_VISIBILITY_ORACLE`,
`TENCHU2_SCENERY_VISIBILITY_ORACLE`). The latter records draw/effect creation as
boundaries; it does not verify the unfinished procedural scenery effects. All 56
campaign casts run the native camera, actor, scenery/contact and activation loops.
The existing actor-tail, object contacts/triggers and snapshot-continuation
checks pass. Rendering the selected scenery, falling props, concrete items and
effects, and the complete native campaign remain integration work.

Native procedural scenery now follows JP `8004f27c`, `8004f57c`, `8004f750`,
`8004fa90` and `80051410`: smoke/ripples/flames, shared fire collision, ambient
cues, and their phase/RNG order. Effect textures come from the user’s
`effect.arc` / `objectef.arc`; the four-frame flame UV cycle follows `8003b134`.
Falling props follow `800503b0` / `800509bc`, retaining the shortened stump
geometry, attacking actor’s direction and authored falling transform. If a prop
first becomes visible after its initial falling tick, native code captures its
direction safely instead of interpreting an actor pointer as a cloned model.

Private original-instruction comparisons cover 4,000 procedural scenery cases
and 1,000 falling-prop transforms (`TENCHU2_SCENERY_EFFECTS_ORACLE`,
`TENCHU2_FALLING_PROP_ORACLE`). Projection and model allocation/drawing are fixture
boundaries; the checks establish phases, RNG, sprites, sounds, collider creation,
transforms and removal, not final pixel output or the stump geometry itself.
All 56 campaign casts, prior visibility checks, strict Clippy and wasm core pass.
Actor-attached burning remains an event boundary until the concrete effect
system is connected; native rendering, items and campaign progression remain.

Native JP particles follow `8003b2bc` / `8003b354` / `8003b390`, `8003d708`,
`8003e260`, `8003e480`, `8003e7c8`, `8003f7dc` and the dust, smoke, flame,
healing, flash and explosion constructors at `8003db48`–`8003f580`. Ordinary
owned sprite groups retain particle phases, authored offsets, attached bones,
visibility-dependent image advancement and source RNG order. The source allocates
64 records but its free-pointer threshold replaces an old priority >=4 effect
at 62 active records; native eviction retains that threshold and insertion order.
Healing point particles use `8003d344`; body attachment tables are read from the
user’s executable, not embedded resources.

`TENCHU2_SPRITE_ORACLE` / `TENCHU2_EFFECT_TABLES` check 600 private mixed original
executable sequences, including all these constructors, overflow replacement,
RNG, expiry, sprite output and point-particle state. Projection is a controlled
boundary in this fixture, and point drawing is excluded; the native projection
has its separate source checks. These particle components still need the world
event adapter and native renderer. Terrain-dependent blood/water, item effects
and campaign integration remain unfinished.

Native JP audio follows `80016834` (hero/area VAB selection), `8001ec68`,
`8001ecb4`, `80016a14` (cast voice IDs, positional attenuation/panning, cooldowns
and fixed voice slots) and `80066008` (ambient scheduling). The latter consumes
the gameplay RNG even without an audio device. Private original-instruction
checks compare 8,000 direct, positional and ambient cases including RNG and
voice-slot state; the SPU key-on call is recorded rather than emulated. The
comparison uses unity effects gain; user volume remains a mixer setting.
Footstep surface triggers and quiet player steps follow `800238a4`, `80023f98`
and `8005e1b8`. Samples come only from the supplied disc.

The internal native preview orders camera, actors, scenery, items and particles
according to `80064a34`, followed by the scene epoch, `8001e318` activation and
`8002e9e8` collision update. It presents a copy of the scene's coordinate cache
so rendering does not alter simulation queries. Three-hero frame/sound snapshot
continuation and rendered captures exercise this adapter. The full original
frame still includes HUD/story/procedural-stage paths that are not connected;
this is not an assertion of whole-frame or campaign equivalence.

Native JP water and blood use `8003cbc4`, `8003ce44`, `80040150`–`80042130`,
`80044828`, `80044f98` and `8004518c`: weighted point bursts, impact sparks,
splashes, delayed ripples, airborne blood, wall runoff, sloped stains, water
spread and corpse pools. Point weights/shifts are loaded from the user's
executable. Blood alternation, particle activation, original contact-sound
positions and effect replacement share the native RNG/effect state.

`TENCHU2_SURFACE_EFFECTS_ORACLE` compares 1,200 private original-executable
sequences on JP map collision data, including spawning, RNG, terrain contacts,
sound positions and expiry. The generator excludes 99 candidate sequences where
the original dereferences a null surface pointer; native code expires that drop
instead. `TENCHU2_SURFACE_DRAWING_ORACLE` checks 1,000 original sloped quad,
wall-drip, ripple and fade outputs. Projection is isolated in these checks;
surface visibility belongs to the native renderer. The prior 600 sprite cases
also pass. These checks do not establish playable native mission/campaign parity.

Native JP actor/environment cues now create the owned effects at the source
call site, preserving RNG ordering: `8002d63c` splash kinds, dust/trails,
`8002ba28` underwater bubbles, block flashes, attached fire and healing. Death
pools use joint 1's world position minus 1024 (`8004192c`); scenery explosions
and burning contacts share this same effect state. The renderer does not own or
advance these effects. Four connected-world checks cover all 56 casts, paired
kills, blocks, healing, drowning and scenery contacts; all three heroes retain
exact world/effect/event continuation after a snapshot. Strict Clippy and wasm
core pass. Items, weapon trails/clashes, audio delivery, native presentation and
the complete campaign still require integration; this is not playable parity.

Cross-build comparison with `../tenchu-decomp` is recorded in
[`docs/tenchu2-reuse.md`](docs/tenchu2-reuse.md). The shared ancestry provides
function names and algorithm references, but checked movement, angle, animation
and combo routines have observable T2 differences. Only verified-equivalent
operations should share the Gaisen implementation.

Native JP item aiming, flight and grapple follow `80052628`, `800529f4`,
`80054404`–`80054ea8`, `8005ad28`, `8005b054` and `8005bed0`. They retain the
source terrain traversal, short-vector narrowing, water contacts, hook phases,
rope subdivision and pull/release timing. Item models and texture archives are
read from the user's disc according to `80052084`; no item artwork is embedded.

Private original-instruction checks compare 1,000 aims, 1,941 flight updates and
400 complete grapple trajectories (15,445 updates). The flight generator excludes
59 cases where the source dereferences a missing terrain node. Projection and
final rope pixels are not compared. A connected-world check exercises launching,
pulling and releasing across a saved-state round trip, and all three heroes pass
the movement/combat snapshot continuation. Other projectiles, native presentation
and campaign integration remain unfinished.

Imported water scrolling follows JP `8003ab60`, `8003c320` and `8003c418`
(EU setup `80039a2c` uses the same map speeds). Terrain textures already contain
the visible water; the omitted VRAM copies are its animation scratch images.
Presentation retains the initial image instead of displaying two uninitialized
startup copies, then uses the source's wrapped texture offsets. A private
original-instruction fixture checks 1,128 copy positions across six maps, and
the same checks pass with EU assets. GPU checks exercise both original and
replacement images, shared static artwork and backward seeking. Native swimming
also enters the swimming controller on Area 0's actual deep-water collision;
this is not a complete interactive water-gameplay comparison.

Native character rendering now uses every source joint, including the 23 JP
bodies/costumes with more than 15 joints. A disc-driven check builds and poses
every catalog rig; Gaisen's blended-joint seam regression still passes.

Native JP thrown blades follow `8005356c` / `80053770` (shuriken), `80053d64`
/ `80053f6c` (kunai), and the resting/falling pickup paths `8005baa0` /
`8005bdec`. They share the source's 30-active-item replacement threshold
(`800533ac`–`800534e4`) with the grapple and reuse coordinates. The allocator's
uncleared floor value survives record reuse; fresh owned slots start at zero.
Projectile damage decodes the collider's low six bits (`800202bc`), separately
from its weapon/contact flags. Blood contact audio uses ID29 (`8004028c`).

`TENCHU2_PROJECTILE_ORACLE` compares 1,600 original constructors and updates on
actual JP collision maps, including deflections, object/body contacts, sounds,
alerts and water entry. Projection/trail drawing and contact enumeration are
controlled fixture boundaries; they are not full-frame comparisons. A connected
world check throws through actor controls, damages a guard, recovers a missed
shuriken, stresses bounded coordinate reuse and restores in-flight items from a
snapshot. Other item types, trail presentation and campaign logic remain open.

Native JP arrows follow `8005c304`, `8005c658` and `8005ca54`; fire arrows use
`80056b10` / `80057000`, and firearms use `8005d1d4` / `8005d480`. Their native
actor-controller call sites retain bow nocking, map/kind-specific fire-arrow
odds, aimed trajectories and sound order. Auto-aim follows `8001c738`, including
`VectorNormal` returning the squared length of signed-halfword inputs.

`TENCHU2_RANGED_ORACLE` compares 2,600 private original constructors and updates
on JP maps, including parent-bone embedding, water extinguishing, deflection,
explosion phases, firearm damage windows and source RNG. Projection, drawing,
contacts and effect creation are controlled boundaries. `TENCHU2_AIM_TARGET_ORACLE`
checks 1,000 target selections. Connected-world checks exercise guard bow,
fire-arrow and firearm hits, the player's fire-arrow inventory/damage path,
and in-flight snapshot continuation. All 56 mission casts and three-hero frame/
audio continuation still pass; these are not complete mission parity checks.

Those connected checks exposed two setup gaps: `80039358` enables assigned AI
with `8002fb20`'s `0x10` return flag, and the zeroed actor created by `8001b5ac`
initially references attack row zero. Missing melee entries later select the
all-zero terminator; `80035740` still reads its zero combo timing rather than
failing. Both loaded editions' terminators have been inspected. The 36,000 JP
combat decision comparison now includes that terminator, and the 29,400 attack
controller and attack-sequence regressions pass.


Native JP grenades follow `80055a8c` / `80055d90`, mines `800560b0` / `800562b0`,
and smoke bombs `80057444` / `80057870`. Throws from cover retain the sequential
camera-direction adjustments and hand origins; terrain probes, bounce damping,
wet duds, smoke expansion and explosion collision windows are original logic.
The shared pickup callbacks `8005baa0` / `8005bdec` also recover grenade duds;
explosions can ignite them again. Fuse sparks use `80041f58`, and positional
explosion sound 51 follows `8003ec74`. Particle creation runs at the item call
site so its RNG consumption precedes the grenade's detonation roll.

`TENCHU2_EXPLOSIVE_ORACLE` compares 2,937 original constructors/updates across JP
maps, with 63 source null-terrain dereferences excluded. Projection, contact
lists and non-fuse effect calls are controlled boundaries. The 600 mixed
particle sequences now include actual fuse allocation, particle geometry,
RNG, expiry and pool replacement. Connected-world checks cover player inventory
use, blast damage, smoke blindness and recovering a quenched grenade across a
snapshot. Mines/smoke store yaw in an unused source root-angle field; their draw
routine uses the separate, zeroed item angles. No game assets or captures are
included in these implementations or tests.

Native effect blending follows the sprite attributes initialized by `8003a44c`
through `80043154` / `8004324c` / `800433c4`, not the TIM page's default blend
bits. The original initializer has been executed with controlled archive/image
inputs to inspect all 26 GsSPRITE records; smoke uses additive blending and
explosion smoke subtractive blending. Scenery supplies a raw ABR value, while
point effects use `80043518` / `8004368c`'s enable bit plus ABR. The renderer
now translates each representation separately. Native effect and item texture
loading also follows `80017600`'s palette normalization: when no nonblack entry
has an explicit STP bit, every nonzero entry gets that bit. Mixed palettes and
transparent black are preserved.

Native JP caltrops use `80055084` / `800553d0`. The four scatter directions,
wall-cover hand/origin rules, RNG speeds, landing sound 53, owner clearing and
body/contact flags follow those routines. `TENCHU2_CALTROP_ORACLE` checks 1,000
original-executable scatters and terrain/contact updates. A connected-world test
uses the actual item animation/inventory, waits for landing, then steps both a
guard and the player onto separate traps. Contact lists are controlled in the
source fixture; this is not a whole-mission comparison.


Native JP poisoned rice follows `80057b00` / `80057fe4`, and target selection
follows `80057e3c`. Flight, settling, owner clearing, consumption restrictions,
recovery and map 12's blindness exception are retained. Its separate lure AI
uses `80032aa0`, `80032ad4` and `80033928`: planar sight distances, its own eye
height and terrain ray, 32-tick checks, alert interruption and layout-program
restoration. Recognition checks the actor's current target after the idle
callback, as `8002fce4` does, so spotting while leaving a lure still counts.

`TENCHU2_RICE_ORACLE` checks 1,500 original throws and terrain updates;
`TENCHU2_RICE_TARGET_ORACLE` checks 1,000 searches through real JP map terrain;
`TENCHU2_BAIT_AI_ORACLE` checks 3,000 original lure decisions. Drawing, contact
lists, steering and fallback sentry calls are isolated where appropriate; the
existing steering/sentry checks cover those routines separately. Connected
checks exercise actual item controls, bait attraction, eating, owner recovery,
alert/recognition interruption and snapshot continuation. Rice's 16-tick scan
phase retains stable source pool slots and a replayable pool-address phase.
The native preview starts that phase at zero; recovering the original heap
phase during complete mission initialization remains a full-frame parity task.

Native JP weapon/projectile ribbons use `8003c848`, `8003c888` and `8003c90c`:
the 16-sample ring, 15-sample capacity, interval-based retirement, narrowing and
per-vertex colors follow the original instructions. They share the 62-entry
effect pool with particles and retain priority zero. Weapon sampling follows
`8001c8f0` and `8002f0b4`; shuriken/kunai sampling follows `80053770` / `80053f6c`.
Weapon clashes now call the `8003eb88` flash at the original attack callback.
The native driver samples once per logic tick, independent of display refresh.
An item discarded outside the map retires its ribbon rather than leaking the
original orphaned effect entry.

`TENCHU2_RIBBON_ORACLE` compares 1,200 original-executable sample/update sequences,
including ring wraparound, fading, narrowing, colors and removal. Drawing is
captured at the primitive submission boundary, not compared as pixels. Existing
blade-flight fixtures isolate projection; connected-world checks additionally
exercise actual melee/throw controls, rendered trail output and snapshots.

Native JP poison darts follow `800566ec` / `80056898`: hand origin, normalized
700-unit ballistic velocity, distance accumulation, terrain and owner/contact
checks, source range limit and ribbon width. They use the existing item-8 damage
decoder in `800202bc`, including the unaware/armed distinction. The item model is
not drawn; the blowgun is held by the actor and the flying dart uses its ribbon.
`TENCHU2_DART_ORACLE` checks 1,524 original constructor/update cases across real
JP terrain; 76 original null-terrain reads are excluded. Projection and contact
lists are controlled boundaries. Connected checks fire through ordinary item
controls at both unaware and armed guards, assert inventory/poison/damage and
compare an in-flight snapshot's continuation. No mission-level parity is implied.

Native JP sleeping bombs follow `80059c3c` / `80059f40`, with gas sprites from
`80045694` / `80045800`. The port preserves reduced throwing gravity, bouncing,
dry-ground arming, the expanding contact volume, emission cadence, underwater
quenching and expiry. The gas uses the shared smoke image's last rotation,
matching the original callback's omission of a rotation write. Sprite rotations
are owned by the effect runtime and survive snapshots.

1,600 original-executable constructor/terrain/contact cases pass alongside the
2,937 grenade/mine/smoke cases (`TENCHU2_EXPLOSIVE_ORACLE`); 600 mixed original
particle sequences now include sleeping gas (`TENCHU2_SPRITE_ORACLE`). Each
particle sequence resets its sprite descriptors, while preserving shared-image
writes within the sequence. Projection remains isolated. A connected actual-use
test throws the item, puts a guard to sleep without health damage, checks gas and
inventory consumption, and resumes the landed bomb from a serialized snapshot.
These checks establish the component connections, not full campaign parity.

Native JP confusion powder follows `80058918` / `80058a90`: head-origin placement,
surface query, forward contact offset, owner exclusion and the original 32-update
lifetime. Its particles follow `8004547c` / `8003cd78`; the five colors are read
from `GAME.EXE` at `80012a18`. Original execution matches 1,000 placement/expiry
cases (`TENCHU2_POWDER_ORACLE`) and 600 mixed particle sequences containing powder,
sleeping gas and prior effects. The connected actual-use check verifies guard
confusion without health damage, particles, item consumption and effect expiry.

Native JP invisibility follows `800583f4` / `800584b0`: the shared `8008e974`
concealment state, 60-update activation, 70-update trail cutoff, 900-update
previous-age expiry and cancellation (including the source's continued update
after removal). Transformation corners use joints 11/5/14/8 and additive effect
image 0. Body faces enable quarter-add blending; held weapons remain separate.
Character TIM loading now applies `80017600` as called by `8001bed4`. Authored
palette colors remain available for stable HD identities, and replacements
inherit loader-enabled blend classes. Verification includes 1,200 independent
original-executable activation/cancellation cases (`TENCHU2_INVISIBILITY_ORACLE`)
and actual item use, detection suppression, inventory restrictions, expiry and
snapshot continuation. This does not establish full mission/frame parity.

Native JP fire-breath scrolls follow `80059934` / `80059a34`: floor-relative
placement from joint 1, four triplets following the owner's current yaw, and
source burst heights/timing. The generated blast colliders follow `800564f4` /
`80056638`, with owner exclusion, the original grenade damage kind and a four-update
expansion window. Original-executable comparisons cover 600 launch/update cases
and 120 blast collision/expiry boundaries (`TENCHU2_FIRE_BREATH_ORACLE`,
`TENCHU2_FIRE_BLAST_ORACLE`). Connected item-use checks cover guard damage, owner
safety, inventory, particles, positional sound and expiry.

Native JP teleport follows `800594dc`, `800595f0` and `800597c4`: source visibility
flag eligibility and list-order ties, full-word squared distance, the 96-update delay,
cancellation and unsnapped placement behind the target's current pose. The shared
paper effects follow `80043fe8`, `80043dc0` and the four motion callbacks
`800443e8`, `800444c0`, `800445f8`, `80044740`, preserving their RNG calls, pool
priority, delayed appearance and motion transitions. Their disc image is
`item.arc` entry 64, configured by `80052084`; rotations use `RotMatrixYXZ`.
Original-instruction comparisons cover 1,600 target sets, 600 placement and expiry
cases, and 240 particle sequences including pool eviction
(`TENCHU2_TELEPORT_TARGET_ORACLE`, `TENCHU2_TELEPORT_UPDATE_ORACLE`,
`TENCHU2_PAPER_ORACLE`). Projection is excluded from the particle oracle. A
connected item-use check covers delayed teleportation to a moving target and
snapshot continuation. Full campaign parity remains unverified.

Native JP coloured-rice markers follow `80055528` / `8005577c`: five return-point
slots, the hand-relative offset, uncached terrain queries, water rejection and
inventory refund, the source collision box, owner-only retrieval and pickup
restrictions. The source clears a touched marker's return-point slot before
checking afflictions; removal by water/eviction does not clear it. Slots reference
reusable scene models to retain that distinction. Models 32–36 come from the
user's item archive. 1,200 original-instruction terrain cases cover 773 accepted
and 427 rejected placements (`TENCHU2_MARKER_ORACLE`); a connected use/restore
check covers other-actor contacts, afflicted-owner contacts and retrieval.
`80051bb0` queues a pickup notice; it does not unlock campaign equipment. Native
projectile, poisoned-rice and marker pickups now emit that notice accordingly.

Native JP resurrection follows `8005a21c` / `8005a5f0`: unsigned horizontal
return-point ranking, home fallback, healing/affliction clearing, the substitute
log's fall and roll, half-health floor, shared counters, control suppression and
camera return. The renderer uses the uniform additive-white pattern from
`8003ba58` / `8003bf20`. Attacker voice 9 follows `8005d5ec` / `8005d638` with
the log as its positional reference; this is audio, not an AI command. Smoke
follows `80046630` / `800467d0`, including all 24 constructor RNG calls for the
single-particle variant. `TENCHU2_RESURRECTION_ORACLE` covers 1,000 original
instruction sequences with terrain, marker ties, phase boundaries and blocked
return transitions. The 600 mixed sprite oracle sequences include dispersing
smoke. A connected fatal-hit check exercises both return destinations, inventory,
health, effects, fade, snapshot continuation and resumed movement. The standalone
preview has no scene loader; `Controls::transition_ready` remains true there.
Campaign loading and XA streaming must supply the original readiness condition
when connected (boss objectives bypass that wait).

Native JP campaign descriptors and mission starts come from `80084b2c` and
`80085b5c` in the user's verified executable. Objective evaluation, target and
population initialization, input suppression, attack-completion wait and exit
countdowns follow the gameplay loop `80064a34`. This includes source ordering
when an unseen objective is both completed and failed in the same update, signed
coordinate truncation, the 99-minute limit, the shorter fade into results, and
last-20-update item suppression. `TENCHU2_MISSION_ORACLE` compares 1,800 initial
conditions and 18,144 countdown updates against original instructions;
`TENCHU2_POPULATION_ORACLE` covers 240 target/population cases. Music scheduling
and camera internals are excluded from these block comparisons. A connected
native-frame test reaches a real exit, blocks input and restores mid-fade.
The regular launcher still uses the Gaisen sandbox; native story dispatch and
campaign carry-over remain integration work.

Native JP result calculation follows `8006343c`: score narrowing, seven ranks,
special results 207/211, best-record ordering, supply awards and returns, and
grand-master/Tatsumaru unlocks. Reward thresholds and item IDs are read from
`80085bd4`; starting stock and record sentinels follow boot `80014374` in
`SLPS_030.40`. `TENCHU2_RESULTS_ORACLE` compares 600 original-instruction cases,
including complete stock/record tables and final RNG. UI drawing is excluded.
`TENCHU2_PROGRESS_INITIAL` checks initialization against the original boot code.
A native-frame check completes sequence 134, computes its result once and
restores the awarded progress from a snapshot. These checks do not establish
cross-area statistics, story progression or the original results presentation.

JP story animation reads the user's `cab/event/E*.CAB` and `event/E*.EVT`
resources using the layout in `EVENT.BIN` routine `800d1c78`. This is a separate
format from Gaisen's CAD scripts. Root movement and joint sampling follow
`800d3554`, `800d38d0`, `800d3be8`, `800d3f5c` and `800d4104`, including relative
translation, packed scale/linear flags, interval boundaries and stopped tracks.
Spline evaluation reuses the port's Gaisen `eval_spline_gte_` implementation;
the JP call is `8002f628`. All 142 campaign event resources parse, and
`TENCHU2_STORY_MOTION_ORACLE` compares 6,009 original instruction states across
145 available event files, including restoration between samples. The oracle
executes the animation code and emulates its spline COP2 operations; matrix
publication is excluded. Story rendering, dialogue, effects and campaign
dispatch remain unconnected at this boundary.

JP story model resources follow `EVENT.BIN` `800d1c78`, `800d5874`, `800d5ad4`,
`800d5e80`, `800d63a8` and `800d63e4`. Names and area associations are read from
the disc's overlay tables at `800d6fac`, `800d7154` and `800d75a8`; weapon
attachments use the executable's existing weapon registry. Active CAB members
override volume resources. Each model keeps its canonical texture coordinates
and a separate atlas instead of reproducing PS1 VRAM relocation. Detached
costume meshes require multiple skeleton roots and forward parent references;
cyclic or missing parents are rejected. The disc-backed resource check loads
843 model placements and 581 weapon attachments across all 141 reachable story
events. Sequence 152/event 88 is unreachable and its E88.ARC is absent from the
JP disc; it is not silently substituted. Facial texture animation and actual
story presentation remain separate integration work.

JP facial texture patches and expression tracks follow `800d56b0`, `800d5758`
and the facial branch of `800d42b4`; random blinking and lip motion follow
`800d53c4`. The two channels retain their held expression while animation is
enabled, and original draw skips suppress automatic animation without skipping
scripted changes. `TENCHU2_STORY_FACES_ORACLE` checks 8,847 original-instruction
updates from seven actual event scripts, including patch order, ignition cues,
channel state, final RNG and snapshot continuation. Texture uploads and the
ignition constructor are intercepted in that oracle; GPU drawing is not tested
by these comparisons. Patches are loaded from the active event bundle and
applied in each model's canonical atlas coordinates.

JP story commands, captions, portraits, pictures and XA cues are loaded from the
EVT header and `EVENT.BIN` `800d1c78`, `800d42b4`, `800d6570`, `800d6908` and
`800d6984`. The resource check decodes all 1,339 captions and opens actual XA
sectors for all 141 reachable events. Portrait commands may address empty slots
in retail scripts (events 44 and 102); those are valid, bounded references.
The internal `render-t2-jp` tool can inspect event camera, cast, expressions and
weapons. Root translation replaces the first joint's bind offset, as in
`800d3554`; camera construction follows `800d2c7c`. Private scene captures were
visually checked for the training introduction and event 4. This capture does
not yet constitute a complete cutscene player or campaign integration.

JP story presentation timers follow `800d12cc`, `800d42b4`, `800d4c20` and
`800d52b4`: fade/tint order, portrait holds, picture transitions, caption timing,
camera roll and weather switches. `TENCHU2_STORY_OVERLAYS_ORACLE` compares 15,508
original-instruction updates from six events, including draw skips and snapshot
continuation. GPU calls and particle constructors are intercepted; the picture
countdown from the outer loop is modeled separately. Event inspection now draws
the original picture/name-card assets, letterboxing and Japanese captions. All
1,339 captions are covered by the bundled outline font. A GPU regression checks
standalone picture materials and background dimming with and without HD artwork.
Timed 3D effects, distortion, sound and ordinary campaign playback remain pending.

The native JP preview now shares its story state and renderer between live
playback and still captures. Meshes persist across frames; facial patches update
only overlapping materials, with distinct bindings for each actor/region.
Unchanged replacement-art pixels are retained. Disc-backed checks restore camera,
captions, expressions and actual facial atlas contents in events 201, 4 and 111,
including subsequent draw skips. Complete XA cues decode for these scenes.
A GPU comparison checks streamed versus freshly prepared frames for events 201
and 4. An ordinary live event-4 session displayed the cast and Japanese dialogue;
captured audio became silent while paused and resumed afterward. This does not
establish full story parity: timed 3D effects, distortion, weather and campaign
handoffs remain unfinished, and the normal launcher still uses the Gaisen sandbox.

Native JP story scenery follows `EVENT.BIN` `800d1150` calling `GAME.EXE`
`80048e5c`, which sets `8008eb7a = 1` before `8004ce78` chooses the object layout
and archive. Loading the gameplay variant here left a static closed hatch over
the scripted `ANA` model in training events 2021/2031. The event variant removes
that duplicate. Disc-backed checks cover both opening tracks with and without
draw skips, and all reachable story casts now load their actual stage scenery.
Original-settings before/after captures of both training scenes are retained
outside Git under `private/two-releases-20261110/trapdoor-*.png`.

Optional native JP HD text consumes the existing source HUD primitives and menu
values through the shared `fonts` and `frontend::raster::Canvas` presentation.
It replaces numeric glyphs and their duplicate bitmap shadows, preserves source
positions, scales and colors, and applies the mission transition fade after the
scene. Equipment/results use the same outline font; introductory text reuses the
Gaisen `frontend::calligraphy` filter per disc column, with original scrolling,
intensity and fade. No simulation state or RNG is changed. GPU checks compare
world pixels, post-processing/fades, paused toggles and exact Original restoration;
captures are private under `private/two-releases-20261110/hd-text/`. Existing
Modern presets and the briefing-lettering demo pair expose the shared feature;
native demo sequencing remains separate pending work. Authored title/rank images
stay on the original artwork path.

Native JP campaign carry-over and navigation follow `GAME.EXE` functions
`80062310` (dispatch, story skip, failure and retry), `800646bc` (area-entry
resets), `80064a34` (health, weapon/poison state, inventory, breath and elapsed-time
transfer) and `8006343c` (results). Local instruction checks cover 483 routes,
336 area entries and 600 exits, including signed time arithmetic and byte
narrowing. Area-entry graphics/CD helpers are stubbed; the 16-byte summary reset
is executed at the original call site. A disc-backed native test carries state
through Rikimaru's first mission, event 4, its boss area, results and retry; it
also checks snapshot continuation and prevents duplicate rewards. This verifies
the state handoff, not a completed ordinary campaign or the equipment screen.

Live JP campaign dispatch now shares that carry-over through gameplay, story,
results and retry. Story exits follow the actual `EVENT.BIN` outer loop at
`800d12cc`, including its inclusive final frame, held-frame camera/face updates,
skip modes, letterbox withdrawal and area-dependent results fade. An instruction
oracle executes the outer loop and original presentation function `800d4c20`,
with GPU/CD/camera/face helpers intercepted: 576 displayed states across 48
natural/skip/fade/next-kind combinations agree. Native integration tests cover
mission-to-boss carry, boss victory/failure, results, next-area reset and retry.
Live windows were checked for story-to-gameplay and results/retry presentation.
Introductions, movies, original HUD/equipment/results artwork and the normal
launcher are not connected yet. A thrown taunt prop was observed as an unhandled
event; this check does not establish complete campaign or combat parity.

JP narrated introductions follow `GAME.EXE` `80062b90`, its image resources and
XA cue table at `800812e4`. The chapter sheet crops/pivots, 60 Hz title fade,
15 Hz narration, staggered right-to-left text columns and input/fade transitions
are kept separate from gameplay updates. `TENCHU2_INTRO_ORACLE` compares 36,516
draw states from 49 original-instruction traces, with snapshot continuation.
Resource/GPU/CD helpers are intercepted; the original 32-byte column reset is
performed at its memset call, and XA completion is supplied as an input. The
disc-backed check loads all seven chapter resources and six narration clips.

Movies use `8006320c` and its final-frame table at `80085ba0`, through the existing
portable STR/MDEC and XA decoders. All ten referenced movies load with matching
15 fps duration/audio and valid initial frames. A native flow check decodes
movie 1 through its original end cutoff, enters results, and checks the skip
route; another carries results through a complete narrated introduction into
the following story. Live artwork/scrolling text and movie-to-results playback
were visually checked; a dedicated audio capture verified the movie output.
This does not verify every movie frame against hardware or complete the native
HUD, equipment/results artwork, story effects or regular launcher integration.

The main launcher now selects this same native JP runtime for Japanese discs,
sharing the main window, input bindings, touch overlay and audio output. It does
not translate JP guards into Gaisen actors. An integration check exercises JP
Hard difficulty, input, menu suspension, returning to F6 and explicit Gaisen
sandbox fallback without advancing or saving Gaisen's campaign. Ordinary native
walking, visible/shallow water and launcher/settings transitions were checked
through the main window; deep swimming remains covered by the source-map session
check. Original HUD/equipment/results presentation, some story effects, modern
lighting and persistent JP progress remain separate integration work.

Native JP HUD state and submissions follow `GAME.EXE` `80061ad0`, `80061bd8`,
`800620dc`, `80062264`, `800515b0`, `8005176c`, `800517c8`, `800518cc`,
`80051bb0` and `80051c4c`. `80052084` and `8003a44c` identify the item/effect
archive images; `80043154` supplies sprite pivots, scales and blend attributes.
These cover player/enemy health, poison/low-health colours, breath, Ki, the
five-item carousel and four pickup notices. Inventory quantities are unsigned
loads in the executable, despite the decompiler's `char` expression. Enemy-bar
requests do not refresh an existing timer; boss bars persist. HUD updates share
the source item phase, survive snapshots and do not depend on display cadence.

`source_hud` compares 4,260 synthetic updates against the original instructions,
including the ready/unready aiming-reticle branches at `80052f68`/`80052f8c`
and `8004311c`. Only sprite/rectangle submission calls are intercepted; the
original number, selection, registration, queue and update routines execute.
Assertions include submission order, image, position, colour, crop width,
scale/rotation, timers, inventory selection and snapshot continuation. Test
inputs/outputs remain private. Native sprites use the source VRAM and palette
masks, with complete mission fades after the HUD and post-processing. Ordinary
item selection, aiming, shuriken release/retrieval and Ki display were inspected
in the native window. This does not establish complete campaign parity.

JP status clouds follow `GAME.EXE` `8005cf1c` / `8005d070`, with the trap
constructor `8005ce94`. The special move at `80028704` transforms the first
weapon attachment at clip `0x121` frame 20, then creates the cloud owned by that
actor. It emits dispersing smoke through the already ported `80046630`, expands
its contact volume on updates 33–64, and expires on update 81. Contact flags
select the original status reaction, not an approximation using grenade damage.
The private cloud oracle executes the original constructor and updater, with
allocation/list/collision registration and particle submission intercepted.
The source comparison checks 1,944 updates including alternate hit flags and
snapshot continuation. Native world checks exercise special-move creation,
particle emission and delayed status contact. Surface kinds 14/15 use smoke,
not flame; trap clouds have no actor owner. The source surface/trigger oracle
was regenerated with the corrected event name. Other projectile trap handlers
remain integration work; this change does not claim those are complete.

JP floor traps 10/11 create the retracting spear (`yari.mdl`, item24), not the
poison blowgun dart. Its constructor/updater follow `8005caf0` / `8005cd40`:
five forward updates, hold, reversal on update35, four retracting updates and
removal on update40. It uses the source flight/terrain routine, hit flags0x5016,
body-contact sound50 and collider removal. A private original-instruction oracle
checks 300 launches/updates with map terrain and body/non-body contacts; no
undefined terrain reads were excluded. Geometry submission is intercepted, while
constructor, updater, SDK vector operations and terrain lookup execute.

Floor traps12/13 use the already checked arrow constructor (`8005c304`) and
projectile update path. The surface caller `8005e1b8` writes three vector words
but leaves `VECTOR.pad` (the constructor's aim-distance adjustment) uninitialised
at SP+0x1c. Native traps use direct aim (zero adjustment) instead of inventing
PS1 stack contents. Exact parity for that undefined field remains unverified;
source actor-fired arrows retain their defined distance/RNG behavior. Connected
world checks cover all four trap types, triggering once and damaging the player.

The second Tenchu 2 artwork pack adds 892 generated paintings identified by a
native JP resource audit: all base maps and props, stumps, sequence variants,
character rigs/costumes, registry weapons and item models. The resulting 4,487
recipes retain the previous Europe paintings and cover all 3,816 unique JP
mission texture identities in the audit. The manifest/provenance record every
new atlas/prompt hash, crop cell, source usage and shipped image hash. Original
sheets remain private references; only generated RGB is distributed, with source
alpha reconstructed from the user's disc. This count excludes story-exclusive
artwork and menu sprites.

Disc-backed pack checks load every audited resource through the actual Rust
recipe path, require four-times dimensions and compare every cutout alpha pixel
to the original nearest-neighbour mask. Both Europe and Japan checks pass.
Private original/replacement captures cover areas 0/1, Ayame's start, all three
heroes, Boron and Tatsumaru's alternate/masked costume; these are selected visual
checks, not an assertion that every texture join has been individually reviewed.
The native GPU regression also freezes the world and points the camera at actual
scrolling water geometry, checks that consecutive phases differ, and that both
source textures return to identical pixels after their full cycle. It passes
with original textures and with the compressed v2 pack loaded through Rust.
The area 0 starting ponds are not those scrolling waterfall materials.

Native JP progress persistence is a port-owned, versioned JSON container around
these source-derived records and supplies. Normal F6 launches load it before
area setup and save once on entry to results. It is independent of Gaisen's save
and the standalone developer preview. Filesystem access and atomic replacement
remain in the platform layer; no host path enters the serialized core state.
Tests cover corruption/version rejection, the on-disk round trip, actual native
results through restart, and main-launcher isolation from Gaisen progress.

JP results presentation follows `GAME.EXE` `8006343c` and `800643c0`: disc
`result.tim`, `rsltnum.tim` and `rank.tim`, palette-15 adjustment followed by
`80017600` blending normalization, source centering/8-pixel numeral spacing,
signed score fields and seven rank rows. The backdrop uses the brightest RGB
channel halved, as in the original framebuffer conversion; widescreen views are
cropped to the results screen's 4:3 area. It is captured once at the transition,
not read back each gameplay frame. Movie frames share their last decoded image.
Controller confirmation follows the printed Circle/Start/Cross choices, waits
for release, plays sound 2 from `menu/sound/menu.vab` (`80016834`), and retains
the screen for sixty vblanks before advancing/retrying/leaving. Mouse/touch
buttons and Enter are port additions. Exiting returns to the port's launcher;
it does not reproduce a PlayStation executable reload or memory-card UI.
Disc/GPU checks render all seven ranks, negative scores and a frozen scene,
including rebuilding renderer resources while results are visible. Campaign
checks exercise held inputs, each result exit and the confirmation delay, plus
save/restart and story/movie/boss transitions. Review images remain private.

JP collision selection follows `GAME.EXE` `8002d86c`: sequences 179 and 216 use
`map2.mcd`, and 245 uses `map3.mcd`, independently of the scenery variant and
hidden-item flag. Disc checks verify both flag values load the arena's 166, 340
and 159 collision records rather than the surrounding map's thousands of nodes.

Native JP backgrounds follow the stage flags, `80047fbc` texture selection,
`800482f4` model setup and `8004c764` drawing: camera-relative BG2/BG1 skies,
map-specific yaw, the BG1 vertical offset and half-rate drift, followed by the
world-positioned BGW distant landscape. BGW vertices use the 1024 scale from
`800188b8`; the name does not identify a water mesh. Drift is presentation time
at nominal logic cadence, not an attempt to reproduce PS1 rendering stalls.
The shared GPU renderer places these layers behind the playable scene. No
background images are stored in the source tree.

T2 `80017600` uploads image pixels before the CLUT, then normalizes palettes
without an explicit mixed STP mask. The distinction matters for overlapping
background palettes (map0), palettes crossing the VRAM edge (maps3/12), and a
map2 sky TIM whose final block size understates its rectangle. The loader keeps
actual buffer bounds checks and follows the rectangle extent used by
`GsGetTimInfo`/`LoadImage`. Original colors remain available to HD identities.
Default actor primitives follow page blend bits0x60 (`80018e6c`); bit0x8000
selects a drawing path and does not itself make a face semitransparent.
Parser regressions cover these cases. Disc checks load all JP/EU base-area
backgrounds and five JP evening variants; GPU captures check background coverage
and foreground depth, and the original/HD water-scroll regression still passes.

MDL corner bytes index the active color table rather than directly supplying
grayscale RGB. `80017e38` initializes that table from the first 256 RGB pixels
at `mapfog.tim+20`, falling back to grayscale only without that file;
`80018e6c` uses it when submitting faces. Native mission/story models resolve
those indices before mesh refinement, without changing texture identities or
simulation. A private controller-only BizHawk training capture supplies the
runtime table for a regression checking all 5,750 character corners in that
scene. The capture also confirms shallow pond entry and foot splashes. A native
controller-only walk enters the same pond with water flags and ripples; this
is an interaction check, not a claim of a synchronized full replay.

Scenery uses different primitive rules in `80018e6c`: terrain modes2/3 and
prop modes1/3 (`8004c764`, `8004fb80`, `80050db8`) draw opaque materials.
Mode2's distant subtractive fog mask is a rendering technique, not material
transparency; the port uses its own fog. Background modes4/5 blend triangles
according to page0x60, but draw quads opaque. Decoding preserves those choices
and black texture cutouts, independently of STP palette normalization. A GPU
regression removes the particle pass from sequence119 and verifies that the
night terrain remains visible; source and HD scrolling water are also checked.

A controller-only native JP sequence9 integration check starts at the mission
spawn, approaches the first guard using turn/walk inputs and attacks periodically.
The guard pursues and damages the player; the target dies at tick1090 with the
player at83HP. Thirty-four target voice cues are mixed through the actual JP
VAB bank with nonzero output. No actor state is injected. This exercises ordinary
session combat/audio, not a synchronized emulator replay. Weapon clashes already
create their source flash and opponent recoil in the core; they no longer leak
through as a falsely reported unconnected host event.

JP equipment selection follows `datamng.bin` `800d0c90`, its grid at `800d8c04`,
Shift-JIS descriptions at `800d8bac`, and input sequences at `800d8d34/800d8d58`.
Resources remain disc-backed (`game/image/items.arc`, the item icons and effect
numerals). Owned slots/stock replace the original stack/global arrays; original
six-slot, 12/24-count, per-item limits, input edges, fades, stock cheats and
confirmation/cancellation rules are preserved. Maps0/1 bypass the menu with their
source training loadouts. The armor selection is returned separately from items.
An ignored regression compares 88 original-instruction traces (26,100 updates),
including every selectable item, both capacities, held/mixed inputs, locked/empty
stock, removal/compaction, cancellation, cheats and resulting inventories. It also
checks portable serialization/continuation. Oracle inputs initialize the original
uninitialized previous-input register and history to zero; no shipped BIOS or
captured RAM is required. The UI uses the bundled outline font for descriptions
in place of the source BIOS glyph lookup.

Equipment is now a campaign phase before a fresh non-training mission. It runs
at the original menu's nominal 60 vblanks while gameplay remains 30 logic ticks;
explicit developer loadouts bypass it. The original images, rotating rings,
item-name sheet, quantities and descriptions are rendered in their source layout.
Quantity spacing/shadows follow `800620dc`; grid quantities use foreground OT1
while icons/rings use OT2. Mouse/touch selection and buttons are additions.
Menu sounds use the hero/area VAB already selected by `80064a34`, without stage
music. Armor follows that caller's model names and skill5 override, preserving
the weapon assignment and enabling the existing source damage rule. Integration
checks cover fixed training loadouts, picking/removing items, audible menu cues,
stock/cancellation, boss-area carry and four armored-costume variants. The normal
F6 launcher check confirms entry through equipment and isolation from Gaisen
progress. Live native-window selection/confirmation and JP gameplay were reviewed.

JP mission selection follows `MENU.EXE` `8010ff30`, names at `80130800`,
descriptions at `80130cb0`, sprite layout at `80130e54` and preview motion
registrations at `80130f14`. The supported MENU.EXE is SHA-256 verified before
reading those tables. Assets (`stage.arc`, `dai.tim`, `demo.mot`, actor rigs and
music cue1) come from the user's disc. The scalar state preserves scrolling,
held-input edges, 16-vblank hero turns, fades, retail locks and unlock codes.
An ignored regression compares 42 original-instruction traces / 25,348 updates,
including locked and unlocked progress, both cheats and snapshot continuation.
The original uninitialized input/history slots are initialized to zero for the
oracle and port. Instruction inspection corrects a misleading decompiler store
ordering: both cheats compare after updating history[0]. Menu preview clips can
now use the same native motion sampler without a fabricated actor registry.

The JP selector is connected to the native campaign in F6/F1 and the standalone
`--menu` preview. It runs two source menu updates per nominal gameplay tick,
uses the source menu VAB/music and six preview clips, and sorts the turning panel
between front/back portrait geometry. Portrait projection uses the original root
position and camera; this is not a pixel-identical PS1 framebuffer recreation.
Descriptions use the bundled Japanese outline font. Mouse/touch/Enter are
additions. All 29 missions are available without modifying saved ranks, stocks
or unlock flags.
Disc integration checks enter each hero's opening story, reach equipment, preserve
supplies and cancel back to selection; the main launcher check covers returning
to Gaisen without changing its progress.

Selector clipping correction (#108): JP `MENU.EXE` stores at `8011029c` and
`801102a8` write model offsets `+0x1c` / `+0x20`, which are root **X=1200** and
**Y=500**, not Y/Z. The model begins with a pointer, followed by a `GsCOORDINATE2`
at `+4`; its flag precedes `MATRIX`, whose translation starts after 20 bytes.
Read-only verification used decomp `include/psxsdk/libgs.h` / `libgte.h`, original
constructor `801061d8` and pose stores `801091b8`. The camera is at Z=-5000;
the projection distance is 300 (`80105190`), with the 320×240 screen center.
The old fitted projection used a root at (0,1200,5500), placing limbs behind the
unchanged backdrop at OT315. Restoring (1200,500,5000) in view coordinates and
the screen center fixes the clipping without changing rigs, motions, blend
timing or the backdrop's source ordering depth. All three idle sequences compare
against unobstructed portrait composition; before/after GPU captures also cover
hero turns. No original assets or private decompiler output are committed.

JP pre-training narration follows MENU.EXE `80110dac`, its cue0x75 at the
`8012f3d8` table, and `katari.tim` / `kmozi01.tim` / `kmozi02.tim`. The selector's
original condition is hero != Tatsumaru and that hero's training record time is
59999; starting another mission does not bypass it. Source input edges, 15 Hz
updates, 20 columns, entry fade and delayed exit fade are retained. A private
original-instruction oracle stubs only input/audio status and drawing helpers;
33 traces / 14,984 draws compare all columns, brightness and fades, including
held inputs and early audio completion. The ignored Rust check also restores
snapshots. Native campaign coverage verifies narration audio, skip and arrival
at the selected sequence without consuming its opening story. The on-screen
skip request is retained until the next 15 Hz update.

Native JP distance shading follows GAME.EXE `80018e6c` modes1/3: subtract
camera-depth units beyond `(stage_distance >> 4) - 256` from the MDL shade
index, then look up the stage RGB palette. `80018688` / `80018b34` reject
polygons whose vertices are all beyond the stage limit. MDL indices now survive
asset loading; the Gaisen sandbox resolves them to RGB at its conversion boundary.
Native rendering clears the Gaisen fog flag and resolves palette colors after
posing. Original sky/landscape shading remains independent of distance. Disabling
fog bypasses the distance reduction and far rejection. GPU checks cover the
training opening, backgrounds, opaque night geometry, animated facial materials
and original/HD water. Triangle subdivision and interpolation use the PC renderer;
the mode2 subtractive ordering-table fog overlay is not reproduced pixel-for-pixel.

The optional native F1 fog tint/haze adapter retains that source palette
subtraction and far rejection. It adds the selected atmosphere after shading,
using the same stage-depth interval (`limit - 4096` through `limit` in world
units). A baked-fog vertex tag prevents the shared renderer from applying a
second distance reduction; native world sprites use the normal fog path.
Forward and deferred lighting preserve that tag. This is a presentation option,
not a change to the source fog algorithm, simulation or Original preset.
Native F9/F1 capture redraws the same ContentDrawing and egui overlay through
the existing PNG readback, without stepping the world. No source code or assets
are imported for these adapters.

Native F1 actor movement/removal reuses the scalar teleport terrain probe,
native idle/pose and rig-collision methods, and activation's existing explicit
hidden-actor set. A move resets the actor's transient AI state and patrol home;
removal keeps its vector index and authored slot, hides collision/rendering,
and clears pending hit/target references without awarding kills. Mission targets
and living kill-quota participants are protected. Imported stages reuse Gaisen's
existing script/story protection through the director's binding, rather than
interpreting native actor kinds as original script identities. These are optional
debug edits and are not source gameplay algorithms. The read-only viewer's
authored placement/model lookup and TAS actor position/collision routing were
reviewed; no code, architecture or game assets are imported for these edits.

### Cross-game hero movesets

The optional Gaisen moveset adapter reads each installed T2 edition's hero
registrations, motion bundles, weapon attachments and atktbl.dat through the
existing verified tenchu_assets::tenchu2 parsers. Bone order uses the same
BONES mapping as the earlier Tatsumaru import and model gallery. Action mapping,
combo edges, temporary grips and selective recovery turns follow the native JP
controllers in tenchu-core/src/tenchu2/control (standing, crouch, wall, jump,
sequence and attack). Both editions store authored 30 Hz motion/attack data.
Gaisen uses that directly, as in the existing Tatsumaru importer, without PAL's
25 Hz load-time retiming. This adds no EU-native AI. Imported clip IDs are isolated
by edition and hero, and full signed source movement speeds are preserved.
Source Gaisen speeds still decode signed bytes unchanged.

This is an explicit cross-game option: Gaisen still supplies its input controller,
collision, damage and voices. Paired kills and item/ledge/grapple
scripts retain host motions. Imported attacks carry their own contact shapes,
combo targets and recovery rule; original attacks use the untouched host rules.
The attack table is selected on entering the imported action, before blend frames
can accidentally consult the previous attack's combo window. No disc data or
animation exports are compiled into the port. Disc-backed tests exercise contacts,
actual hits, full forward combos, heading recovery, mid-attack save/rewind restore,
movement overrides and weapon restoration on both Gaisen heroes; optional GPU
captures verify imported bodies/costumes with their own animations.

### Cross-game melee and native JP model overrides

The Circle stance preference follows the applied moveset's game, independently
of its displayed body. T2 guard/step actions `0x110..0x114` map to an optional
Gaisen stance and its four chase dashes, retaining the selected source clips and
speeds. Held-direction priority, step repetition, forward/back jump and armed
step-attack transitions follow the already verified native `control/standing.rs`
branches. Gaisen retains its own collision, damage and effect machinery; this
control option does not convert a T1 mission into a native T2 world. Missing guard
poses use the selected actor's standing pose, and the existing optional T1 R1
controls retain their press-to-dash behavior. Native T2 applies the Circle/R1
preference before camera-relative navigation and the source pad history; menu
buttons remain unchanged. The idle-taunt preference must not suppress a manually
requested T2 `0x110` guard action.

The same disc-parsed action map now includes compatible T2 guard/boss melee
registrations. Missing optional clips, projectile-only attacks, contacts on
unmapped extra bones and attacks exceeding the two-contact Gaisen adapter are
excluded rather than substituted with ineffective animations. Imported IDs are
isolated by edition and actor, outside the separate Tatsumaru unarmed import
range; hero IDs remain unchanged. Costume aliases share
their source actor. Both editions retain authored 30 Hz motion/attack data.

The native JP override adapts the existing Gaisen model library and scalar
game/moveset implementation, using the verified T2 BONES mapping in reverse.
It remaps geometry skin joints, motion tracks, weapon attachments, contact
spheres and registration/combination IDs, retaining the host protagonist's
identity and collision body. Gaisen's actor/combat controller carries its root
pose between combo strikes and commits yaw on recovery; T2's sequence/attack
controller applies selective per-strike recovery. The adapter preserves that
distinction. Synthetic definitions and clips use reserved negative IDs, outside
the native source's clip-specific event dispatch. The default path is unchanged.

This remains a player override, not a cross-game AI replacement: source scripts,
items and voices remain host behavior. Paired kills remain host behavior unless
the separate T1-only paired import above is enabled. Native T2 projectile/extra
boss-script adapters remain separate work. Both runtimes now carry imported T2
weapon geometry and its VRAM through the same moveset adapter. Each edition's
weapon registry specifies bones, contact eligibility, draw rules and the three
visible/two stowed slots. Gaisen's original four slots retain their meaning; an
extra accessory slot holds T2's permanent sheath. Weapon models are single rigid
parts on the supported discs; the importer rejects articulated data rather than
silently flattening it. Source-qualified resource identities keep EU/JP textures
separate, while the original HD-pack IDs stay usable. No executable, motion,
texture, mesh or audio data is added to the source
tree. Swaps reuse scene joints and weapon slots and do not consume gameplay RNG.


### Cross-game character audio

The moveset library reads Gaisen character programs using the existing VAB loader
and stage appearance tables. T2 actor programs follow native JP `8001ec68` /
`8001ecb4`: program 4 for the selected hero, then programs 5+ for the map's cast.
Both editions supply their own `R_E_*.vab`, `A_E_*.vab` and `T_E_*.vab` banks.
Only the selected program and its referenced decoded samples are retained; all
sample/pitch/envelope/volume data still comes from the user's disc.

Character-local cue translation uses Gaisen's `src/main.exe/sound.h`, `SEMNG.C`
and attack/damage/AI call sites in the read-only `tenchu-decomp` reference, and
the already verified JP `control/attack`, `control/damage`, `control/special`
and `ai/perception` implementations. T1 attack voices 9/10 become T2 10/11;
T2 hurt/death 13/14/15 become Gaisen hurt/heavy variants, rather than interpreting
those numbers as Gaisen alert barks. The presentation adapter leaves source
simulation event timing, audio allocation and RNG calls intact; it does not claim
that every imported motion has acquired its original game's event script.
Global world effects remain host-owned; paired-kill event scheduling is also
host-owned unless the separate T1-only paired import above is enabled.

### Cross-game draw/sheath transitions (2026-11-10)

The shared action map now includes T2 actions `0x700`/`0x701`. Imported clips
retain the disc registry's weapon event frames, using authored 30 Hz timing for
both JP and EU clips in Gaisen (before PAL's load-time 25 Hz patch). Source
`control/special.rs` supplies weapon-state gating, sound eligibility and the
loop-completion transition, including zero-duration unarmed motions. Original
Gaisen transitions keep `src/main.exe/MOTION.C`'s half-duration event. The
optional sheathing fallback yields to selected source registrations and is
restored when the moveset is removed. Native JP imports preserve those event
frames through their remapped clip IDs. No source assets are checked in.

## Native T2 recorded gameplay and ambient ripples (2026-11-11)

The existing hash-pinned Nymashock CPU observer and TNRUN002 reader now support
Japanese `GAME.EXE` boundaries: actor loading `80064d3c`, mapped input `80065314`,
ambient audio `80066008`, camera `80060ad0`, actor update `8001c8f0`, scenery
`8004c764`, effects `8003b134`, display `80017280` and its decision at `800173b8`,
activation `8001e318` and collision `8002e9e8`. The original SDK epoch is
`800cee68`; clock/RNG are `8008eaa4`/`800d05e0`. The checker initializes once and
uses the observed display decision and activation budget as reference inputs.
Native interactive play keeps one nominal tick and its existing fixed budget.

The common ambient-water branch in `8003ae78` samples one probability per update;
`80047208` chooses the player/camera-relative position, performs the original
Base floor query and emits `80044f98` ripples on water. The new scalar helper
reuses the existing ripple implementation. A 4,600-case original-instruction
oracle over 23 authored MCD maps matches RNG, terrain cursor and all 1,071 emitted
positions/speeds. This increment does not implement the map-specific weather
branches of `8003ae78`.

Recorded gameplay also identified two field/order mistakes in actor activation:
`8001e318` sets the short patrol wait at actor+0xda, rather than the byte turning
counter at +0x98; resetting the source position also changes the aliased root
translation. The actor loader assigns layout yaw after constructing its root
matrix, which retains identity rotation until the first actor update. Native
owned state now preserves that order, including the initial collision centre
when a dormant actor wakes. The prior activation-oracle adapter's misnamed
"turn" field referred to +0xda and is now mapped to the correct native wait.

Local evidence is under `private/two-releases-20261110/t2-recorded`: original
controller receipts, independent full-RAM checkpoint hashes, phase captures,
first-divergence logs, source-instruction ripple oracle and native comparisons.
The bounded training recording covers idle activation, turns and walking; it is
not evidence for complete missions or all native AI/effect/item state. Source
assets and captured RAM remain outside Git. Sibling repositories are unchanged.

Imported fatal-floor/long-fall handoffs preserve native physics and camera 19.
T2 can leave the current actor motion/state intact after setting health to zero;
the original Gaisen `game::events` gate instead waits for its Dead state and
motion completion. The imported director now maps this terminal camera/health
combination into that gate and retains the source Fall camera's death-wait path.
Only the cinematic adapter changes; native actor health, state, animation and
collision are not rewritten. Disc-backed floor surveys and direct fall fixtures
are recorded under `private/two-releases-20261110/t1-*handoff*.log`.

The optional F1 force-kill command reuses Gaisen's `MOTION.C` death motions,
`RecordPlayerKill` classification and existing scalar corpse controller; the
read-only reference is `~/programming/tenchu-decomp/src/main.exe/MOTION.C`.
The TAS damage implementation and viewer's authored-actor/motion lookup were
reviewed read-only; no architecture or code was imported from them. Native T2
uses the existing source-backed `control::damage` death selection (including
the random `0xb01..0xb05` fallback), `world::controls::credit` and
`control::death` update. Kind `0x75` and swimming deaths retain their dedicated clips.
Force kill is explicitly an experiment: it bypasses damage, invulnerability and
resurrection, without inventing an attack contact or deleting the actor. Normal
gameplay paths are unchanged. Direct fixture evidence is kept under
`private/two-releases-20261110/kill-*.log`; this is not an ordinary-play recording.

Native F1 placement reuses the existing JP actor constructor (`8001b5ac`),
layout initialization (`80064d3c`), rig/weapon binding, packed AI assignment
(`8002fb20`) and native inventory generator. The source initialization order
is shared with ordinary loading; no source actor arithmetic was replaced.
The optional editor chooses a registered actor's authored AI assignment, replacing
a patrol with LookAround because no route was placed. Unused definitions use the
existing stationary, civilian or guard programs. Added actors have no authored
script slot, cannot replace mission target bindings, and increase all-enemy
quotas when their deaths can contribute. Scene-only variants retain source health.

Resource loading shares the imported-stage cast loader. Missing JP horse/hawk/
crow clips remain unsupported rather than borrowing PAL assets. Out-of-stage
voices use the existing single-program VAB reader and source cue numbers;
independent per-kind bark timers retain the source 30-tick suppression without
using another stage actor's bank or changing ordinary sound allocation. Actors
without a registered voice program do not borrow the player's voice. No retail
assets or decoded samples are committed. Read-only references reviewed include
Gaisen `HUMAN.C::CreateHumanoid`, the research simulator's dog item initialization,
and `tenchu-viewer/src/actors.rs` model/motion loading. Their architectures were
not imported. Direct placement/AI/death, audio, campaign-binding and GPU evidence
is under `private/two-releases-20261110/spawn-*`; ordinary-play regression uses
the existing recorded T2 input/draw-skip comparison described above.

Cross-game NPC placement keeps that native controller and separates the source
actor kind from a private body definition. T1 bodies reuse the imported-stage
counterpart table and the established Gaisen/T2 joint permutation. Additional
story choices map Roujyu/Hime/Tono to Sekiya/Lady Kei/Matsunoshin. T2 gallery
bodies retain the original MDL skeleton and ARC palettes, including costume and
animal joints omitted by the Gaisen projection. Source VAB banks are shared with
the moveset importer and retained independently of player overrides. Native
registrations, positive clip IDs and weapon resources remain unchanged.

The Gaisen spawn helper's nearest-animal fallback is not used for T2 source
bodies. The resource-only crow selects the native crow, which currently lacks
JP flight clips. S1/S2 are excluded from native actor placement: visual inspection
of their disc meshes shows stone scenery, and their source `APPEAR.C` floating
flag and `CHRANIM.C` cinematic death cue do not justify assigning an animal AI.
An earlier read-only decompilation comment calling them fish was insufficient
evidence; private review captures retain the rejected mapping. ARROW likewise
has no actor controller. These exclusions do not change authored T1 story scenes.
Source references remain read-only; no sibling architecture or assets are copied.

### Native T2 controller vibration (2026-11-11)

JP GAME.EXE `8001fcbc` filters requests to the player and converts signed shorts
to `power = level * 63`, a weak-motor flag for power above 127, the low power byte
for the strong motor, and `duration * 5` input polls. Both multiplications retain
signed-short wrapping. `80016634` replaces both motor bytes and the signed
countdown; `80015d38` decrements positive countdowns once per input poll and clears
the bytes on reaching zero. Initially nonpositive values remain unchanged.
The main loop `80064a34` polls at `800652fc` before game updates, clears the motors
on pause, and requests the detection pulse every 30 updates with radar zero.
The SDK binding at `80015bbc` transfers the two motor bytes to PadSetAct.

`tenchu-core/src/tenchu2/feedback.rs` implements this small scalar state. Native
Session applies actor, attack and scenery cues in source order, then detection.
JP `8001ee58` requests drowning directly through `80016634`, using twice the
missing health before damage and five polls; it does not use the level helper.
JP `8002c394` requests paired-kill and interrupted-kill pulses for the global
player even while updating the victim. These two call paths are corrected at the
native output boundary. Added action labels only select host intensity gains;
they do not change the original events, RNG or simulation. The five shared actions
without original T2 requests stay explicitly unavailable instead of adding pulses.

Both desktop hosts reuse Controls/gilrs and the shared vibration preferences.
Constant weak/strong effects are replaced or stopped from logic observers;
redraws do not decrement their duration. Pause, focus loss, errors, scene exits,
shutdown and frame stepping stop output. Hardware amplitude and latency remain
driver-dependent. The Gaisen envelope stays unchanged: read-only comparison with
`tenchu-decomp/src/main.exe/PADCMD.C::PadProc` confirms that its twice-per-60-Hz
envelope is a different algorithm. The TAS `hang.rs` reference confirms fixed
grip feedback consumes no gameplay RNG; no batched state or sibling code is
imported. The viewer supplies no separate vibration implementation.

A private Unicorn comparison executes the original JP helper/setter/input poll
with only hardware pad discovery stubbed: 1,713 conversion/filter/direct-drowning
cases and 42,825 countdown polls match. Disc-backed fixtures exercise attacks,
paired and interrupted kills, drowning and scenery routing. Transport comparisons
cover different redraw cadences and simulation speeds with identical World/RNG,
pause, manual stepping and scene replacement. Driver scaling and shared F1
editing/reset/navigation are checked independently; these checks do not claim a
physical controller feel comparison. Vibration stays outside graphical presets
and retro/demo comparisons; Modern High/Ultra preserve its separate preferences.

### Imported blocking and sheathed movement corrections (2026-11-11)

The shared action map preserves T2 block reaction `0x916` as Gaisen `MOT_ENGAGE`
(`0x500`). Native hit resolution at JP `800202bc` requests that registration before
accepting a parry; clearing it with the ordinary attack range made imported
movesets take damage. Native fallbacks now retain it and imported reactions do
not acquire attack contacts. Default native input keeps the original Circle
block/dodge and R1 crouch/roll mapping independently of the displayed body or
imported moveset. Explicit optional button swapping remains separate.

T1's optional sheathing fallback now yields to imported sheathed locomotion as
well as idle and draw/sheath registrations. Native imports retain the complete
source weapon event (frame and sound eligibility) from JP `80028704`, avoiding
an attachment-order inference after equipment conversion. Source fist-only
Tatsumaru transitions remain quiet. Disc-backed tests exercise real block
contacts in both runtimes, source locomotion, event timing and audible mixed
PCM for the applicable transitions. Existing read-only Gaisen MOTION.C and the
previously verified native control implementations remain the references; no
sibling code or copyrighted assets were modified or imported.

### Independent equipment/voice and native story appearance (2026-11-11)

Equipment selection reuses Gaisen Actor::setup_weapons/equip and its original
weapon table, plus T2's native registry at JP80081e5c. Its held/stowed/accessory
slots and single/dual swap classes are imported independently of attack support.
Gaisen local attachment offsets are retained, including character width offsets.
The original moveset still owns attack contacts, damage, animation events and
input semantics. Selecting a weapon alone does not enable T2 Circle controls.
Sound cues0..5 follow equipment; vocal cues6..15 use the independently selected
VoiceSet and the existing cross-game cue translation. Shared mission bank storage
preserves resource sharing through Gaisen savestates/rewind. Native weapon-only
changes retain the current root/motion instead of reinitializing the player rig.

The Japanese character module identifies armored Jubei as kind239, model yorojyu,
weapon0x1200. Its nitoA/syotoA blades bind to bones5/11 at slots3/4; nitoC/nitoD
bind to root0 at slots0/2. The separate cinematic name jyubee does not identify
that gameplay definition. Tatsumaru's Suzaku equipment supplies his sword;
ordinary Tatsumaru's fist moveset remains distinct. All geometry and sound banks
are loaded from the user's discs; no assets are included in source control.

The native event module's model-name tables at offsets699c/6b44 identify hero
tracks, including Riki2/3, Rikia2/3, alternate Ayame and Tatsumaru/Suzaku variants.
The appearance adapter uses those names and the campaign hero, leaving other cast
tracks and scenery untouched. It reuses the existing fifteen-joint permutation,
scalar appearance retargeting and attachment relocation after pose interpolation.
Cinematic world-root translation is preserved separately from rest-pose height.
Source facial patching continues on original resources; replacement bodies use
their own texture layouts, so patches for a different face are not applied.
This is a presentation override, not a change to the event script or original
playback/RNG. Custom-folder bodies share the native gameplay skinning adapter.
The read-only sibling research/viewer repositories were consulted for the prior
weapon/appearance work; no additional sibling implementation was imported here.

### Native menu confirmation preference (2026-11-11)

The PC input boundary maps the existing physical controller menu sample into
T2 JP's Circle-confirm convention. It reuses the shared Circle-confirm preference
and focus/release handling; the original MENU.EXE selection and datamng.bin
equipment algorithms above are unchanged. Keyboard face-button bindings and
touch inputs use the same preference, while Enter/Esc retain host actions.
Gameplay and movie/story skip input bypass this menu mapping. The existing
native transport retains menu taps until a logic update and discards them on
pause/scene changes. It does not infer retail draw skips from PC redraw cadence.

Mission selection swaps rows1/2 of its original button sheet. Equipment's first
items.arc image and result.tim embed their legends: the presentation adapter
exchanges only the two 16-pixel-wide icon regions (equipment x7/55,y197,h16;
results x84/195,y204,h20). Originals remain intact and Japanese confirmation
restores them exactly, including while paused. The PC action labels follow the
same preference. This is optional host UI behavior, not a new source-game rule;
no sibling implementation or copyrighted assets were imported.

### Native story weapon atlas (2026-11-11)

EVENT.BIN `800d1150` loads the path at `800d0f78`,
`o:\cdimage\game\weapon\weapon.arc`, through `8001779c` before loading the
event texture groups. The port previously initialized its shared story atlas
empty. It now reuses weapons::textures before those groups, preserving event
overrides and per-character atlases. Attached weapons and standalone weapon
tracks both inherit the corrected base. The existing resource fixture now
checks each source-visible weapon face against the actual scene texture atlas;
the former path failed on event201's ninB. Across 141 distinct reachable events,
the fixture visits 866 model placements and 610 attachments (some events occur
in multiple campaign sequences). No weapon geometry or timing is changed.

### Native story blood commands (2026-11-11)

EVENT.BIN `800d42b4` dispatches effect commands before scripted expressions and
the `800d53c4` automatic facial RNG. `800d12cc` updates particles through
`8003b134` after actor motion on drawn source updates; its explicit skipped
updates dispatch commands without advancing particles. Host render cadence does
not select that source skip branch. Playback now owns the particle state, last
drawing frame, terrain cursor and elapsed update count, including exit draws.

Commands 2/29 reuse GAME.EXE `80042130` (100/20 and 36/6 speed/gravity). Its
16-byte position copy initializes active drops' floor word from the event value.
Command 3 reuses `80041988` after Y-1000, then sets lifetime 3000 and age 60 when
value is 2. Commands 4/25/26/34 use `80041c94`'s four-control weighted point
burst, four RNG calls, narrowing, 30-update lifetime and original packed colors.
Command 25 retains the source's zero-vector fourth burst; 26/34 retain their
green/gray colors instead of being restyled as red blood. The existing scalar
particle and terrain routines remain shared with gameplay. The private original-
instruction fixtures cover dispatch, RNG, active particle fields, surface
contacts and source draw skips, and combined blood/facial ordering in events
5, 11 and 129. Non-blood timed effects, ignition, special effect tracks and warp
remain separate unfinished adapters; this is not full cutscene-effect parity.

Story presentation now uses the shared T2 effect atlas and particle renderer;
the shared contact history and environment accept story sprites without a
gameplay World. This preserves existing blood style, retention, pool and Modern
preset behavior. All scene meshes/portraits keep their independent textures.
No copyrighted assets, captured state or private oracle outputs are committed.


### Imported hero idle, stowed grips and turning (2026-11-11)

Gaisen's original Rikimaru/Ayame definitions register static neutral clip509
for `MOT_NORMAL`, but spawn armed (also reflected by the read-only viewer's
weapon attachment catalog). Treating that registration as a sheathed idle
overrode both the optional Gaisen NINJAB/KUNOITI fallback and native T2's
standing clip. Only those two T1 hero neutral registrations yield to the host
sheathing fallback; source-owned draw, stow and T2 neutral clips still win.
No motion keys were invented or imported from sibling repositories.

The original NINJA/KODATI grip subsets already exclude blade faces. Rendering
registered them under the full weapon's artwork ID, allowing a full HD mesh
to reintroduce the blade. Derived grips now use `weapons/<kind>/grip` identities,
retaining texture identity and metal classification separately from the full
weapon replacement. Full drawn weapons and source collision stay unchanged.

Gaisen moveset selection now copies the selected character's source turn value
unless Keep player movement is requested. The native JP heroes use40 angle
units per update, compared with Gaisen Rikimaru50/Ayame60. For imported T2
sheathed locomotion, forward turning uses half that value, backward turning
uses twice it, and a backward walk without a turn button stays straight, as in
JP `800238a4` / `80023f98`. Gaisen's original backward-walk left-turn glitch
remains in its own controller path. The existing scalar MOTION.C implementations
in the two read-only decompilation repositories and the verified native standing
controller are the references; no sibling files were changed.

Disc-backed regression fixtures compare turning against native T2 updates,
exercise both original protagonists and all three imported heroes, retain the
host movement override, and check sheathed poses, source attacks and checkpoint
restoration. A replacement-mesh regression reproduces the hidden-blade failure
and checks both ordinary and weapon-material rendering paths. Visual evidence
is kept outside Git. These fixtures do not represent a full ordinary playthrough.

## Recorded cultist audio comparison (2026-11-12)

The Mission 6 audio regression uses a new controller-only branch from receipt
`278a828df431aadc7e8550823e6cefd87830b9923c17fe7c0e2088167717218e` in the
read-only `ayame-mission-6-full-stock-20261029/final` archive. The existing
retail capture runner verifies the original entry RAM; a private observer adds
instruction-entry reads at Gaisen `PlaySE` (`80018b64`) and `SsUtKeyOnV`
(`800707f4`). The additional observer produces identical endpoint RAM.

`tenchu-decomp/src/main.exe/AUDIO.C::PlaySE` explains the modulo-24 channel
selection. No source algorithm was imported or modified. The test checks the
recorded 55 cue/clock/volume/pan events and voice reuse after the cultist's death. Its
expected digest comes from the original instruction observations, not the port.
The source sample, RAM, replay and observer artifacts remain private; see
`docs/validation.md` for coverage and remaining audio boundaries.

An additional read-only observer at `ControlHumanoid` (`80027ae0`), `Sound`
(`8004ff10`) and `SoundEx` (`8004fc70`) establishes the clock-38 footstep's
emitter and listener coordinates before the speed scroll's later movement.
Both recaptures retain the original inputs and identical endpoint RAM.
`SEMNG.C`, `HUMAN.C`, `MOTION.C` and `ITEM.C::ProcItemShinsoku` explain this
call order. Actor events now retain those coordinates and listener orientation
instead of resolving final actor positions during playback. Source arithmetic,
cue ordering and channel reuse remain unchanged. Save/rewind and explicit
listener overrides are covered by the recorded regression. No sibling repository
was modified or algorithm imported.

## Indexed terrain boundary audit (2026-11-12)

The Mission 4 guard-contact regression comes from the existing BizHawk watch
recording, rooted at receipt
`d2542abfb69f02cb987105fc5293bfedb60c69293834a03bb6fadf5550b8bc79` in the
read-only `ayame-mission-4-full-stock-20261028/final` archive. A private observer
adds instruction-entry reads at `80019cb4`, `80019cd4`, `80019ce0` and `80019e6c`
without changing recorded inputs, RAM or registers. Its final RAM matches the
previous capture; node visits and break decisions also match isolated original
MIPS execution in captured RAM. The last hook precedes the return-value move;
its V0 field is not a captured return value.

`tenchu-decomp/src/main.exe/CONFLICT.C::GetAreaMapLevel`, `LoadAreaMap`,
`VALLOC.C` and `vmemory.h` explain the signed lookup and allocation boundaries.
Read-only `voldump.py` from `tenchu-decomp-glitch-research` and the verified user
volume identify the stray reads in `AYAME.AMD` and `NINKEN.MAD`. The TAS terrain
code also reads relative file offsets; the viewer visualizes terrain nodes.
Neither supplies an independent reproduction of this out-of-bounds behavior.
No algorithm or assets were imported from those repositories.

The bounded lookup treats entries outside the sixteen-short table
as empty and continues the existing row search. It preserves flattened aliases
that stay inside the table. This is an explicit boundary policy, not an attempt
to reproduce original PS1 heap contents. The original-C sight-passage harness
pads those extra entries with the same empty policy and therefore does not claim
original out-of-bounds memory parity. See `docs/validation.md` for exact addresses,
source-data provenance, the recorded consequence and coverage.


The Level Studio showcase reuses `demo::Player`, `video::Export`, the ordinary
Studio authoring/playtest operations and the offline audio mixer. The new catalog
contains authored scenes/captions and disc references only. It does not embed
models, textures, samples, inputs captured from retail, or another input framework.
Staged authoring changes and illustrative playtests do not establish retail parity.

The scalable TRIAL HUD presentation consumes the existing core sprite packets.
`tenchu-decomp/src/trial.exe/DrawTrialMissionTimer.c` and
`DrawTrialEnemyCandles.c` were rechecked for glyph spacing, leading-zero/blink
behavior, survivor counts and the three source RNG-selected candle frames.
No gameplay code or artwork was imported. The clock uses the existing bundled
UI font; the new candle is code-native vector geometry with the source sprite
bounds and frame selection. Original sprites remain the fallback.

Studio custom files reuse the existing portable `visuals::obj` triangulated OBJ
reader, `visuals::pack::decode_png`, model/material renderer and audio mixer.
Original files are immutable, content-addressed map payloads; no path extraction
or source-disc asset copying occurs. Audio decoding uses unmodified Symphonia
0.6.1 (MPL-2.0), pinned in Cargo.lock without SIMD features. Its official
`symphonia/examples/basic-interleaved.rs` documents the decoder API; playback,
queues and resampling use this port's existing scalar mixer. Release dependency
notices include MPL-2.0 and the source archive includes every pinned Symphonia
crate and checksum. No sibling code, game assets or generated recordings were
imported into the repository.

Campaign authoring reuses the existing MissionAssets and T2 Sandbox scene loader,
ACM/MCD readers, scalar collision queries and source model triangulation. The
read-only references `tenchu-decomp/src/main.exe/CONFLICT.C::GetAreaMapLevel`,
`tenchu-viewer/src/collision.rs` and the terrain query in
`tenchu-decomp-glitch-research/tools/tenchu-worker/src/terrain.rs` were rechecked
for height layers, node order, slope directions and subdivision masks. No sibling
code was imported or modified. New authoring-only routines rebuild affected
collision lists and clip source presentation polygons; original gameplay query
arithmetic is unchanged. Projects retain source node identities and authored
placements/edits; retail mesh, texture and audio bytes are not bundled.

## Optional Wang Xiaohai unarmed style (2026-11-16)

Reuses the existing T2 registry, motion collector, weapon-table reader and the
Tatsumaru portable import/sheathing path. User-disc JP SLPS-03040 and EU
SLES-02452 actor `0xe3`, model `syaohai`, weapon `6`: actions
`0x900,901,904,905,906,907,90a,910` map to clips `0x3ce..0x3d5`.
The five-strike front combo uses the existing T2 combat continuation rules;
no crouched/backward attack is invented. Native T2 selects the source clips,
attack rows and contacts without replacing the armed definition or equipment.
T1 reserves IDs `0x6000 + clip`, maps the final strike to `MOT_UNARMED_FINISH`
and retains the source hand/foot geometry through imported attack metadata.

Weapon-table source bones 5/11 are hands (center `0,-100,0`), bone 8 is the
striking foot (center `0,100,-200`), all radius 500. The portable format
`tenchu2-wang-xiaohai-v1` carries these per-strike spheres with the authored
30 Hz tracks, hit/combo windows, speed and idle-root heading. PAL's 25 Hz load
patch is not applied to a 30 Hz T1 import. The original Tatsumaru format and
file remain compatible. Resources are read locally and never shipped.

Reviewed sibling decomp and research `src/main.exe/MOTION.C` attack contact,
combo and root-recovery paths and the viewer's `src/weapons.rs`; the port's
existing scalar adapters remain the implementation. No sibling code/assets
were imported or modified. Validation uses disc imports and the existing
isolated optional-mode combo/contact/save fixtures; it does not establish new
ordinary-play parity. Graphics presets remain independent of gameplay styles;
the existing Onikage demos continue to work without a second disc.


## Complete native T2 unarmed counter presentation (2026-12-02)

The optional stowed-blade renderer continues to use the authored held/stowed
slots and body mounts. Rikimaru's action `0x926`, source clip120, performs a
shoulder throw and final arm lock after its opening strikes. The previous
frame66 cutoff incorrectly treated the later blood event as a sword finish.
Read-only `tenchu-2-decomp/src/game/datamng.bin/actor_motion_players.c` maps
that action to clip120; `stealth_events.c` supplies the same attacker cue14
at frames16/41/66/129, blood at130 and Finish at161. Source-pose inspection from
the owned JP disc confirms the sword points away during the final arm lock.
The blood cue is preserved; it does not select equipment visibility.

The preference now covers the complete original Rikimaru/Ayame counter while
retaining the active source-clip, actor-state and target guards. It changes only
which existing weapon attachments are drawn. Source motions, weapon flags,
contacts, event order, kill timing and RNG are unchanged. The existing setting,
T1 hero demos and off defaults in Original/Modern High/Ultra remain in use.
No new source-game code or assets were imported; the previously reviewed T1
`MOTION.C`, research actor/equipment code and viewer weapon mounts remain the
references for the unchanged T1 adapter. All sibling repositories are read-only.

## Optional native T2 background music (2026-12-02)

Reuses the existing bounded Symphonia importer, local atomic audio preferences,
scalar mixer and native content/transport lifecycle. The original JP cue table,
`Music::step` boss/death scheduler, source channel allocation and tutorial/story
tracks remain unchanged. The mixer adds a separate optional loop behind authored
XA playback; its host presentation clock continues while a source cue has
priority, pauses with the existing music preference and seeks from the restored
30Hz scene tick. It never advances gameplay or estimates original frame costs.

The existing source scheduling references in `tenchu-2-decomp` and read-only T1
`AUDIO.C`/`MOTION.C` remain the references for disc fallback. The research
repository's campaign audio replay tooling and viewer asset readers remain
unchanged; no separate playback/capture framework is introduced. No source-game
code, assets or generated audio were imported. Modern High/Ultra and Original
remain independent of user-owned audio;
the demo catalog keeps its existing disc-backed soundtracks.

## Optional native T2 battle cue replacements (2026-12-03)

The two user-owned battle slots reuse the current bounded importer, version-1
local JSON preferences and portable scalar mixer. Cue identity comes from the
unchanged native source scheduler, whose JP `GAME.EXE` instruction comparison
at `0x80065b6c..0x80065cb4` covers 18,432 objective/target/health/busy cases.
All 24 authored battle rows request cue9 or cue10 (four final battles). The
read-only `tenchu-2-decomp/src/game.exe/mission.c`, `music_tracks.c`, `xa_play.c`
and `xa_update.c` establish the catalogue, interruption and end-sector rules.

Only presentation PCM changes. A short replacement loops inside the decoded
source clip window; a longer replacement stops there. The existing sector/tick
scheduler retains its restart gap and later voice requests. The source clip,
cue/start tick and checkpoint fields remain unchanged; a transient output
command carries the cue identity. Resume and live preference edits select the
current local replacement at the existing elapsed position. Tutorial/story and
other native cues bypass the two slots. No additional source-game code, tables
or assets were imported, and all sibling repositories stayed read-only.

The previously verified T1 `AUDIO.C`/`music.h` in `tenchu-decomp` and research
copies retain their separate channel/cue namespaces; the viewer's disc/model
readers offer no native campaign music replacement logic to reuse. Existing
capture/replay tooling remains authoritative for ordinary-play comparisons.
Source scheduler, full campaign-row, save/resume and generated PCM fixtures are
isolated checks, not a new ordinary-play claim. Original/Modern High/Ultra and
the demo catalog continue to use disc audio unless explicitly configured by the
user; no preset or bundled demo audio changes are needed.

### Selected native death and fall voices (2026-12-03)

The native T2 death stream requests remain the source `kind * 2 + 14/15`
ordinary/fall events, including the already supported selected Japanese hero
mapping. `tenchu-2-decomp` at 74131a72d0223bd2572e8933c1cfdf8ff821918f,
`src/shared/actor_damage.inc`, `src/shared/actor_control_status.inc`,
`src/shared/actor_physics.inc` and the existing
verified world movement/status controls establish their scheduling. The source
also emits character fatal effects during damage, while status/fall paths can
emit only the stream request. NPC death vocals use the owned VAB's character
cue 15; the existing Gaisen translation resolves that to character cue 8.

Gaisen heroes' distinct fatal-fall vocal is **0x49**, confirmed against
`HUMAN.C` and `sound.h` in read-only `tenchu-decomp`
78c1d9725eb5bd7da87b974ab87a3395f36619d8 and research
05b3cf5a0d0f468f94cc44197bf6e79e8c9dd511, and the port's existing
`selected_hero_voice_includes_global_player_vocals` fixture. Cue 0x4c is item use,
not fatal fall. All four Gaisen regional hero packs retain their source program 4
slots. No sibling code was imported; viewer 677cdc1f37710eec17b0479e7714dc3be09f2003
has no additional campaign death-routing implementation to reuse.

Selected VAB vocals are rendered using the existing scalar `Voice` pitch,
gains, interpolation and ADSR at 44100 Hz, with at most half a PCM unit of rounding.
Nonlooping samples retain their natural duration, including NPC cries longer
than the native 90-tick death stream window. Looping banks use that source window;
a 30-second rendering limit rejects extreme optional banks before any platform
usize conversion. Missing, empty or silent cues retain campaign XA. European
heroes have empty VAB 15 slots; their actual XA 14..19 are decoded through the
existing connected-disc/edition and `Clip::load` boundary. Missing or wrong-edition
discs retain the campaign fallback. No audio assets are embedded in the port.

The actual selected clip occupies the existing serialized `Music.clip`; source
cue/start/scheduler fields and checkpoint layout remain unchanged. Preference
changes do not replace a playing death; each fresh death request clears the
previous selection's cached clip, including when its source cue is unchanged.
Save/rewind resumes the saved PCM at the original 30 Hz playhead without requiring
an imported disc again. A same-update player fatal effect is muted only when its
resolved bank and cue exactly match a successfully rendered replacement, after
original source slot allocation, so the old mixer slot is still replaced.
Distinct hurt effects remain audible. Pending/new tutorial narration retains
its existing priority and leaves the fatal effect audible when it wins the
stream handoff. Campaign identity, damage, collision, RNG and update order are
unchanged. No graphical preset or demo changes are appropriate for this repair
of the existing independent voice selector.

Disc-backed isolated checks cover the regional pack pitch/envelope/loop scan,
real poison/fall updates with complete world-state equality, source fatal weapon
contacts, Ayame body/moveset/explicit or Follow voice on the Rikimaru campaign
from all three supported libraries, Japanese and European hero selection,
exact original XA comparison,
same-cue retries, disconnected-disc save continuation, cached serialization,
PCM seek, precise fatal-effect suppression and old-slot eviction. A prepared
weapon contact plus queued tutorial narration is exercised through actual
`Playback::step` and `Update::play_audio`. These are isolated behavior/audio
fixtures, not new ordinary-play evidence; existing capture/replay tools retain
that role. Local before/after WAVs and source/settings metadata stay outside Git.
Imported T2 hero death/fall playback in the T1 host remains a separate routing
boundary: its character cue maps to the empty VAB 15 slot and its global fatal
fall cannot currently select the imported hero's XA. This native correction
does not claim that remaining #156 scope.

### Selected death voices in the Gaisen host (#156)

The T1 host follow-up uses the same source references and owned XA decode path
above. `HUMAN.C` emits global player fatal-fall cue 0x49 and NPC character
heavy-death cue 8; `MOTION.C` emits character cue 8 on fatal weapon damage.
`SEMNG.C`/`AUDIO.C` retain the campaign program and round-robin effect slot.
T2 hero death recordings are XA cues 14..19; their VAB cue 15 is empty. Before
the correction, all eight JP/EU Ayame explicit/Follow ordinary/fall routing
cases failed: ordinary deaths were silent and fatal-fall events used campaign
Rikimaru. Local before/after WAVs retain the precise source/settings metadata.

An unsaved `Sourced.player_death` marker retains the original T1 cue before voice
translation. Only player global 0x49 and dead-player character 8 are marked;
NPC, world, hurt and imported paired-kill sound events keep their previous
routing. The PC boundary resolves selected hero XA from the connected owned
edition, placing it in the existing effect slot with source volume/pan. Both
live output and video export use that same resolver. NPC fall events retain
their authored VAB pitch/envelope/loop behavior through the existing character
8/15 translation; missing, empty or silent selected data restores the campaign
bank and original cue. No source event, allocation, music or gameplay state is
reordered, and no assets are embedded.

Explicit voice identity already lives in saved `moveset.voice_model`. Follow
identity is recovered from the saved importer's reserved `moveset.kind` ranges
(JP hero 0x3000/0x3801/0x4002, EU 0x4800/0x5001/0x5802, NPC ranges 0x6800 and
0x7400) and the owned source registry. A visual body's native actor can differ
from its imported motion donor; the chosen imported character is authoritative.
Campaign character/model identity and every serialized field remain unchanged.
T1 saves clear sound effects as before; subsequent source events resolve the
restored selection. This does not introduce mid-vocal seeking or music-stream
replacement. Active effect clips retain their existing pause and slot-eviction
lifetime.

Disc-backed fixtures cover every selectable JP/EU hero voice alias, explicit
and Follow selection, named Ayame body/moveset on Rikimaru, real fatal weapon
contacts through `Game::step`, saved/cached continuation, original regional T1
vocals, NPC fall events, unavailable/invalid banks, disc disconnect/reconnect,
unmarked event identity, exact 48 kHz live/export PCM and source slot eviction.
These remain isolated source-state/audio checks, not ordinary-play validation.
The routing audit also found a missing authored fall event in T1 terrain
contact. The source correction below closes that separate emission boundary.

### Fatal terrain emits its authored voice

The read-only `tenchu-decomp` `src/main.exe/HUMAN.C` death-floor branch
(lines 455–476, revision `78c1d9725eb5bd7da87b974ab87a3395f36619d8`)
plays player `SE_FATAL_FALL` (0x49) or NPC `CHAR_VOICE_HURT_HEAVY` (8)
before changing camera mode and life. The port already reproduced the fatal
terrain/height/float/life gates but omitted the voice. Terrain contact now
returns that source event, capturing its position and listener before the
changes, and the game queues it before body contact and actor control.
The existing invulnerability option and all terrain arithmetic remain intact.

An isolated ACM fixture fails on the prior implementation (zero events) and
passes with one player event, selected JP Ayame fall PCM and no repeat on the
next update. After clearing audio events, the complete resulting checkpoint is
byte-identical to the baseline. Player/NPC fixtures cover height24999/25000/25001,
grounded/dead/invulnerable/floating actors and the pre-fall direction-camera
listener. Other source death paths in damage, drowning and death actions retain
their existing raw8 cue; the selected routing handles these when health is zero.
Together with the native death fixtures and T1 lethal-contact/restore checks,
this completes the demonstrated selected-Ayame death-voice scope of #156. It
does not claim ordinary-play or complete-game parity. No sibling files or game
assets were imported or modified.

## Imported-stage actor refresh (2026-12-03)

The native T2/T1-stage presentation now reuses its prepared native scenery and
original cinematic stage while replacing both sets of actor meshes. It reuses
the existing `native/render/gaisen/{player,cast}.rs` rig/equipment conversions,
ordinary `visuals::models` preparation and material binding. The original
director's `Game` does not receive the selected native moveset or body: its
source geometry identities are checked before reuse, and imported source worlds
retain the full preparation fallback. Temporary cinematic equipment meshes are
replaced as one overlay, retaining no obsolete pointer-keyed copies.
The native actor GPU posing frame is renewed with those meshes so its rest-pose
cache cannot reuse an old source allocation's address for a different body.

The read-only `tenchu-decomp` model constructors and coordinate ownership in
`src/main.exe/model.h` (78c1d9725eb5bd7da87b974ab87a3395f36619d8), the viewer's
MAD/TMD part transforms in `src/mesh.rs` and original trigger units in
`src/scene.rs` (677cdc1f37710eec17b0479e7714dc3be09f2003), and the research
worker's scalar `tools/tenchu-worker/src/terrain.rs` probes
(05b3cf5a0d0f468f94cc44197bf6e79e8c9dd511) were rechecked. None supplies a
PC presentation cache to import. No source-game code, collision policy, AI,
animation, input, RNG, table or asset was changed/imported for this optimization.
The paired director/native-state, full-geometry and authored cinematic-handoff
fixtures remain isolated presentation checks. Original and Modern High/Ultra,
and the existing demo catalog, need no new setting or gameplay change.

## Regional opening and title films (2026-12-03)

The existing English cinematic choice now covers `OP_MOV.STR` and `TITLE.STR`.
Read-only `tenchu-2-decomp` revision
`2e2218f30a5383eb437b344f54d5cdbc52e03974`, `src/menu.exe/title.c`,
provides the Japanese `RunTitleMenu` sequence at `8010fa3c`. Its opening/title
cutoffs are2690/213. Direct instruction inspection of the owned European
`MENU.EXE` (`0fa5e5de3e77aafba47c50fa5d61bd0f6f2327387da3d4fd88f5fd171652f82f`)
finds `RunTitleMenu` at `8010eaac`, opening cutoff2991 at `8010ebb4`, and title
cutoff239 at `8010ecac`. Both regional menus retain the carried-input latch,
opening→title→menu order and whole-film volume handoff. The native host retains
its active Japanese menu controls and title-menu behavior.

Complete encoded frame-head scans verify JP2695/218 and EU2996/242 frames,
respectively. JP frame heads are10 sectors apart, EU9 with the existing one-sector
XA collision displacement. The runtime reuses the existing150-sector/second
movie clock and retains each opened regional disc for the active stream. A
missing/unreadable European movie falls back as a whole at entry. Preference or
connected-disc-list changes apply to subsequent films; they cannot splice the
active source. No new serialized state or asset is added.

Full JP/EU opening and title playback matches every decoded source frame and
exact XA PCM, including preference/disc-list changes, campaign-state stability,
source terminal frames and return to the original title menu. Separate checks
cover held/released skip input, the absence of the gameplay quit chord here,
missing-disc fallback and the existing title→campaign/options/editor transitions.
Captures are private decoded presentation frames, not ordinary-play validation.
Original/Modern High/Ultra and the demo catalog remain independent of language.

### Native training instruction artwork (2026-12-03)

Read-only `tenchu-2-decomp` revision
`958e62f92af31a884e46335ec0e0decefa4c88c5`,
`src/game/datamng.bin/training.c::UpdateMissionTraining` (`800d202c`),
establishes Japanese caption selection, source sprite geometry and update order.
The owned JP `DATAMNG.BIN` caption rows start at offset `8758`; direct European
instruction inspection uses base `800ce598`, row offset `818c`, setup
`800cfd30..800cfe20`, caption copy `800d0238..800d0320`, and draw `800d0808`.
Both regions load `tuto1.tim`, `tuto2r.tim` and `tuto2a.tim` from their game image
volume. The port reads those resources from the user's discs; none are bundled.

Japanese sheets contain 18 main and 7 hero rows of 13 pixels; European sheets
contain 23 main and 9 hero rows of 10 pixels. The hero sheet follows the source
campaign character. Source caption image/line metadata supplies every crop.
The source Y anchors (-80 Japanese, -88 European) both place the sprite at
screen Y=40 in their respective 240/256-pixel viewports. English captions over
the retained Japanese gameplay viewport therefore use -80 with the European
single-row pivot of 5; multiline captions keep that pivot.

The visible instruction is reconstructed from the existing saved spoken lesson
cue, not the next lesson or current XA request. This preserves the old caption
on an advance update and through shuriken reminders. Entry, exit and blank rows
draw no caption. Runtime resources and GPU materials are cached outside saved
state; restoration reloads the original sheets without changing checkpoint
bytes. Explicit English subtitle selection loads the European sheets, falling
back to Japanese when unavailable. Other subtitle choices use Japanese here.
The existing regional texture decoder preserves source transparency.

All 27 regional rows and both heroes are checked against source metadata.
Isolated entry, advance, reminder, exit and save/restore checks preserve lesson
identity and complete saved bytes. Original and Modern High captures compare
Japanese, English, absent-European-disc and unsupported-language choices;
fallback images exactly match Japanese. The existing original-instruction
training oracle and narration restoration fixtures remain gameplay controls.
This is presentation validation, not ordinary-play parity. Modern High/Ultra
and the demo catalog need no new option: language remains independent of presets,
and Original gains its missing authored instructions.

Training narration remains Japanese. European narration has different durations,
target positions and special cue mappings; changing PCM alone would change
lesson deadlines. This caption work does not add English cinematic subtitle text.

## Modern T1 impact-site blood texture (#63, 2026-12-03)

The Modern hit style suppressed `Graphic::Impact(2)`, replacing its authored
texture with five small translucent patches. It now retains that source sprite
with the existing Original HD smoothing, alongside the existing Modern droplets.
Both the source screen-drawing and world-billboard presentation paths use this
choice. Original, Original HD and Off retain their previous behavior. No new
effect, lifetime, RNG call, saved field, damage rule or asset is introduced.

Read-only `tenchu-decomp` revision
`78c1d9725eb5bd7da87b974ab87a3395f36619d8`, `MOTION.C` damage handling and
`EFFECT.C::SetImpact`/`DrawImpact`, identifies the hit sprite, source scale,
rotation and expiry draw. Existing research at
`05b3cf5a0d0f468f94cc44197bf6e79e8c9dd511`,
`tools/tenchu-sim/src/effects.rs`, agrees on those source operations. Viewer
`677cdc1f37710eec17b0479e7714dc3be09f2003`, `src/effects.rs`, independently
maps impact kind 2 to owned image 12 and decodes the same source geometry.
These references were inspected without modification; no architecture was copied.

The reporter's linked comparison video (`PyzbHlcMgsw`) supplied accessible public
storyboard frames for visual review. The older marked screenshot was unavailable
(HTTP404); the full video stream returned HTTP403. The scoped correction reuses
the existing Original HD impact shape identified by the follow-up request.
Matched isolated source-effect captures show the missing texture before and the
restored burst afterward. The complete source lifetime, expiry, unchanged game
serialization, disabled/original styles and continued Modern droplets are
checked. Captures remain outside Git and do not establish ordinary-play parity.

Modern High/Ultra already select Modern hit blood, so they gain the repaired
burst without new preset values. The existing blood comparison demo description
and hit-style tooltip now identify it. Later wound spurts, severed bleeding and
ground stains remain independently selected effects.

### Optional native T2 stealth corpse pools (2026-12-04, #168)

Compared the current scalar `tenchu2/control/death.rs` with the read-only
`tenchu-2-decomp` shared `actor_death.inc` (f752d7986a2d1fc7438c3ad69a0b5c4c4d52a35c).
Source ordinary death actions 0xb01–0xb05 emit GroundPool after completion outside
maps 0/12; 0xb10–0xb16 finish through a separate branch without a pool. The host
records settled corpses and adds presentation-only growing pools using the
existing native player-pool dimensions/timing and shared surface projection.
This is an explicitly configured enhancement, not an asserted retail behavior.
Existing T1 scalar corpse pools and shared wound/gush code provide the behavior
reference. No sibling repository was modified and no game asset was imported.

### Additional T2 blade execution head controls (2026-12-04, #171)

Audited all 3×7 tables in read-only `tenchu-2-decomp`'s
`src/game/datamng.bin/stealth_events.c` at f752d7986a2d1fc7438c3ad69a0b5c4c4d52a35c,
then verified the selected frames against the owned JP registry. New chances:
Tatsumaru right at first neck blood (128), Rikimaru falling at neck blood (20),
Rikimaru crouching at final neck cut (121), Ayame front at second neck cut (16),
Ayame left at final neck cut (84). The later cuts avoid replacing preceding
stabs with an early detachment. All use the existing scalar detach/settle path.
The rear chance already covers rear executions; Rikimaru left, Ayame falling,
Tatsumaru left/front already had independent controls. Torso-only blood in
Rikimaru front/right, Ayame right/crouching, Tatsumaru crouching does not establish
a neck cut. Rikimaru drawing and Tatsumaru falling use unarmed impact cues;
Ayame drawing is bloodless; no new controls are attached to those tracks.
Tatsumaru drawing shares his rear event table rather than a separate move.
This is an optional extension, not a newly discovered regional retail mechanic.


### Optional transferred blood trails (2026-12-04)

`tenchu-pc/visuals/blood/trails.rs` is new presentation code, not a retail
mechanic. T1 sole selection reuses `visuals/footprints.rs` and owned TMD/pose
transforms; T2 reuses native snow-footprint joints 8 and 14. Retained mark
triangles determine pickup, with per-page bounds cached without copied geometry.
Only original splats/pools replenish transfer; the eight-contact weakening,
sole shape and short smear are explicit enhancement choices. Existing projection,
wall intersection, memory limits and checkpoint machinery are reused. Enhanced
T1/T2 pool centers are anchored before growth so moving bodies leave blood behind.
Native corpse contact uses the actual root-to-floor distance: the retail cached
terrain height can remain stale after a finished stealth animation. A real
source R1/Circle carry fixture verifies pickup after looting, movement and smears.
No sibling reference repository was modified or copyrighted asset imported.


### Optional blood diffusion in water (2026-12-04)

`tenchu-pc/visuals/blood/water.rs` is new presentation code. T1 droplets use the
existing rendered-receiver intersection, including the water material catalog;
T2 records the existing `effects::surface::Blood::Water` source quads with their
logic tick. Dry retention does not retain these events. Growing overlapping
soft plumes, dilution, the 1–30-second timer and drift cap are explicit visual
choices, not a retail fluid simulation. Drift comes from the original TMD UV
basis plus T1 `Misc::TextureScroll` fixed-point velocities or T2's existing
`level::initialize_water` scroll metadata. No current is invented where absent.
Source gameplay/RNG is untouched; authored submerged T2 billboards stay original.
The 128-cloud state and common geometry bound are separate from retained dry
pages. Source droplets on owned T1/T2 water, rendered expiry, deterministic
restore/pause, shore clipping and bounded storage are checked privately.

### Optional T1 corpse dragging (2026-12-04, #170)

The read-only `tenchu-2-decomp/src/shared/actor_death.inc` at
f752d7986a2d1fc7438c3ad69a0b5c4c4d52a35c was reviewed for native T2's R1 + Circle
pickup, paired carry and release conditions. T1's new opt-in scalar `Dragging`
state is a separate adaptation: source crouch walk translates a settled corpse
without altering its collapsed pose. Existing T1 `terrain::vector` and
`terrain::passage` queries reject blocked, steep or wet destinations. No T2
animation or asset is imported. Disabled and unused-option fixtures preserve
source game state/RNG. Owned-disc checks cover both T1 heroes and Circle modes,
release, repeated directions, unsafe contacts, terrain boundaries, save/rewind,
and presentation-only blood smears. These isolated fixtures are not ordinary-play
parity recordings. Graphics presets and demo comparisons do not enable dragging.

### Unarmed attack swing selection (2026-12-04, #167)

The read-only T2 `src/shared/actor_attack.inc` at
f752d7986a2d1fc7438c3ad69a0b5c4c4d52a35c emits voice cue 2 at the attack's authored
contact-start frame; the current T1 scalar attack path uses the same cue. The
existing optional unarmed bank previously retained only impact cues 4/5. It now
also retains cue 2 from the owned Onikage/Tatsumaru bank, with no changes to
attack timing, damage or RNG. Native saved impact-only programs are upgraded;
older portable imports retain their impacts and select a separate Onikage swing
fallback. The bank's serialized schema stays unchanged. Owned-disc checks compare
decoded PCM, all selectable unarmed styles and heroes, selected weapon voices,
armed/spoken cues, old imports and saved attacks. No audio is bundled in Git.

## T1 action-specific audio contexts (2026-12-10, #176)

Reviewed `tenchu-decomp/src/main.exe/ITEM.C` (`ProcItemSmoke`, `ProcItemBunshin`,
`ProcItemHenshin`, `ProcItemShinsoku`), `MOTION.C` and `sound.h` against the
existing scalar item/actor port. `tenchu-decomp-glitch-research/tools/tenchu-sim/
src/items/disguise.rs` confirms the 600-tick disguise expiration and absence of
an expiry cast cue. Read-only `tenchu-viewer/src/world_items.rs` was consulted
for existing item presentation boundaries. No sibling code/assets were imported.
Action labels attach to existing emitted cues; original IDs, spatial levels,
voice allocation, gameplay/RNG and serialized source sound pairs are retained.
The mixer and pack identity extension are original port code. Isolated owned-disc
fixtures do not establish ordinary-play parity or reproduce an unknown user pack.

## T2 grapple ascent and underwater model colors (2026-12-10, #179/#180)

Read-only `tenchu-2-decomp/src/game.exe/grapple_control.c` switches from
`UpdateGrappleTrail` to `DrawGrappleRope` at GRAPPLE_PULLING. `grapple_rope.c`
uses only hand part 11 and the hook endpoint during pull. The port now selects
that presentation path; flight arithmetic and the existing source trail remain.
`src/shared/model_color_effect.inc::SetModelColorEffect` adds 0x20 to the blue
channel, clamps to 0xf7 in GAME.EXE, and restores the saved dry tables on exit.
`src/shared/camera_update.inc` supplies the already-ported underwater predicate.
The renderer now applies this palette to native T2 model shade indices, bypassing
the dry terrain cache while submerged. No disc assets or sibling files imported.
These fixes do not claim new geometry, opacity or whole-game/ordinary-play parity.

The T1 mission replacement editor reuses this repository's randomizer import
path (`visuals/appearance/library/import.rs`) and scalar `Game::replace_actor`.
Original previews reuse the existing model gallery. Dormant location previews
read Gaisen `ActorCommand::Activate` placements and the same floor lookup as
`game/cinematic.rs`; they do not advance the script or mutate actor state.

## Optional T1 enemy executions (2026-12-10, #82)

The owned Wrath of Heaven USA ISO's SLUS_203.97 was inspected privately. Its
symbol sections are empty. EffectJointStealthPlayer at 0x477370 is referenced
by the effect constructor at 0x35ec70; this establishes an effect path, not its
AI trigger. No PS2 executable, asset or unverified AI algorithm is imported.

The issue's clarified next-rear-attack design is an explicit optional adaptation
of the existing T1 scalar `Actor::attack_input` / `Actor::dead` source paths
(read-only `tenchu-decomp/src/main.exe/CHRANIM.C`). NINJAB/ONIKERAI reuse the
three Rikimaru attack registrations; KUNOITI/ONIKUNO_EN reuse Ayame's. Their
matching victim registrations and source death-event tables are already shared.
Range, facing and flat-ground checks retain the source arithmetic. New owned
pair state selects the actual attacker for death voices and releases interrupted
pairs. It does not replace enemy navigation or assert WoH AI parity. Disabled
eligibility consumes no RNG; optional chance/variant draws are explicit changes.
Owned-disc fixtures cover six pairs against both protagonists, interruptions,
checkpoint continuation and settings/retry/recording integration. These are
isolated optional-mode checks, not ordinary-play parity recordings.

## Mixed Original/Modern blood colors (2026-12-10, #178)

T2's existing scalar `effects/blood.rs` follows the read-only decomp's original
point colors and textured surface quads. The source red sprite palette is read
from the user's loaded T2 resources; T1 uses its existing 128/0/0 particle red.
The mismatch was in optional presentation: Modern floor stains multiplied the
receiver material by crimson absorption while original particles were unlit.
Automatic mixed-style matching reuses the source red without changing original
quads or their blending, and retains Modern-only output. Explicit prior/custom
palette choices remain available. This is a new presentation option, not source
gameplay or a retail color-management algorithm. No palette image is bundled.

## Enemy execution feedback follow-up (2026-12-11, #82)

The opt-in T1 trigger still uses the scalar facing and grounded-state predicates
from `src/main.exe/MOTION.C` in `../tenchu-decomp` (also checked against the
read-only glitch-research copy). Its distance is intentionally tripled at the
user's request; the existing terrain passage query rejects intervening walls.
The attacker now joins the victim's origin, and the existing pose publisher
samples the victim immediately. The viewer's `src/motion.rs` confirms the same
root/bone mapping; no viewer code was imported. `game/events.rs::death_wait`
sets StageEnd, which optional pair completion must preserve. Source default
execution behavior and RNG remain unchanged when enemy executions are off.

T2 enemy pairs reuse the existing JP/EU 30 Hz importer described above, including
`datamng.bin/stealth_events.c` and `shared/actor_death.inc` from
`../tenchu-2-decomp`. Enemy registrations occupy attack actions 0x730–0x73b and
victim actions 0x1120–0x112b, with separate event tables and voice-bank slots
(-6 through -8); the player's imported pairs and unarmed fallback remain separate.
Attacker references, grip changes, interruption and finish handling now support
an enemy attacker and player victim. Sword enemies begin Tatsumaru pairs with
the blade stowed; his hold/release events draw/stow it, then restore the enemy's
original grip. This accounts for the source hero's unarmed starting posture.
The player's final scream and optional head removal occur once at the final source impact cue, independently of NPC
pain grunts and ordinary player dismemberment. No PS2 AI, disc data or other
copyrighted assets are included in Git.

Verified read-only source hashes for this follow-up: T1 `MOTION.C` in both
references `7d5cddc279921e20a9e1e0066370d08b1f0dd8e81a2b047d46e0995ef5df7a82`;
T2 `stealth_events.c` `de7f1b4aba82f30048bc1631fb1397737bc98274fa102d3d2ca56f0eadcbc02e`
and `actor_death.inc` `091cb7d93eae9393b697cc809d84050330d82e12f738e44ac1cbcdac774bda51`;
viewer `motion.rs` `124849546ac1135c963f6e9cd6c1e2077d06b2aecc6315d9a3c491ca411949a7`.

## Combat style feedback and configurable enemy reach (2026-12-11)

The optional enemy execution trigger still uses the verified T1 scalar facing,
grounding, source length lookup and terrain queries described above. The new
25–500% reach setting scales `character.width + 1000`, with the previous 300%
value as its default. This is a user-requested gameplay option, not a PS2 AI
port. Quantized distance boundaries were checked using the actual source math.

Optional mixed player kills use the existing T1 directional pairs and T2 JP/EU
imported tracks/events. One source RNG draw selects the pair family only when
mixing is enabled and both imported tracks exist; disabled behavior and fallback
consume no extra draws. Owned-disc fixtures cover both heroes, all four directions,
both outcomes, pair completion and identical checkpoint continuation.

Imported weapon cues retain their decoded PCM. Custom sound lookup additionally
checks the equivalent campaign hero cue, including the existing T1 ninja-bank
draw/sheath mapping in `visuals/appearance/library/voices.rs`. Campaign action
rules take precedence over campaign shared rules, then imported action/shared
rules; independently selected vocals and unarmed impacts retain their own sources.
Owned Gaisen/T2 JP checks cover all six weapon cues for both T1 heroes and three
imported T2 heroes, normal and stealth-kill contexts, mute overrides and exact
unmodified PCM. No new retail code or assets were imported for these changes.

Six repeated style switches with the reporter's visual settings, active movement,
attacks and audio are a diagnostic fixture, not ordinary-play/BizHawk parity.
The Windows RTX 2070 SUPER persistent slowdown has not been reproduced on the
Linux GTX 1080 Ti test system. Reports now retain active gameplay CPU timings;
no verified fix for that reported slowdown is claimed.


## Optional enemy execution completion (2026-12-12)

The optional execution cleanup introduced in v0.45.1 now holds queued guard
controls without clearing combat state until the victim and attacker have both
finished. A source death-event handoff also waits for the optional pair. Normal
T1 AI and event timing with this feature disabled are unchanged. The tests use
the existing owned-disc scalar fixtures, including a lone attacker, witnesses,
all original pairs, and the imported T2 tracks/events already documented above.
No additional retail code or assets were imported.


## Death presentation and cutscene continuity (December 2026)

The expanded optional catalogue reads humanoid death registrations from the
user's T1 executable and HUMAN/MOTION AMD archives, and T2 registry/MOT resources
from the connected Japanese or European disc. Skeleton parents are checked
against each game's Rikimaru; animal rigs and T2's corpse-drag loop are excluded.
No animation data is bundled. The existing T2 BONES conversion, source spline
basis and PAL load-time rate conversion are reused. T1 CHRANIM.C in both
`../tenchu-decomp` and `../tenchu-decomp-glitch-research`, `../tenchu-viewer/src/motion.rs`,
and T2 `src/shared/actor_death.inc` and event.bin story actor motion code were
reviewed read-only. Simulation death controls, RNG, collision and failure timing
are retained; selection and replay are presentation state. The optional stump
star is generated geometry and the cosmetic particle budget is bounded at 512.


## Wrath of Heaven asset import (unreleased, December 2026)

The user's USA PS2 disc, SLUS-20397, supplies every imported byte at runtime.
ISO9660 access reuses the portable Disc reader. `ARC/CHARA.BIN` contains 89
MDSP model packages. The bounded decoders follow executable functions 263e50
(MDSP), 264da0 (KMDs), 260cf0 (TEXx) and the VIF/GIF batches: signed fixed-point
positions/normals, two-bone weights, restart-aware triangle strips, 31 source
joints plus two head/neck rendering helpers, and indexed K2Tx textures.
K2Tx PSMT8 swizzling and CLUT bank exchange were checked against the source
uploads and private texture captures. No external extractor code was imported.

The presentation adapter maps those joints onto the existing 15-bone model
replacement rig. It retains skin weights (normalizing authored nonunit sums),
uses source inverse bind transforms for bone anchors, converts centimetres to
T1/T2 units, and brings humanoid arms into the PS1 rest pose. Nonhumanoid and
partial/scenery assets remain identified separately by name. These replacements
use the active engine's animations; source WoH movesets are not yet imported.
The existing T1/T2 pose and attachment paths, originally referenced against
`../tenchu-viewer` and the decomp repositories above, are reused unchanged.

All 89 primary body meshes and 255 textures decode. Owned-disc fixtures exercise
both T1 heroes and the three native T2 heroes, compare simulation state before
and after presentation changes, and capture gallery/native renderings. These
are optional presentation fixtures, not retail ordinary-play parity evidence.
All captures and extracted data are kept outside Git. No models, textures or
executable data are bundled with the port.

The 20 SMP archives expose 114 scenery sections through the executable's
412f20 descriptor tables, following loaders 24bdf0 and 24d570. The stage MDL
decoder reads bounded DMA/VIF packets, RGB vertex colors, source strip restart
and winding rules, GIF primitive transparency and indexed textures. Only the
selected region's layers are decoded for play. Local mesh chunks preserve
source coordinates while fitting the PS1 renderer's signed-short vertices.
Layer kinds come from each group entry's upper halfword, as read by 24d570.
Type 3 layers take a separate render path in 250b70/252980/255610; their
`yajirusi`/`yazirusi`/`yazirushi`/`uemizu` arrow placeholder materials are omitted.
Static water and foliage textures remain; runtime water reflections are not
imported. This distinction was verified against private texture/contact-sheet
captures, including the cave area's `uemizu` arrow.
Continuous PS2 texture opacity has its own rendering path; original PS1
palette blend classes are unchanged. The GIFtag/PRIM bit layout was checked
against [PCSX2 GSRegs.h](https://github.com/PCSX2/pcsx2/blob/master/pcsx2/GS/GSRegs.h).
No code was copied from that source.

BOH.BIN collision extents come from 3b20f0/3b2160; THIT ground files use the
412d20 path table. The ground sampler follows 247aa0's three-corner interpolation
and discontinuity rule. BOH triangles retain their normals and source attributes;
inactive objects and degenerate triangles are skipped. Imported floor and wall
queries use the original triangles, then feed the existing T1/T2 probe responses.
The optional scenery sandbox generates clear player/guard positions using
visible triangles and the imported collision. Sections without a matching safe
collision surface use visible mesh triangles. This placement and collision
adapter is new optional-mode code, not a port of WoH physics or mission scripts.
Source interactive props, moving scenery, water behavior and mission events
remain outside the imported scenery.

The embedded sound IRX at ELF address 3baa80 retains symbols. BG_POS_TBL and
BG_SIZE_TBL map to ELF 3c3b80/3c3c7c and describe 63 extents in BIN/IS.BIN.
BG_Thread, _BG_BgmOpen and _BG_PreLoad supply the streaming contract: 48 kHz
signed PCM with successive 256-sample left/right blocks. The transfer layout
was cross-checked against [PCSX2 AutoDMAReadBuffer](https://github.com/PCSX2/pcsx2/blob/master/pcsx2/SPU2/Dma.cpp)
and [PS2SDK audsrv](https://github.com/ps2dev/ps2sdk/blob/master/iop/sound/audsrv/src/upsamplers.c).
The existing cancellable music loader handles those tracks through an explicit
encoding tag; T1/T2 XA tracks keep their original decoder and sector units.

SOUND/SE_CM.KVB supplies 77 shared effects. PLAYERS.SE1 and PLAYERS.SJ1 each
contain 16 character banks selected by loader 2d0ff0, with count/offset/size
tables at 462c30 and 461f40. KVB offsets address SPU ADPCM after a 2048-byte
aligned directory; the sample rate follows _SE_SetVoiceParameter's 0x3ad pitch
at 48 kHz. Recordings reuse the existing ADPCM decoder and sound-library
preview/import path. Action mapping is explicit in the editor. All track
extents and both recording catalogues decode in owned-disc fixtures.

KMTv motion loading and rig evaluation supply the optional hero combat adapters
described below. Appearances still use the active combat style; choosing a model
alone does not enable a gameplay override.

Verification includes every area's spawn in both terrain adapters, all five
host hero rigs, 20 T1 stage captures, native T2 movement/retry/state restoration,
music source/seek restoration and graded-alpha GPU rendering. Modern High/Ultra
and the demo catalogue were reviewed: disc imports remain explicit content
choices, with a source-disc model demo for discoverability. Original presets
and gameplay RNG are unchanged. These are optional-mode fixtures, not a retail
WoH ordinary-play comparison.

### Ordinary player death corrections (0.47 feedback)

The optional death catalogue now follows the actor and motion enums in the
read-only `tenchu-decomp/src/main.exe/game_types.h` and
`tenchu-2-decomp/include/actor.h`: T1 ordinary human pages through the oni
guards plus the civilian page, actions 0x1100/0x1101; T2 heroes, palace
civilians, guards/ninja and town civilians, actions 0xb00..0xb05. Model
hierarchy compatibility remains required. Animals, named special bosses,
undead, poison/drowning, paired execution victims and zero-duration bind
poses are excluded. The owned discs yield 8 T1 and 10 T2 animated clips.

The independent presentation clock distinguishes explicit cutscene animation
restarts from the source motion counter's natural wrap. The chosen corpse
holds through the optional post-death observation mode. Cosmetic pools are
gated by that visible pose; native T2 effect frames identify the owning actor's
source pool quads so presentation can substitute a delayed pool without
changing source emissions, lifetimes, RNG or collision. The animation viewer
uses the same catalogue and pose evaluator without updating gameplay.

T1 `music.h` identifies stage event cues 100..108, 126 and 127; the latter two
are the bonus stages, while 109/110 are outcome themes and 111/114/115/130
include combat themes. The optional death view remembers stage cues only.
Dead players retain their optional sheathing state when cinematic animation
commands select a motion; living cinematic equip behavior stays intact.

Severed stars use the same disc texture as source blood: T1 impact-star image
12, and T2 blood-drop effect image 1 (T2's hit sparks are not red blood stars).
White modulation preserves the source shade, with the existing Original HD
shader selected by the severed-blood style. Modern presets and demo settings
retain their existing severed bleeding levels; Original remains unchanged.

### Wrath of Heaven hero combat adapters

Owned USA SLUS_203.97: player definitions 41aa20/41c880/41e2a0 point to
six-byte action rows at 417b40/41ac80/41cae0. Their clip/resource/model indices
use the 101-row archive table at 433040. Loader 2ccba0 chooses the default
motion extent at row offsets 16/20; 267770 resolves indices including the two
MTLt header words. KMTv frames use 30 eight-byte entries, quaternions /4096
and root/helper translations /32. 267e80/268f20 interpolate two 60 Hz source
frames per authored sample. The 30 Hz adapter retains the preceding sample
at each even source frame. Quaternion rotations are conjugated for the host
matrix convention; source hierarchy 268940, KMDs translations/inverse bind
matrices and the established model anchors supply the 15-part retarget.
Euler branches are unwrapped before conversion to the host's YXZ tracks.

Normal combo dispatchers 271ff0 (Rikimaru), 2793e0 (Ayame) and 27ad10 (Tesshu),
with callbacks 271dd0/271c60, 279360/279210 and 27ac80/27ac10, select the imported
chains. 274db0 selects crouch attacks; 2749d0 selects the forward lunge.
20e8d0 reads 12-byte animation events: opcodes 14/15/16 set damage, enable
contacts and disable them. The adapter reads those windows from the disc.
The six-byte combo tables at 418950, 41ba90 and 41d8e0 supply explicit opening
and closing frames; existing T1/T2 metadata keeps its original centered input
window. Imported metadata allows a source window so early host input cannot
cancel a WoH strike before it becomes active. T1 retains the final WoH contact
through its next collision-consumption pass: otherwise its player-first actor
update removes a one-tick contact before the guard can consume it. This adapter
flag leaves original T1/T2 contact lifetimes unchanged.

Host directional slots reorient the basic strike, not unverified WoH special
moves. Contact shape and sword equipment come from the host weapon library;
Tesshu uses empty equipment and hand contacts. No WoH mission logic, enemy AI,
IK solvers, physics, skill unlocks, multi-hit specials, paired grapples or
execution controllers are claimed. Source voices remain explicitly assignable
through the disc audio browser. The 34 source clips produce three independent
style entries; three directional variants per hero reuse those tracks.

### WoH separate character parts (0.48.1)

Close-up showcase capture exposed missing faces/hands and Ayame's hair in the
primary-body-only import. USA SLUS-20397 loader 263e50 assigns the four KMDs
body detail levels, hair 14/18, accessory 20, and KMDp upper/lower face and hands.
The part selector 2dec20 chooses 28/4c/70/94 for detail zero and b8/dc/100/124
for detail one; renderer 264f70 uses the main body's joint matrices for these
parts. KMDp VIF 7c/8000 batches store float positions/normals, a rigid joint
index and a texture index; they reuse the restart-aware 7d/8079 strips. The
importer now includes the neutral shape of each available part, with the
source hair-detail fallback. Expression morphing remains outside the adapter.
Owned-disc coverage checks every package and complete triangle inventories for
Rikimaru, Ayame, Tesshu and a detail-one guard; synthetic packets cover float
coordinates, joint attachment, strip winding and malformed/truncated data.
Before/after captures remain outside Git under private/woh-video.

### Per-move combat styles (0.53.0)

The optional mixer uses the existing Gaisen and T2 registration readers and
the resource-disc adapters above. Compared command selection and combo
branches against `tenchu-decomp/src/main.exe/MOTION.C` and the input
transitions in `tenchu-decomp-glitch-research/tools/tenchu-sim/src/input_fsm/rules.rs`.
Checked clip duration and key handling against `tenchu-viewer/src/motion.rs`.
The registered aerial strike and recovery use T1 actions 0x70f/0x710 and
T2 actions 0x911/0x912. The Japanese T2 hero recovery tracks have no
separate attack record. Source clips, contact data and event times are
read from the connected discs at runtime. No sibling code or assets were
copied.

### Mixed stance recovery (0.53.1)

At the end of an attack, `tenchu-decomp/src/main.exe/MOTION.C` subtracts
the first waist yaw of `MOT_ENGAGE_STANCE` from the current waist yaw
and adds that difference to the actor's facing. The mixer uses the attack
source's own stance for that subtraction and the selected stance for the
new pose. Compared the transition and key layout against the simulator
and viewer references above. No motion data is bundled.

### Return from Darkness and Wrath of Heaven stages (2026-12-14)

Compared the user's Xbox game partition and USA PS2 ISO with
`tenchu-3-decomp` at `6591254`. The reference files are
`src/stage/initial_areas.cpp`, `area_tables.cpp`, `replacements.cpp`,
`bonus_areas.cpp`, `map_tables.cpp`, `enemy_data.cpp`, `enemy_placements.cpp`,
`enemy_update.cpp`, `include/enemy_data.h` and the disc checks in
`tools/check_areas.py` and `tools/check_disc.py`. No sibling source or
disc data is bundled.

- Checked the Xbox player loader at `0x29fd30` in the supplied DEFAULT.XBE.
  It indexes starts by stage and actor at `0x4d9320`, with ST29 and ST30
  following the ten story stages. Extra maps use `0x4d9560`. The fourth
  component of each vector is the facing angle in radians. Compared the
  corresponding USA PS2 tables at `0x41ecc0` and `0x41eea0` and the
  separate relocation records for both builds.
- The stage paths and BOH collision offsets pair ST10–15 with ST20–25
  respectively. Checked the second set of fixed enemy records against
  the corresponding USA PS2 executable. ST21 is an encounter with no
  regular guards. ST12's records do not land on this map's floors.
  ST20 and ST22 are the default setups for STG10 and STG12 so the
  player and guards start on the same map. The standalone STG18 file
  remains available as extra scenery.
- The Xbox block tables at `0x4a6248` and `0x4a6518` and the PS2 table at
  `0x3afa50` index ARC/EN_SDATA.BIN by character, guard layout and stage.
  Checked all 96 Xbox and 78 PS2 block lengths. The executable supplies
  fixed placements on some additional stages. Host guards use the original
  X/Z, heading and difficulty mask. The host floor query resolves Y.
  Enemy command scripts, actor identities and event spawns are outside
  this sandbox.
- The Xbox mesh index in the SMP layer header and the PS2 geometry table
  identify stage pieces. The sandbox holds adjacent scenery together in
  world coordinates. The retail engine streams pieces into shared slots.
  Arrival points let players enter sections normally reached through
  scripted transitions.

### Imported stage collision (2026-12-17)

Checked `tenchu-3-decomp` at `0ff3dbe`: `src/stage/map_tables.cpp`, `map_select.cpp`,
`load_maps.cpp`, `area.cpp`, `actor_ground.cpp`, `actor_walls.cpp`, `props.cpp`
and `doors.cpp`, plus `src/collision/group_search.inl`. The Xbox ground-set,
count and area tables are at `0x4c0a00`, `0x4c0af8` and `0x4c0960`; the USA
PS2 equivalents were verified at `0x412e20`, `0x412f00` and `0x412d90`.
The adapter reads the selected THIT blocks and second SMP area map from the
user's disc, retaining the source area thresholds and layer arithmetic.
It uses floor mask `0x20000` and wall mask `0x840000`. Disabled groups and
animated door groups are excluded; fixed walls, including the building wall
behind STG00's unused fourth panel, remain. The scenery sandbox does not run
door or stage event scripts. No reference code or disc data is bundled.
The separately exposed Xbox STG18 scenery retains its own single THIT grid;
retail stage 18's table aliases STG13 and does not describe this unused file.

### Kagami costume visibility (2026-12-17)

Verified the JP and EU T2 `kagami.mdl` and its texture archive through the
existing owned-disc readers. Page 23 palette 24856 identifies the cape on
the torso and native joint 16. Palettes 24600/24664 on the torso and shoulders
identify the raised collar and pads; skin uses a different material. The right
shoulder is native joint 9 and converted joint 5. Rendering omits 18 cape
triangles and 48 collar/pad triangles while retaining the original rig, skin,
animation and gameplay data. Custom replacement meshes keep their own geometry.
Both native and converted rigs and all four costume combinations were checked;
comparison images remain outside Git under `private/dec17-feedback/costumes`.

### Tenchu 2 mission failure

The Japanese disc and the sibling tenchu-2-decomp files
`src/game.exe/{mission_failure,campaign_paths,mission_pack_prefixes}.c`
identify the three GOVER TIMs, hero order R/A/T, XA cue 4 and 4/256 fade
steps. The port keeps its existing immediate retry, selection and back
actions. No image, text or audio from these resources is distributed.

## Demo appearances and costume geometry (2026-12-21)

The additional PAPX-90029 demo models come from the mounted disc’s MAD
directory. The appearance library uses the same demo VRAM and loader as
the four known actors. No behavior is inferred for unplaced meshes.
For Kagami, compared the torso vertices in the JP and European T2 archives
and in the converted picker mesh. The optional collar repair joins existing
skin vertices with the original material. No extracted textures are stored.

## Gaisen movement and equipment variants (2026-12-21)

Gaisen actor registrations 0087 and 008A share HUMAN/NINJA.MAD but map
the advance action 0600 to tracks 109 and 93 respectively. The second
style uses the latter actor’s own registration table. The separate T1
scabbard uses the same RIKIMARU torso faces identified by the existing
sheath replacement, attached to the back independently of the sword.
Imported draw and stow use the selected registration and its weapon event
where available. The JP T2 disc gives Suzaku no 0700/0701 registrations
and the related Tatsumaru track 163 has zero duration. Neither supplies
a playable body-only weapon transition.

## RFD Tatsumaru movement and strikes (2026-12-21)

Checked the user's Xbox disc against tenchu-3-decomp f01592e, specifically
config/symbols.txt and src/stage/{actor_types,boss_profiles,bs01_actions,
bs01_events}.cpp. The type 24 profile at 0045f390 selects the BS01 rig
and V2 bank 15. Actions 0074–0077 use event tables 0045ed10, 0045ed80,
0045edd8 and 0045ee30. The first two combo windows start at 00472ec4 and
00472ecc. The existing resource style importer converts these tracks for
the two PS1 engines. It uses the host three-hit chain and puts the final
strike in the lunge slot. Scripted grabs, victim actions and AI follow-ups
stay outside this mapping. Original motion data is read at runtime.


## RFD borrowed pose and weapon coating corrections (2026-12-23)

Verified PS1 parent-first rotation composition against the read-only viewer's
`src/motion.rs` and `tenchu-decomp/src/main.exe/GsMulCoord0.c`, and the scalar
sampling reference in glitch research's `tools/tenchu-sim/src/pose.rs`.
No source was imported. The RFD S4 bind hierarchy and existing parsed motion
frames show that the lower spine and pelvis are siblings beneath the motion
root, with extra spine and clavicle joints absent from the PS1 fifteen-part rig.
Retarget all those intermediate rotations to their owning PS1 part instead of
preserving a second native animation. Keep the host root path, action clock,
contact timing and damage machinery. Disc-backed tests exercise the full bind
hierarchy for every loaded hero motion and existing contact/rewind checks.

Weapon coatings retain the existing shared contact, aging and flow state and
procedural mask, now sampled in weapon-local coordinates inside the RFD material
shader. This lets the coating receive the same lighting and shadows as the
blade, without a separate unlit red surface. The disc's `weap01.dds` material
identifies metal faces; Modern presets enable the existing metal-only option.
Original remains unchanged. The demo catalog's blood scenes already cover that
option; RFD close-ups are optional disc/GPU fixtures, not ordinary-play proof.


## RFD alternate-camera scenery, snow tracks and lantern shadows (2026-12-23)

Reviewed `tenchu-3-decomp/src/model/stage_visibility.cpp` and `stage_draw.cpp`
read-only for the retail per-stage far limits, counters, deferred parts and
animated-material updates. Retained static draw records are presentation-only;
the source visibility decisions and material clocks remain unchanged. No code
was imported from the reference repositories.

Modern snow stamps reuse this port's shared surface clipping, using RFD's
submitted stage triangles rather than its coarse gameplay height grid. Their
native coordinates are projected on the GPU with the same matrix as the stage.
For alternate cameras or modern tracks, stage and track clip Z is reconstructed
from W and the original lens coefficients. This avoids independently rounding nearly parallel
Z/W rows across RFD's long frustum; no large track depth offset is needed.
Paper-lantern transmission reuses the shared renderer's source-size rule from
`renderer/shadow.wgsl`, applied to RFD's `choutin2.dds` material. Other materials
and directional shadow passes remain occluders. Original presets retain retail
tracks and lighting. The capture fixtures are isolated presentation checks,
not ordinary-play parity validation.

## RFD all-area camera (2026-12-27)

Reviewed `tenchu-3-decomp` at `f01592e`, in particular
`src/stage/area_files.cpp`, `area_tables.cpp` and `stage3_areas.cpp`.
No code was imported. The renderer reads the current stage's executable
geometry list and the disc's G.CON and T.CON archives. It excludes scene
swaps to other maps and leaves Gohda Castle's two flashing layers to the
live room callback. In both Echigoya and Limestone Caverns, adjacent meshes
share triangles. Live geometry wins equal-depth comparisons.

## RFD seeded PlayStation patrol bodies (2026-12-23)

Reuses the port's connected-disc character library, PlayStation-to-S4 outfit
converter and source-joint dressing path. Seeded assignments use the existing
randomizer domains and challenge placement eligibility. No source code or game
assets are imported into Git. The native RFD actor still owns AI, collision,
weapons, attacks, routes and loot. Borrowed meshes use a separate cloth RNG and
are captured with the existing checkpoint state. They are gameplay selections,
so the Original graphics comparison retains them. Existing native-only seeds
retain their pool and ordering. Modern presets need no change; the feature is
discoverable in F7's Enemy games choices. Validation uses isolated optional-mode
fixtures, not ordinary-play parity.

## RFD individual network views (2026-12-23)

The renderer selects the assigned native world viewport and expands its lens
and viewport to the full game picture. Camera motion still comes from the
source camera controller and display-pose interpolation. Source draw records,
controller input and game state are unchanged. Ground marks use the selected
view's projection and viewport; optional sky and post effects use one camera.
The client HUD reads health and the selected item from its own public Player
snapshot. The split divider is tagged in the queue and omitted from individual
views; tagged source clocks/counters move to the top and follow HUD visibility.
Local multiplayer retains the original split-screen rendering.
No source or asset imports. This is a room presentation choice, independent of
Original/Modern presets; the network menu and guide explain it.


## RFD expanded network arena (2026-12-23)

The optional arena extends the owned scalar `PLAY` tasks and versus resource
loader. Player IDs are 0, 1, 3–9; actor+915 == 2 remains the original NPC marker.
The twenty fighter IDs are the actor profiles in
`~/programming/tenchu-3-decomp/src/title/multiplayer_art.cpp`, not the adjacent
portrait texture indices. Their resource groups, animations, collisions,
weapons, damage and camera tracking use the existing port. The source's
`stage/actor_types.cpp` and `stage/player_starts.cpp` define the profiles and
native starts. Additional spawns search near those starts using the existing
floor and camera collision probes, with room for each body and initial view.
Placement finishes before camera construction. Two-player and story starts
retain their source placement.
No reference repository was modified and no game assets were imported into Git.

Per-player globals have separate storage for ten internal IDs. Camera shot
banks load through the existing resource queue, and each extra camera reuses
the presentation view construction and source camera controls. The arena submits
all actor meshes consistently on every peer; only the local view selection
changes presentation. Weather, tracks and body effects include the extra players.
The source's two-player result manager is replaced only in this optional mode
by last-survivor elimination. Its legacy two-player demo-record packets remain
unchanged; extra players use the network's confirmed input stream and owned
checkpoints. Protocol 8 validates room capacity and fighter count, exchanges all
players' inputs at 60 Hz and compares state every 30 ticks. This is an added
mode, not a claim of native Xbox support for nine players or ordinary-play parity.

The initial expanded arena is restricted to stage 13 (village). The other five
versus stages are not exposed in this mode: visual review found occluded
extra-player cameras and missing scenery outside the two original views.
Original two-player stage selection is unchanged. The shared roster/configuration
lives with the portable disc metadata, so browser network code can read the
protocol without linking the native RFD game.

The RFD cross-game patrol loader prepares only body IDs assigned to actual
ordinary placements in the active mission. Unused randomizer slots retain their
owned converted data without allocating source graphics resources. This follows
the existing challenge placement eligibility; it does not change the heap limit,
native resource allocation or gameplay rules. Full T1, T2 and mixed pools were
checked on stages 3 and 8, including checkpoint continuation.

The December 28 RFD floor regression used selector 255 for both imported
terrain and generic retail maps. Imported void detection now uses its reserved
stage 31 selector; the retail fall-zone predicates and authored starts are
unchanged. Disc-backed checks cover both reported castle starts, all layouts,
fresh/post-multiplayer launches, solo multiplayer maps and custom-wave retry,
alongside the existing imported-stage pit fixture. These are isolated checks,
not a new ordinary-play comparison or evidence about the reported online crash.

Custom-wave Headless Giant damage retains the reaction and guard arithmetic
from read-only `tenchu-3-decomp/src/stage/guard_damage.cpp::bs11Damage`.
Only actors registered to the optional wave roster bypass its holy-blade
damage-bit requirement. A native contact-dispatch fixture verifies immunity
without wave ownership, ordinary melee damage with ownership, defeat and the
wave verdict. Story encounters and item/projectile resistance are unchanged.

RFD network story loading now prepares the authored mission without supplying
cutscene-skip inputs. Opening playback runs through the existing synchronized
input stream; partner placement runs once after the original introduction.
The explicit `start_arena` fixture still advances to gameplay for isolated
arena tests. This changes optional room setup, not the source event scripts or
single-player campaign. The relay fixture watches the first Rikimaru opening
on two peers, compares states, restarts and restores the offline games.

## RFD camera-relative eye glow (2026-12-28)

Read-only `tenchu-3-decomp` f01592ee `src/stage/eye_draw.cpp` appends the
inverse-view matrix before changing its translation for the two eye visibility
tests. The grouped quads therefore remain at the original camera origin;
the following individual halos use world positions. Preserve this source
packet order and arithmetic. Tag only the grouped packet as camera-relative
so alternate/interpolated views retain its native near-plane clipping rather
than bringing an oversized orange sprite into the scene. World-space eye
trails, halos, fire and capture effects retain their existing transforms.

The owned-disc GPU fixture advances actual display history while moving the
camera along Rikimaru's first waterway. The earlier fire probes did not advance
that history. The new fixture checks Original, interpolated Original, Modern
High/Ultra and zero heat shimmer; evidence remains outside Git. These are
isolated presentation checks, not ordinary-play retail replay validation.
