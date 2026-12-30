# Changelog

User-visible changes are collected under **Unreleased** until a version is
tagged. Internal refactors, formatting and test-only changes are omitted.

## Unreleased

- Both Kurenai co-op cameras now use one shot choice for a shared boss event. Two simultaneous player actions still choose their own shots.

- Kurenai fire arrows and cannon rounds now slow correctly underwater. Submerged masks and spinning tops last as long as darts, preventing an early second mask throw.

- When Kurenai is paused, distant guards and Semimaru now follow the original drawing distance even in the free camera.

- A boss counter in Kurenai no longer delays the next spread shuriken by a frame when its hit freezes the action.

- In Kurenai co-op, Easy Continue now restarts the correct boss fight if a player falls at the victory trigger in episodes 7, 8, 16 or 17.

- Kurenai now keeps counting the time a guard stays in reach across a room boundary while paused. This prevents stealth kills through a wall after resuming in solo or co-op.

- During a Kurenai pause, dropped weapons can finish settling and spread shuriken and caltrops finish spawning. Flight and active timers stay frozen.

- Prevent a Kurenai co-op player from picking up a body visible only
  in the other player’s room. A player already carrying a body can
  still cross the boundary.

- Restore the original ceiling grab timing for a standing jump in
  Kurenai. Ayame can catch the low beam after running down the
  Episode 6 slope.

- Fix an Episode 2 co-op stall when the last guard dies of poison
  after both players cross the gate. Kurenai now waits for the
  guard’s defeat to finish before advancing.

- Rin’s rope snare now hits a door that closes on the launch frame
  in Kurenai. Both players use their own camera for the shot.

- Let the Episode 4 boss finish his victory pose if he and a player
  die together in Kurenai. Continue and the story camera now follow
  the original timing.

- Correct the direction of a quick bow shot after a melee combo in
  Kurenai. The first swing resets how far the archer has turned.

- In Kurenai, a quick bow shot now follows the turn left by running,
  aiming, releasing a wall or using the grappling hook. Older mid-aim
  checkpoints may use the previous running direction until you aim or
  run again. Campaign saves are unaffected.

- In Kurenai solo missions, finish entering a crawlspace before moving
  to the next area. This fixes an unintended ledge catch in Episode 7
  and incorrect landing positions at other exits.

- Add **F1 → Movement → Repeat air jumps** for local Kurenai practice.
  Press Jump again during a second jump to keep going. This optional
  mode replaces wall kicks and wall runs while enabled.

- Keep the last Episode 2 guard’s death running if Easy Continue moves
  both Kurenai players away before the objective updates.

- In Kurenai split screen, guards in the other player’s room no longer
  push, block or hit you through a room boundary.

- Fix an Episode 2 co-op stall in Kurenai when one player takes a gate
  on the same field that the other player defeats the last guard.

- Kurenai co-op now checks the attacking player’s room for stealth
  prompts, takedowns, normal swings, grabs and weapon targeting. A guard
  active only for the other player can no longer redirect an attack.

- Guards in Kurenai co-op now keep watching the player they spotted.
  Approaching from behind no longer inherits the other player’s detection.

- In Kurenai split screen, draw hanging cloth only in the areas visible
  to each camera.

- Match Kurenai’s original input and music timing when opening Gallery,
  All Missions, Survival and Boss Practice.

- In Kurenai co-op, Ayame’s charged combo no longer veers toward
  a guard active only in her partner’s room.

- If a disc fails to open from Gaisen’s F6 launcher, show the error
  in **Connect game discs** so you can select another file.

- Match Kurenai’s original timing between the title, Options, Mission
  Select and Item Select. When leaving the supply screen, stop its music
  at the end of the transition and ignore late item commands.

- Kurenai’s follow camera now uses the configured lock button, R2 by
  default. Cycling items with L2 no longer changes the direction of
  the next run.

- In Kurenai co-op, hide the destination room and its shadows until the
  fade reveals the stage to both cameras.

- Gaisen’s F6 launcher now offers **Play Tenchu Kurenai…** and recognizes
  the Japanese PS2 ISO under **Connect another disc…**. Connecting the
  disc preserves the current game and the last title played.

- Kurenai checks player one’s L1 button when Training begins. Hold L1
  through the transition to choose Ayame, or release it for Rin.

- Kurenai’s English guide now follows the scrolling instructions in all
  eight practice areas. It shows how to finish a lesson or reset guards
  and corrects the instructions for putting down a body.

- In Kurenai, the title, Options, Mission Select and Item Select now wait
  for their original loading steps before taking input. Switching bags in
  local co-op keeps the item screen ready.

- Kurenai’s English training tips now show your keyboard bindings for both
  sticks, walking, swimming, the map and combat. Menu controls keep their
  usual buttons after you remap an action.

- Keep flames, mist and foot splashes in the correct room when Kurenai
  co-op partners are separated.

- Restore the boss's forward jump speed after a dash attack or a rolling
  shuriken throw in Kurenai Episode 24.

- Keep Kurenai's practice and title buttons visible when both co-op bags are
  shown or the window is short. Skip the retry row until a session is running.

- Kurenai’s F7 randomizer and F1 audio lists now match the episode
  numbers in F6 and the command line. The launcher, window title and
  rooms distinguish mission branches such as 3A and 3B. Existing
  selections and audio files stay linked to the same episodes.

- Kurenai guards and bosses start a throw on the same tick that
  they choose the item. This corrects the aim and timing of the
  shuriken after a roll in Boss Practice 24.

- In Kurenai episode 3 co-op, losing Juzo as the pursuit camera
  starts no longer leaves a black screen after Game Over. In solo,
  **F6 → Retry current session** recovers from this rare wait.

- `play-kurenai` can reopen the last Kurenai ISO or prompt for one.
  Add `--quick` to open the F6 launcher. The shared `play` command
  with Kurenai and `--quick` now opens that launcher too. Use
  `--episode 0` to jump straight to the first mission.

- On the Kurenai desktop title, click **English menu guide** to
  see the current choice and PS2 buttons. Keyboard prompts follow
  your bindings. The title also offers a direct Tenchu 2 button.

- Kurenai co-op now releases a lock on a guard who has left your
  area, even while your partner can still target that guard.

- Pausing as the pursuit camera starts in Kurenai episode 3 now
  preserves the shot. Resume, Retry and Item Select wait for it
  to finish.

- In Kurenai, enemies carry their approach into a running jump.
  Standing jumps and missed quick draws keep the shorter travel.

- The desktop startup chooser offers **Connect Tenchu Kurenai…**
  and other missing games below your connected discs. A failed switch
  from the Gaisen title now leaves you on that title screen.

- Kurenai co-op now hides a distant player’s aura, ropes and weapon
  trails with the player in blocked rooms. Open passages still show
  the effects from both cameras.

- Open Tenchu Kurenai directly from the Gaisen, Tenchu 2 or Return
  from Darkness title screen. The desktop button asks for your ISO
  the first time. Press Right from RFD or Left from Gaisen to reach
  Kurenai. Its title screen also has buttons for switching back,
  opening Settings and launching a quick game.

- Kurenai’s English guide shows the current bag and stock counts for
  the selected supply, along with remaining capacity.

- Changing an F1 preference during a Kurenai recording keeps the
  viewer’s graphics on disk. Resuming play returns to that view.
  Joining a network room keeps the offline rewind timeline separate.

- Team Continue in Kurenai episode 9 returns both players to safety
  when one falls while the other is hanging over a collapsed floor.
  Climbing back onto solid ground still lets the team resume there.

- In Kurenai episode 16, an attack that carries the lead through a
  return gate during the spy scene now finishes the scene before
  changing rooms.

- Kurenai diagnostic and crash reports include both heroes, mission
  state and recent pad inputs. Reports saved while viewing a rewind
  clip include its original diagnostics.

- Kurenai maps follow the current objective in episodes 3, 7, 8, 10
  and 16. Shared scenes close both players’ maps.

- Kurenai substitution now uses the attacker’s last position when the
  attacker dies during the technique. A replacement guard in the same
  slot no longer redirects it.

- In Kurenai episode 16 co-op, the arena now opens when the spy scene
  finishes, even if the lead was already waiting at the gate.

- Kurenai rewind recordings now include the split layout, map marker,
  free camera scenery and player and weapon models. Turning recorded
  graphics off restores the viewer’s own choices, including text
  sharpness, widescreen and HUD size.

- In Kurenai co-op, Continue now takes the second player out of the swimming animation when the team returns to dry land. A deep-water return still lets both players swim.

- Shared scenes at the signs in episode 14 and the spy in episode 16
  now draw the correct room when the second Kurenai player triggers
  them far from the lead.

- Kurenai’s English guide explains all 61 training pages. It follows
  the current PS2 action assignments and shows which button cycles
  items. The remaining objective counts also fit narrow screens.

- In episode 14 of Kurenai, player two can trigger each sign scene
  while the lead waits near the start. The boss gate now waits for
  the final sign scene to finish.

- Older Kurenai snapshots taken during a paired fall now recover the
  missing character pose when loaded.

- Kurenai co-op hides a distant partner and their shadow when a wall
  blocks both the hero and the camera and the partner’s floor is missing
  from that view. Open doorways and shared paths stay visible.

- Rin’s aerial throw in Kurenai no longer stops the game when she or
  her target falls into a pit during the move. This fixes solo play and
  both co-op roles.

- The optional Kurenai English menu guide shows objectives for all
  18 episodes at Mission Select and on pause. It tracks remaining
  attackers and signs during the two counting objectives.

- The Kurenai English menu guide works in active network rooms. Player
  two can see player one’s selection, and exits that end the session
  show when both players will return to the lobby.

- In Kurenai co-op, guards now disappear from each camera when its own
  room timer expires. The second player can keep fighting a
  guard without making it appear outside the room on the first screen.

- Semimaru’s bite now deals damage once if he leaves on the same tick it
  hits. This applies to solo play and either player in Kurenai co-op.

- In co-op practice, player two now keeps pickups after a win even when
  the team skipped item selection. They carry into the temporary Story or
  All Missions run. Returning to the title restores the original campaign.

- The Kurenai English menu guide also covers training, pause, Continue,
  Game Over and results, including the different choices after each ending.

- Kurenai stops drawing guards and their shadows after their room becomes inactive. In episode 14 this fixes guards appearing in open air when both players leave a room.

- Kurenai has an optional **English menu guide** under **F1 → General**.
  It follows the current choice, including first-time setup, save prompts,
  mission branches, co-op bags and gallery pages. It shows the PS2 buttons
  for each choice and leaves the original Japanese artwork in place.

- Controllers that receive inputs while Kurenai is in the background now wait for those buttons and sticks to be released when the window regains focus.

- Kurenai ignores held buttons and tilted sticks when assigning a controller to either player automatically. The next fresh input still selects the controller.

- In Kurenai co-op, the final boss now reacts to the aim of the ninja who fired even when he is chasing the other player.

- Kurenai controllers with slight stick drift can regain control after
  closing settings or returning to the Android app.

- Kurenai co-op now lights player two and nearby guards with the lamps
  in their room when the players separate. Shared flames flicker together.

- In Kurenai co-op, nearby enemies now kick up dust and splash water
  when the other player is watching from farther away.

- Android now uses the complete right-stick axis pair on controllers
  with an extra Z axis. This restores both directions and lets input
  resume after switching apps.

- Reconnecting the second Kurenai controller after a pause can no longer
  trigger an old jump or attack after its normal input window has expired.

- Kurenai co-op maps now show a blue arrow for your partner on the same
  map page. Toggle it in F1 → Graphics → Partner on map.

- When you rebind a Kurenai gamepad or select a different controller,
  held buttons and stick directions stay inactive until you release
  them. This works on either player’s port.

- Kurenai co-op now plays actions, hits and item sounds near player
  two even when player one is across the map. Moving between the two
  cameras keeps a single voice playing.

- Holding player one’s L2 in Kurenai episodes 11 and 12 now hides
  the same effect layers as on the Japanese disc, even while paused.

- `render-kurenai` now accepts `--layout` and `--size`. Point
  `TENCHU_SETTINGS` at your F1 settings to capture widescreen, split
  layouts, model choices and other visual preferences.

- Kurenai startup, overwrite and retry prompts now wait for the original
  card checks. Changing profiles during a pending transfer cancels it
  before it can affect the newly selected slot.

- Kurenai Boss Practice and Boss Survival now finish normally if
  you use F1 to edit actors just after the last hit.

- In Kurenai co-op, doors, fires and other stage sounds follow the
  nearer player’s camera. Story scenes keep a single listener.

- In Kurenai episode 28, a boss added with F1 can no longer take
  over the original boss’s attack camera.

- **F1 → Movement → Stay sheathed for unarmed kills** lets Rin keep
  her weapon stowed through front, overhead and uneven-ground single
  stealth kills in local play.

- Moving a player with F1 during a Kurenai boss scene now keeps
  the scripted camera running and releases it when the scene ends.

- The Kurenai results screen shows how long you were detected beyond
  the 15-second grace period even after the points penalty reaches 999.

- Kurenai co-op now keeps both views together during the episode 28
  boss scene when a bolt lands after the gunner falls. Retry releases
  the earlier camera lock for both players.

- Kurenai’s **F1 → Teleport / actor** page lets you change individual
  patrols in solo and local co-op. Save a lineup for each episode,
  layout and difficulty. States and recordings keep their own lineup.

- The second scene in Kurenai Playhouse selection 13 now starts with
  its own sky, wind, fog and cloth animation.

- Kurenai now waits for the Japanese result screen and ability artwork
  before showing awards. The corrected timing also affects which bonus
  items you receive.

- Kurenai keeps the gameplay and story cameras’ focus distances
  separate across cutscenes and restores both from new savestates.
  In co-op, both players can see the boss’s victory pose when one
  hero falls just after the other.

- Kurenai bosses now play the victory pose and camera after defeating
  a hero. The surviving partner can interrupt the pose in co-op.

- Kurenai’s follow camera switches to indoor framing at the original
  room boundaries, including in reused arenas. Each co-op view follows
  its own player’s room.

- Kurenai keeps the correct health bar for shots that land after the
  shooter has left play. A new state containing that shooter’s details
  needs an updated build.

- Kurenai’s fog now follows the active camera through scene changes,
  Continue, Boss Practice and Survival. Older builds cannot load a new
  state captured during a Boss Practice pause retry.

- Kurenai’s opening, attract movie, Story narration and results screen
  follow the Japanese process timing when starting or returning from a movie.

- **Rin voice** and **Ayame voice** under Kurenai’s **F1 → Player
  model** change action sounds independently. Story dialogue and narration
  keep their original voices.

- Replacing a guard in Kurenai practice clears the old lock-on health
  bar on both screens. An active lock on a different guard stays visible.

- Kurenai’s **F1 → Player model** lets you swap or hide Rin’s and
  Ayame’s drawn blades separately. The choices stay on this device
  and leave reach, damage and timing unchanged.

- Kurenai Playhouse now checks player one’s held L2 when starting a
  scene and restores the gallery music as the selector returns.

- In Kurenai episode 3, moving the pursuit target in F1 preserves the
  patrol. The actor panel warns when a second copy would break the mission.

- The Kurenai Start prompt now stays on screen through the button press.
  Attract movies also start on the Japanese title screen’s original timing.

- Kurenai’s F1 Move and Defeat wait until the hero finishes reacting
  to a guard escaping a throw.

- **F6 → Rin supplies** and **Ayame supplies** now pack Kurenai practice
  missions. Both bags return on retry. Hosting from practice copies the
  starting supplies into the room without spending campaign items.

- Kurenai network missions offer 31 starting supplies across the two
  heroes. Bags follow the hero when switching the lead. Rooms honor each
  item’s carry limit and leave the offline campaign’s stock alone.

- Kurenai co-op players can lead two-way gate travel in episodes 2,
  5 and 6 and through a second pair of gates in episodes 7 and 8.
  The original story locks and boss transitions still apply.

- Kurenai practice spawns and reinforcements no longer inherit attacks
  or health displays from a removed enemy while its shot is still active.

- Kurenai wound marks, motion rules from local artwork packs and
  benchmark scenes use the player models selected in F1.

- Kurenai Mission Select, Boss Practice and Survival now fade in from
  black without a flash of the full menu.

- Either Kurenai co-op player can lead the team through the two-way
  gate in episode 4. Player one still triggers the pursuit in episode 3
  and the boss entrance.

- **F1 → Player model** in Kurenai lets either hero wear any of the
  eight player outfits on your disc. Each choice is local and leaves
  equipment, armor protection and campaign unlocks unchanged.

- Kurenai co-op now lets either hero use two-way gates in episodes 0,
  1, 7 and 8. Crossing a gate while the other hero is near a room boundary
  no longer lets the old room interrupt the trip.

- Kurenai bosses release an automatic block when the attacker’s combo
  ends, even if the other hero has already started swinging.

- **F1 → Persistent effects → Death pools beneath heroes** in Kurenai
  hides player pools on land and in water while keeping guard pools.
  Both players’ pools remain visible by default.

- **F1 → Graphics → Local split screen** in Kurenai can stack the two
  co-op views or automatically choose the larger fit. Side by side remains
  the default. Mouse picking and actor labels follow each camera.

- Either Kurenai co-op player can lead the party through two-way gates in
  episodes 15–17. Both heroes wait for active grabs or hooks to finish.
  Returning through a narrow gate now gives them room to stand apart.

- Kurenai fast-forward returns to normal speed at Pause, Continue, Training
  selection and round results. Accelerated movies also yield between frames
  to keep the controls responsive.

- Kurenai’s PS2 character shadows and sky shadows now have separate F1
  switches. Auto-optimise can lower the cost of character shadows without
  removing shadows from scenery.

- Spinning tops in Kurenai keep the thrower’s direction after the thrower
  leaves the area. Turning player one no longer redirects the drop.

- Both Kurenai co-op players can cross the connecting pool passages in
  episodes 7 and 8, including simultaneous trips in opposite directions.

- F1 Reset now restores the right armor and skills for both Kurenai heroes
  after loading a state or a recording with a different lead.

- Co-op heroes can crawl through Kurenai passages independently.
  Each camera follows its own player through turns and return trips.

- In Kurenai co-op, a volley fired overhead follows the intended hero even
  when the archer leaves the fight before the bolts come down.

- Removing F1 skill grants in Kurenai Training restores the course
  restrictions for each player. Saved skills remain available outside Training.

- Kurenai now combines the offline simulation and cutscene speeds. Max and
  Unlimited can advance more than eight ticks per redraw. F4 steps one
  tick at every speed. Main menus and online games retain normal timing.

- Kurenai Training keeps completed lessons and the final reward through
  **F6 → Retry**. A fresh quick launch during Story Training returns to
  the title without writing practice progress to the campaign.

- Kurenai cameras, aiming and hit positions now use the same rotation
  calculations as character poses. Thrown weapons keep their aim
  correction separate from the owner’s facing.

- Kurenai now uses the game’s inverse cosine for grappling hook pitch,
  character animation and swinging equipment. Opposite-sign rotation
  keys can blend without dividing by zero.

- Kurenai movement, moving walls, sliding doors, wind and animation
  blends now use the Japanese game’s sine and cosine calculations.
  This keeps small differences in the host math library from changing
  those updates across platforms.

- In Kurenai, a spinning top can still deliver its delayed hit after
  the guard leaves the area. The victim’s health bar now shows the
  damage and the other co-op player’s health stays unchanged.

- Kurenai now uses the Japanese game’s direction calculations for
  movement, stealth, guard sight and camera turns. This fixes cases
  where a guard directly beside the player fell outside stealth range.

- In Kurenai co-op, an attached Haze Guruma now follows the other
  player over a ledge. Detonating it during a fall places the blast
  on the moving target.

- Kurenai keyboard players can press **G** for L3. Hold R1 and tap
  L3 to use Rin’s or Ayame’s unlocked hiding skill. Reassign L3 in
  **F1 → General → Controls**. Left Alt still controls walking.

- Arrows and Haze Guruma charges now stay attached when a Kurenai
  guard leaves the active area. R3 detonates the charge at the guard’s
  position, and a returning archer can finish the shot.

- Kurenai now ignores new pause and reset requests during Survival
  and Boss Practice transitions. Resetting at Time Up could previously
  discard a pending record.

- Fixed sinking or floating feet after using a disguise in Kurenai.
  Foot placement now follows the active outfit and motion for both
  heroes and guards.

- A Kurenai guard in a co-op grab now stays active while either hero
  can see the guard’s room. The original target keeps the grab until
  it finishes.

- Kurenai artwork packs can add movement to character meshes through
  **F1 → Secondary motion**. The [artwork guide](docs/kurenai-artwork.md#secondary-motion)
  includes an example for Rin’s starting outfit.

- Kurenai now restarts Survival and Boss Practice on the correct
  frame after choosing Retry on the defeat screen.

- Fixed a Kurenai crash when a guard moves out of the active area
  during a grab. Throws can still deal damage as the guard leaves
  the room.

- In Kurenai co-op Survival, a lethal grab that finishes after the
  timer expires now leads to the defeat screen and retry controls.

- In Kurenai co-op, a hero can keep swimming, using a snorkel, or
  crawling while the other turns a revolving wall. Loading a new area
  still pauses both heroes.

- Fixed black patches on Kurenai scenery near the edge of the screen
  on OpenGL, including the bridge in episode 3.

- Kurenai door peeks and directional room transitions now use the
  hero’s current facing on the frame a turn finishes.

- Heroes and guards moved out of a pit with Kurenai’s F1 tools can
  take hits again after landing.

- Kurenai Training keeps controls locked while replacing guards
  after an early reset. Both heroes now see the simulated noise in
  Lesson 7.

- In Kurenai story scenes, projectiles stuck in a hero now follow
  the moving character and disappear with a hidden partner.

- Kurenai’s F1 player trail now shows both co-op routes in both
  views, with gold for player one and violet for player two.

- In Kurenai local co-op, use **Practice player** to choose who
  teleports, whose coordinates to copy and who gets the shadow preview.
  Click in either view to move the chosen hero.

- Attached arrows, shuriken and Haze Guruma now move with Kurenai
  heroes on the first frame after a warp or skipped scene.

- Pausing as the grappling rope first goes taut in Kurenai now
  anchors it to the hero’s hand in both views.

- Kurenai ends both heroes’ active weapon strikes as soon as a
  cutscene takes over.

- Kurenai co-op no longer spends a second Easy continue when both
  heroes fall into a pit a few frames apart.

- Moving a fighter in Kurenai’s F1 menu now cancels the hit at
  their old position. A boss defeated through F1 can no longer start
  a counter at zero health.

- Kurenai Mission Select shows a blank medal for invalid ranks on
  imported cards. The saved rank stays intact.

- Moving a Kurenai hero with F1 while the game is paused now clears
  the interrupted hook, rope or return tether from both views.

- Kurenai network rooms let you pick Rin’s and Ayame’s outfits.
  Armor reduces damage. A restart keeps both choices.

- Continuing on Easy in Kurenai now clears blood from the previous
  attempt in solo and co-op.

- In Kurenai co-op, one hero can aim and release the grappling hook
  or catch a ledge while the other turns a revolving wall.

- Kurenai online co-op keeps both players in sync when they use
  different settings for blood effects and footprints.

- Kurenai’s **F1 → Weather** page can preview up to an hour of weather
  in both views. Saves and rewind keep the chosen weather time.

- In Kurenai, a boss counter now replaces the previous attacker as
  the source of damage when the counter lands.

- Kurenai returns the right number of items when you cancel a throw
  after changing **Reduce item counts** or loading a state mid-aim.

- Retrying Kurenai Boss Practice or Boss Survival during a weapon
  clash now returns to the fight without a missing-opponent error.

- Kurenai keeps delayed caltrop hits tied to their owner. They no
  longer put blood on the other hero’s weapon during substitution.

- In Kurenai co-op, a falling partner can still see the lodged lance
  and its shadow. Interrupting a rotating wall now resets it immediately,
  including during pause.

- In Kurenai, choose **F1 → Lighting → Preview model shadows** to
  see characters and weapons cast shadows on scenery. Both cameras
  share the movable light. Ending the preview restores your lighting.

- Kurenai pauses the partner’s fire and status effects while a story scene hides them, then resumes the same effects on return.

- Kurenai keeps poison and fire effects on guards outside the active area and clears their blood effects before reusing a Survival slot.

- When both Kurenai players reach the same item, player two can take
  it if player one is full or cannot use it. Both heroes now receive
  their own version of supplies dropped during an interrupted throw.

- In Kurenai, **Distant scenery** shows sliding doors, revolving
  walls, ships, lanterns and mission markers with F2 and **Always
  load all areas**. Broken objects and collapsed floors stay that way.

- Kurenai’s **Blood runs down surfaces** now follows fixed walls and
  slopes. Both cameras and rewind keep the same trails.

- Kurenai now finishes picking up a dropped bow or polearm when its
  owner disappears. Interrupted pickups and guards reaching for rice
  leave another player’s new item alone.

- In Kurenai, removing a guard in F1 as a grab or clash begins no
  longer interrupts play. Defeated guards finish their death animation.
  Both co-op players can lock onto the next enemy at the same time.

- Kurenai hit effects now follow the attacker’s animation during a turn.
  Ground shockwaves also turn with the target.

- Hits on an armored bear in Kurenai now play the impact sound and
  show blood or sparks when the bear survives the attack.

- Kurenai’s explosive kunai attack now finishes if its target dies
  mid-jump. The fight no longer stops when the boss releases the blades.

- Survival retries in Kurenai now return control to a player who was
  using substitution. A full item list or cleanup during substitution
  no longer interrupts the return or hides someone else’s item.

- Kurenai traps now vibrate the controller of the player who placed
  them, even if that player is using substitution when they go off.

- **Stain wounded models** now follows hits on heroes and guards in
  Kurenai. Marks follow the animation, camera detail level and rewind.

- **Blood diffusion in water** and **Blood drift with water** now work
  in Kurenai’s shallow waterways. Both views follow the same marks.
  Modern High and Ultra use four seconds of diffusion.

- An injured guard in Kurenai can alert nearby guards as soon as the
  hit lands. Quiet kills still leave them undisturbed.

- Kurenai guards and bosses can finish an attack if round cleanup
  removes their ammunition. They no longer fire another actor’s item
  when the game reuses the slot.

- A Kurenai guard defeated by poison or Semimaru while the attacker is
  using substitution now earns the right kill credit in solo and co-op.

- Kurenai’s character selector and results screens now show the active
  outfit for Rin and Ayame, including after you load a campaign.

- In Kurenai, moving a hero with F1 and immediately aiming again no longer
  leaves a second grapple or a set of throwing blades in their hand.

- Kurenai’s **Blood on weapons** now coats 19 blade models after direct
  strikes. F1 controls coverage, flow and whether to stain only the metal.
  Stowing keeps the mark. Changing weapons clears it.

- Kurenai guards now wait for the route fade or loading pause to clear
  before reacting to poison. Normal background loading leaves them active.

- When a projectile hits the other player in Kurenai co-op, the thrower
  now briefly slows too. A reflected shot uses its new owner.

- A Kurenai spread throw can no longer fire the other player’s grapple
  when both use items during Training cleanup.

- **Flame heat shimmer** now works above visible Kurenai torches, candles
  and lanterns. Both split-screen cameras use their own depth buffers.

- Moving either hero or a guard with F1 now moves weapons, hair and cloth
  immediately in Kurenai, even while paused. Old blade trails disappear.

- Kurenai Survival now scores a smoke bomb correctly when Rin recovers
  it after a hit interrupts either player’s throw.

- **Metal weapon reflections** adds sky and lamp highlights to Kurenai
  blades and weapon tips in both views. Modern High and Ultra enable it.

- Kurenai’s **Corpse blood smears** option leaves a short trail when a
  fallen body slides through retained blood. The trail stops on lifting.

- Repeating Kurenai’s projectile lesson no longer stops play when a throw
  starts during item cleanup. An interrupted throw still costs ammunition
  and leaves the other player’s grapple intact.

- Kurenai guards can use medicine again after finding a loose dose. Finding
  a suspicious item now alerts the other guards.

- Kurenai now keeps F1 supplies separate from campaign stock and Survival
  bonuses when either player recovers a dropped or interrupted item.

- In Kurenai co-op, throwing many items no longer removes the other
  player’s held weapon, aimed grappling hook or active rope.

- Kurenai’s **F1 → Persistent effects** adds optional wound drips,
  spurts and death bursts. These effects follow the character in
  both views and through rewind.

- Kurenai now supports **F1 → Sky lighting** and **Time of day**.
  Both views share the sun, moon and stage clock. The cycle lights
  outdoor characters and scenery, colors fog and adds glints on water.
  Modern High and Ultra start at 22:00.

- Fixed a Kurenai co-op interaction where Ayame aiming a hook could
  cancel Rin’s cord kill and cost the team its stealth score.

- Kurenai now honors **Remember item counts** when starting or
  retrying Boss Practice, Survival and Boss Survival.

- Kurenai Boss Practice now stops the clock on the finishing hit
  even when you pause on the same frame. This can save a tenth of a
  second on the recorded time.

- Rin’s cord now stays attached to her hand during the pause on a
  successful Kurenai stealth kill in solo play and either co-op slot.

- **F1 → Persistent effects → Bloody footprints** now works in Kurenai
  for both heroes and guards. Each sole leaves a fading trail after
  contact with a retained floor mark or pool.

- In Kurenai co-op, player two now rejoins after the three-boss fight
  even if you pause as it ends or a controller disconnects.

- In Kurenai co-op, a disguise, substitution or combat flash now
  covers the affected player’s view. The other player can keep aiming.

- In Kurenai, **F1 → Persistent effects** can fit retained floor marks
  and pools to slopes and ledges. Both cameras use the original texture
  and size of each patch.

- Restarting a Kurenai timed round at full health clears bleeding for
  both players. Continuing to the next Boss Survival fight preserves
  existing wounds.

- Kurenai Survival now counts earned supplies when you edit a bag
  in F1. Adding items no longer inflates the score or blocks results.
  Protected story items take up their usual inventory slots.

- In Kurenai co-op, starting a story scene releases the other
  player’s grappling hook. The partner can rejoin after the scene
  even when they were aiming as it began.

- Kurenai’s autumn maps now have optional windblown leaves. Adjust
  the amount under **F1 → Contact effects**. Modern High and Ultra
  enable the effect.

- Kurenai’s **F1 → Movement** lets you choose a stealth-kill animation
  for either hero. Single kills on level ground use the selected pair
  while mission scoring follows your approach.

- Fixed Kurenai co-op scoring after a lethal hit from a teammate’s
  shuriken, bomb, mine or fire scroll. It no longer counts as an enemy
  kill or removes the no-kill bonus.

- Nearby explosions now shake each Kurenai co-op camera in range,
  including player two’s. Distant cameras stay steady.

- Kurenai’s **F1 → Model refinement** now includes **Vegetation volume**
  and **Varied tree shapes**. Modern High and Ultra use the original stage
  textures to add depth to grass, flowers, shrubs and tree branches.

- Using a substitution doll or warping in Kurenai co-op no longer
  resets the other player’s camera while they’re looking around.

- Fixed missing Kurenai scenery after using F1 to teleport past room
  loading triggers. The fix covers solo play and both co-op cameras.

- In Kurenai, heroes and guards can kick up settled snow and splash
  through rain puddles. Use **F1 → Contact effects → Footstep / landing
  scatter** or choose Modern High or Ultra.

- Kurenai’s **F1 → Contact effects** now adds droplets and ripples
  where a character hits water. Modern High and Ultra enable them.

- Kurenai movies preserve both players’ button history and repeat
  timing. Releasing and pressing Start again after using F1 skips the
  movie without leaking the press into gameplay.

- In Kurenai co-op, one player drowning no longer interrupts the
  other player’s camera during a defeat.

- In Kurenai co-op, the short fade after a throw now stays on the
  player who performed it. Shared story transitions still cover both views.

- Kurenai characters, clothing and props now line up with the PS2
  subpixel grid. This improves clipped edges and texture alignment.

- Disconnecting the second controller in Kurenai now stops that player’s
  inventory from repeating the last direction.

- Kurenai’s **F1 → Persistent effects** can retain floor marks and pools
  in both views. Set a fade time, count limit or memory budget and clear
  the marks during play. Save states and rewind preserve the history.

- Fixed two Kurenai Options crashes when an imported save has
  an incomplete button layout or an out-of-range volume.

- In Kurenai co-op, finishing a throw or stealth kill now releases the
  correct camera while the other hero’s technique continues.

- With **Unarmed attacks while sheathed** enabled in Kurenai’s F1
  Movement settings, both heroes can use Rin’s three standing strikes
  without changing their equipped weapons.

- After closing F1 or another host menu in Kurenai, a fresh button
  press now registers on the first gameplay tick.

- **F1 → Secondary motion** adjusts hair, costume ties and accessories
  in Kurenai gameplay and in-engine scenes. Modern High and Ultra
  enable these effects.

- A boss counter in Kurenai co-op now catches only the first attacker
  when both players strike in quick succession.

- Kurenai now pauses when player one’s controller disconnects,
  including when the game has to wait for a scene change to finish.

- In Kurenai co-op, pressing Start or a direction on the second
  player’s item screen now takes effect even if the first player
  has an older button press buffered.

- **F1 → Movement → Draw / sheathe weapons** lets each Kurenai
  player use H or R3 to draw or stow weapons. You can adjust speed,
  visibility to guards, blocking and incoming damage while stowed.
  Remote bombs take priority.

- Using **Kill selected actor** on the bowgun boss in Kurenai episode 28
  now triggers the surviving boss’s second phase.

- **F1 → Lighting → Shadowed scenery lights** in Kurenai lets up to eight
  lights cast shadows from fixed scenery. Both cameras share the shadows.
  Modern High uses six lights and Ultra uses eight.

- Kurenai now supports **F1 → Weather → Snow footprints**. Both heroes and
  patrolling guards leave tracks on snowy ground. Adjust **Fresh-snow burial**
  or clear the tracks in both views without clearing the snow.

- Fixed a Kurenai restart error when a boss grabbed either hero during
  the fade after confirming Retry.

- When a blocked item placement returns supplies to a full Kurenai
  inventory, the player now sees the pickup icon.

- Kurenai waits for player two’s death or substitution to finish before
  opening the shared pause menu.

- Kurenai network rooms can start Boss Practice, Survival, Boss Survival
  and Training. Each player gets a separate camera during play.

- In Kurenai’s co-op boss fight with the bowgun, the supporting shooter
  targets the captive during both volleys and can switch back to the
  closer hero after release.

- Kurenai’s **Dynamic lighting** now lights opaque scenery in both views.
  Adjust lamps, fire and explosions, flicker, ambient brightness, light
  radius, intensity and the number of lights per region.

- A Kurenai boss can grab only one hero with a single-target strike.
  A successful grab no longer pulls the other player into the same move.

- Kurenai’s swimming hook now uses the correct release height when a low
  anchor follows a wall exit.

- Kurenai’s F6 launcher now opens Boss Practice, Survival, Boss Survival
  and Training before you unlock them. Use episodes 21–39 to play or
  render those stages directly from the command line.

- Both players can practice all eight Kurenai Training lessons together.
  The instructions use a shared screen. Each player gets a camera, lesson
  equipment and HUD when the lesson starts.

- Kurenai’s **Roof runoff** and **Roof drip amount** settings add rain
  flowing down fixed roofs and dripping from eaves in each view.

- Removing Semimaru’s target in Kurenai’s F1 editor no longer stops
  the game. He returns to Ayame until his next search, even when she’s
  player two.

- Kurenai now supports local co-op in Boss Practice, Survival and Boss
  Survival. Both heroes keep their own supplies and share a round timer.
  Co-op clears count toward unlocks. Solo times and scores stay separate.

- Kurenai’s camera now follows ledge contact immediately after a grapple.
  A previous ceiling or corner throw no longer pulls the camera off target
  when aiming the hook from deep water.

- Kurenai’s actor editor keeps mission and practice targets available
  while the game needs them. **Kill selected actor** can still trigger
  their normal defeat sequence. Spawning guards now waits for elimination
  and boss setup to finish when extra actors would block the mission.

- Kurenai now supports **High-detail heroes**, **Character surfaces**,
  **Character contours** and **Smooth model lighting**. Modern High and
  Ultra refine nearby characters in both views.

- Kurenai’s water settings can smooth waterfalls and add foam and spray.
  Scenery blocks the spray independently for each camera.

- Kurenai’s ceiling-grip warning resumes at the correct stamina level
  after throwing an item.

- Kurenai supports right-button mouse drag for the follow camera and
  aiming. Enable **Mouse camera** in **F1 → Movement**.

- In Kurenai episodes 0 and 15, boss health and timer events now let
  player two finish a grab before taking control.

- Shared Kurenai shortcuts now wait for both players to finish a grab
  or resolve a defeat. Travel no longer revives player two for free.

- **F1 → Movement → Start aiming toward camera** can now turn each
  Kurenai hero toward their own view for manual look, grapple and aimed
  items. Quick throws keep their original direction.

- Kurenai keeps the camera facing the corner while either hero throws
  items from cover or scatters caltrops, then returns to the wall.

- Fixed an episode 12 co-op crash when player two was holding the last
  boss as the other two fell. The scene now waits for the grab to finish.

- Kurenai’s **F1 → Water** controls add optional ripples, sky highlights
  and reflections from local lights. Each camera gets its own view.

- During Kurenai’s pursuit mission, grabbing the target as player two now
  delays the event camera just as it does for player one.

- In Kurenai, **F1 → Contact effects → Detailed rope / hook** draws a
  smoother hook and a braided rope along the game’s grapple path. The
  rope stays visible during pause.
  Modern High and Ultra enable it.

- The Kurenai grappling hook stays in the player’s hand while aiming at a
  valid anchor.

- Kurenai now matches the disc’s held and paused item visibility for
  samurai shuriken, interrupted scrolls, flying darts and grapples.

- In Kurenai co-op, a grab in the pursuit mission stays active when the
  other player crosses into a different room.

- Kurenai’s **Weather mist** setting adds haze in rain and blizzards. Each
  split-screen view takes nearby shelter into account.

- Either player can finish standing up after a Kurenai boss throw
  even if the attacker disappears before recovery ends.

- **Modern gunfire** under **F1 → Contact effects** adds directional
  flashes, smoke and character lighting to Kurenai's bamboo gun and cannon.

- Kurenai now uses the PS2 launch directions for thrown caltrops.
  The random draw still occurs before each caltrop is initialized.

- In Kurenai co-op, either hero can recover from the episode 14 rear
  hold after a rescue even if the attacker leaves during the release.

- Kurenai now shows wet stone, sky highlights, puddles and snow buildup
  on exposed scenery. Adjust these effects under **F1 → Weather**.
  Split-screen and network views use the same stage weather clock.

- In Kurenai, attached arrows, bells and sticky bombs stay on the guard
  when they go out of range or a player carries the body. They disappear
  when the guard leaves the mission.

- Removing a body through **F1 → Teleport / actor** in Kurenai now
  prevents either player from getting stuck trying to lift it.

- Kurenai adds **Modern sparks** and **Spark amount** under **F1 →
  Contact effects** for blocks, deflections and weapon clashes in either
  view. Original and F8 preserve the disc effects.

- In Kurenai, arrows stop at the point where they shatter a prop.
  Fire arrows explode there even if the prop has already disappeared.

- Kurenai keeps inventory taps separate from movement, including when
  W and Up are pressed together. Gamepad buttons assigned to movement
  now move the intended player while the D-pad selects items.

- Kurenai checks the camera at launch for aimed projectiles, including
  shots fired while crawling. Each co-op camera is tracked separately.
  Development savestates and rewind clips now require `kurenai-jp-19`.
  Regular campaign saves remain compatible.

- In Kurenai co-op the second boss now sidesteps an incoming bowgun
  volley based on the hero it threatens, even if the bosses switch targets.

- In Kurenai’s custom audio editor, **Show shared weather** makes rain,
  wind and thunder available for replacement across games. Kurenai-only
  exports keep these shared sounds separate.

- After a co-op clash ends, Kurenai can finish the recovery animation
  even if F1 removes the opponent before the hero returns to neutral.

- Kurenai’s optional weather adds rain, wind and delayed thunder with
  independent volume controls. Shelter quiets the loops, and F8 switches
  back to the original sound mix.

- Kurenai co-op separates both heroes at the entrance to episode 13
  when a nearby wall leaves space on the other side.

- Kurenai waits for a fatal grab to finish before letting F1 remove
  the victim. This prevents a crash during the throw.

- Kurenai’s samurai now show a shuriken while holding it. Interrupting
  a flute attack no longer drops a dart the player can collect.

- In Kurenai co-op the overhead bowgun volley now follows the boss’s
  target when the bolts begin to fall. The four surrounding shots
  stay centered on that spot even if the boss switches targets.

- In Kurenai, reflecting an incoming shot now credits the defender
  immediately. A successful deflection no longer opens the shooter’s
  life gauge as if the player had taken damage.

- Kurenai now resolves dart and gunshot hits after the shooter leaves
  the room. Thrown items follow the animated release angle, and enemies
  aim shuriken and cannon shots at the target’s height.

- Kurenai adds **F1 → Persistent effects** for hit spray, floor marks
  and death pools. Choose the style, color, amount and pool size.
  Modern High and Ultra use the Modern style. F8 shows the originals.

- **F1 → Weather** in Kurenai adds clear skies, rain, snow, storms,
  blizzards and changing weather. The effects follow both cameras and
  rewind. F8 restores the disc weather.

- In Kurenai co-op, interrupting the other hero’s weapon clash now
  gives the attacker the hit vibration, brief slowdown, disguise
  break and blade effects.

- During turns in Kurenai, throws, carries, and weapon clashes now
  follow the facing of the character’s animated body.

- Kurenai’s paralysis ring now surrounds the hero caught by the spell
  in co-op, including when player two takes the hit.

- Kurenai supports **Scale2x** and **Scale4x** under **F1 → Visual
  assets → Texture reconstruction** in both cameras. Local PNGs
  keep their own resolution. F8 restores the original textures.

- Kurenai now uses the PS2 camera angle for directional attacks.
  This corrects combo selection on steep views. Rolling off a roof
  no longer catches an edge a tick early, and airborne boss counters
  no longer inherit status effects from a previous hit.

- Kurenai co-op keeps water and animated textures moving in both
  rooms when the heroes separate. Interrupting a revolving wall with
  a scene or an F1 move releases its rider.

- In Kurenai co-op, animals and stage hazards react to either hero.
  Two players can no longer claim the same guard during a grab or
  weapon clash. Removing a boss during a rear hold releases the hero.

- Either Kurenai hero can open a shared sliding door and start a
  nearby guard conversation. Hiding one hero no longer clears the
  shared alert while the other is visible.

- Kurenai adds **Surface depth** and **Depth strength** to F1 Graphics.
  Modern High shades grain and seams. Modern Ultra adds parallax on
  nearby surfaces. Auto-optimisation can disable the effect.

- Kurenai now checks for a nearby ledge when a grappling pull hits
  a roof. Both heroes can catch the edge when controls are enabled.

- Kurenai now supports **F1 → General → Restore defaults**. It resets
  shared preferences and debug tools without changing mission progress
  or either player’s equipment.

- **F1 → General → Performance charts** now shows live CPU and GPU
  timing in Kurenai, including split-screen. The FPS counter also
  shows the current mission tick.

- Kurenai keeps disguise lighting on costume changes, uses the second
  face palette in the final episodes and clips both character selector
  and Monzen backdrops with their own cameras.

- **Smooth model motion** under **F1 → Graphics** now works in
  Kurenai. Modern High and Ultra smooth both heroes, their equipment
  and gameplay cameras between ticks in solo and co-op.

- Loading and rewinding Kurenai co-op states now work while player
  two is disguised, including compatible earlier disguise states.

- Kurenai’s **F1 → Image effects** adds distance fog colors and
  atmospheric haze. Both work with split-screen and edge anti-aliasing.

- Kurenai bosses now wear the correct outfits in gameplay and
  cutscenes. Some early All Missions development states with custom
  supporting outfits may no longer load. Campaign saves still work.

- Clipped Kurenai scenery now stays aligned with the PS2 camera
  during shake and changes of lens.

- Fixed overlapping Kurenai save and load sounds, option preview
  volume, and the timing of random changes in menu sound pitch.

- **F1 → Image effects** now works in Kurenai, including bloom,
  contact shading, color controls and sharpening. Co-op views are
  processed independently. Automatic tuning can reduce these effects
  on supported graphics adapters.

- Removed thin dark seams at water edges in Kurenai, including
  when edge anti-aliasing is enabled.

- Fixed Rin’s mask in co-op, including the missions where she
  removes it. Enemies start with their scripted facial expressions.

- Bright Kurenai particles and distortion effects now use the full
  PS2 alpha range, including in split-screen and with anti-aliasing.

- Kurenai keeps stage props visible when cutscenes reuse a slot,
  including episodes 7 and 8. Older development states and rewind
  clips are incompatible. Regular campaign saves still load.

- Kurenai’s **Cinematic stealth-kill camera** smooths the transition
  into and out of stealth shots, including both co-op cameras.

- Kurenai supports **Music while paused** during offline missions.
  F3, F1 and switching windows can keep the music playing while
  gameplay and effects stay paused.

- Kurenai now draws each hero’s equipped outfit and armor in both
  co-op views and in Playhouse. Weapons follow the gallery scene’s
  hand changes.

- **F1 → General** in Kurenai lets you freeze the scene before Game
  Over or keep watching the guards. Time spent watching leaves the
  retry and saved state unchanged in solo and local co-op.

- Close walls and floors in Kurenai now clip at the PS2 camera
  boundaries, including separate views in co-op and widescreen.

- Rewinding Kurenai no longer advances the next choice in a set
  of custom sounds or music tracks.

- A guard caught by Rin’s rope in Kurenai co-op stays attached
  to her attack when the other player comes closer.

- Kurenai quick launches now respect the saved effects volume.
  Restoring a state preserves the episode’s music selection and
  clash sounds. Earlier development states and recordings are
  incompatible. Regular campaign saves still load.

- **F1 → Movement** in Kurenai adds Circle and R1 stance choices
  and an optional Back + attack shortcut for Rin and Ayame’s spin
  attacks. Your in-game button layout stays intact.

- Co-op pickups now respect each hero’s equipment. Ayame leaves
  Rin’s rope for her, preventing a crash on a snare hit. Shared
  supplies use the receiving hero’s variant.

- Kurenai co-op now waits for player two to release a carried body
  before starting a story scene.

- Ambient sounds in Kurenai now start at the right time when a
  cutscene moves the player, including the openings of episodes 7 and 8.

- Corrected overly bright flashes during Kurenai clashes and the
  strength of additive and subtractive effects.

- Fixed a guard in Kurenai taking the wrong amount of damage and
  losing track of the attacker after eating poisoned rice.

- **F1 → Simulation** in Kurenai now lets Coward guards and witnesses
  call for help from cover. You can set the group size and population
  limit. In co-op, new guards stay out of sight of both players.

- A Kurenai boss who survives Ayame’s Last Arcana now uses the
  correct grapple animation on the next grab.

- **F1 → Enemy behavior** in Kurenai adds guard profiles, per-guard
  overrides, patrol and lookout controls and optional Watchman
  shuriken. Overrides and remaining throws survive saves and rewind.
  Earlier Kurenai development states and recordings are incompatible.
  Campaign progress is unchanged.

- Nearby Kurenai item sounds share loop channels according to the
  last model positions seen by each player’s camera.

- Kurenai fog uses the scene depth after water and shadows, including
  each sample when edge anti-aliasing is enabled.

- Kurenai draws the cockpits, minimaps and clash flashes after the
  scene filters. In-engine scenes show the original cinematic bars
  under the captions unless **Hide cinematic bars** is enabled.

- In Kurenai co-op, enemies can finish a borrowed animation after
  switching targets. Both heroes now share the loaded motion data.

- Kurenai updates looping item sounds before movement. F1 sound
  markers identify the channel, effect and playing voice.

- Water distortion in Kurenai now samples the finished surface in
  both views, before the moon and particle sprites are drawn.

- Rin can finish a jumping strike against a boss without
  switching to his ground grapple.

- In Kurenai co-op, paired moves keep the correct hero even when a
  guard was following the other player. Only one hero can pick up
  the same body at a time.

- Training guards in Kurenai can get back up after a knockdown in
  the third lesson.

- Kurenai combines scrolling clouds on the original 256×256 sky
  texture before tinting the dome in each view.

- Kurenai whistle calls play the appropriate sound and alert guards
  when the motion or reusable item triggers the call.

- Rin’s jumping finisher carries its opponent into the paired attack.
  Both fighters now land and recover separately.

- Kurenai adds a walking threshold under **F1 → Movement**.
  Hold Walk to slow down without changing combat inputs.

- Kurenai now allocates voices and positional effects before stealth
  cues and samples pitch changes before weapon highlights.

- Kurenai adds **Edge anti-aliasing** for 3D scenes in F1 and
  benchmarks. Modern High requests 2× and Ultra requests 4×.
  Close-up scenery now keeps partially visible surfaces in view.

- Kurenai adds optional **F1 → Bleeding** with separate wounds and
  bandages for each local player. Select a bandage with the D-pad or
  press B to treat a wound.

- Kurenai releases a hero’s grip when leaving a ledge. Music volume
  changes take effect at the next sound transfer. Rewind clips and
  mid-mission states now require `kurenai-jp-11`. Campaign files
  remain compatible.

- Kurenai now updates faces and hands during damage, stealth
  attacks and paralysis. The Gallery, title and mission menus resume
  at the correct point after movie playback.

- Kurenai network rooms let you choose the lead hero and pack a
  separate bag for each player. Retry restores both bags.
- Kurenai corrects the title background and petals, score reveal,
  shadows over characters and music replacement while paused.

- Kurenai supports local and network co-op in F7. Preview the
  partner’s outfit and supplies, then host a room from the active
  roll to play together. Leaving restores the offline run.
- Room transitions in Kurenai no longer mute the soundtrack or
  play a pause sound. Gallery scenes retain the correct voice bank.
- Kurenai adds **Quick shuriken evasion** and **Strict corpse
  visibility** to the optional guard settings in F1.
- Kurenai now waits for voice banks when opening and closing
  cutscenes, viewing rewards and switching bosses in Survival.
- Kurenai now supports **Damage per repeat detection** in **F1 →
  Simulation**. Inspect a guard to see how many times they spotted
  you and how much extra damage they deal. The setting starts off.
- Kurenai local co-op now lets each hero choose supplies in Story
  and All Missions. Retry restores both bags. Unused items and
  pickups return to the right hero after a win.
- Kurenai supports [local artwork](docs/kurenai-artwork.md) for
  characters, equipment, scenery, weather and special effects under
  **F1 → Visual assets**. Use `export-kurenai-artwork` to create a
  catalog from your Japanese disc.
- Kurenai now sorts and clips weapons, items and stage props in
  each camera. Spatial sounds retain their original positions
  when an actor or item disappears.
- Kurenai title and gallery menus now follow the music transitions.
  Movies finish pending audio changes so old sounds do not return
  when playback ends.
- Defeating distant guards with F1 now lets their deaths count
  toward Kurenai objectives after you leave the room.
- Kurenai now checks character visibility against both gameplay
  cameras and draws models and shadows in the original order.
- In Kurenai, **F1 → Simulation → Forward melee assist** helps either
  local player track a visible target during the wind-up of a swing.
- Kurenai now supports all five gameplay presets and **Reset
  simulation tweaks** under **F1 → Simulation**.
- Fixed Kurenai’s HUD while paused and cleared stuck lock-on input
  when retrying training and extra rounds.
- Kurenai’s **F1 → Graphics** adds texture filtering up to 16×
  anisotropy and four close-up modes for scenery and characters.
  Auto-optimise can lower anisotropy when the GPU limits performance.
- Kurenai’s optional **Independent enemy attacks** in F1 lets more
  guards join a fight and removes the group delay on chain and dart
  attacks in local play.
- Remembered F1 settings in Kurenai now preserve armor from an
  equipped outfit. Wearing armor no longer applies its protection to
  the other player or future missions through remembered settings.
- In Kurenai, **F1 → Simulation → Multi-target player attacks** lets
  either local player hit several characters in one melee swing.
- Restored Kurenai’s moon and corrected the skies in early Beniya
  gallery scenes.
- Fixed the opening health gauge in Kurenai and the two co-op
  proximity indicators. Enemy health bars and lock-on markers now
  reflect health, poison and camera position at the time of the update.
  Older development states and rewind clips are incompatible.
  Campaign saves still load.
- Kurenai’s F6 launcher can start a practice mission with either
  hero and separate outfits for Rin and Ayame.

- Restored moving cloth in six Kurenai stages and corrected when
  characters, scenery and enemy sight return during fades.
- Kurenai rain, wind, leaves and lightning now follow both co-op
  cameras, including each player’s view in network rooms.
- Fixed background timing in Kurenai story scenes and the room change
  halfway through Playhouse entry 13.
- Restored the wall spear trap in Kurenai episodes 9 and 10. Either
  hero can trigger it in co-op.
- Restored the illustrated narration and final black screens in both
  Kurenai endings.
- Corrected Rin’s equipment in Kurenai cutscenes when she takes
  Ayame’s place in All Missions.

- In Kurenai, **F1 → Lighting** can label stage and effect lights,
  focus the camera on the nearest source and place a movable light.

- Kurenai now draws blade sweeps and curved attack trails. In co-op
  each camera follows the fog, blur and focus of its own area.

- Fixed a Kurenai loading stall when a story fade ended during a
  background scenery read.

- Kurenai co-op now fills missing rooms when the players separate.
  Story scenes wait for music changes, and the linked scenes in
  Playhouse entry 13 keep their correct voice bank.

- Kurenai's **F1 → Teleport / actor** can place additional mission
  actors with their original equipment, moves and patrol routes.

- In Kurenai, **F1 → Vibration** now adjusts ten effects individually.
  Mid-mission states and rewind clips include the current and queued
  pulses, blade trails, moving cloth, practice outfits and weather
  for both cameras. Earlier development states and clips are incompatible.
  Regular campaign saves still load.

- Kurenai's optical camouflage now shows the scenery behind the
  character while keeping nearby walls and weapons visible.

- Kurenai now draws impact distortion and screen effects separately in
  each camera. Story and optional modes wait for the outgoing mission
  to finish its fade and stage load before switching screens.

- Kurenai claymores detect player two. A co-op fire scroll can travel
  beyond the first camera's view, and ground hits belong to the caster.

- In Kurenai, **F1 → Camera → Always load all areas** lets the free
  camera explore scenery beyond the rooms loaded for play. Animations
  in unloaded rooms stay frozen.

- Kurenai boss earthquakes now reach both co-op players. Paralysis
  follows the hero caught by the attack until that hero breaks free.

- Either Kurenai co-op player can now trigger Continue or Game Over.
  Continuing on Easy brings both players back together.

- Choose local Kurenai Story co-op from F6 or the Quick button on
  touchscreen devices. The campaign uses the usual save slot.

- Kurenai supports remapping both sticks, including keyboard control
  of the PS2 right stick. F1 now includes orbit camera sensitivity,
  inversion, deadzone and recentering.

- Kurenai can now finish Results while carrying the item that opens
  episode 10. In co-op, either hero can also find the Beniya spy.

- Kurenai F1 teleports now load missing scenery when player one jumps
  past a stage loading trigger. Stage textures also scroll and animate.

- The Android preview can import a Japanese Tenchu Kurenai ISO and
  launch the game with touch controls. Kurenai also supports per-episode
  music choices and improved handling of transparent scenery.

- Kurenai co-op lets either player turn a revolving wall or collect
  the item that opens the alternate story route in episodes 7 and 8.
  Ayame can use Tekagi to grip walls and kick while airborne.
- Kurenai adds widescreen gameplay, HUD sizing, sharper Japanese text,
  more cutscene lighting and F1 custom audio. Older Kurenai development
  savestates and rewind clips are incompatible with the new game state.
  Campaign saves remain compatible.

- Kurenai story and gallery scenes now show character effects including
  sparks and delayed smoke. F1 Overlays adds a 30-second player trail,
  guard noise ranges and clickable ambient sound previews.

- Kurenai displays the episode’s animated loading screen while preparing
  Story and All Missions in the background. Gameplay starts as soon as
  the mission is ready.

- Kurenai supports desktop benchmarks from F1 and the command line.
  Compare four mission scenes with CPU timings and GPU measurements
  on compatible adapters, or test shadow settings with Auto-optimise.

- Kurenai stages and Playhouse scenes now show the original rain,
  lightning and falling leaves. Weather also affects combat timing
  through the game’s shared random sequence.

- Kurenai now asks for confirmation when automatic saving creates or
  overwrites a campaign file. Players can retry or cancel a failed write.

- Corrected Rin and Ayame’s names in Kurenai’s campaign details,
  practice controls and randomizer. Existing campaign slots and seeded
  character selections keep their original in-game characters.

- Kurenai shows equipped knuckles on both hands during gameplay.

- Kurenai checks campaign storage before the company logo and offers
  recovery when the save is missing or unreadable. Skipping a damaged
  save protects that file from automatic writes.

- In Kurenai, **F1 → Overlays** can show guard sight bounds, preview
  standing or sneaking and explain blocked views for either player.

- Kurenai stages and story scenes now blend frames using their own
  color settings. Stealth zoom uses the previous view when available.

- Kurenai co-op plays player two’s voice and effects from the correct
  character bank, including after a state load.

- Kurenai combat effects now follow moving blades and character bones.

- Kurenai’s local **F1 → Experiment** controls can change guard awareness
  and activation, protect the players and provide separate practice
  supplies in co-op. Network games keep the standard rules.

- Kurenai’s concealment cyclone now plays its looping effect and stops
  when the object expires. Clashes and magic attacks show their flashes.

- Kurenai missions apply depth blur past the active camera’s focus
  distance. Each co-op view follows its own camera.

- Kurenai plays the Game Over particle sequence through the continue
  prompt and clears it when you retry.

- Ayame’s camouflage cloth now appears on the wall and falls away when she
  releases it.

- Kurenai now runs ambient stage particles and light effects in missions
  and Playhouse scenes. Busy scenes can use more rewind memory per tick.

- Kurenai cutscenes can shift focus between foreground characters and the
  background using the scene’s original focus planes.

- Kurenai now shows the directional hit effects, flash lighting and
  costume-specific trails triggered by character motions.

- F7 opens the Kurenai randomizer for a temporary solo run with seeded
  missions, characters, costumes, patrols and supplies. Ending the run
  restores the suspended campaign and its rewind history.

- Kurenai now restores temporary character parts on cue and sends
  gameplay, menu and cutscene vibration to the active controllers.

- Kurenai supports clicking or tapping the stage to teleport, set a
  destination or defeat an enemy. F2 lets you click an actor to select
  it. Actor labels and the orbit camera now use the posed body height.

- Kurenai’s F1 → Teleport / actor page can move either local player
  or an active enemy, snap to a roof or terrain, and defeat or remove
  enemies. These edits can affect mission objectives.

- Kurenai’s F1 camera can follow the selected actor while you play or
  pause. Adjust the orbit distance under Camera and press F2 to return.

- Kurenai now shows all eight X-ray cut-ins with their timed sound cues
  and respects the blood setting.

- Kurenai displays Ranbu portraits and action effects. Foot contact
  now produces dust and splashes according to terrain and water depth.

- F1 → Overlays in Kurenai can show hitboxes, collision surfaces, event
  regions, patrol paths and actor labels in either camera. X-ray reveals
  lines behind walls and collision-only mode hides the scene.

- Kurenai enemies can drop scrolls, items and weapons. Ambient chickens,
  cats and mice follow their stage routes, with reactions and sounds
  that can alert nearby guards.

- Kurenai stealth attacks now pause the affected tasks on impact, show
  the cut-in and apply negative and zoom effects to the player's view.

- Kurenai shows the animated scroll count when collecting a scroll or
  checking the map. Recovery, power-ups, poison and concealment have
  visible effects, and broken eggs now linger and fade.

- Press Select (M or Tab) to open the Kurenai mission map. Each player
  can track objectives, colored rice and nearby search targets independently.
- Kurenai displays technique names for each hero, burning characters
  react to water, and launched fireworks light the scene.

- Host or join Kurenai story co-op from F1 → General → Network
  multiplayer. Each player has a full-screen view. Room sessions keep
  offline campaigns and saves separate.

- Touch controls in Kurenai provide two sticks, independent
  directional buttons and the PS2 button layout. Use F1 → General
  to move, resize or mirror the controls.

- Kurenai's in-game Options now confirms manual saves and loads in
  the selected campaign. Empty slots, overwrite prompts and unreadable
  saves use the Japanese card messages.

- Kurenai bombs now show the floor wave, sparks, smoke, flash and
  reflected light from the original explosion.

- Kurenai has five savestate slots per campaign. F11 saves and F12
  loads, then F3 resumes. Enable rewind history in F1 → Simulation
  and press Ctrl+F12 to review play or export a clip. Imported clips
  resume in practice mode. The original second-controller command
  can also show the current score and time.

- Boss Practice and Survival in Kurenai now retry in place, keeping
  the stage loaded and carrying pending records back to the selector.

- Kurenai's gallery respects the campaign's auto-save option.
  Combat effects now light nearby character models.

- Kurenai now projects character shadows onto the scene. F1 → Graphics
  can turn them off. F8 restores the original shadows.

- Kurenai's gallery now replays unlocked in-engine scenes with their
  original camera, cast and stage. Hold L2 to preview armor once acquired.
  Ayame's alternate outfits now use the correct models in co-op.

- Kurenai's gallery opens the artwork, movie, rankings, abilities,
  costume and Survival pages. Gallery movies return to the same page.
  Gun smoke, muzzle flashes, clash sparks and firecracker effects are visible in play.

- Kurenai now opens all eight training lessons from the title screen
  and new-game setup. Hold L1 when entering to train as Ayame.
  Completing lessons updates the current campaign's training record.
  Combat now shows blood spray and ground marks when enabled.

- The Kurenai character selector now shows the moonlit rooftop, and
  the highest and lowest mission ranks show their 3D result scenes.
  Thrown items now leave trails and ground impacts emit effects.

- Kurenai shows Japanese mission objectives, in-engine subtitles and
  continue prompts. Press Start to pause, retry, return to item selection
  or leave a mission. F3 still pauses the desktop simulation separately.
  Boss Practice now opens from the title menu and records clear times.

- Kurenai plays the company logos, opening movie, episode previews,
  narration and credits from disc. Press Start to skip. Grappling
  ropes, item shadows, explosions and spell effects now appear in
  the game view.

- Kurenai now supports F1 settings, controls and campaign files. Use F2
  for a free camera, F3 to pause, F4 to step one tick and F6 to launch
  or retry a mission. F8 compares retro graphics, F9 saves a screenshot
  and F10 hides the HUD and pauses for photos. F1 also has controls
  for volume, rumble, cutscene speed, fog, exposure and frame rate.

- Local split-screen co-op in Kurenai pairs Rin and Ayame in one
  mission. Use `play-kurenai GAME.iso --coop` for keyboard and controller,
  or `--two-pads` for two controllers. Player one leads the story. Both
  players see the same cutscene and resume with separate cameras.

- Open a Japanese Tenchu Kurenai ISO with `play`, `verify` or by dragging
  the image onto Tenchu Native. The game chooser remembers its disc.
  Once connected, Kurenai sits between Return from Darkness and Shinobi
  Gaisen when moving left or right on their title screens.

- `tenchu-native play-kurenai GAME.iso` opens the Japanese PS2 title.
  Story mode includes setup, mission and item selection, in-engine
  cutscenes, results, rewards and campaign saves. The game plays music
  and sound effects from disc, including scene voices and positional
  sounds. Press P for Start, Shift for Circle and
  Space for Cross. WASD moves, Alt slows movement and arrows select
  items. Doors and moving objects update collision, torches cause
  damage and the episode 16 informant reacts to contact. The stage
  renderer includes pickups and thrown items, with their disc models.
  Use `--episode 0..17` and `--layout 1..3` for a direct launch
  that leaves the campaign unchanged. Extra modes and some
  graphics and audio are still in development.

- `tenchu-native render-kurenai GAME.iso OUTPUT.png` renders Japanese
  Kurenai from disc with animated characters, weapons, stage textures,
  fog and story cameras. Use `--episode 0..17` and `--ticks N` to choose
  the starting episode and number of neutral input ticks. Some effects,
  scenery, props and interface layers are still missing.

- `tenchu-native audit DISC` reads the Japanese Tenchu Kurenai PS2 disc
  (SLPS-25384) and checks episode starts, initial background file ranges,
  ground and object collision, event grids, character skeletons, animation
  banks, timed commands, character definitions, enemy placements and patrols,
  motion references, jump parameters, controller tables, cutscene commands,
  embedded animations, camera samples and Japanese subtitle data. It reports five boss
  motion references outside their banks. Gameplay is still in development.

## 0.84.3 — 2026-12-28

- Android text fields in Return from Darkness and native Tenchu 2 now open
  the native editor, restoring paste of scanned multiplayer invite codes,
  editing names and chat, and copying room codes.

## 0.84.2 — 2026-12-28

- RFD no longer draws a persistent oversized orange glow across the view
  when display interpolation is enabled, including near the first waterway's
  fire. The fix applies with or without flame heat shimmer.

## 0.84.1 — 2026-12-28

- RFD retail stages use their original fall zones again. This fixes embedded
  castle starts for Rikimaru and Ayame and repeated falling deaths in solo
  multiplayer/custom waves, including retries.

- RFD's Headless Giant can be defeated with ordinary melee attacks in custom
  waves. Its original story encounter still requires the enchanted weapon.

- RFD network story rooms play their opening scenes together instead of
  skipping them during room loading. Partners join their gameplay positions
  after the introduction.

## 0.84.0 — 2026-12-27

- **Return from Darkness** adds **F1 → Camera → Always load all areas**.
  Explore the whole stage with the free camera, even while paused. The
  setting is off by default and leaves gameplay and room triggers unchanged.

- RFD checkpoints retain a stable order for archive and task metadata, avoiding
  spurious differences when comparing replay snapshots.

- A [separate PS2 test build for Japanese Tenchu 2](docs/ps2.md#tenchu-2-test-build)
  is available from source with `nix build .#ps2-tenchu2`. It supports
  single-player area selection, equipment, combat, sound and records.
  Story scenes and movies are skipped.

- Reduced PS2 frame drops in busy Shinobi Gaisen scenes by keeping
  unaffected textures on the GS and skipping redundant sound envelope
  calculations. Added [optional emulator timing logs](docs/ps2.md#reporting-slowdowns).

- PS2 homebrew checks the host directory when an emulator reports a
  missing save as an I/O error. This allows a fresh start while protecting
  unreadable saves. Host launches also initialize the ROM module loader
  for the embedded sound drivers.

## 0.83.0 — 2026-12-26

- **PlayStation 4** gets an experimental standalone Shinobi Gaisen
  homebrew app and a shadPS4 folder. Supply your own SLPS-019.01 Track 1
  for training and all ten missions with either character, stereo sound
  and progress saves. Tested in shadPS4. Physical PS4 testing and PS5
  backward compatibility are pending. [PS4 setup and controls](docs/ps4.md).

## 0.82.1 — 2026-12-26

- Fixed held D-pad, stick, keyboard and touch inputs cutting out in
  Tenchu 2 when launched directly or from Return from Darkness.
- Fixed SDL controllers losing their connection when switching games
  from a desktop title screen.

## 0.82.0 — 2026-12-26

- **PlayStation 5** gets an experimental Shinobi Gaisen core for PS5
  RetroArch. Use your own SLPS-019.01 Track 1 to play training and all
  ten missions with either hero, equipment, stereo sound and progress
  saves. Tested through the PS5 frontend's loader on Linux. Physical
  PS5 testing is pending. [Setup and controls](docs/ps5.md).
- Release downloads now include both MIT notices for the file dialog
  library and use a consistent order for Rust dependency notices, so
  rebuilding the console ZIPs on different machines gives stable checksums.

## 0.81.0 — 2026-12-26

- **PlayStation 2** gets an experimental Shinobi Gaisen homebrew build.
  Supply your own SLPS-019.01 Track 1 BIN, choose either hero and play
  training or any of the ten missions. Includes equipment, stereo sound
  and progress saves. Tested in Play! with emulated storage. Physical
  consoles and USB performance remain unverified. [PS2 guide](docs/ps2.md).

## 0.80.0 — 2026-12-25

- **PlayStation Vita** gets an experimental homebrew build of Shinobi
  Gaisen. Install `tenchu-vita.vpk` and supply your own Japanese
  SLPS-019.01 Track 1 BIN. Choose training or any of the ten missions,
  play as Rikimaru or Ayame and save results. The handheld launcher
  skips the original menus and movies. Tested in Vita3K. Physical Vita
  performance remains unverified. [Setup and controls](docs/vita.md).

## 0.79.0 — 2026-12-25

- **Return from Darkness** lets you choose one looping track for missions
  under **F1 → General → Custom audio… → Mission music**. Pick a track from
  your RFD, Shinobi Gaisen or Tenchu 2 disc, or import a WAV, Ogg/Vorbis,
  MP3 or FLAC file. The original soundtrack stays selected by default.
- Fixed guest fighters freezing after equipping a dropped spear or switching
  back to their own weapon in RFD. Fighters missing bow animations can now
  draw and release a shot.
- Fixed RFD audio and sound pack imports being ignored after selecting a
  file on Android.

## 0.78.0 — 2026-12-25

- Tenchu Native now opens the last game you played, including switches
  between Shinobi Gaisen and Tenchu 2 in the same window. With several
  playable games and no saved choice, you can pick one at startup. Set
  **F1 → General → Game at startup → Ask every time** to keep the chooser.
  A single game opens directly. Opening a disc explicitly still takes priority.
- On Android, use the system Back button at the title screen to return to
  the launcher for imports, reports and disc management.

## 0.77.1 — 2026-12-25

- **Return from Darkness** adds Tenrai (alternate) and Tenrai (transformed)
  to Player model, the **Y** roster and network rooms. Update each player
  and any standalone relay to use the new fighters online.
- Guest fighters and custom wave bosses such as Kagura can now play
  missing voice lines from other stages on your disc. **F1 → Player model
  → Extra fighter and boss voices** is on by default. Each player can
  switch it off locally. Versus movesets now use their own player voice
  banks in story missions.
- Restored Chimera's volley and gunfire sounds on stages that lack them.
  The voice switch leaves weapon sounds enabled.

## 0.77.0 — 2026-12-25

- **Level Studio → Projects → OBJ maps · T1 / T2 / T3** on desktop can
  export visible terrain, PNG textures, UVs, vertex colours and a separate
  collision mesh. Import a new OBJ map or replace terrain while keeping
  placements and events. Set collision flags in Studio, with material
  names or with vertex colours. Studio splits large meshes automatically.
- **Campaign maps** adds Return from Darkness and Wrath of Heaven stages
  alongside Gaisen and Tenchu 2. All use Studio's Gaisen playtest rules
  and require the matching discs. [Map editing guide](docs/level-studio.md#whole-maps-in-blender-and-other-obj-editors).

## 0.76.2 — 2026-12-25

- **Return from Darkness → F6 → Custom waves** now offers 30 opponents.
  Added first-phase Tenrai, Mr. D CEO, the headless giant from Brothers,
  Kagura, Fake Ayame, Hamada, Tesshu, Spirit Fox and Mifuyu. They work
  solo, in local co-op and online. Update both players and any standalone
  relay to use the new opponents online.
- Each enemy row shows a portrait from your disc. Browse the dropdown
  to preview an opponent before choosing. Click or tap the portrait to
  enlarge it, then tap again to shrink it.

## 0.76.1 — 2026-12-25

- **Return from Darkness** now has 38 playable fighting styles. Press **Y**
  on the Versus or Co-op character screen to browse more fighters on
  either pad, locally or online. The 18 additions include the armoured
  swordsman, Chimera, Tenrai, Echigoya and three more Onikage profiles.
  Choose them in **F1 → Player model**, Versus arena and Story co-op too.
- Fixed guest fighters freezing or leaving the map on stages that also
  load their cutscene models. Fighters keep their animations when changing
  weapons or fighting a copy of themselves in the five-round mission.

## 0.76.0 — 2026-12-25

- **Return from Darkness → F6 → Custom waves** lets you build a mission in
  the five-round arena. Choose 1–60 waves, up to six enemies per wave and
  120 enemies total. Mix 21 enemy types, repeat opponents, set individual HP
  and damage, and multiply either value by enemy, wave or mission.
- Play solo, in local split screen or online with a friend. Save a draft,
  share a mission code or exchange JSON files on desktop. The room sends the
  mission to both players. Update both clients and standalone relays together
  for multiplayer protocol 10.
- RFD guest movesets now use a normal attack near unaware guards, matching
  Versus. This prevents broken stealth animations and instant kills with
  missing partner clips. Hero movesets retain their stealth kills.
- Restored Tajima’s gunshot and cocking sounds in campaign stages that lack
  those cues, using the recordings on your RFD disc.

## 0.75.5 — 2026-12-25

- **F1 → Player model → Return from Darkness** now offers all 20
  Versus fighting styles for either local player, including both Jonin,
  Semimaru and Ninja dog. Choose **Moves** to keep your selected body or
  **Both** to pair the fighter with their own model. Moves take effect at
  the next mission load. Campaign progress stays with your story character.

## 0.75.4 — 2026-12-25

- Fixed a black item screen in Shinobi Gaisen when using the on-screen
  **Quick launcher** button during the opening movie.

## 0.75.3 — 2026-12-25

- **Import T2 stealth kills** now works with T1 Rikimaru and Ayame without a
  moveset change. The game selects a pair based on approach direction,
  crouching and whether the enemy is drawing a weapon. You can also choose
  **From above**, **Crouch** or **Draw counter** for eligible T2 pairs.
- T1 can keep an already sheathed blade put away through an unarmed kill.
  Enable **Stay sheathed for unarmed kills** in Movement. For older savestates
  and rewind recordings, use the version that created them.
- In Return from Darkness, enemies at the sides of a 16:9 view keep their
  bodies visible alongside their weapons when the camera turns.
- The optional day/night cycle in Return from Darkness preserves room lighting
  under roofs. Turn off **Keep indoor lighting** in Time of day to restore
  the previous effect. Roofs and walls also block custom rain and snow.
- Fixed a crash at certain render resolutions and excessive glare from
  overlapping water ripples in daylight, including the pool before Onikage
  in Limestone Cavern.
- Fixed blood stains floating over open sky or distant scenery in Return
  from Darkness when a collision surface had no visible wall or floor.
- **Touch controls → Edit layout** lets you drag buttons and sticks, change
  their size and opacity individually and enable **Tap to hold** for gameplay
  buttons. Tap again to release.

## 0.75.2 — 2026-12-25

- Blood takes less space in rewind history and savestates. This helps keep
  rewind available during long fights with high blood settings. Open older
  savestates and rewind recordings with the game version that created them.
- Further reduced the cost of heavy bleeding in Return from Darkness, especially
  on detailed character models. Long fights now have fewer hitches when older
  stains are removed to stay within the blood memory limit.

## 0.75.1 — 2026-12-24

- Fixed severe frame rate drops and a possible crash as blood built up on
  characters in long Return from Darkness fights. Detailed models and the
  Exaggerated blood preset were especially affected.
- Fixed fading blood pools and temporary ground marks disappearing immediately
  in Return from Darkness.

## 0.75.0 — 2026-12-24

- Tenchu Native now saves local, compressed crash reports for all three games.
  Desktop shows the report path after an unexpected exit. Android offers a
  copy in the launcher, and browser builds offer a download on a Rust panic.
  Nothing is uploaded automatically.
- Reports include the build, platform, recent game state and settings when
  available. Rust panics can include the failing thread's backtrace and a full
  F1 report. A background writer keeps a smaller recovery snapshot for abrupt
  exits. `inspect-report` now accepts both plain and gzip-compressed JSON.

## 0.74.0 — 2026-12-24

- Under **Settings → General → Touch controls**, choose compact Xbox buttons or PlayStation symbols in any game. Classic remains the default. Changing style keeps touch areas and button assignments intact.
- Return from Darkness now has **F1 → Graphics → Aspect ratio → 16:9**. Widen the 3D view in missions, local split screen and full-screen network play. The default, title, movies and F8 retro view stay at 4:3.
- Return from Darkness now goes directly to the title after you confirm an exit from co-op results, including both wins and losses. It releases the controller slots and skips the opening movie.
- In Versus and Co-op, press Start and move up from Resume for Retry or down for Return to Title Screen. The player who paused confirms with A or cancels with B. Works solo, on split screen and in two-player online matches.

## 0.73.0 — 2026-12-24

- Japanese Tenchu 2 now starts directly from its own disc on desktop and
  Android. Choose its CUE or tap **Play Tenchu 2** for the title, campaign
  saves and two-player rooms. You can also switch straight from Return
  from Darkness to Tenchu 2 without installing Shinobi Gaisen.
- Desktop startup remembers all three playable discs and can fall back to
  another installed game if the last one is missing. The `verify` command
  also recognizes Japanese Tenchu 2.

## 0.72.0 — 2026-12-24

- In Return from Darkness, you can now leave a single-player story mission
  from the pause menu, including Rikimaru’s prologue and bonus mission.
  **Return to Title Screen** asks for confirmation and keeps your last save.
- Fixed a Windows hosting bug that could disconnect guests before they
  joined a multiplayer room in any of the three games.
- The Windows development shell now builds C dependencies with MinGW and
  finds SDL3 when running Windows tests under Wine.
- In Return from Darkness story co-op, partners can see nearby keys, items
  and doors and detonate their own explosive pinwheels while Player 1 is
  elsewhere. Animals now react to nearby partners, including cats that
  alert guards when approached without sneaking.
- Reduced stack use when Return from Darkness loads or restarts a mission or
  joins a network room. The Windows game now reserves 8 MiB of stack space
  to prevent crashes during these transitions.

## 0.71.0 — 2026-12-24

- Return from Darkness network pairs can pick any of the six original co-op
  missions under **Two-player Co-op / Versus → Start at**. Each device keeps
  its full-screen camera through introductions, round changes and results.
  The shared collection counter shows its scroll icon. Local pairs keep
  split screen.
- Return from Darkness can unlock all local multiplayer stages under
  **F1 → Simulation → Unlock multiplayer stages**. This saved option starts
  off. Choose Multiplayer with one controller or use F6 to play the six
  co-op missions and six versus arenas solo, full-screen, with any hero.
  Solo stealth kills earn joint credit in the score mission. Versus practice
  uses guards as opponents. Campaign progress stays separate.
- In Shinobi Gaisen multiplayer, if a player disconnects during a pickup,
  another player can collect the item.
- Tenchu 2 co-op guards can spot a visible partner even when their current
  target is out of sight. Player 2 no longer clears the shared Ki meter or
  makes alerts expire twice as fast.

## 0.70.2 — 2026-12-24

- In Shinobi Gaisen multiplayer, doors and pitfalls stay active near any
  living, connected player. With body dragging enabled, only one player can
  drag a body at a time. Player 1 can no longer attack while dragging it.
- Tenchu 2 partners can grapple at the same time, aim independently and
  release their own hooks. Held items, pickups, markers and return points
  follow their owners. Either player can trigger floor alarms.
- Return from Darkness Story co-op now lets partners operate the castle
  lift and trigger traps and moving walls away from Player 1. Revolving
  walls carry the player who entered. The falling ceiling only hits players
  inside its trap.
- The hot spring in Story co-op tracks healing, overheating and cooldowns
  for each player.
- Gaisen auto-aim skips teammates protected from the weapon in use. Poisoned
  rice follows the friendly status effects setting. Disconnecting stops
  the player's body and weapons from blocking or hitting other players.
- When a guard spots either player and ends a Tenchu 2 stealth mission,
  both cameras show the guard facing the player they saw.
- In Return from Darkness Story co-op, the Cemetery hands can grab and
  release a partner away from Player 1. Disturbed beehives can target
  players beyond the first two slots and switch targets after a defeat.

## 0.70.1 — 2026-12-23

- Return from Darkness Story co-op now checks the player using a key, approaching
  a door or entering a crawlspace. Partners can unlock Echigoya Estate without
  Player 1 standing nearby.
- Any living player can trigger story regions and shared passages. The party
  regroups when a map changes or a Cemetery seal closes, so players can continue
  together. Player 1 still leads mission results.

## 0.70.0 — 2026-12-23

- RFD network rooms can now play regular story missions with two to nine players,
  independent full-screen cameras and native guards. Choose the campaign hero,
  stage, layout and difficulty; Player 1 leads events and objectives. Offline
  campaign saves stay separate. Existing two-player and versus rooms remain available.
- RFD expanded-room fighters consistently use player hit reactions, guarding,
  item pickup and projectile controls beyond the first two slots.
- RFD artwork v5 corrects the health HUD's invented moon and dragon imagery,
  retaining the original abstract spinning emblem and frame shapes at higher resolution.
- Network protocol updated for story-room configuration; all clients need matching builds.

## 0.69.2 — 2026-12-23

- **RFD HD artwork v4** adds a redrawn health HUD with a detailed moon
  medallion and bronze dragon frame. Update it from **F1 → Visual assets**.

- **RFD hidden HUD** also hides the awareness flames, including photo mode
  and multiplayer captures, without changing their gameplay updates.
- **RFD weather** no longer coats weapons in snow or treats blades as roofs
  that shelter the ground from rain and snow.
- **RFD original actor shadows** have their own **F1 → Lighting → Xbox stencil
  shadows** setting, enabled by default in Modern presets as well as Original.
  T1/T2 blob-shadow preferences remain independent.

## 0.69.1 — 2026-12-23

- **RFD cross-game randomizers** load replacement meshes only for patrols in
  the selected mission. Large connected T2 enemy pools no longer exhaust the
  graphics heap while loading unused placement slots.

## 0.69.0 — 2026-12-23

- **RFD network arenas** support 2–9 players on the village versus stage, with
  individual cameras and a choice of the disc's twenty versus fighters. Last
  survivor wins; restart together or return to the lobby. Original two-player
  Co-op/Versus and local split screen remain available. Update clients and
  standalone relays together for protocol 8.
- **RFD network multiplayer** gives each device its own full-screen camera
  and health/item display. Local multiplayer keeps the original split screen.
- **RFD Randomizer → Enemy games** can mix connected T1/T2 humanoid bodies
  with native guards on RFD maps. Imported bodies keep RFD AI, attacks and
  weapons. Only ordinary patrols change; story roles and existing seeds remain.
- **Return from Darkness** keeps loaded buildings visible to free and smoothed
  cameras when the original game camera looks away. Modern shadows can also use
  those offscreen walls as occluders.
- **Return from Darkness** places modern snow tracks on the rendered ground
  instead of the coarse collision grid, and projects them with the ground's
  camera matrix to prevent clipping and flicker.
- **Return from Darkness** lets paper lanterns transmit their own modern point
  lights while characters and solid scenery still cast shadows.

## 0.68.1 — 2026-12-23

- **Return from Darkness** fixes borrowed T1/T2 fighting styles adding the
  Xbox spine and shoulder animation a second time. Imported bodies stay
  aligned through stance and attack poses; the host action timing is retained.
- **Return from Darkness** shades optional weapon blood with the blade's
  lighting and shadows, with darker streaks and visible steel between them.
  Modern presets now enable **Weapon blood → Metal only** to keep grips clean.
  Existing custom settings can enable it in F1 → Graphics → Blood.

## 0.68.0 — 2026-12-22

- **F7 → Randomizer** adds independent T1, T2 and T3 choices for stages,
  enemies and items. Gaisen and native Japanese T2 can mix connected maps
  and guards. Item pools use matching actions in the game you are playing.
  Existing seeds keep their original pools.
- **Network multiplayer** can share an active Gaisen or native T2 randomizer.
  Host from the run, retry the same roll or choose **Next roll together**.
  Everyone needs matching discs for the selected content. Update standalone
  relays and clients together for protocol 7.

## 0.67.0 — 2026-12-22

- **RFD → F1 → Graphics → Recover hurt eye expression** reopens a living
  player's eyes once the hurt expression ends.
  Modern presets enable this. Existing custom settings can enable it in F1;
  Original/F8 retain the retail pose. Cutscenes and defeated players keep theirs.
- **Return from Darkness** separates keyboard movement from item selection.
  WASD / arrows control the stick; **[ / ]** select items, and numeric keypad
  **8 / 2 / 4 / 6** controls the D-pad. Rebind these separately in F1 → Controls.
- **Return from Darkness** fixes repeated exposure on captured fire heat,
  including the character-select screen. **Flame heat shimmer** softens its
  edges and keeps the distortion aligned when the camera clips a heat card.
  Modern High/Ultra enable this; Original retains the Xbox card edges.
- **Return from Darkness** attaches optional blade and body blood to the
  displayed animation pose and refined mesh. Body stains wrap across folds
  instead of forming a clipped band, and coatings stay on the surface.
- **Return from Darkness** avoids an extra Wayland compositor wait while the
  game window is focused, fixing Modern graphics dropping from 60 to 30 FPS
  despite sufficient rendering headroom. VSync off also renders unlocked.

## 0.66.4 — 2026-12-22

- **Tenchu 2** keeps your **Weapon equipment** choice when Rikimaru, Ayame
  or Tatsumaru drops a weapon in a story scene. The selected blade follows
  the throw and stays on the ground without a spare hilt appearing on the hero.

## 0.66.3 — 2026-12-22

- **Tenchu 2** keeps your **Weapon equipment** selection when Rikimaru,
  Ayame or Tatsumaru draws or sheathes a weapon in story scenes that animate
  the sword separately. Other characters and loose weapons keep their own models.

## 0.66.2 — 2026-12-22

- **Gaisen** keeps characters, weapons and the original oval shadows visible
  where they overlap nearby walls, matching the PS1 draw order more closely.
  Turn off **F1 → Graphics → T1 wall overlap** to restore the previous rendering.

## 0.66.1 — 2026-12-22

- **Gaisen** guards can now take damage from the final active pose of a
  sword swing imported from Tenchu 2, including when a combo continues
  immediately. Side follow-ups move in the direction of the turn.

## 0.66.0 — 2026-12-22

- **F6 → Layout** adds regional patrol practice on Gaisen story maps.
  Connect a Stealth Assassins or Rittai disc to select from up to 52 more
  layouts. Scores stay separate and practice leaves campaign supplies and
  progress untouched.
- **Gaisen** uses Tatsumaru's swing and hit sounds from a connected Tenchu 2
  disc for unarmed attacks, including Onikage's kicks. Turn off **F1 →
  Movement → Tatsumaru fist sounds** to keep the original style sounds.
- **F1 → Movement → Stealth-kill animation** lets you choose a front, back,
  right or left execution for eligible solo attacks in Gaisen and native
  Tenchu 2. **By approach** keeps the original selection. Gaisen uses the
  same animation on both sides unless a T2 pair is imported.

## 0.65.0 — 2026-12-21

- **Gaisen** can show the original illustrated mission titles and hints
  after equipment selection, including retries and Training. Turn on
  **F1 → General → Pre-mission hints** to wait at a color-cycling
  **PRESS X TO CONTINUE** prompt. The setting is off by default.

## 0.64.1 — 2026-12-21

- **Player model → Moveset source** now keeps **Onikage · alternate
  advance (008A)** selected in Gaisen. Both Onikage styles use the voice
  for the selected game language.

## 0.64.0 — 2026-12-21

- **Return from Darkness** disc owners can choose Tatsumaru’s movement and
  unarmed attacks in Gaisen and native Tenchu 2. The first three strikes
  form a combo and the finishing blow uses the lunge slot. Scripted boss
  grabs and throws are outside this style.
- Gameplay presets now choose normal-speed cutscenes with audio in all
  three games. Re-enable 4× for the three guard presets under **Simulation**.
  If an earlier setting speeds through scenes, choose **Restore 1× with
  sound** in General or Simulation. Manual fast-forward remains available.
- **Player Model** offers Onikage’s alternate forward movement, Rikimaru’s
  T1 sword with its own back sheath, and an optional **Use model’s draw
  and sheathe animations** setting. Explicit styles take priority. Missing
  or zero-length transitions keep the host animation.
- Alternate deaths now wait for the death animation if the lethal hit
  starts with a damage reaction in Gaisen or native Tenchu 2.
- **Simulation → Light and weather affect enemy sight** is an optional
  gameplay edit in Gaisen and native Tenchu 2. With clear night as the
  baseline, daylight or nearby lamps add 10%, rain or snow subtract 10%,
  and storms or blizzards subtract 20%. Lightning briefly restores daylight
  visibility. All three percentages and the lamp rule are adjustable.
- **Weather → Random** starts clear and checks once per minute for a 15%
  chance of rain or snow. Each spell lasts three to five minutes with short
  fades and a 5% chance of becoming a rainstorm or blizzard. Change the
  odds, timing, precipitation type and repeatable seed on the Weather page.
- **Sky lighting** can use separate sun and moon colors and blend distance
  fog through midnight, dawn, noon and dusk. **Time of day** adds optional
  star twinkling and shooting stars, including over imported panoramas.
  Try the **Stars beyond the rooftops** demo.
- In Gaisen, ordinary guards disengage and put their weapons away after
  a boss defeat scene instead of continuing to pursue the dead player.
- **Player Model** lists all 50 RNK demo appearances when the PAPX-90029
  disc is mounted. The additional models use your selected fighting style.
- Removing Kagami’s cape now keeps the skin between the neck and shoulders
  closed, including on converted models.
- **Native Tenchu 2** now shows the campaign hero’s original Game Over art
  and plays the failure music. Turn off **Tenchu 2 game over screen** in
  General for the previous plain retry prompt.
- **Native Tenchu 2** can draw a stowed weapon with two quick taps of Guard,
  including with unarmed attacks enabled. Turn on **Draw / sheathe weapons**
  and **Double guard draws / sheathes** under Movement. Stowing keeps T2’s
  original character and story restrictions.

## 0.63.2 — 2026-12-21

- **Return from Darkness** now opens full Xbox ISOs directly, even when
  DVD video comes first. Game-partition XISOs and rebuilt ISO-9660 images
  with the same supported game files also work. Desktop and Android accept
  `.xiso` files, and disc archives can now hold up to 8 GiB.

## 0.63.1 — 2026-12-21

- **Return from Darkness → F1 → Player model** now has searchable tabs for
  the Xbox cast, Shinobi Gaisen and both editions of Tenchu 2. Preview
  the models from your own discs before applying them. Each local
  player can choose a body, a compatible moveset or both. Imported attacks
  use the source poses and melee power with RFD timing and combo rules.
- Fixed the blank Shinobi Gaisen bear cub in the player model library.

## 0.63.0 — 2026-12-21

- The Android build failed before publication. The player model changes
  ship in the next release. The v0.63.0 tag is unchanged.

## 0.62.3 — 2026-12-21

- Fixed an intermittent crash when closing Return from Darkness on Wayland.
  The standalone Tenchu 2 preview now uses the same shutdown order.

## 0.62.2 — 2026-12-21

- Return from Darkness reuses shadow maps as combat lights appear and fade,
  reducing stutters during fights. Modern lighting now adjusts shadow detail
  for distance and light radius, using the closer camera in split-screen.
  This reduces GPU work at 4K without changing the output resolution or
  disabling effects.

## 0.62.1 — 2026-12-21

- Return from Darkness now decodes mission music one audio frame at a time.
  This fixes periodic **Sim + Audio** spikes that grew larger as a song
  played, including during fights in Retro mode.
- Reduced first-hit and movement hitches in Return from Darkness. Blood,
  weather and impact effects now use the stage's height grid directly
  when finding nearby surfaces.

## 0.62.0 — 2026-12-20

- [Return from Darkness HD v3](https://github.com/Fuuzetsu/tenchu-native/releases/tag/rfd-artwork-v3)
  covers all 3,902 static textures in the reference Xbox disc export.
  The 314 new paintings include multiplayer portraits, skies and mission
  results. That brings the total to 828 paintings, 2,455 textures with shared
  materials and 619 textures reconstructed at double resolution from your disc.
  Choose **F1 → Visual assets → Return from Darkness HD artwork → Download
  and install**, then enable **Replacement artwork**. You still need your
  own disc. The game also supports v1 and v2.
- Return from Darkness now decodes archived paintings when their textures
  first appear. The renderer also waits until it needs a static texture
  to upload it to the GPU. This reduces the wait when starting missions
  and switching artwork. Pack authors can use more paintings, leave cells empty and
  [reconstruct lettering and effects](https://github.com/Fuuzetsu/tenchu-native/blob/master/docs/rfd-artwork.md#reconstruct-text-and-effects)
  at double resolution from the player's disc.

## 0.61.0 — 2026-12-20

- **Return from Darkness** has a new [HD artwork pack](https://github.com/Fuuzetsu/tenchu-native/releases/tag/rfd-artwork-v2).
  Open **F1 → Visual assets → Return from Darkness HD artwork** to install
  or update it. The 514 paintings cover all three heroes, alternate
  outfits, enemies, wildlife, weapons, scenery and parts of the menus.
  Shared materials add detail to another 2,455 textures. You still need
  your own Xbox disc. The v1 pack remains supported.
- RFD pack authors can [paint individual textures](https://github.com/Fuuzetsu/tenchu-native/blob/master/docs/rfd-artwork.md#paint-individual-textures)
  in a grid and let the game apply the original disc’s transparency.

## 0.60.1 — 2026-12-20

- **Return from Darkness** reuses ground blood marks on the GPU in
  long fights. You can keep persistent blood enabled without rebuilding
  every mark for each camera and frame.

## 0.60.0 — 2026-12-20

- **Return from Darkness** now has an optional [HD artwork pack](docs/rfd-artwork.md).
  Download it from **F1 → Visual assets** on desktop or Android. It adds
  fine detail to scenery, props and outfits while keeping your disc’s
  original colors and transparency. Toggle **Replacement artwork** for
  a direct comparison. The Xbox game partition is still required.
- **RFD artwork creators** can export character textures and alternate
  costumes with `export-rfd-artwork`, share material layers across textures
  and restrict detail to part of a costume or a fixed scale on scenery.

## 0.59.2 — 2026-12-20

- **Return from Darkness** now fast-forwards the route map during
  offline stage loads. Turn off **F1 → Simulation → Fast stage loading**
  to restore the original timing.

- **Return from Darkness** spends less time recording rewind history
  during gameplay, including fights. Performance reports now show
  rewind time separately from simulation and audio.

## 0.59.1 — 2026-12-20

- **Disc recovery** on desktop now opens the other saved game if the
  last disc fails verification. If neither works, or a dropped image
  fails, you can choose another disc. A failed switch from Gaisen to
  Return from Darkness opens the disc panel and keeps Gaisen running.

- **Return from Darkness** accepts USA/Asia discs with the same game
  tables and layout even when the Xbox code or metadata differs.
  Disc errors identify the detected title or show the game-data hashes
  for a revision mismatch. F6 and Android warn when a disc can supply
  resources but cannot start the Xbox campaign.

- Fixed a missing **Return from Darkness** or **Wrath of Heaven** tab in
  **F1 → Player model** in Gaisen and Tenchu 2 when the saved custom
  model folder moved or became unreadable. Connected disc models and
  their movesets remain available.

## 0.59.0 — 2026-12-20

- **[Network multiplayer](docs/network-multiplayer.md)** now works in
  Return from Darkness and Japanese Tenchu 2 on desktop and Android. Open
  **F1 → General → Network multiplayer** to host, share an invite or join a
  friend. Use matching builds and a disc on each device. Update standalone
  relays too, including Gaisen relays, for network protocol 6.

- **Return from Darkness** lets two players choose Co-op or Versus online.
  Each controls one side of the original split screen. **Tenchu 2** adds
  two-player co-op across 54 mission areas with independent cameras and
  inventories. Both games keep online play separate from campaign saves.

- Fixed Tesshu's defeat screen in Return from Darkness starting Rikimaru's
  smoke effect and advancing the random sequence before a retry.

## 0.58.0 — 2026-12-20

- Play [Return from Darkness](docs/rfd.md) in Rust from your own Xbox
  game-partition ISO on desktop or Android. Includes the title screen,
  three story campaigns, local co-op and versus, practice and F1 tools.
  No game data is bundled. Xbox Live is offline. Disc-backed tests cover
  progression with forced completions. Ordinary play through every mission
  still needs retail Xbox verification.

- **Android** can start Return from Darkness directly from your imported
  Xbox game partition, including when it is the only disc installed.
  The game uses the launcher’s Vulkan or OpenGL ES backend and Xbox touch
  controls. The OpenGL ES renderer handles devices that stretch animated
  characters when reading joint transforms. RFD skips advanced lighting
  and post-processing when the required floating-point textures are unavailable.

- **RFD → F1 → General → Touch controls** adds both sticks and the Xbox
  buttons on port one. Adjust the size and opacity, mirror the controls
  or hide them. Aid appears during play when bleeding is enabled.
  The title prompt keeps Start clear of the game switcher. F1 shows
  Xbox button names for confirm and back.

- **RFD → F1 → General → Benchmarks** measures four stages on your disc.
  Test your current graphics or tune for 30, 60 or 120 FPS. The benchmark
  pauses the active game and keeps campaign saves and rewind history intact.

- **RFD** restores the angle of the portal and the shaft of light in
  Rikimaru’s bonus mission.

- **RFD → F1 → General → Save diagnostic report** writes a local JSON
  file with the current mission, actors, settings, hardware, timings and
  recent controller inputs. The report omits game assets and save data.
  Rewind recordings include diagnostic context and game data. Keep
  recordings private.

- **RFD → F1 → General → Restore defaults** resets shared preferences,
  character overrides and debug tools. It keeps your mission, inventory and
  save files. During a randomized run it also preserves the rolled rules.

- **RFD → F1 → Visual assets → High-definition text** sharpens subtitles,
  menu fonts, HUD numbers, mission times and scores at display resolution. Modern presets
  enable it. F8 restores the original text.

- **RFD → F1 → Graphics → Distant scenery without fog** shows loaded
  sliding doors beyond the active area when using the free camera,
  extending fog distance or disabling fog. F8 restores original visibility.
  Locks, collision and room activation stay unchanged.

- **RFD → F1 → Player model** adds an alternate player death chance.
  Both local players can use the other standing combat deaths on their
  disc. The animation follows the original timing, and F8 Retro shows
  the original pose. The option starts off.

- **RFD → F1 → Enemy Behavior** adds optional executions when guards
  attack from behind. Choose the chance, reach, guard types, animation
  set and rear head cut chance. Paired animations load from your Xbox
  disc. The option starts off.

- **RFD → F1 → Persistent Effects** adds optional enemy and player
  dismemberment on fatal combat hits. Adjust diving attacks, forearm
  chances, side preference and head resting pose independently of the
  PlayStation games. Both options start off.

- **RFD → F1 → Movement** adds Draw / sheathe for both local players.
  Press H, click Right thumb or enable the double Guard shortcut. The
  weapons disappear from both hands until drawn. Attacking draws them
  automatically by default. A pinwheel takes priority over the thumb
  shortcut. Enable Unarmed attacks before loading a mission or local
  match to use Tesshu’s punches while stowed. Tap X in sequence and
  hold the final press to charge. Guard can draw weapons automatically,
  and you can disable blocking while stowed.
  While stowed, adjust movement speed, guard detection range and damage
  taken, or enable one-hit death. Use the middle mouse button to recenter
  the orbit camera when the thumb shortcut is enabled.

- **RFD → F1 → Simulation** can record missions and in-engine scenes
  at 60 ticks per second. Ctrl+F12 rewinds or pauses. Scrub the timeline,
  play forward or press F3 to resume from the selected frame. Export
  selected intervals privately with their game data. Imported recordings
  resume in practice mode to protect the current campaign.

- **RFD → F1 → Simulation** has five save-state slots per campaign.
  F11 saves during a mission or in-engine cutscene, including both
  players in local games. F12 restores the selected slot and pauses.
  F3 resumes. Use the same game build and Xbox disc when loading.

- **RFD → F1 → Player model** lets each player borrow Rikimaru’s,
  Ayame’s or Tesshu’s moveset on the next mission load. The story,
  starting point and progress stay with the original hero. Body, weapon
  and voice overrides still work independently.

- **RFD → F1 → Player model** lets each local player choose a body,
  weapon and voice independently from the Xbox disc. Pick from 26 weapon
  models or hide held weapons. Moves, reach and damage stay unchanged.
  F8 shows the original body and weapon even while paused.

- **RFD → F1 → Graphics → Smooth model motion** interpolates character
  poses, weapons and gameplay cameras between 60 Hz ticks on both screens.
  Pausing and frame stepping show the current tick.

- **RFD → F1 → Graphics** can ease the camera into and out of solo
  stealth kills. Modern presets enable this option. Original and
  Retro keep the Xbox cuts.

- **RFD → F1 → Movement** adds optional orbit controls for single-player.
  Rotate the camera with the right stick or hold the right mouse button
  and drag. Click the stick or middle mouse button to recenter. Choose
  whether to start aiming in the direction of the camera.

- **RFD → F1 → General** lets you switch story subtitles among English,
  French, German, Spanish and Italian or turn them off. The game reads
  translations from your disc and keeps the original line where a
  translation is missing. Voices and movie playback stay unchanged.

- **RFD → F1 → Movement** can put crouch on B and guard and grab on
  Black, or let the three heroes use their reverse attacks with Back
  + attack. These controls are saved separately for RFD. The default
  follows the Xbox button layout.

- **RFD → F1 → Bleeding** adds optional blood loss and bandages.
  Set the hit chance, damage, duration, starting stock and whether
  healing potions stop bleeding. Cycle past the last item and use a
  bandage, or press **B** on the keyboard. Controls can rebind the
  shortcut. Each player has separate supplies.

- **RFD → F1 → Simulation** lets you set the number of guards per
  reinforcement call, randomize it or cap the enemy population. Cowards
  retreat to call for help. With **Keep enemies active** on, guards can
  also call when they see a patrol guard die in combat. Recruits need
  cover from both players and cannot call in more guards.

- **RFD → F1 → Enemy behavior** adds combat and patrol profiles,
  seeded assignments, mission progression and individual guard overrides.
  Watchmen can carry three extra shuriken. Profiles default to off, save
  separately for RFD and leave story actors and bosses alone.

- **RFD → F1 → Simulation** adds Independent enemy attacks and Quick
  shuriken evasion. More than three enemies can engage each player at
  once. Guards can sidestep an aimed shuriken once per second. Both
  options default to off and save separately from Gaisen and Tenchu 2.

- **RFD** keeps the escape timer in the upper right when you pause
  in Amagai Castle, leaving the mission instructions visible.
- **RFD** keeps a defeated character in the death animation after
  a lethal throw. Some split-screen grabs could restart when the
  victim’s final voice line played.
- **RFD → F1 → Simulation → Multi-target player attacks** lets
  new melee swings hit several enemies. Each enemy can take one
  hit per attack window and can block independently. Off by
  default and saved separately from the PS1 games.
- **RFD → F1 → Simulation → Forward melee assist** helps a player
  turn toward a nearby opponent during each swing’s wind-up. A
  clear path is required. Reach, damage and the active frames of
  each attack stay the same. Off by default and saved separately.
- **RFD → F1 → Simulation → Damage per repeat detection** increases
  a guard’s damage each time they spot a player again after the alert
  clears. Set a maximum bonus and check each guard’s count and bonus
  in Inspect actor. Off by default and saved separately for RFD.
- **RFD → F1 → Secondary motion** adds hair, cloth and equipment
  movement for Rikimaru and Ayame and sleeve movement for Tesshu.
  Adjust strength, stiffness and breeze independently. Artwork
  packs can [define custom motion regions](docs/rfd-artwork.md#secondary-motion),
  including optional body motion.

- **RFD → F1 → General → Wait after death** holds the scene just
  before the game-over fade. Press Enter, menu confirm or Start to
  proceed. **Keep world running after death** lets the stage and
  effects continue while you wait. Easy’s continue prompt still comes
  first.

- **RFD → F1 → Visual assets** loads local PNG replacements from
  `assets/hd-rfd` or `TENCHU_RFD_ASSET_PACK`. Reload edits while
  paused or press F8 to compare with the disc. A failed reload
  keeps the last working pack. Use `export-rfd-artwork GAME.iso DIRECTORY`
  to [create a local catalog and starter pack](docs/rfd-artwork.md).

- **RFD → F1 → Visual assets → Texture reconstruction** adds Scale2x
  and Scale4x for static textures from the disc. The setting works
  while paused and keeps movies and camera captures at their usual
  resolution.

- **RFD → F1 → Model refinement** adds Vegetation volume and Varied
  tree shapes for plants in stage meshes. Modern High and Ultra use
  folded leaves sampled from the original disc textures. **Breeze**
  in Secondary motion moves the branches and their shadows together.

- **RFD → F1 → Contact effects → Falling petals / leaves** adds
  windblown petals at Echigoya and autumn leaves at Buddha Temple.
  Adjust **Falling foliage amount** to change how many fall. Footstep
  scatter lets players and enemies disturb the fallen leaves.

- **RFD → F1 → Contact effects → Footstep / landing scatter** lets
  players and enemies kick up snow in the Bamboo Forest and disturb
  fresh snow and rain puddles. Works in split screen.

- **RFD → F1 → Surface depth** adds bump shading and optional
  parallax on opaque stage textures. Depth strength controls the
  amount. Modern High uses Bump and Ultra uses Parallax.

- **RFD → F1 → Contact effects → Detailed rope / hook** gives the
  grappling and retrieving hooks a round braided rope. It also refines
  the original grappling hook mesh. Modern High and Ultra enable it.
  F8 restores the original line and hook.

- **RFD → F1 → Model refinement** adds High-detail heroes and Character
  surfaces for player characters and enemies. **Visual assets** adds
  Smooth model lighting and Character contours. Modern High and Ultra
  refine character meshes. F8 restores the original models.

- **RFD → F1 inventory and randomizer** reserve the bamboo gun for
  Tesshu. Giving it to either ninja could leave the character stuck
  drawing the gun. Saved counts return when you play Tesshu again.

- **RFD → F1 → Contact effects → Modern gunfire** adds directional muzzle
  flashes, smoke and impact sparks. Dynamic lighting lets gunfire light
  nearby surfaces. Modern High and Ultra enable it. Original and F8 keep
  the Xbox effects.

- **RFD → F1 → Contact effects → Water contact splashes** adds droplets,
  expanding rings and fading wet marks when characters wade or land in
  water. Modern High and Ultra enable it. Original and F8 keep the Xbox
  sprites.

- **RFD → F1 → Contact effects** adds Modern sparks and Spark amount
  for blocked strikes and projectile impacts. With dynamic lighting,
  the sparks light nearby surfaces. Original and F8 keep the Xbox effects.

- **RFD → F1 → Persistent effects → Metal weapon reflections** adjusts
  how strongly blade materials reflect the sky and nearby lights.
  Modern High uses 65% and Ultra uses 100%. Original and F8 keep the
  Xbox materials.

- **RFD → F1 → General → Custom audio** now supports sound packs, labels,
  muting and replacement variants. Preview effects and voices from recent
  play or choose a combat sound or any of the 66 music cues directly.
  Restoring the original resumes the disc audio at its current position.

- In **RFD → F1 → Randomizer** or **F7**, share seeded missions, retry
  a roll or tour eligible stages without repeats. Choose heroes, layouts,
  difficulty, HP, sight, supplies and pickups. Patrols can draw from the
  guard models and AI available in that layout. Story actors and keys
  stay in place. Ending a run resumes the previous session. Seeded play
  uses a separate game and leaves campaign saves alone.

- In **RFD → F1 → Vibration**, adjust individual Xbox pulses from 0 to
  200%, including attack moves, hits, throws, ceiling grip and enemy
  alerts. RFD saves these levels separately and shares the master
  intensity with the other games. The Xbox controls menu still enables
  gameplay vibration for each player.

- In **RFD → F1 → Simulation**, turn on **Strict corpse visibility** to
  require a clear view of the animated body as well as its stored position.
  The option is saved separately for RFD. Gameplay presets restore the
  original Xbox check.

- In **RFD → F1 → Movement**, adjust how far to tilt the stick to run
  or hold Left thumb (Left Alt by default) to walk. The optional
  setting keeps RFD’s original walk and run animations and is saved
  separately from Gaisen and Tenchu 2.

- RFD now uses the Xbox model draw order at the start of Ayame’s
  Samurai Mansion mission.

- RFD’s **F1 → Inspect actor** now shows each player’s or enemy’s
  animation frame and event index separately from the action timer.
  It also shows when a clip is blending, has ended or comes from a partner.

- In **RFD → F1 → Persistent effects**, adjust decapitation chances for
  Rikimaru’s and Ayame’s front, left and right stealth kills. Gameplay
  presets restore the Xbox chances. Graphics presets and F8 leave them alone.

- Fixed a dark corner on a hanging curtain in RFD's Bamboo Forest.
  Cloth lighting now follows the Xbox layout across builds.

- **RFD → F1 → Persistent effects** adds separate styles for sprays,
  surface marks and expanding death pools. Spray styles also apply to
  joints, weapons, boss attacks and cutscenes. Adjust opacity, pool
  size and the color of Modern pools and marks. Retain stains,
  set a fade time, or cap their count and memory use. Enable bloody
  footprints, smears, runoff and an earlier pool beneath a fallen player.
  Let blood spread and dissolve on water. Set how long it lasts and
  how far it drifts with the current.
  Stain wounded characters and adjust the style, duration and strength
  of extra bleeding. Wounds follow the animated surface. Optional death
  bursts start with the first cut after a fatal hit. After a decapitation,
  adjust the style, amount and duration of extra bleeding from both ends.
  Stain weapons when the game signals a cut. Adjust coverage and flow
  or limit the coating to metal on weapons with separate blade materials.
  Modern High and Ultra use the Modern styles. F8 restores the Xbox
  appearance.

- RFD now uses the full frame for motion blur in missions. This fixes
  the zoom during stealth kills and keeps weapon coatings aligned with
  the blades.

- **RFD → F1 → Weather** adds rain, snow, storms, blizzards and clear
  skies. Preview the buildup of snow or puddles while paused. Adjust
  runoff, footprints, mist, lightning, rain, wind and thunder. Both
  split-screen views use the same settings. Modern High and Ultra add
  tracks to the snow in Bamboo Forest. F8 restores the original weather.

- RFD's **F1 → Time of day** now controls the sun and moon, daylight
  relighting, ambient light and time lapse. Add stars, distant scenery
  or a panoramic PNG. The clock pauses with the game and both players
  see the same time in split-screen. Modern High and Ultra start at
  22:00. Original keeps the sky from the disc.

- Fixed distant scenery disappearing behind the sky with weather and
  shared lighting enabled in Gaisen and Tenchu 2.

- RFD's **F1 → Water** adds ripples, reflections, waterfall curves,
  foam and spray. Modern High and Ultra enable the effect. Reflective
  water is a separate option for sky sheen and local light highlights.
  Original keeps the Xbox water. Collision and swimming stay unchanged.

- RFD's **F1 → Sound triggers** shows rivers, hives, waterfalls and
  scripted sound locations. Click or tap a marker to hear its recording
  from the disc, including while paused or using the free camera.
  Turn off the overlay to stop the preview.
- RFD now supports **Music while paused** in F1. Looping mission music
  can continue during desktop pauses and frame stepping. The Xbox pause
  menu still pauses the soundtrack.
- RFD's **F1 → Lighting** now supports movable lights, lamp and flame
  lighting, model and weapon shadows, source markers, flame motion and
  heat shimmer. **Preview model shadows** puts a light over player one.
  The sky controls add directional lighting and shadows. Modern High
  and Ultra use the new lighting. Original keeps the Xbox lighting.
  The game still chooses which rooms and geometry to draw, so a caster
  outside both views can be missing. Guard detection stays unchanged.

- RFD's **F1 → Overlays → Enemy sight bounds** shows the wider field
  at close range and full circles when guards bypass angle checks.
  Select a guard to see its last sight line. **Inspect actor** shows
  distance, range and why the guard could or couldn't see its target.
  Stand and Sneak preview a different stance without affecting play.

- RFD supports all five F1 gameplay presets during missions. Switch
  guard activity, sight, cutscene speed and practice tools together.
  Reset simulation tweaks keeps the current armour setting. Both
  controls leave graphics and inventory unchanged.

- RFD's **F1 → Overlays → Event regions** shows the current scene,
  room, flags and pending delays. Gold outlines mark locations for the
  current scene and blue outlines mark other scenes on the loaded map.
  Photo mode hides the guides.

- RFD's F1 collision tools show nearby ground, steep edges and object
  surfaces. Overlay the scene, see through walls with X-ray or isolate
  collision geometry. Photo mode hides these guides.

- RFD supports named campaigns in F1. Create, duplicate, rename or
  switch saves and see cleared missions and Grand Master ranks for each
  hero. Your existing save stays in Campaign 1.

- The RFD quick launcher (F6) can start a practice run with Rikimaru,
  Ayame or Tesshu. Pick a story mission, layout and difficulty, or use
  Rikimaru’s prologue, bonus mission or training. Practice starts with
  the grappling hook and leaves campaign saves unchanged. Player two
  can keep moving while the first player uses free camera.

- F2 and the Camera, Actor and inspection tools in F1 now work in RFD.
  Fly, follow an actor, bookmark a view, inspect health and AI, and show
  hitboxes, labels, sight cones, patrol targets or the player trail.
  Pick a destination on the stage, teleport, move, place, remove or defeat
  a mission actor. Split-screen camera controls affect the first viewport.
  The game still culls geometry from its original camera.

- The RFD Experiment page lets you edit player one's consumables, pack
  six supplies, keep counts across missions, and toggle combat protection,
  armour and guard detection. Enemy activation and sight distance also
  work in RFD. Each game keeps its own saved item counts.

- RFD's Controls editor shows Xbox button names and connected ports.
  Reserve port 1 for the keyboard to use one gamepad for player two.
  Stick remapping preserves analog input and controller vibration goes to
  the assigned port for each player.

- RFD supports F1 bloom, ambient occlusion, tone and color adjustments,
  sharpening and vignette. The game draws its HUD after these effects.
  Hide the HUD with F10 or F1, or turn off the black bars in in-engine
  cutscenes. F8 restores the original display settings.

- RFD's F1 graphics controls now include anti-aliasing, texture filtering
  up to 16× anisotropic, close-up filters, fog distance, exposure, textures
  and vertex shading. These apply to the world and preserve the original
  menu and HUD sampling.

- Switch between Shinobi Gaisen, Tenchu 2 and Return from Darkness with
  left and right on the desktop title screens. F6 also opens the Xbox title.
  Each game uses its own disc and progress.

- Start **Return from Darkness** directly from a verified Xbox game
  partition ISO (41560026). The desktop picker and `play` remember the
  selected game separately from the Gaisen disc used by imports. No game
  assets are included. Use `play-rfd GAME.iso --quick` for the launcher or
  `render-rfd GAME.iso OUTPUT.png` to capture the title.
- The Xbox game has its own progress file, controller ports, 60 Hz
  simulation, movie playback and stereo audio. F1 exposes display, audio,
  controls, timing, screenshots and performance tools. F8 compares the
  display with the original 640×480 resolution. Xbox Live is offline.

## 0.57.0 — 2026-12-17

- **Hide cinematic black bars** now works through native T2's settings menu
  and saved preferences, including paused cutscenes. Captions, fades, camera
  framing and timing are preserved.

- **Blood memory budget** is now configurable in MiB. **Retained stain limit**
  accepts counts above 65,535; set either limit to **0 / Unlimited** to disable
  it. Type larger values directly. Existing blood settings keep their saved
  count and receive the previous 256 MiB geometry budget.
- Modern High/Ultra retain blood by memory budget (256/512 MiB) without a count
  limit; Exaggerated uses 1,024 MiB. Original keeps retail blood timing. Finished
  stain pages use less memory, and overlapping stains share floor geometry.
- Large projected death pools no longer disappear when they finish growing
  because of a separate per-stain cap. Original-style splats fall back to their
  source sprite when surface projection fails. Gaisen ground blood survives HUD
  artwork, character appearance and model-detail changes.

## 0.56.0 — 2026-12-17

- Connect **PAPX-90029** in **F6 → Connect another disc…** to add the demo's
  unused town boss TUZI and three Mei-Oh guard variants, including the gold
  ONIKERAI guard. Find them in **F1 → Player model → T1 demo**, fighting styles
  and enemy replacements. Models and compatible animations come from your disc;
  host gameplay rules remain in use. Includes four character demos.
- **F1 → Graphics → T1 HUD artwork** offers **Stealth Assassins Ki symbols**
  and **Rittai Ninja Katsugeki health bars + Ki symbols**. Connect the matching
  USA/Europe SA or SLPS-01272 RNK retail disc in F6. Gaisen remains the default
  and fallback. Ki detection and animation retain the current game's behavior.
  These optional desktop/Android resource discs do not add separate campaigns.

- **Cinematic stealth-kill camera** in F1 → Graphics smoothly pans into
  T1 kill shots and back to play. Uses the source shot selection and terrain
  queries without changing gameplay timing. Modern presets enable it;
  Original retains the original cuts. Includes Rikimaru and Ayame demos.

- Fixed blocked paths and incorrect floors in imported **Return from Darkness**
  and **Wrath of Heaven** stages. Collision now uses the source surface flags,
  ground selection and layout tables. Animated door panels are omitted in the
  scenery sandbox, where their original controllers are not available.
- Older diagnostic save states must be recreated. Campaign saves are unchanged.
- **F1 → Player model** now offers independent Kagami cape and collar/shoulder
  pad toggles. The **⚙ Kagami costume** menu in the T2 model gallery updates
  her preview immediately. Both JP and EU models work in T1 and native T2.
- **F1 → Graphics → Hide cinematic black bars** removes the letterbox overlays
  from in-engine T1 and T2 cutscenes while retaining subtitles and framing.
  Movie borders and the display aspect ratio are unchanged. Off by default.

## 0.55.0 — 2026-12-14

- **Return from Darkness** and **Wrath of Heaven** now load neighboring
  areas together in one stage. **F6 → Starting point** also lets you
  enter sections reached by scripted transitions in the original game.
- The stage sandbox uses player starts and guard positions from your
  disc. Choose a **Stage route**, **Guard layout** and **Difficulty**
  where available. STG10 through STG15 also offer their alternate
  **Stage setup**. Set **Guard limit** to **Off** to explore alone.
- Fixed a Tenchu 1 error when the camera came close to imported scenery
  on stages including STG16 and ST29.

## 0.54.0 — 2026-12-14

- **F6 → Game** now lists connected Return from Darkness and Wrath of
  Heaven discs alongside Shinobi Gaisen and Tenchu 2. Choose a title to
  open its stage sandbox directly, with keyboard and controller support.
- **Connect another disc…** puts **Browse…** first and shows which games
  are supported, connected and selected. Opening the window or trying a
  different path keeps the current game available.

## 0.53.1 — 2026-12-13

- Mixing fighting stances and attacks now preserves the attack's original
  turn in T1 and native T2. Using Rikimaru's T2 stance with his T1 crouch
  attack, right-to-left combo, back special or forward lunge no longer
  swings him and the camera off course.

## 0.53.0 — 2026-12-13

- **F1 → Player model → Mix fighting styles** lets you choose a different
  source for each stance, combo, individual hit, special, guard and movement
  in T1 and native T2. Choose from compatible moves on connected discs,
  including supported Return from Darkness and Wrath of Heaven moves.
  Name, edit, copy or delete mixes, pick them under **Moveset source** or
  assign them to the three combat style slots.
- Assigning a **Down + Square** back special enables the shortcut for that
  mix. Other styles keep the usual **Movement** setting.

## 0.52.1 — 2026-12-13

- **Severed wound bleeding** now uses full-size death spurts on both
  the body and the detached part. T1 uses its rotating blood star and
  bright spray. With **Original** or **Original HD** ground blood, enable
  **Retain original blood** and turn off **Retained original blood follows
  surfaces** to keep the spots as camera-facing sprites. Native T2 uses its
  own burst animation and ground effects, including in the free camera.

- **Custom audio** now lists T1 crouching rolls, feints and step-ups
  separately. Each still plays the original shared recording by default.
  Assign an action replacement to change just that move.

## 0.52.0 — 2026-12-12

- **Wrath of Heaven** (USA PS2) works alongside **Return from Darkness**
  (Xbox) again. Connect either ISO in F6 or on Android and switch between
  remembered discs without reimporting. Each provides models, combat
  styles, scenery and audio for T1 and native T2.
- The PS2 gallery also reads extra compatible models in modified character
  archives. The ZIP/TAR import limit is now 5 GiB to fit a PS2 DVD.

- **Preview death animations** can stay open alongside the character gallery.
  The random pools and previews omit Hikone’s knockdown and a seated T2 pose.
- **Original HD** applies to the airborne death spray of dismembered characters.
  T1 wound stars now use the same lighting and blending as regular death stars.
- In T1 boss fights, optional cuts happen during the real-time death replay.
  Surviving bosses disengage during live post-death observation. Sheathed
  weapons stay put during introductions, including Mission 9 against Onikage.
- A sound effect error can no longer drop a boss-to-stage music cue.
  In Mission 4, losing the opening fight also brings back the stage
  theme during post-death observation.

## 0.51.0 — 2026-12-12

- **Return from Darkness** replaces Wrath of Heaven as the optional resource
  disc. Connect your Xbox game-partition ISO in **F6 → Connect another disc…**
  or the Android launcher. Old PS2 connections can be removed in **Manage discs…**.
- Choose from **98 appearances** in **F1 → Player model**. Rikimaru, Ayame
  and Tesshu combat styles now match their steps to their stride in both
  T1 and native T2, reducing foot sliding during walks and dashes.
- Explore **121 areas across 22 stage packages**, including Xbox-exclusive
  ST29 and ST30, with T1 or T2 controls and guards. These are scenery
  sandboxes without the Xbox campaign or mission scripts.
- Select from 65 music tracks in the stage launcher. **Custom audio** offers
  79 shared effects and 18 character banks in English and Japanese.
- The ZIP/TAR importer now accepts disc archives up to 3 GiB to accommodate
  the Xbox game partition.

## 0.50.1 — 2026-12-12

- In **F1 → Experiment**, **Remember item counts** now works independently
  of armour and other toggles. T1 and native T2 restore your edited counts
  at each stage start and retry. Existing saved counts carry over.
- **Reduce counts on use** is on by default. Turn it off to keep the
  quantities you set fixed during play. Untouched items still work normally.

## 0.50.0 — 2026-12-12

- **Manage discs** on the Android launcher or under **F6 → Connect another
  disc** lets you remove a remembered path, free its app-owned copies and
  extracted files, and clean up unused imports. Original files, saves,
  settings, HD artwork and other connected editions stay in place.
- Restore the three lines of the Game Over poem for both T1 characters in
  English, Japanese, French and Italian, with original and HD backgrounds.

## 0.49.0 — 2026-12-12

- Host T1 multiplayer from desktop or Android and invite friends by code
  or QR. **Host online** requests temporary UPnP port forwarding and can
  use STUN to find your public address. **Host on LAN** works on local
  and virtual networks. The host must stay connected. Separate relays
  remain available for HTTPS browsers and networks that block hosting.
  See [Network multiplayer](https://github.com/Fuuzetsu/tenchu-native/blob/v0.49.0/docs/network-multiplayer.md).
- Fix **Remember Experiment toggles** losing edited item counts on stage
  changes, retries and restarts. T1 and native T2 remember equipment
  separately. Untouched slots keep their usual stage loadout.
- Add town houses, tiered pagodas and castle keeps to **Level Studio → Terrain
  → Buildings** in all twelve tile themes. Rotate and place whole buildings,
  edit individual sections and use the solid rooftops in playtests. Save maps
  with buildings as `.tenchu` projects.
- Reduce repeated rendering work in native Tenchu 2 story scenes by reusing
  fogged terrain while the camera and fog settings stay the same.
- Fix uneven playback of European Tenchu 2 3D cutscenes. Camera and animation
  updates now fall 40 ms apart at normal speed, with smooth interpolation
  across the extra input tick. Japanese scenes and gameplay retain 30 Hz.

## 0.48.1 — 2026-12-12

- Restore missing Wrath of Heaven faces, hands, hair and accessories in the
  model gallery and both game engines. Import the separate neutral facial and
  hand meshes alongside each body's matching detail level.

## 0.48.0 — 2026-12-12

- Restrict alternate player deaths to ordinary humanoid combat deaths: 8 from
  T1 and 10 from T2. Exclude animals, special bosses, execution victims and
  zero-length placeholder poses. Preview the choices in Player model settings
  with pause, scrubbing, replay and copyable source/clip IDs.
- Play the selected death once through the end of T1 boss cutscenes, then hold
  its final pose. Blood pools wait for the visible collapse in both engines;
  replayed cutscene deaths clear an unfinished pool until the animation ends.
- Preserve sheathed weapons during player death cutscenes. After a boss death
  cutscene, the optional live death view restores the stage theme instead of
  repeating boss music.
- Use the game's blood artwork and shade for severed-wound stars. The severed
  blood style now controls both stars and droplets, including Original,
  Original HD and Off.
- Connect a USA Wrath of Heaven ISO to use its 89 character and special model
  packages in the T1/T2 model gallery. The new Wrath of Heaven tab provides
  names, search and animated previews; appearance changes keep the selected
  engine's controls and combat rules. The disc location is remembered.
- Add optional Wrath of Heaven combat styles for Rikimaru, Ayame and Tesshu
  in both engines, independently of the chosen body. Import locomotion,
  crouch attacks and basic melee chains with the disc's damage, hit timing
  and combo windows; adapt directional strikes to the host controls. Keep
  host equipment, items and paired kills. Styles work in the combat-style slots.
- Explore 114 scenery areas from 20 Wrath of Heaven stage archives with the T1
  or native T2 engine. F6 offers stage/area, hero, guard count and soundtrack
  choices. Imported ground, building collision, textures and soft transparency
  are retained; retries and savestates return to the selected sandbox.
- Play any of the disc's 63 music tracks in those sandboxes. Preview shared
  effects and English/Japanese character recordings in Custom audio, then
  assign them to existing T1/T2 sound actions.
- Android's additional-disc importer accepts the Wrath of Heaven ISO and keeps
  it alongside installed T1 and T2 discs.
- Savestates use format 56 for imported scenery, collision and PCM soundtracks;
  older savestates need to be recreated. Campaign saves and settings still load.

## 0.47.0 — 2026-12-11

- Preserve the selected alternate player death when T1 boss cutscenes replay it,
  and keep detached heads and arms through T1/T2 cutscenes and saved playback.
- Expand alternate player deaths to the compatible humanoid death catalogues
  from T1, T2, or both, including boss and execution-victim poses, in both engines.
  Connect the source discs to import animations; the chance remains off by default.
- Add pulsing blood stars at severed necks and arms. Strong blood settings now
  increase the shared particle budget, so maximum intensity is no longer capped
  at the normal setting's 128 droplets. Original presentation remains unchanged.
- Savestates use format 55 for remembered death poses and cutscene injuries;
  older savestates need to be recreated. Campaign saves and settings still load.

- Let optional enemy executions finish both paired animations before guards
  become unaware, sheathe weapons or enter a death cutscene.

- Keep every settings page scrollable on small Android screens. Size the page
  to the space below its header, use a category dropdown in narrow windows,
  and stack controls when the screen is too narrow for two columns.
- Add **Remember Experiment toggles**, off by default, for God mode, Never
  noticed, armour protection and click tools. Selections carry across T1
  missions and T2 areas, retries and game restarts; equipment quantities and
  one-time actions remain local to the mission.

## 0.46.0 — 2026-12-11

- Add cross-platform network co-op for T1 missions on desktop, Android and
  browser clients. Each player has independent controls, camera, HUD and
  inventory in one shared world, with enemy activation and targeting around
  the whole group. Open **Settings > General > Network multiplayer**.
- Keep parties together from the main menu through retries and stage changes.
  Any remaining member can select or start a mission after the creator leaves.
  Shared gameplay settings, equipment and content are checked before launch;
  each device retains its own graphics, controls, offline settings and save.
- Use a portable WebSocket relay and bounded rollback for delayed inputs.
  Menus and lost focus send neutral controls while the mission continues.
  Rooms accept 2–64 players; four and eight are the tested sizes. A separately
  running relay is required. See
  [setup and tested limits](https://github.com/Fuuzetsu/tenchu-native/blob/v0.46.0/docs/network-multiplayer.md).
- Add deathmatch, team deathmatch, capture the flag, tag, solo/team king of the
  hill and escort. Choose modes in the lobby or switch the whole group directly
  from a running mission. Configure teams, score/time limits, respawns or
  elimination, spawn protection and spectator views.
- Add shared friendly-fire switches for melee, projectiles, explosives and
  status effects, plus self damage and player collision. Disable body collision
  to let all players pass through each other without disabling objective touches.
- Add escort with a courier immune to damage and player blocking, plus two
  terrain-checked routes per stage. Stay nearby to advance, contest to stop, or
  defend to push back slowly. Choose the route, direction and attacking team;
  escort uses respawns.
- Add touch, sword-hit and any-damage tag rules. Show persistent hill scores and
  escort progress to both teams, with status, counters and chat spaced clearly
  at different window sizes. Avoid debug-build arena startup overflow.
- Make CTF flags physical pickups with the original pickup and drop motions.
  Hits, entering water and using the carried inventory flag drop it. Unsafe
  drops recover on nearby connected walkable ground. Add always-visible
  flag/carrier beacons, terrain-checked bases, side swapping and **Reset flags
  to bases**, which also returns carried flags without changing scores.
- Configure enemy names and health independently; enemy labels require clear
  sight from both the camera and player. Show small teammate names on the map.
- Add player names, peer latency, connection status, room chat and join/leave
  history. Messages support 1 KiB of UTF-8 and local-time timestamps. Native
  browser/Android editors preserve IME composition; bundled fonts add Chinese
  and Korean coverage. Press Enter during play to open chat.
- Add a multiplayer showcase catalog and checksum-verified network recordings
  for the existing 4K/60 exporter, using the game renderer and original BGM.
- Multiplayer clients must use the same build and protocol (version 5).
  Manual savestate format 54 replaces earlier formats; older states require
  their original game build. Original single-player behavior is retained.
  Campaign cinematics/progression, split-screen, joining an active mission and
  reconnect are outside this initial network mode.

## 0.45.2 — 2026-12-11

- Use the Cut seal application icon for Android launchers, Windows executables
  and game windows, and browser favicons in release downloads.

## 0.45.1 — 2026-12-11

- Clear combat alerts and restore calm KI readings throughout optional enemy
  executions, including saved/interrupted pairs. Guards stop circling the dead
  player and sheath their weapons after their current animation finishes.
- Correct Mission 9 execution eligibility: the sword demon KIMEN13 can execute
  the player. Add a separate **Polearm demon executions** option for ONIKERAI,
  off by default. Enabled enemies share the selected animation pairs and
  rear-only execution decapitation chance.

- Allow actor editing for the first ordinary guard when its slot was previously
  used to load the summoned dog. Actual summoned dogs remain protected.

## 0.45.0 — 2026-12-11

- Restore Rikimaru and Ayame's original grave backgrounds and localized title on
  the T1 game-over screen, with immediate retry/menu controls. Optional HD grave
  paintings are available in artwork-v5; Original retains the disc artwork.
  Add both graves to the visual demo catalog.

- Avoid rebuilding unchanged player artwork when switching combat styles. Treat
  style preparation as a loading pause instead of accumulating catch-up ticks;
  existing pending gameplay time is preserved. This addresses the brief FPS drop
  after switching between T1 and T2 styles.

- Stop guards fighting the dead player during optional enemy executions, including
  long T2 pairs; retain the death halt through completion and interruption.
- Include all seven T2 enemy execution pairs per hero in **All animations**,
  including falling, crouching and drawing/back-to-back kills. Existing saves
  retain their original direction-pair registrations and sound/event tables.
- Limit enemy execution decapitation to rear animations. The polearm-wielding
  ONIKERAI retains its executions but cannot decapitate the player with them.
  Clarify the separate ordinary combat-death dismemberment controls, and prevent
  that option from severing parts after an interrupted execution.

- Avoid a reproduced Mali Vulkan shader-compiler crash when preparing alpha
  effects, preserving texture cutouts and Original HD blood coverage. The
  separate startup failure reported on Mali-G76 r26 still needs a phone retest.
- Save Android startup/crash reports as JSON files from the launcher, so native
  traces can be attached intact instead of being cut off by text/paste limits.

## 0.44.0 — 2026-12-11

- Keep T1 custom weapon-sound rules when using imported T2 combat styles or
  equipment, including draw/sheath and action-specific overrides. Unmodified
  cues retain their imported audio; independently selected voices stay separate.
- Add **Keep T1 stealth kills too** under Player model. With imported T2 kills
  enabled, each eligible directional kill can use either game's animation pair
  with equal probability. The option defaults off and supports saves/rewind.
- Add an **Enemy execution range** slider under Enemy behavior, adjustable from
  25% to 500% of the original reach calculation. The existing 300% default and
  rear-facing, grounded and unobstructed-path requirements are preserved.
- Retain the last 300 active gameplay CPU timings in diagnostic reports when
  menus are opened, so reports can capture slow play even while paused. The
  reported persistent combat-style slowdown remains under investigation.

## 0.43.0 — 2026-12-10

- Improve optional enemy executions from behind (#82): triple the trigger range,
  check for intervening terrain, and move the attacker into the pair while keeping
  the player in place. Publish the victim's pose immediately, preserve the
  game-over halt when the pair finishes, and play the player's death scream at
  the killing blow. Add a separate 0–100% execution decapitation slider.
- Add imported T2 enemy execution choices: Rikimaru or Tatsumaru for sword ninjas
  and their demon counterparts, and Ayame for kunoichi and female demons. Rear-only
  and all-direction variants are available, independently of the player's model
  and moveset. Import your JP or EU T2 disc through the Tenchu 2 menu; T1 remains
  the default and the fallback when that disc is unavailable. Enemy executions
  remain off by default and graphical presets do not enable them.

## 0.42.0 — 2026-12-10

- Match Modern ground blood and pools to the original red palette when combined
  with Original/Original HD hit splatter, fixing the mixed-style color mismatch
  reported in T2. Persistent effects also offers explicit Original red, previous
  Modern crimson and custom colors. Original effects and Modern-only presets
  retain their appearance; the blood demo previews the mixed combination.

- Add optional T1 **Enemy executions** under Enemy behavior. Sword ninjas and
  their demon counterparts can use an eligible rear attack to execute either
  protagonist, with a 0–100% chance and rear-only or all three paired animations.
  Uses the existing T1 disc's motions, supports saves/rewind and defaults off.
  Requires grounded actors on level terrain; no Wrath of Heaven disc is needed.

- Add saved T1 **Mission enemy replacements** under Teleport / actor. Choose
  each enemy or boss, compare original/replacement models, search by name or
  actor number, and inspect current or scripted entry locations. Apply by
  restarting with current equipment; choices persist per mission, protagonist
  and layout and are restored on retry. Randomizer lineups can be inspected
  and copied into a draft. Story identity, patrols and dormant activation remain.

- Add optional stars, mountain/forest/coastal backdrops and PNG panorama import
  under Time of day. Brightness, density, rotation and horizon height are
  adjustable. Imported images survive preset changes. All presets leave the
  additions off; the new “Stars beyond the rooftops” demo previews them. Imports
  allow up to 8 MiB on desktop/Android and 1 MiB in browsers.

- Fix T2 grapple ropes looping behind the player during ascent. Both Original
  and detailed ropes now switch from the flight trail to the source straight
  hand-to-hook segment when attached.
- Restore T2's source underwater model palette when the native camera enters
  submerged water, including its original blue-channel cap and dry restoration.

- Add action-specific Custom audio entries for T1 items, grappling, shuriken,
  stealth kills and weapon draw/sheath. Shared recordings remain the fallback;
  individual actions can use replacements, original audio or mute independently.
  Named action rows, an Actions only filter and portable sound packs retain the
  scope. Existing global sound packs keep their behavior.

## 0.41.0 — 2026-12-05

- Add a general **Custom audio** library for both games. Browse recently played
  sounds, pause gameplay, audition originals and replacements with play/pause,
  add searchable labels, mute individual sounds, and choose up to 32 replacement
  variants randomly without immediate repeats or in sequence. Effects, voices,
  UI sounds, streamed music/dialogue/movie audio, ambience and generated weather
  share the same replacement system; existing combat/music shortcuts remain.
  Import/export portable sound-pack ZIPs or link an editable pack directory on
  desktop. Packs retain labels, filenames, volume and variant settings. Video
  export uses the sound preferences selected when recording starts. Graphics
  presets and gameplay saves remain independent of audio preferences.
  Browser movie soundtracks now use the shared mixer, and new browser asset
  exports retain native sound IDs across audio transcoding for pack compatibility.

## 0.40.0 — 2026-12-04

- Fix unarmed attacks using the equipped weapon's swing sound in both games.
  Punches and kicks now use the fist pack's swing and impact sounds, including
  selected weapon voices and restored attacks. Older imported moves retain
  their impact audio and use an Onikage swing fallback until reimported.

- Add optional **T1 corpse dragging** under **F1 → Movement**. Hold R1 + Circle
  beside a settled humanoid corpse and use directions to drag it with the
  existing crouch walk. Release either button to let go. Walls, steep drops,
  water and interrupted movement release the body; saves and rewind retain
  held bodies. This gameplay option starts off and is separate from blood smears.

- Add **Blood diffusion in water** for both games: blood spreads into a soft
  local cloud, drifts with authored texture motion where available, and fully
  dissolves after 1–30 seconds. Drift strength is separate; retaining dry blood
  never makes water blood permanent. Modern blood presets use four seconds;
  Original and existing saved preferences keep the source effect.

- Add **Bloody footprints** and **Corpse blood smears** under Persistent effects
  for T1 and T2. Retained floor blood coats soles and moving bodies, leaving
  finite, weakening trails. Enhanced pools stay anchored while corpses move.
  Modern blood presets enable both; Original and existing saved choices remain.

- Add independent T2 head-removal chance sliders for **Tatsumaru right**,
  **Rikimaru falling/crouching**, and **Ayame front/left** stealth kills. Each
  uses the move's authored neck-blood cue, requires dismemberment, and defaults
  to 0%. Existing rear and other per-move chances remain separate.

- Add an **Exaggerated** blood preset for T1 and T2 under **F1 → Persistent
  effects**, combining large retained pools with strong wound jets and prolonged
  death gushes. Native T2 enhanced blood now creates pools after settled stealth
  kills and keeps them on the floor when corpses move. Original defaults remain.

## 0.39.0 — 2026-12-03

- Add **T2 stealth kills tolerate terrain** in **F1 → Movement**. This optional
  gameplay change lets grounded paired kills start across modest height
  differences and finish on slopes or beside nearby obstructions. Corrections
  are limited to 500 units; water, hazards and lost pairings retain their
  original checks. Saves and rewind preserve the choice; it stays off by default.

- Add **Temporary blood fade** in **F1 → Persistent effects** for T1 and native
  T2. Choose 1–60 seconds for Original/Original HD surface splats and death
  pools, or keep **Source timing**. Retention overrides this timer and Modern
  stains remain permanent. Expiry follows logic ticks, saves and rewind; Clear
  blood and the existing resource limits still apply.

- Fix native T2 Original and Original HD blood abruptly disappearing when its
  authored fade begins. Restore the blood-mask palette and subtract-before-add
  drawing order for temporary stains, death pools and submerged blood.

## 0.38.0 — 2026-12-03

- Restore authored Japanese instructions during native T2 training. Select
  **F1 → General → Subtitle language → English** to use instruction artwork
  from your connected European T2 disc, with Japanese as the missing-disc
  fallback. Narration, lesson timing, controls and saved progress are unchanged.

- Restore the textured burst at the origin of Modern T1 blood spray. Use the
  authored impact artwork with Original HD smoothing while retaining Modern
  droplets. Source hit timing, damage and other blood styles are unchanged.

- Fix custom-model saves and rewind failing to reload when the model pack has
  hair, cloth or equipment motion rules. Preserve the existing checkpoint bytes
  and retain authored body-motion regions.

- Restore the original player and NPC death cues when entering fatal terrain.
  Selected player voices now apply to those falls as well as lethal hits, without
  changing fall movement, collision, camera transitions or death timing.

- Use the selected T2 hero's death recordings for T1 player voice events,
  including **Follow moveset**, saved games and video export. NPC fatal-fall
  events use their own death vocal. Missing or unusable selected audio retains
  the original campaign voice; existing sound slots and music remain unchanged.
- Honor selected T1 and NPC player voices for native T2 deaths and fatal falls,
  including **Follow moveset**. Selected European heroes use their own death
  recordings from the connected European disc. Keep distinct hurt cries, avoid
  duplicate fatal vocals, and preserve selected playback through saves and rewind.
  Unavailable source audio retains the campaign fallback.
- Add own-file **Native T2 boss battle music** and **Native T2 final battle music**
  in **Custom audio**. Replace the authored cues across all 24 campaign battles,
  retaining their original playback windows, restarts and voice interruptions.
  Short files loop and long files stop at the source endpoint. Live edits and
  restored saves use the current local selection at the existing cue position;
  restoring disc sound keeps that position. Save formats remain unchanged.
- Add **F1 → Tenchu 2 → Cutscene language** to play English dialogue from
  your connected European disc during the Japanese native campaign. Use each
  complete European scene, with its authored camera, regional edits and 25 Hz
  timing; retain Japanese as the default and missing-disc fallback. The next
  scene uses the current preference, while saved scenes retain their edition.
  Campaign movies also use the complete European video and audio at their encoded
  timing. The active movie retains its source when the preference changes.
  Chapter introductions and the prologue also use the European narration, artwork
  and source timing, retaining the campaign controls. Opening/title attract
  movies also follow this choice, retaining the source for each active film.
  English subtitles and training narration remain unsupported.

- Add independent optional native T2 head-removal chances for Rikimaru's left,
  Ayame's falling, and Tatsumaru's left/front executions under **F1 → Persistent
  effects**. Each defaults to 0% and requires dismemberment; original paired
  motions, sounds and weapon events remain. Settings survive saves and rewind,
  separately from graphics presets.

- Reduce native T2 combat-style and actor-selection stalls by retaining prepared
  terrain, scenery, items, HUD artwork and environmental effects while refreshing
  actor meshes, including both gameplay and cinematic actors on imported T1
  stages. Scene, mesh-setting and source-resource changes retain full preparation.
  Refresh the GPU pose cache with the actor meshes to avoid reusing obsolete body
  geometry after a selection change.
- Add Android native gamepad input for buttons, D-pad, sticks and triggers through
  the existing controls editor, menus and diagnostics. Keep touch available and
  suppress held inputs across focus changes/disconnections. Physical USB/Bluetooth
  controller verification remains open; Android controller vibration is unavailable.

- Extend **Movement → Back + attack special** to native T2. Hold Back and press
  attack with weapons drawn to use the selected moveset's authored backslash
  without a backward dodge. Off preserves source controls; guard, crouch,
  stealth attacks and committed actions retain their existing priority.
- Add optional **Import T2 stealth kills** for T1 heroes using a T2 Rikimaru,
  Ayame or Tatsumaru moveset. Import both actors' front, back and side execution
  tracks, authored sound/blood cues and Tatsumaru's weapon transitions. T1
  eligibility, interruption, recovery and blood effects remain; default behavior
  and graphical presets are unchanged.

- Keep Rikimaru's sword stowed through his complete native T2 bone-breaking
  counter when **Stow blades for unarmed kills** is enabled. Restore the drawn
  appearance after the execution; source timing, damage and weapon state are unchanged.

- Add **F1 → General → Custom audio** to import your own block and weapon-clash
  audio for players and enemies in T1 and native T2. Each sound can be previewed
  or restored to the disc version; original event timing, sound channels,
  spatial levels and volume/pause controls are retained. Local audio preferences
  are independent of graphical presets and compatible with existing saves.
- Add an optional own-file background theme for native T2 in **Custom audio**.
  Loop during ordinary gameplay, yielding to authored music and streamed speech. Menus,
  story scenes, death and imported T1 stages retain their audio; pause, music
  volume and restored scene time are respected. Disc audio remains the default.
- Custom player bodies can opt into ambient shading, retaining curved surface
  detail in shadow under dynamic lighting. Existing packs and Original are unchanged.
- Custom skinned player models can supply per-joint inverse bind transforms,
  preserving authored arm poses and smooth joints when retargeted to the retail
  animation skeleton. This affects presentation only; existing packs retain
  their previous bind convention.
- Add **Secondary motion → Body motion** for explicitly authored custom model
  regions, with bounded inertia, fixed boundaries and matching CPU/GPU poses.
  Original remains off; Modern presets enable supported regions. Retail bodies,
  gameplay, collisions and equipped weapon transforms are unchanged.
- Demo catalogs can select a named player model for each clip, including
  deterministic 4K/60 fps videos of custom appearance options.
- Reduce T1 combat-style switching stalls by retaining prepared terrain and
  other unchanged meshes. Refresh the selected appearance and sheath, and keep
  full preparation when a style first imports new weapon geometry.
- Add **F1 → Tenchu 2 → Difficulty** with Easy, Normal and Hard during native
  T2 gameplay and menus, including T1 stages using T2 rules. Show the current
  choice and retain changes across areas, retries and savestates; Normal remains
  the default. Existing actor state is preserved and graphical presets remain
  independent. Randomizer retries keep changes; new rolls use seeded difficulty.
- Give optional unarmed hits their own fist impacts instead of the equipped
  weapon's sound. Native T2 and new T2 move imports use Tatsumaru's samples;
  T1 uses Onikage's fist sounds when imported impact audio is unavailable.
  Existing moveset imports, savestates and replay formats remain readable.
- Fix independently selected Hanbe and Tatsumaru (Suzaku) / Izayoi swords
  staying hidden with other movesets in T1 and native T2. The selected swords
  follow draw/stow state; attack contacts, damage and source movesets stay intact.
- Restore temporary sword draws during imported T2 attacks in T1, including
  Tatsumaru's left attack. Follow moveset and independently selected swords use
  the same source draw window without changing motion or attack contacts.
- Restore Hanbe's four temporary sword draws when using his moveset in native
  T2. Imported Hanbe and Tatsumaru blades also recover when damage interrupts
  an attack on any hero. Existing Hanbe saves fill missing draw metadata from
  the connected model library while retaining their saved pose and timing.

## 0.37.2 — 2026-11-27

- Filter SDL controller stick drift and jitter before all input consumers,
  including freecam in T1 and native T2. Preserve gilrs as the default with its
  existing filters; retain raw SDL readings in diagnostic reports.
  Reported native PS4/PS5 input failures under gilrs remain under investigation.
- Follow the selected T1 hero moveset for optional sheathing, drawing and
  sheathed turning animations, including changes made during a mission. Keep
  the chosen player movement and unarmed style preferences.
- Include T1 jump, fatal-fall and item-use vocals in the selected player voice,
  including **Follow moveset** and localized voices.

- Rename the project to **Tenchu Native** at `Fuuzetsu/tenchu-native`. New builds
  launch as `tenchu-native`; keep `tenchu-pc` compatibility executables and the
  existing download archive names. Update desktop, browser and Android branding.
- Use `tenchu-native` desktop data/configuration/cache directories for new
  installs, with fallback to existing `tenchu-shinobi-gaisen-pc` directories.
  Preserve campaigns, saves, settings, artwork and explicit `TENCHU_*` overrides.
- Android now installs as `org.tenchu.nativeport`, separately from the old app;
  import discs/artwork again. Browser storage uses `tenchu-native/`; old browser
  saves can be transferred with Export save / Import save.

## 0.37.1 — 2026-11-26

- Add a live controller backend selector under **F1 → General → Controls**:
  gilrs remains the default; desktop builds can switch to SDL automatic without
  restarting. Windows also offers XInput-only and WGI-only diagnostic modes.
  Include the upstream gilrs vibration-worker shutdown fix for safe switching.
  Keep existing bindings, simultaneous keyboard input and vibration; package SDL
  with the desktop downloads. No Steamworks setup is required.
- Add manual controller selection and require deliberate input for automatic
  selection, preventing small stick drift from claiming the active device.
- Add a controller input test, stuck-input release/reconnect controls and test
  notes. Diagnostic reports retain eight backend attempts, device mappings,
  button/axis activity, focus/polling history, initialization errors and backend
  warnings. A disc-free **check-controllers** command checks initialization and
  switching. These tools help diagnose Windows/Steam reports; the reported
  hardware combinations have not yet been verified.

## 0.37.0 — 2026-11-25

- Add one optional imported music theme to the T2 scenery sandbox in F6, on
  desktop and Android. Retain WAV, Ogg Vorbis, MP3 or FLAC bytes, loop the whole
  file and keep the selected disc theme as fallback. Saved sessions retain their
  own theme without changing the next-launch choice; native T2 music is unchanged.
- Clarify completion controls for T1 stages played with native T2 rules: show
  **Stage complete**, **Retry stage** and **Quick launcher (F6)** instead of
  campaign completion and mission selection. The standalone preview offers
  **Close preview**. These single-stage runs still do not advance a campaign.
- Add optional **Enemy behavior → Watchman shuriken** for Gaisen. Eligible
  Watchmen receive three shots once per actor, using original aim, throw and
  projectile behavior without taking NPC inventory. Off by default; changing
  profiles or settings does not refill stock. Saves and rewind retain it.
- Level Studio's T1 scenery browser lists the eleven source areas by name and
  prevents selecting nonexistent areas. Added scenery remains decorative.
- Show English T1 title and options labels when English and High-definition text
  are selected, including choices, controller layouts and records. Original
  retains its disc lettering; baked background and movie lettering are unchanged.
- Mid-mission savestates and exported `.treplay` rewind recordings use format 50
  to retain optional Watchman stock and sandbox audio. Load older states and
  recordings with the build that created them; campaign progress remains compatible.

## 0.36.0 — 2026-11-24

- Opening, training and ending movies now use the built-in decoder when FFmpeg
  is missing on Windows or Linux. No installation or download is needed for
  playback; explicit FFmpeg paths remain supported and report configuration errors.
- Add optional **Movement → Double guard draws / sheathes** for Gaisen's
  enhanced guard controls. Two quick guard taps draw or stow, while held guard,
  directional dodges and committed actions keep their behavior. Requires weapon
  sheathing; off by default. Native T2 retains its original shortcut.
- Add **General → Menu buttons → Cross / Triangle** for Cross to confirm and
  Triangle to go back in T1 and native T2. Localized prompts and original/HD
  menu artwork follow the choice. Keep the existing Cross/Circle and Circle/Cross
  preferences, keyboard actions and gameplay bindings.

- Add three selectable **Player model → Combat style slots** and a rebindable
  **Next combat style** action for Gaisen and native T2. The shortcut is unbound
  by default and switches complete compatible movesets only from a free grounded
  stance, preserving body, independent equipment/voice and unarmed preferences.

- Tighten high-definition HUD numbers in T1 and native T2, keeping health, Ki and
  item counts aligned as values change. Apply the same compact spacing to native
  T2 equipment and results; Original retains its disc sprites and spacing.
- Replace the optional bleeding banner with a small red drop beside health while
  bleeding in T1 and native T2. **Bleeding → Detailed bleeding status** restores
  the countdown; bandage stock and treatment remain in the item selector.
- Add **Movement → Back + attack special**, off by default, to trigger Gaisen's
  original Up–Down–Square attack with held Back plus attack. Uses the active
  moveset's authored special, including supported imports; unavailable moves and
  native T2 keep their original controls.

- Add **Simulation → Full enemy melee damage**, off by default, for T1 and native
  T2. Remove the original NPC-on-NPC melee reduction to one-third damage while retaining
  other source modifiers, blocking and damage reactions. Player attacks,
  projectiles and special damage keep their existing rules.
- Strengthen optional Blizzard weather with denser blowing snow, directional
  trails and cold mist. Weather mist controls the veil while roofs and walls
  preserve shelter; Original weather and enemy detection remain unchanged.
- Shorten automatic graphics tuning in T1 and native T2 with quick trials across
  every scene, followed by full-duration validation before applying the result.
  Show tuning phase, scene progress and elapsed time; cancellation keeps settings.
- Fix rigid sheathed idle poses when selecting T2 boss movesets in either game.
  Use the host's existing sheathed idle when the source only supplies a bind
  pose, preserving authored idle animations, combat moves and original NPCs.
- Add **Player model → Stow blades for unarmed kills** for T1 Rikimaru's
  bone break and Ayame's leg lock, plus native T2's unarmed counter phases.
  Keeps existing stowed equipment and the T2 sword finish, with no changes to
  damage, timing or weapon state. Off by default; both heroes have demo clips.
- Modern sparks now give T1 bonfires and burning characters small warm embers
  with fading trails, including the Mission 5 execution scene. Original retains
  its square particles; the `fire-sparks` demo compares both appearances.
- Remember separate sheathed unarmed styles for Rikimaru, Ayame and Tatsumaru
  under Movement. Choices follow the campaign hero across T1/native T2 and saves,
  independently of body and armed movesets. Each hero initially follows the
  existing default style; reset an individual choice to follow that default again.
- Fix floating Rikimaru sword grips and overlapping T1/T2 scabbards with mixed
  equipment, including the optional T2 sheath. Keep independent T1 swords'
  stowed grips and restore draw/sheath sounds when selecting T1 hero moves or
  weapons in either game.
- Add the original European Kagami/Toda execution to native T2 through
  **Persistent effects → Uncensored execution scenes**, including the severed
  head, ignition and throw. Requires a connected EU disc and uses its English
  audio and scene timing. Off by default; the Japanese scene remains the fallback.
- Compatible T2 player appearances now blink and move their mouths during native
  T2 cutscenes, using the scene's original cues and each selected body's facial
  textures. Preserve playback and expressions through save/rewind.
- The updated optional T2 HD artwork reconstructs the aiming reticle from the
  disc, preserving its outlined four-blade shape and colors.
- Optional unarmed punches and kicks no longer sever limbs in T1 or native T2.
  Remember the lethal strike through death animations and saved-state restores,
  preserving blade kills and scripted executions.
- Fix native T2 freezing after optional reinforcement calls, including Seeded
  Mix: newly summoned guards now render with their weapons.
- Restore native Tenchu 2 boss and final-battle music from the original disc,
  including battle restarts, death music and saved playback positions.
- Restore original Tenchu 2 rain in Toda War Camp and Gohda Castle, and snowfall
  at Rikimaru's Burning Dawn Temple. Preserve source splashes, thunder, cutscene
  weather commands and timing; optional weather settings remain available.
- Mid-mission savestates and exported `.treplay` rewind recordings use format 48.
  Load older states and recordings with the game build that created them;
  campaign progress files remain compatible.

## 0.35.14 — 2026-11-15

- Add **Movement → Unarmed style → Wang Xiaohai (Tenchu 2)**: his five-strike
  punch/kick combo, side attacks and forward lunge while weapons are stowed.
  Native T2 reads the running JP disc; T1 imports a JP/EU disc or a portable
  `.t2moves` file for desktop, Android and browser use. Preserve his source hit
  timing and strike geometry, the selected armed moveset and existing defaults.

## 0.35.13 — 2026-11-15

- Add **Player model → Tenchu 2 Rikimaru sheath**, an optional visual replacement
  for T1 Rikimaru using an imported T2 JP or EU disc. Remove his built-in sheath,
  retain his sword and combat, and align the stowed grip with the replacement.
  Also fits his armoured outfit. Off by default, with original assets as the
  fallback when T2 is unavailable; includes the `rikimaru-t2-sheath` demo.

## 0.35.12 — 2026-11-15

- With T2 Block / dodge controls in T1, hold Circle and a direction to roll away
  from a settled wall-hug, matching T2's shortcut. Double-tap rolls remain available.
- Add **Movement → Allow unarmed blocking** for native T2 and T1's optional
  guard controls. Block frontal melee while weapons are stowed, using the active
  moveset's block reaction and recoil. Independent of unarmed attacks; off by
  default to preserve retail T2's drawn-weapon requirement.

## 0.35.11 — 2026-11-14

- Keep object identifiers visible on T2 scenery gallery cards instead of
  shortening every label to the game name.

## 0.35.10 — 2026-11-14

- Select visible campaign walls in Level Studio, along with floors and roofs.
  Wall clicks select their source collision column; a separate collision picker
  and edited-surface list retain access to invisible or cut terrain.
- Replace the campaign terrain inspector's raw collision field with named T1
  flags and a mutually exclusive T2 material selector. Preserve other source
  bits and keep raw values under Advanced.
- Add searchable visual galleries for character types, T1/T2 appearances and
  scenery, with game/source filters, textured previews and selection highlights.
  Show model previews on placed-object tooltips and PNG previews when importing
  assets or assigning custom materials. Prepare only visible previews.
- Keep campaign prop, pickup and patrol sections expanded when adding, removing
  or moving entries changes their heading text.

## 0.35.9 — 2026-11-14

- Speed up terrain edits in Level Studio by reducing shadow-preparation work,
  preserving spatial cell order and triangle order within each cell.
- Reduce smooth-model preparation work during loading and Studio edits by
  avoiding many small temporary allocations. Preserve normals and curvature.

## 0.35.8 — 2026-11-14

- Reduce terrain rebuild work in Level Studio with smaller vertex-sharing
  lookups for rigid meshes, preserving seams, normals and triangle order.
- Reduce CPU work when preparing refined models during scene loading and
  graphics changes, while preserving geometry and skinning.

## 0.35.7 — 2026-11-14

- Speed up campaign terrain sculpting in Level Studio by skipping faces outside
  the edited footprint and reusing temporary polygon storage. Preserve surface
  clipping, side walls, UVs and collision alignment.
- Reduce repeated Studio edit stalls, especially on imported T2 maps, by reusing
  texture analysis while source texture data is unchanged. New UV regions and
  changed palettes or source images still refresh normally.

## 0.35.6 — 2026-11-14

- Reduce CPU work when sorting large groups of translucent effects, including
  detailed waterfalls. Preserve equal-depth blend order and coplanar stain layering.
- Reuse prepared translucent terrain in T1 and Level Studio, including detailed
  waterfalls. Camera-dependent blend order stays live, and terrain edits or
  graphics changes rebuild the cached geometry.

## 0.35.5 — 2026-11-14

- Reduce Studio edit stalls by sharing texture analysis between artwork,
  terrain and lighting preparation. Cached artwork avoids decoding unchanged
  model textures again while new assets retain their sprite and recipe inputs.
- Speed up smooth-model and waterfall geometry preparation by reusing vertex
  adjacency indices, preserving normal calculations, curved surfaces and seams.

## 0.35.4 — 2026-11-14

- Reduce static terrain and shadow upload memory and Studio edit stalls by
  sharing repeated vertices on the GPU and sorting shadow triangle indices.
  Preserve triangle order, texture seams, weather shading and source geometry;
  unshared geometry keeps its existing upload path.

## 0.35.3 — 2026-11-14

- Reduce Studio terrain-edit and scene-loading stalls by preparing mist only
  from waterfall geometry, avoiding redundant geometry copies during uploads,
  and skipping unused curvature data for meshes that only need smooth lighting.
  Geometry, effects and graphics presets are preserved.
- Further speed up edits to imported T2 terrain by sharing texture analysis
  with artwork selection and reusing unchanged image data during material binding.
  Edited assets, scrolling textures and artwork switches still refresh normally.

## 0.35.2 — 2026-11-14

- Speed up Level Studio terrain edits and scene loading by sharing texture
  lookups across material and lighting preparation, and skipping archive reads
  for absent artwork overrides. Existing graphics settings and rendered output
  are preserved.

## 0.35.1 — 2026-11-13

- Fix Android release compilation for Level Studio's bundled-asset support.
  Individual asset import remains available on desktop and in the browser;
  Android opens maps with their assets already bundled.

- Reuse prepared characters, weapons, scenery and decoded artwork during Studio
  terrain edits. Rebuild source terrain/collision without reloading unchanged
  assets, and keep weather accumulation running across edits.
- Show live character, ornament and scenery counts in Studio. Open **Limits** to
  raise per-map character, ornament, patrol, scenery, event and campaign-object
  budgets. Extended `.tenchu` maps retain every placement; retail `.msn` export
  rejects counts it cannot represent. Extended elimination missions show a
  readable remaining-enemy count. Schema 4 retains existing JSON project support.
  Recreate trial-mission savestates and rewind recordings from earlier builds.
- Populate the campaign browser when opened and explicitly reload the selected
  T1 layout or T2 sequence into the Studio preview. Browsing untouched campaign
  templates no longer fills the project library and prevents further loads;
  edited work is still saved before switching.

- Level Studio shows every placed character in the 3D editor, including actors
  that start dormant under the original gameplay rules. Playtests retain those rules.
- F1 opens the normal settings and inspection menu during Studio playtests.
  Temporary playtest settings are discarded on restart or return to editing.
  Switching campaigns, running benchmarks and importing savestates/rewind require
  returning from Studio first, keeping the playtest and campaign separate.

- Use physical WASD/QE positions for Studio camera movement, matching in-game
  free camera and default playtest controls on Dvorak and other keyboard layouts.
  Text entry and editor shortcuts continue to follow the keyboard layout.

- Open T1 campaign layouts and connected T2 map/sequences as Level Studio projects.
  Edit source terrain elevation, ramps and holes with matching visible geometry
  and collision, plus characters, patrols, static props and pickups. Campaign
  projects use Gaisen playtests and authored events; retail scripts/cutscenes,
  native T2 AI and dynamic T2 scenery are not imported. Source-disc assets remain
  references in saved projects.

- Import custom PNG textures, triangulated OBJ models, and WAV/Ogg Vorbis/MP3/FLAC
  music and effects into Level Studio. Set model scale and material textures,
  place models, audition audio and queue it in events. Custom files are embedded
  in shared `.tenchu` maps; source-disc assets remain references. Earlier Studio projects remain readable.

- Record map schema, game version and source commit in Studio projects, preserving
  the creator build and updating the last-saved build on export and save. Inspect
  these markers under **Projects → Map format & build**.

- Render the mission-editor clock with sharp text and remaining-enemy candles
  with scalable artwork. Preserve the original clock spacing, leading-zero and
  blink behavior, candle count and source flicker. Original sprites remain
  available with Sharp text / Replacement artwork disabled.

- Seek weather from dry ground to a selected elapsed time in Level Studio and
  **F1 → Weather** in both games. Preview snow cover, wetness, puddles and storm
  lighting immediately, including while paused, without advancing gameplay.

- Fix Level Studio freezing on viewport clicks and drags. Align the title tools
  in a themed panel and reorganize Studio into clear workspace tabs, view modes
  and grouped environment controls.
- New Studio maps and imported retail challenges inherit your current graphics
  settings. Saved projects keep their environment; **Use my game settings** in
  Environment restores your preferences for the current project.

## 0.35.0 — 2026-11-13

- Not published: Android compilation failed before release publication. The
  Studio update is included in the next release; the v0.35.0 tag is unchanged.

## 0.34.0 — 2026-11-13

- Add a built-in **demo --studio** tour with fourteen short feature chapters,
  including T1/T2 assets in one map. Export it through the existing 4K/60 video
  recorder with synchronized source sound cues. Demonstrations use temporary
  projects and do not read or write the user's project library.

- Build maps faster in Level Studio with rectangular selections, atomic area
  fills, tile sampling, rotated two-layer stamps saved in projects, and region
  events created from a selection. Add precise scenery snapping, keyboard
  nudging, grounding and named camera views. Older Studio projects still open.
- Add **Projects → Open T1 + T2 garden example**, an editable mixed-disc map with
  cherry trees, lanterns, T2 scenery and Rikimaru, patrols and weather events.

- Add **Level Studio**, a separate editor integrated into the game. Open it from
  either title or with **Shift+F10** in the menus. Includes a 3D workspace and
  zoomable map, terrain brushes, character and patrol editing, undo/redo,
  project libraries, original challenges, and retail mission import/export.
  Preview project lighting, shadows and animated weather, combine disc-backed
  T1/T2 character appearances and decorative scenery, and author events with
  ordered sound/music cues. Isolated playtests restore the previous game and
  settings on exit. The original Mission editor remains available.

## 0.33.1 — 2026-11-13

- Fix T2 invisibility leaving T1 model overrides mostly opaque. Imported bodies
  now use the same quarter-strength additive effect on native T2 and imported
  T1 stages; separately selected weapons keep their normal appearance.

- Restore T2's textured transformation, weapon and projectile trails, and draw
  the invisibility cloth in front of the character as in retail. Applies to
  native T2 stages and T1 stages played with T2 rules.

## 0.33.0 — 2026-11-13

- Add optional HD artwork to T2's title, mission selection, equipment, results,
  prologue and briefings, plus HUD and all 21 inventory icons. Download **Tenchu 2
  artwork v3** from **F1 → Visual assets** and enable **Replacement artwork**.
  Item icons also work on T1 stages with T2 rules. Sharp text stays independent;
  original artwork remains available, including with older or partial packs.
- T2 HD menu legends follow the selected confirm/cancel button convention,
  including live changes while paused.

## 0.32.2 — 2026-11-13

- Add **F1 → Overlays → Sound triggers** for native T2: instruction-sign entry
  regions, spatial lesson targets and sound-producing scenery. Click or tap a
  cyan marker to preview its audio, including while paused or in free camera,
  without advancing lessons or activating traps.

- Fix in-game update/download and other web links failing to open the browser.

- Include **Cross the Checkpoint** (Shinobi Gaisen Mission 4) in the built-in
  performance benchmarks and automatic graphics tuning.

## 0.32.1 — 2026-11-13

- Follow original mission and Tatsumaru unlock progression from the T2 title's
  **Campaign** entry. F6's original mission-selection shortcut still exposes all
  missions. Existing campaign progress and v0.32.0 quickstates remain compatible.

- Return to the T2 title after a campaign's ending and credits, and when leaving
  chapter narration or movies with Start + Select.

## 0.32.0 — 2026-11-12

- Fix T2 blood flickering on floors and walls as the camera moves, including
  overlapping stains and HD blood.

- Keep the game window responsive while the diagnostic-report save dialog is
  open. Gameplay, rewind and frame advance remain paused until it closes.

- Show T2 training signs and other dormant scenery at long distances with
  **Distant scenery without fog**. Restore the training signs' Japanese
  instruction audio and original lesson progression. Native T2 quickstates now
  include lesson and narration state; make fresh F11 snapshots after updating.
  Campaign progress saves remain compatible.

- Keep mapped T2 enemies and their own equipment in T1 cutscenes played with
  T2 rules, including Onikage's encounter in **Free the Princess** (Mission 10).

- Reduce frame preparation time in native T2 and T1 stages under T2 rules,
  especially with detailed characters and all enemies active.

- Fix native T2 sky and distant scenery layers flickering through one another,
  including the training stage. Backgrounds now compose in their original
  order without competing for the same depth value.

- Keep multiple named campaign saves for Shinobi Gaisen and native T2 JP. Open
  **Campaign saves** from either title or the top of F1 to see each character's
  progress, create or duplicate a campaign, rename it, or switch back to it.
  Existing saves remain the first campaign; autosaves and F11/F12 slots stay
  separate for each campaign. Browser save exports include every T1 campaign.

## 0.31.1 — 2026-11-12

- Match the original T2 title's selection colors while fading into its idle
  movie: all three choices turn red instead of keeping one highlighted.

## 0.31.0 — 2026-11-12

- Switch between Shinobi Gaisen and the original Japanese Tenchu 2 title menu
  with Left/Right or the on-screen button. Importing the T2 disc opens its title
  directly; the menu leads to campaign selection and PC settings, with the
  original artwork, sound effects, fades and idle movies. T2's mission editor
  remains unavailable.

- Keep the selected player body and weapon set during T1 cutscenes played with
  T2 rules, including Mission 10. Custom bodies and independent weapon choices
  follow the authored poses and drawn/sheathed state.

- Fix freshly landed T2 blood flickering against floors, including T1 stages
  played with T2 rules. Live stains use the same surface separation as retained
  decals; original drop physics and fade timing are unchanged.

- Reduce geometry preparation and uploads in imported T1 cutscenes, including
  Mission 10's Onikage encounter, and in native T2 scenes with fog disabled.

- Keep Backspace cutscene fast-forward available when an overlay button has
  keyboard focus. Open settings and modal dialogs still reserve their input.

- Fix excessive geometry rebuilding and uploads in T2 gameplay with fog disabled,
  including T1 stages played with T2 rules. Stationary scenery stays on the GPU;
  moving objects, foliage animation and transparent face ordering remain live.

- Hide the timer and time-adjustment notices in custom maps and Mission editor
  challenges with **F1 → General → Custom map timer**. Time limits, scoring and
  records continue normally.

- Choose **F1 → General → Subtitle language (T1)** independently of dialogue
  audio and scene/camera language. Supports English, French, Italian and Japanese
  in T1 scenes, movies and T1 scenes played with T2 rules. Follow game language
  keeps the original linked behavior; native T2 JP captions remain Japanese.

- Restore the remaining native T2 cutscene particles, animated fire/light sprites,
  burning actors and original frame-feedback effects. Pausing keeps effects still;
  Original and Modern presets share the authored timing and random-number order.

- Restore Android and packaged desktop/browser builds after adding HTTPS support
  for artwork downloads and release checks.

- Download and install either HD artwork pack from **F1 → Visual assets** on
  desktop and Android. Shows version, size, progress and cancellation; verifies
  downloads before activation and preserves existing packs on failure. Installed
  packs are shared across game updates; manual imports remain available.

- Show newer stable releases at the top of F1. A background check runs once per
  game launch and can be disabled in General. Updates are downloaded manually;
  the game never replaces its executable.

- Fix actor sounds using positions from later in the update, which could give
  footsteps the wrong volume and stereo position while using a speed scroll.

- Update the mid-mission savestate format to retain pending sound positions,
  T2 story effects and independent subtitle tracks.
  Older snapshots require the build that created them; campaign saves are unchanged.

## 0.30.1 — 2026-11-12

- Restore Android builds after the native T2 randomizer integration.

- Fix a Mission 4 guard treating valid ground as a wall at an indexed terrain
  boundary. Out-of-range lookup entries are skipped safely instead of reading
  neighboring pointer data.

- Fix replacement player bodies sinking into the ground in native T2 cutscenes,
  especially while kneeling. T1, T2 and custom bodies now follow the authored
  body's contact height, including during jumps and falls.

- Fix large reinforcement groups stacking at one point and pushing guards out
  of bounds. Optional T1 group calls now use separate nearby spaces on clear,
  covered ground connected to the caller. Single-guard source placement remains.

- Fix stationary guards in the T2 scenery sandbox turning toward an unseen
  player. Guards without a route now use Gaisen lookout AI; guards with a route
  retain patrol AI. Applies to Europe and JP sandbox mode.

- Fix limbs disappearing behind the wooden backdrop in T2's mission selector.
  Character previews now use the original model position and camera projection.

- **HD artwork v4** fixes the corrupt yellow/red strips on the original volume
  menu's slider knobs. Update the separate artwork pack; existing compatible game
  builds can use the correction.

- Fix optional severed-wound bleeding in Kataoka's SA execution scene. The
  detached head and stump now bleed for the configured duration and leave ground
  stains in both English and Japanese endings. Original scene timing is retained.

## 0.30.0 — 2026-11-11

- **F1 → General → Benchmarks** now runs native T2 scenes in both hosts,
  including automatic graphics tuning. The active campaign or randomizer stays
  untouched; returning preserves weather, cloth and wound effects. The existing
  `benchmark` command also accepts a Japanese T2 disc.

- Native T2 supports **F1 → General → Randomizer** and **F7** in both desktop
  hosts. Roll native JP missions or connected T1 stages, player bodies and
  movesets, starting enemies, health, facing, equipment and ground pickups.
  Mission roles and patrols remain attached to their authored slots. Native
  seeds use a separate format and preferences file; existing T1 seeds retain
  their rolls.
- Native randomized runs preserve health and supplies across areas, retry the
  same roll, advance after results and leave normal campaign saves untouched.
  Start a native seed before loading its savestate; **End randomizer** restores
  the normal session. T2 models and movesets can load without a T1 donor disc.

- Native T2's F1 → Movement can export Tatsumaru's moves directly from the
  running JP disc to a portable `.t2moves` file for T1 on other devices.
  Native T2 already has these moves; the import button now explains that it
  applies to T1.

- F1 explains that native T2 already randomizes ordinary player death motions;
  **Alternate player deaths** applies to T1's fixed collapse animation.

- Native T2 and imported T1 stages support F1's optional **Enemy behavior**
  profiles, seeded mixing, per-guard combat/idle choices and mission progression.
  Native perception, weapon reach, motions and collision remain in use; bosses,
  story actors and mission targets keep their original behavior. Off by default.
- Optional Coward and witnessed-kill reinforcement calls now work in native T2.
  Calls require distance and terrain cover, respect group/population limits,
  preserve the caller's guard appearance and voice, and cannot form recursive
  waves. Witnessed-kill calls require **Keep all enemies active**. Saves and
  rewind retain assignments and pending calls.
- Fix native T2 actor placement and repositioning remaining unavailable after
  a completed stealth kill.

- Restore T2's original ground shadows in gameplay and 3D cutscenes, including
  T1 stages played with T2 rules. Shadows follow the native feet and terrain,
  and remain visible on coplanar floors. F1's **Original blob shadows** now
  controls them; Modern High/Ultra keep using their existing model shadows.

- F1 explains why the T1 Mei-Oh lightning and burning-body crackle controls do
  not apply to native T2. Weather lightning and native fire sounds remain
  separate.

- **High-detail heroes** now covers T2 Rikimaru, Ayame and Tatsumaru outfits
  in both games, including native T2 cutscenes and character overrides. Refined
  surfaces preserve joint lengths, skinning and attachments; custom models are
  retained. Native T2 exposes the setting in F1. Modern High/Ultra include it,
  and Original keeps the authored geometry.

- Native T2 supports F1's **Modern gunfire**: brief muzzle flashes and lights,
  drifting smoke and impact flashes follow the original shots. Effects retain
  finite lifetimes through saves, rewind and fast-forward. Modern High/Ultra
  enable them; Original remains unchanged.
- Savestates and recordings use an updated state format. Earlier files require
  the build that created them.

## 0.29.1 — 2026-11-11

- Fix roof slope and grapple checks on imported T1 stages. T2 now receives the
  surface that produced the queried height, instead of an overlapping roof
  underside that could incorrectly reject a grapple or change ledge handling.

- Native T2's F1 menu explains why T1 shop-room lighting and the English
  **Crimson Blade → Shuriken** correction do not apply to its equipment screen.

## 0.29.0 — 2026-11-11

- Fix blue-tinted T2 guards, player models and weapons on imported T1 stages.
  Imported stages now use neutral shading instead of the palette from the T2
  map used to load character resources.

- Native T2 cutscene player overrides now use the selected character's weapons
  and scabbards, including explicit weapon choices and equipment inherited from
  an enabled moveset. Authored held/sheathed states and other actors are retained.

- T1 character voice overrides now follow T1's dialogue language instead of
  always using the Japanese bank. F1's voice selector also offers explicit
  English, French, Italian and Japanese T1 voices in both games, including
  English T1 Ayame with a T2 body or moveset. Weapon sounds remain independent.

- Fix white severed-limb droplets and death gushes in native T2 with
  **Original** and **Original HD** blood. Both now use T2's red blood sprite.

- Native T2 and imported T1 stages support all five F1 gameplay presets:
  **Original**, **Living world**, **Keen guards**, **Relaxed stealth** and
  **Practice**. Apply them during a mission to set activation, sight, cutscene
  speed and practice tools, reset other gameplay tweaks and disable armour.
  Graphics, character overrides, inventory and mission progress are retained.

- Native T2 supports F1's repeat-detection damage and maximum-bonus controls.
  Each guard gains damage only after fully calming down and directly seeing
  the player again. Shared alarms and brief sight loss do not count. Melee,
  arrows and gunshots retain native hit reactions and timing; saves and rewind
  preserve each guard's history. Off by default; disabling it or entering a
  new area resets encounters.

- Native T2 supports F1's **Forward melee assist**. Forward and side melee
  attacks prefer a nearby enemy ahead with a clear terrain path, retain valid
  combo targets, and steer only during the original wind-up. Imported movesets
  and optional unarmed styles work with the same setting. Native damage,
  reach, hit timing and other attack types stay unchanged. The option stays
  off by default and persists through saves and rewind.

- Native T2 supports F1's **Multi-target player attacks**, including imported
  movesets and optional unarmed attacks. Each striking limb can hit each enemy
  once during its active frames, while native damage, blocks, terrain checks,
  recoil and clashes still apply. The setting stays off by default; changes
  apply to the next swing. Saves and rewind preserve an active swing's hit list.
- Savestates and recordings use an updated state format. Earlier files require
  the build that created them.

## 0.28.0 — 2026-11-11

- Selecting T1 Rikimaru or Ayame no longer replaces the sheathed idle with
  their rigid neutral pose. T1 keeps its optional sheathing fallback, and T2
  keeps its native sheathed idle. Draw, sheathe and attack animations still
  follow the selected moveset where it supplies them.
- Fix HD replacement blades appearing through the sheaths when T1 heroes
  stow their weapons. Stowed grips now use separate geometry from drawn weapons.
- T2 movesets in T1 now use their own turn speed, including T2's slower
  forward turning and straight backward movement while sheathed. **Keep player
  movement** retains T1's movement behavior and turn speed.

- Fix retained ground blood disappearing along Mission 4's route after the
  first boss (#65). Stains and wound drips now recognize the blended ground
  polygons, and the renderer draws their opaque texels before the stains.
  Original, Original HD and Modern stains remain on the actual ground.

- Fix a native T2 weapon-clash crash when all-active mode or placed actors
  produce more than 64 overlapping collision entries. Clashes retain their
  original order and process contacts beyond the original pool size.

- Native T2 supports F1's **Quick shuriken evasion** and **Strict corpse
  visibility**. Enemies can sidestep during shuriken aim, with a per-enemy
  cooldown and terrain checks; corpse discovery can require sight to the animated
  body. Both stay off by default and survive saves and rewind. F1 also explains
  that T2 already uses independent enemy attack cooldowns.

- Native T2 supports optional enemy/player head and forearm severing through
  F1's dismemberment controls, including chances, side preference and resting
  pose. Rear kills use T2's authored blood timing; detached parts retain their
  state through saves and rewind. Native, imported and custom player bodies
  use the shared finite severed-wound bleeding. The SA Kataoka execution option
  also works in imported T1 Mission 5. Gameplay changes stay off by default.
- Fix native T2 rendering discarding the selected body-stain, wound-drip,
  weapon-blood and extra death-gush settings.

- Native T2 supports **Unarmed attacks while sheathed** and **Unarmed style**.
  Tatsumaru uses the running JP disc's punches, kicks, hit frames and striking
  limbs; Onikage uses the connected Gaisen disc. Grounded attacks and combos
  leave weapons stowed and retain the selected armed moveset and voice. Style
  changes wait for the current attack to finish. Saves and rewind retain the
  optional attack state, including on imported T1 stages. Unarmed hits do not
  add blood coatings or swing spray to stowed blades.

- Native T2 supports the rebindable **Draw / sheathe** action and F1's sheathed
  movement speed, detection range, damage multiplier and one-hit challenge.
  Manual transitions use the active moveset's original animation, weapon-swap
  frame and sound. Committed actions and scripts retain control. The optional
  settings and pending input survive saves, rewind and recordings in both
  launchers, including imported T1 stages. Native T2 already keeps weapons
  sheathed after injury; F1 now explains why that T1 option does not apply.

- Native T2 supports **F1 → Movement → Analog / modifier walking** and its
  walk/run threshold in both launchers. Light stick input or the rebindable Walk
  modifier uses T2's original ninja/kunoichi walk cycles; full tilt restores the
  selected moveset's run. Classic controls walk forward, and camera-relative
  controls support every direction. Saves, rewind, recordings and simulation
  resets retain the option. The Controls editor also exposes the native Bandage
  binding.
- Savestates and recordings use an updated state format. Earlier files require
  the build that created them.

- Native T2 supports F1 foliage detail, per-tree variation, falling leaves and
  petals, leaf density, and movement scatter. Original T2 vegetation textures
  now drive the shared geometry and wind effects; its autumn trees shed leaves.
  These effects also work on imported T1 stages and advance on game ticks,
  independently of redraws, with save/rewind support. Modern High/Ultra include
  them; Original stays unchanged.
- Native T2's **Tracks on existing snow** works on imported T1 snow stages
  with Original weather. Tracks use the imported terrain's texture for their
  snow mask, persist across redraws and can be cleared from F1.

- Native T2 supports **F1 → Simulation → Rewind history** and **Ctrl+F12** in
  both launchers. Seek, play recorded states backward or forward, and resume
  from a selected frame across gameplay and 3D cutscene transitions, including
  imported T1 stages. Menus and movies are omitted; playback audio stays muted.
  Export selected intervals and import T2 `.treplay` recordings with their
  controller settings, graphics and camera. The updated recording format
  distinguishes T1 and T2; older recordings require the version that exported
  them.

- Native T2 supports five separate savestate slots through **F1 → Simulation**,
  **F11** and **F12** in both launchers. Save gameplay or 3D cutscenes, including
  T1 stages running under T2; loading restores the campaign/retry state, character
  overrides and accumulated presentation effects, then pauses. T2 slots are
  separate from T1 slots, and loading does not write campaign progress. Imported
  T1 stages require the same stage, source character, layout and language.

- Native T2 supports **Restore defaults** and **Reset simulation tweaks** in
  F1. Reset experiments without restarting the mission or changing inventory,
  armour, kills or campaign progress; the simulation reset keeps graphics and
  character choices. Pending click and actor-edit actions are cancelled.

- **F1 → Clear blood** also clears retained native T2 cutscene stains, including
  while paused, and they stay cleared when graphics settings rebuild the scene.

## 0.27.0 — 2026-11-11

- Restore scripted blood bursts, droplets and pools in native T2 cutscenes.
  They follow the original command timing, particle motion and terrain contact,
  and honor Original, Original HD, Modern and Off blood settings. Modern presets
  also retain cutscene ground stains and replace pools using the shared effects.

- Fix missing weapon textures in native T2 cutscenes. The scene now loads the
  original shared weapon atlas before event textures, restoring enemy and player
  equipment, including separately animated weapon tracks.

- Native T2 supports **Circle confirms in menus** throughout F1, mission
  selection, equipment, results and retry screens in both launchers. Controller
  menu buttons use physical positions independently of gameplay remapping;
  touch buttons and the disc/PC prompts follow the chosen convention. Menu taps
  survive redraws between logic ticks, and holding confirm into a cutscene no
  longer skips it. Gameplay and cutscene controls keep their source mappings.

- Native T2 supports **F1 → Bleeding** in both launchers, including imported
  T1 stages. Optional wounds from enemy melee and piercing shots drain health
  on game ticks, pause during scripted scenes and leave at least 1 HP. Separate
  bandages work with the item carousel, rebindable quick-use and F1; the HUD shows
  status and stock with original or HD text. Healing potions cure on their actual
  effect when enabled; resurrection always cures. Wounds and supply carry through
  areas/cutscenes, reset on retry, and never use campaign shop stock. The mechanic
  stays off by default and does not consume the original RNG.

## 0.26.0 — 2026-11-11

- F1 Character adds independent **Weapon equipment** and **Player voice**
  selectors for T1 and native T2. Choose Kagami's sword, Jubei's dual katana,
  Tatsumaru/Suzaku's Izayoi or other available disc equipment without changing
  the body or moveset. Held, stowed and sheath models retain their bindings;
  attacks, reach, damage and controls still follow the moveset. Weapon sounds
  and gameplay voices can come from different characters. **Follow moveset**
  restores the previous combined behavior, and visual presets retain selections.
- Native T2's 3D cutscenes honor the selected humanoid player body, including
  folder models and alternate costumes, in both launchers. Only the campaign
  hero is replaced; original scene motion, weapons, dialogue and the other cast
  remain authored. Replacement bodies retain their own face textures. Resetting
  Player body restores the original scene models and facial animation.

- Fix native T2 model/moveset overrides dropping the block reaction, which made
  frontal melee attacks damage a guarding player. Native T2 defaults to its
  original Circle block/dodge and R1 crouch/roll controls, including with T1
  movesets. T2 movesets in T1 use those same buttons by default. F1 retains an
  explicit crouch-on-Circle option; blocking requires a drawn weapon.
- Imported movesets retain their own sheathed movement when optional sheathing
  is enabled in T1, instead of using armed running poses. Native T2 imports also
  preserve source draw/sheath sound eligibility alongside the weapon event frame.

- Native T2 supports controller vibration in both launchers, including imported
  T1 stages. Original motor strengths and durations follow game updates, with
  global and per-action intensity controls in F1. Added native actions cover
  carrying bodies, drowning, scenery contacts and enemy detection. Pausing,
  losing focus, leaving play and manual frame stepping stop the motors. Actions
  for which T2 has no original vibration request explain that in the menu.

- Native T2's **Place new actor** offers its source actor catalog without needing
  a Gaisen disc or model gallery. Guards, bosses, civilians, animals and scene
  variants retain their native rigs, weapons, animations, AI and voices, including
  actors from other stages. Placement works in imported T1 stages, preserves
  authored story targets, and resets on retry. Horse, hawk and crow definitions
  report the animation files missing from the Japanese disc.
- Native T2 placement also offers the shared T1/T2 body gallery, including animals
  and alternate costumes. Selected bodies and voices use the corresponding native
  T2 actor's AI, weapons and animations. T2 bodies retain their full source rigs;
  NPCs keep their resources when changing the player's model or moveset. The T1
  arrow and S1/S2 scripted scenery have no native actor controller; imported
  crow/hawk/horse choices report missing JP animations. Added scene characters
  can be moved without giving them health or changing authored story actors.

- Native T2's F1 actor editor can copy positions, pick a floor point, move a guard
  with a new facing, and remove actors. Edits reset on retry or area change and
  also work in imported T1 stages. Moving clears the old patrol; removal leaves
  script IDs intact and gives no kill credit. Players, story actors and mission
  targets are protected; living targets of kill quotas must be killed instead.

- Native T2 supports **F9 / Screenshot** in gameplay, cutscenes and menus,
  retaining the current camera, HD text, HUD/photo settings and visual effects.
  PNG files go to `screenshots/` or `TENCHU_SCREENSHOTS`.
- Native T2's **Distance fog color** and **Atmospheric haze** now affect scene geometry,
  using the stage's original fog range while preserving its palette shading.
  Original rendering and game state remain unchanged.

- F1 adds **Kill selected actor** under Teleport / actor and **Click to kill**
  there and under Experiment, in Gaisen and native T2 (including imported T1
  stages). These force a living NPC's death, bypassing invulnerability and
  resurrection while retaining its death animation, corpse and mission triggers.
  Click/tap targeting uses body hitboxes; Esc/Back cancels and new areas reset
  the mode. Cutscenes and paired kills are protected. Gaisen ends input recording
  before the edit and treats the run as practice without TRIAL records.

## 0.25.0 — 2026-11-10

- Native T2 restores ambient water ripples and their original RNG timing.
  Offscreen guards retain the original initial root orientation and reset their
  patrol wait and root position correctly when sent home, preserving collision
  centres when they become active again.

- Experimental `play-t2-jp` / `render-t2-jp --gaisen GAISEN.cue` loads T1 stages
  with native T2 characters, AI, movement, HUD and results/retry. Select a stage,
  hero and placement layout with `--stage`, `--hero` and `--layout`; both discs
  are required. Original single and paired doors and pitfall flaps open through
  T2 body contacts, retaining their meshes and replacement artwork. Pitfalls
  preserve the authored holes and native T2 falling/death behavior. Hot floors
  cause native T2 fire contacts, damage and reactions. Water and other scrolling
  textures retain their original speeds and wrapping, independent of rendering
  cadence. Water supports native swimming, diving and breath through added
  underwater collision, with a default depth of 4,000 game units. `--water-depth`
  accepts 0–16,000 in multiples of 10; 0 disables the added collision. Original
  surface heights and shorelines are retained; T1 has no authored underwater
  floors or seabed artwork. Wooden floors stay dry. F6 offers these stages under
  **Shinobi Gaisen → Gameplay rules → Tenchu 2 (JP)**, with all three T2 heroes,
  difficulty, water depth and native equipment selection. Both games' saved
  campaigns are preserved. Original medicine, grenade and smoke-bomb placements
  supply their T2 equivalents, with native pickup animations, inventory and HUD
  notices. Original mission objectives, scripted encounters, success and death
  scenes now run in both F6 and the command-line player. Cutscenes retain their
  T1 cast, camera, captions and disc audio; T2 gameplay resumes at the authored
  handoff. Tatsumaru follows Rikimaru's story. Open doors and trap flaps retain
  their native poses during scenes. Collected supplies stay gone; remaining
  pickups and loose native items retain their models, positions and artwork
  through cutscenes. Active native particles and their lights remain frozen
  through scenes, retaining their original or HD artwork. Authored fire,
  bonfires, steam, snow, decorative sprites and ambient sounds also run during
  T2 gameplay, with their T1 artwork and sound banks. Existing fire lighting
  and weather settings apply. Native fatal floors and long falls reach the
  original mission's failure flow even when T2 retains the falling/idle animation.
  Underwater scenery remains sparse because T1 has no authored submerged geometry.

- Native Tenchu 2 JP supports F1's **High-definition text** for health, Ki and
  item readouts, equipment quantities and results numbers, plus clearer
  disc-derived prologue and briefing calligraphy. Changes apply while paused,
  respect HUD hiding and fades, and are enabled by Modern High/Ultra. Original
  rendering remains available; story dialogue already uses outline text.

- Fix native Tenchu 2 cutscenes using gameplay scenery, which left a duplicate
  closed trapdoor over the opening animation in Rikimaru's and Ayame's training.
  Story scenes now load their original event scenery variants.

- F1 Movement now offers **Shift / Circle action**: Follow moveset, Crouch or
  Guard / dash. T2 movesets default to their guard stance and repeated directional
  steps, with R1 for crouching and rolls; the setting also works with T1 bodies
  and movesets. Display-only model changes do not change controls. Native T2
  supports the same setting, and disabling idle taunts no longer disables its
  manual guard stance.

- Selected movesets now use their own draw/sheath animations when available,
  including Tenchu 2 heroes imported into Gaisen. Weapon swaps follow the source
  animation's event frame; switching back restores the original fallback motions.
  Imported draw/sheath motions also retain their timing in native T2.

- Native Tenchu 2 JP supports **Keep all enemies active** in F1. Distant actors
  continue patrolling, fighting and animating without the original distance or
  actor-budget suspension. Scripted holds and deaths remain intact; disabling
  the option restores source activation rules. Enabling it allows collision
  storage to grow beyond the retail 64-slot limit until the area reloads.
  Off by default; ordinary play retains the original collision limit.

- Native Tenchu 2 JP supports the shared F1 Player trail overlay, including
  X-ray viewing. It records recent movement without altering gameplay, breaks
  across large teleports and clears when changing areas.

- Native Tenchu 2 JP supports optional death gushes with shared Original,
  Original HD and Modern styles, strength and duration. They begin at the source
  death-blood event, follow its animated body joint and stop after the selected
  duration. Ground stains, impact audio, player opt-out and Clear blood use the
  same controls as Gaisen; gameplay and RNG are unchanged.

- Fix native Tenchu 2 camera-relative movement and debug teleport remaining
  unavailable after completing a stealth kill. Active kill animations still
  retain their source controls.

- Native Tenchu 2 JP supports shared weapon blood, coverage, metal-only coating
  and wet flow. Native and imported blades stain on successful melee hits and
  bloody stealth-kill events, follow their animated hands and shed droplets on
  swings. Sheaths and unarmed accessories stay clean; the existing ground style,
  retention and Clear blood controls apply without changing gameplay or RNG.
- Fix blood coatings being hidden inside single-sided weapon faces, including
  native T2 blades and smoothed weapons.

- Native Tenchu 2 JP supports shared wound drips and pulsing jets, with independent
  Original, Original HD and Modern styles, duration and strength. Drops follow
  animated wounds, stop after the configured time and use the selected ground
  blood style on contact. Impact sounds use T2's own bank; pause and fast-forward
  preserve timing without changing damage, source audio state or RNG.

- Native Tenchu 2 JP now supports Stain wounded models, using the same body-blood
  projection, retention and Clear blood control as Gaisen. Stains follow animated
  native, imported and custom player bodies without changing damage or RNG.

- Native Tenchu 2 JP now supports the shared enemy sight-distance slider and
  Never noticed experiment, with matching sight overlays and diagnostic reports.

- Native Tenchu 2 JP supports F1's Wait after death and Keep world running after death. The hold waits for the finalized corpse, keeps effects alive in live mode, and preserves the failure result and retry RNG while observing. Enter, menu confirm, Start or the on-screen button continues; disabling the option also proceeds to failure. Original automatic transitions remain unchanged.

- Native Tenchu 2 JP shares the hair, cloth and equipment motion controls with Gaisen, including 3D cutscenes and custom models with motion rules. Authored regions cover the three T2 heroes' hair, Ayame's bow and Rikimaru's loose shoulder gear; imported T2 models use the same rules in Gaisen. Motion follows logic ticks, remains visual-only and turns off cleanly while paused. Modern High/Ultra already enable it; Original stays unchanged.

- Native Tenchu 2 JP now shares the performance charts, detailed GPU scene timings and diagnostic-report histories with Gaisen, on desktop and Android. Frame intervals include loading or graphics-change stalls even when the simulation clock discards that time.

- Native Tenchu 2 JP supports the shared distant-door option: fog-off, extended-fog and custom-camera views can show dormant doors and collapsing platforms at their current poses without activating collision or triggers. Moving props also participate in dynamic shadows in gameplay and 3D cutscenes.

- Native Tenchu 2 JP lanterns use the shared dynamic lighting and shadows in gameplay and 3D cutscenes. Verified emitting textures identify lamps without lighting unrelated bright scenery; light positions remain available beyond the original draw distance. Packs can select lamp surfaces by texture ID as well as model name. Static props also render outside the original camera's draw list when fog is off or free camera is in use.

- Native Tenchu 2 JP can add a player death pool when the source death has none. It waits for the settled corpse pose, supports the shared death styles, size, retention and clearing, and avoids duplicating pools already created by T2.

- Native Tenchu 2 JP supports Off / Original / Original HD / Modern death-pool styles, pool size and retention through the shared blood renderer. Source animation completion and pool growth are preserved, including paused style changes. Original ground splats and death pools now render from both sides, fixing missing blood caused by back-face rejection.

- Native Tenchu 2 JP supports shared ground-blood styles, Original/Original HD retention, surface fitting, runoff, retention limits and clearing. Stains survive skipped rendering and model/artwork rebuilds, use cached geometry and leave hit-blood settings and gameplay independent.

- Native Tenchu 2 JP supports the shared Off / Original / Original HD / Modern hit-blood styles. Modern droplets follow the source particles, and Original HD smooths the original shapes. These controls leave ground blood, death pools and gameplay independent.

- Native Tenchu 2 JP supports F1's Detailed rope / hook option, using the same round woven rope and hook refinement as Gaisen. The rope follows T2's actual flight/pull path and the displayed hand; gameplay, collision and Original rendering stay unchanged.

- Native Tenchu 2 JP supports the shared modern water-contact droplets, ripples and temporary wet marks on nearby ground. F1's Water contact splashes option replaces only the matching source effects; delayed rendering, pause and live restoration keep their timing independent of gameplay.

- Native Tenchu 2 JP burning characters, explosions, fire breath and embers illuminate nearby bodies and scenery through the shared fire-light and shadow settings. Lights follow the actual source effects, remain active off-screen and fade with their particles; Original remains unchanged.

- Native Tenchu 2 JP uses the shared modern grapple, projectile-impact and weapon-block sparks, with moving spark light and impact flashes. F1 controls their amount, Modern High/Ultra enable them, and Original preserves the source particles. Pausing, fast-forward and model/artwork reloads preserve their timing without changing gameplay or RNG.

- Native Tenchu 2 JP supports optional camera-relative controls, full left-stick direction, shared mouse/right-stick orbit, camera recentering and camera-aligned grapple/look/item aim. Committed attacks and native wall, ledge, underwater and aiming controls keep their source behavior. F1 settings, frame-step, fast-forward and diagnostic input history support the new mode; classic controls remain the default.

- Native Tenchu 2 JP supports the shared modern water shader, reflections, ripples, waterfall smoothing and spray through F1. Water is identified from the source level definitions, including when using HD artwork; unrelated animated textures keep their original appearance. The same material handling applies to JP/EU maps in the Gaisen scenery sandbox. Original water animation and gameplay are unchanged.

- Native Tenchu 2 JP now supports shared movable lights, camera-follow lights, light-source markers, nearest-flame inspection, flame flicker and heat shimmer. These also work in 3D cutscenes; Modern High/Ultra use the existing flame settings and Original remains unchanged.

- Connect native Tenchu 2 JP to shared smooth model lighting, character contours/surface refinement and weapon reflections, including 3D cutscene characters. Imported T2 bodies also respect Gaisen model-refinement settings. Added vertices retain their bone weights, and live quality changes preserve weather and footprints.

- Enable native Tenchu 2 JP diagnostic report export from F1, with source actor/AI/item state, cutscene state, recent inputs, model/moveset selection, settings and GPU details. Reports use the shared portable JSON format and path redaction, with native input encoding identified.

- Native Tenchu 2 JP can use custom-folder player models through the shared F1 gallery, including weighted meshes and adjusted body proportions. Weapons, held items and grapple ropes follow the displayed hands; visual swaps leave collision and gameplay unchanged. Model folders and artwork can be reloaded during play, preserving snow, rain and footprints.
- Native Tenchu 2 JP now uses shared visual interpolation for actors, weapons, held items and the gameplay/follow cameras. Cutscene characters also interpolate while authored camera cuts remain exact. Enable Smooth model motion or a Modern preset; collisions, source updates and RNG are unchanged.
- Enable native Tenchu 2 JP simulation-speed controls: 25%, 50%, normal, 2×, 4× and Unlimited. Every original update still runs; pause and frame-step remain exact, and menus keep their normal input rate.
- Enable native Tenchu 2 JP Follow Actor with the shared orbit camera, terrain avoidance, mouse/right-stick controls, distance and sensitivity settings. Following a guard survives player death; switching actors, recentering and returning to the original view leave gameplay unchanged.
- Player moveset overrides now use the selected character’s disc-backed voice and weapon sounds in both Gaisen and native Tenchu 2 JP, including JP/EU T2 banks and Gaisen characters from other missions. Other actors, world effects and ambience keep their own sounds. Imported audio also works in recordings and restored Gaisen savestates.

- Imported Tenchu 2 movesets now carry their own disc-backed weapons, handles and sheaths into Gaisen and native JP, including edition-specific textures and HD-pack replacements. Attachments follow source draw/holster rules; Gaisen weapon blood and reflections recognize the imported blades. Changing only the moveset refreshes its rendering resources too.
- Update the mid-mission savestate format for imported weapon, sound, water-material and moveset transition resources. Earlier mid-mission states require their original build; campaign progress and settings are unaffected.
- Connect native Tenchu 2 JP to the shared sun/moon lighting, directional shadows and time-of-day controls, including 3D cutscenes. The visual clock follows simulation time through pause and fast-forward; model/artwork changes preserve it.
- Enable native JP god mode, armour protection and mission inventory editing in the shared F1 Experiment tab. The inventory lists T2's own items; edits preserve active effects and leave campaign stock unchanged. God mode prevents combat, poison, drowning and fall damage without refilling health or removing hit reactions.
- Native Tenchu 2 JP gains collision, patrol, mission-destination and surface-trigger overlays. Guard sight overlays use JP terrain checks, show obstruction points and explain the selected guard's next perception check without changing gameplay.
- Enable coordinate and click/tap teleporting in native JP through the shared F1 tools, with floor/wall checks and camera/collision updates. Free-camera clicks can select actors for inspection.
- Native Tenchu 2 JP stage flames can use the existing dynamic lighting and model/terrain shadows, with shared F1 quality controls and Modern preset settings.
- Native Tenchu 2 JP now uses the shared F1 hitbox, actor-label and actor-inspection overlays, including X-ray and photo-mode handling.

## 0.24.0 — 2026-11-09

- Enable the shared F1 player-model gallery in native Japanese Tenchu 2.
  Select Gaisen or imported T2 bodies and optionally use their locomotion and
  melee movesets, independently of appearance. Player-movement and idle-taunt
  overrides work here too; returning to Original restores the native hero.
  Swaps wait for a living, idle/crouching player outside cutscenes, preserve
  mission identity and inventory, and keep weather buildup when rebuilding models.
- Extend both editions' imported T2 movesets to supported guards and bosses,
  usable as player moves in Gaisen or native JP. Import attack timing, contact
  shapes, combos and temporary weapon holsters. Source-specific combo recovery
  prevents unwanted facing changes. Scripted/projectile-only attacks remain
  unavailable; voices, paired kills, items and unmapped actions use the host game,
  and imported T2 moves still use compatible Gaisen weapon geometry.
- Fix a black Gaisen shop after starting directly in T2 and switching games
  through F6. Load the Gaisen menu resources when first returning to it.

## 0.23.0 — 2026-11-09

- Enable imported Tenchu 2 Rikimaru, Ayame and Tatsumaru movesets in Gaisen:
  choose either installed edition in F1 → Player model → Moveset source, or
  follow the selected hero/costume. Import locomotion and melee combos, including
  blade/fist/foot hitboxes, attack timing, temporary weapon holstering and recovery
  facing. The existing player-movement override remains available. Paired stealth
  kills, items and unmapped actions retain Gaisen behavior; guard/boss movesets
  and T2 weapon/voice imports remain separate work.
- Update the mid-mission savestate format for imported motion/contact data.
  Earlier mid-mission states require their original build; campaign progress
  and settings are unaffected.

- Connect the shared rain, snow, blizzard and storm effects to native Japanese
  Tenchu 2 gameplay and 3D cutscenes. F1 weather settings now control wind,
  roof/wall shelter, surface wetness and snow, rain haze/reflections, runoff,
  lightning, rain/wind ambience and thunder. Native actors leave snow footprints;
  clear-weather/clear-tracks buttons work, pause freezes buildup, and changing
  artwork preserves accumulation. Weather stays optional and leaves game logic
  and RNG untouched.

- Add native Tenchu 2 free camera in gameplay and 3D cutscenes: F2, mouse/stick
  flight, adjustable speed/FOV, actor/player focus, overhead view and camera
  bookmarks through the shared F1 menu. Touch controls support flying and
  returning to the game camera. Photo mode hides the gameplay HUD and camera
  help; inspection never changes the simulation camera or consumes player input.

- Use the full shared F1 settings menu in native Japanese Tenchu 2, with the
  same categories, presets and controls as Gaisen. Unsupported features remain
  visible but disabled, with explanations on hover and keyboard/controller
  selection; disabled edits and resets preserve saved preferences. Add a
  Tenchu 2 category for the JP mission selector, integration diagnostics and
  quick launcher, and show the correct T2 artwork pack/download link.
- Support shared F1 category navigation, value reset and nested menu back on
  native JP's keyboard/controller path. Keep settings input from activating
  the game menus underneath, and use a taller default panel on desktop.

## 0.22.0 — 2026-11-09

- Expand native Japanese Tenchu 2's F1 menu with display/HUD controls, visual
  presets and custom preset management, retro comparison, texture filtering and
  artwork, post-processing, keyboard/controller remapping and touch settings.
  Use the same resizable panel in the main launcher and standalone JP mode;
  expose cutscene fast-forward on screen for mouse/touch. Clearly list Gaisen
  enhancements still unavailable in native JP rather than presenting no-op switches.

- Support cutscene fast-forward in native Japanese Tenchu 2: hold Backspace or
  choose 2×–16×/Unlimited in F1. Narration, movies and in-engine scenes retain
  every logic update, stop acceleration at menus/gameplay, and resume dialogue
  at the current scene position. Standalone JP play uses saved preferences too.

- Use Tenchu 2's stage palettes and draw distances in native JP missions and
  cutscenes instead of applying Gaisen's black fog. Remove distant black terrain
  silhouettes over the sky; disabling fog still extends the view.

- Restore the Japanese Tenchu 2 menu's narrated prologue before Rikimaru or
  Ayame's campaign while training is incomplete, including the original scrolling
  text, audio and fades. Start/Circle, Enter or the touch button can skip it.

- Add the original Japanese Tenchu 2 mission selector to F6 and the JP F1 menu,
  with all three heroes and 29 missions available, animated portraits, original
  music/artwork and readable Japanese descriptions. Support mouse/touch alongside
  the original controls, enter each mission at its opening scene, and retain saved
  ranks and supplies when returning from equipment or results.

- Restore Japanese Tenchu 2 equipment selection before missions: original disc
  artwork, supply counts, six-slot loadouts, item limits and sounds, with mouse
  and touch buttons alongside the original controls. Carry supplies into boss
  areas and apply each hero's armored costume and protection when equipped.

- Fix transparent or glowing Tenchu 2 terrain and props by honoring their
  original opaque drawing modes, including night stages and HD replacements.

- Use Tenchu 2's stage-specific shading colors for scenery, characters and
  equipment, restoring the original warm interiors and blue night lighting.

- Restore Japanese Tenchu 2 sky layers and distant scenery in gameplay and
  story scenes, including the alternate evening palettes. Correct overlapping
  and wrapped texture palettes so these backgrounds load without corrupt colors.

- Load the original alternate collision maps for three JP Tenchu 2 boss arenas,
  instead of using the surrounding stage's walls and floors.

- Show Japanese Tenchu 2 results with the disc's original score panel, numbers
  and seven rank images over a dimmed final-scene backdrop. Restore the printed
  Circle/Start/Cross actions, confirmation sound and delay; mouse and touch
  buttons remain available.

- Save native Japanese Tenchu 2 ranks, supply rewards and unlocks at results,
  and restore them on the next launch. JP progress uses its own portable save
  file; Gaisen campaign progress is unchanged.

- Expand the separate Tenchu 2 artwork pack to cover JP mission terrain, props,
  skies, distant scenery, costumes, weapons and items, including the missing
  area 0 textures and evening variants. Preserve Europe coverage and reconstruct
  all cutout masks from the selected disc.

- Restore native JP floor-triggered spear and arrow traps, including their
  projectile models, contact damage, sounds and spear retraction.

- Connect JP enemy status clouds and floor smoke traps to native particles and
  collision, including their original expansion, sleep/blindness and expiry.

- Route Japanese Tenchu 2 selections in F6 and `play-t2` into the native JP
  runtime: original actors, AI, voices, swimming, scenes and campaign transitions.
  Reuse the main window, saved controls and Android touch overlay, with F1 for
  supported settings and F6 to return. Gaisen saves stay separate. The Gaisen
  scenery sandbox remains an explicit JP option and the default for EU imports.
  Some effects and modern lighting remain integration work.

- Draw the Japanese Tenchu 2 health bars, Ki meter, underwater breath gauge,
  aiming reticle, item carousel and pickup notices using the user's disc artwork.
  Enemy bars, low-health/poison colours, selection and notice timing follow the
  JP routines. Integration diagnostics now stay hidden until requested.

- Connect the Japanese campaign's chapter titles, narrated introductions and
  movies in the internal preview, using artwork, XA audio and streamed STR video
  from the user's disc. Keep original text scrolling, fade and skip timing;
  playback continues into the following story, mission or results screen.

- Play JP cutscene cameras, cast animations, facial expressions, original name
  cards/pictures, Japanese captions, fades and disc dialogue in the internal
  `play-t2-jp` preview. Pause/resume also pauses dialogue. Cutscenes hand off to
  gameplay or results, including original skipping and final-frame transitions.
  Timed 3D effects remain in progress.

- Add native JP campaign scoring, records, supply rewards and unlock rules,
  with health, inventory, RNG and score totals carried across areas. Calculate
  rewards at the results sequence, after intervening story scenes. The internal
  preview can continue between areas, enter boss encounters, show results and
  retry after failure.

- Connect native JP mission objectives and end transitions in the internal
  preview, including unseen objectives, boss targets, input lock and fade timing.

- Connect resurrection leaves in the internal JP preview: lethal-hit recovery,
  return to coloured-rice markers or the starting point, substitute log and smoke,
  and the original camera/white-fade transition.

- Connect coloured-rice markers in the internal JP preview, including their five
  colours, terrain placement, owner-only retrieval and return-point slots.

- Connect teleport scrolls in the internal JP preview, including original target
  selection, delayed placement, cancellation and success/failure paper effects.

- Connect fire-breath scrolls in the internal JP preview, with directional bursts,
  expanding blast damage, source flames and positional sound.

- Connect invisibility in the internal JP preview: activation and expiry, guard
  detection and item-use restrictions, transformation trails and translucent
  character rendering. Keep HD texture identities and blending compatible.

- Connect confusion powder in the internal JP preview, including its short-range
  contact effect, original particles and confused guard reactions.

- Connect sleeping bombs in the internal JP preview: throwing and bouncing,
  expanding gas, guard sleep reactions and underwater quenching.

- Connect poison darts in the internal JP preview, including blowgun controls,
  flight trails, terrain/range limits and the original poison damage rules.

- Restore native JP weapon swings, shuriken/kunai trails and weapon-clash flashes
  in the internal preview. Trails fade on impact or attack interruption and
  survive restoring an in-flight snapshot.

- Connect poisoned rice in the internal JP preview: original throws, guard luring,
  eating/poison reactions and owner recovery. Distracted guards can still spot
  the player, and resume their original patrol when interrupted.

- Connect native JP caltrops: four-piece scattering, wall-cover throws, landing
  sounds and armed traps that can hurt guards or their owner. Available in the
  internal JP preview.

- Connect native JP grenades, mines and smoke bombs, including throws from cover,
  grenade bounces/duds and pickups, blast damage and smoke blindness. Restore
  positional explosion sounds for native fire arrows and explosives. Correct
  native sprite blending and palette transparency so smoke, flames and sparks
  no longer draw opaque rectangles. These changes apply to the
  internal JP preview.

- Connect native JP bows, fire arrows and firearms, including arrow attachment,
  deflection, explosions and the player's fire-arrow item. Fix mission setup
  leaving native guards' perception disabled and ranged combat failing when a
  motion has no melee-combo entry. These changes apply to the internal JP preview.
- Connect native JP shuriken and kunai to flight, impacts, guard damage and
  recoverable shuriken pickups. The internal preview accepts `--loadout 4:20`
  for testing and now plays positional blood-contact sounds.
- Animate imported Tenchu 2 water and waterfalls at their original map-specific
  speeds, including HD replacements. Native JP rendering also supports the full
  joint counts of costumes that exceed Gaisen's 15-joint character layout.
- Add an internal `play-t2-jp` / `render-t2-jp` preview for the native Japanese
  Tenchu 2 actor, terrain, camera and particle runtime, with its own cast voices
  and stage ambience. Projectiles, story, the original HUD and campaign
  progression were initially unfinished; subsequent entries above describe the
  connected systems and remaining boundaries.
- F1 now reports both Shinobi Gaisen and Tenchu 2 artwork pack paths, with the correct separate download name when either is missing.
- Japanese Tenchu 2 imports now select each mission’s alternate scenery and prop layout where the original uses one.

## 0.21.0 — 2026-11-07

- Fix stretched severed arms on imported Tenchu 2 characters. Detached parts
  stop sharing animated vertices with the corpse, including their attached
  weapons; heads and player model overrides use the same separation.

- Imported Tenchu 2 female enemies now use female Gaisen combat voices instead
  of inheriting the selected guard's male voice. Imported Ayame and Rikimaru
  use their corresponding Gaisen voice banks.

- Extra wound, severed-limb and weapon blood now makes positional splatter
  sounds on contact, using the effects-volume setting. A shared rate limit
  prevents dense blood sprays from overwhelming combat audio.

- Fix walking and seeing through blocked terrain in imported Tenchu 2 maps.
  Wall interiors and masked voids now stop collision/sight queries instead of
  exposing the floor underneath; stacked surfaces keep their source ordering.

- Restore Tenchu 2's map-specific background sound banks and ambient scheduling,
  verified against retail BizHawk recordings. F6 defaults to **Stage ambience
  (retail)** instead of repeating character-selection music. Ambient sounds use
  effects volume, pause with the game, and stay separate from Gaisen combat audio.

- Fix the unwanted right turn after Tatsumaru's imported attacks. Attack recovery
  now uses his source resting hip angle, while retaining intentional turning
  strikes; older personal moveset exports receive the fix too.
- Add repeatable `play --tenchu2 DISC` arguments and a shared F6 quick launcher
  with mouse/touch controls for Gaisen missions and connected Tenchu 2 editions.
  Europe and Japan stay available together; select the game, area and patrol
  layout without opening a separate sandbox menu.
- Support the Japanese Tenchu 2 disc (SLPS-03040), including its character
  textures, 23 scenery areas, 56 patrol layouts and sandbox music. Both supported
  editions now include the two previously omitted masked Tatsumaru variants,
  for 83 selectable bodies each. This remains a Gaisen gameplay sandbox, not a
  port of Tenchu 2's campaign or mission editor.
- Separate the F1 model gallery into Shinobi Gaisen, Tenchu 2 Europe, Tenchu 2
  Japan and Custom folder tabs. Both imported editions can stay connected at
  once, with separate remembered paths and model choices.
- Allow resizing the desktop F1 window vertically as well as horizontally, and
  open the model gallery in its own panel with **Choose player model…**.
- Read disc folders and ZIP, TAR, TAR.GZ/TGZ, TAR.XZ/TXZ and TAR.ZST/TZST
  archives on desktop and Android. Archives are unpacked once into a local
  cache; the Android launcher offers folder/archive import for either game.
- Read Japanese Tatsumaru attack timings and both striking hands for his
  two-handed lunge. Correct the imported animation blend sign so lunges and
  directional/crouched strikes activate their hitboxes; existing moveset exports
  receive the correction automatically.
- Correct Rikimaru's optional sheathing animations and sounds to use Ninja B's
  sword, rather than Ninja A's claws. Add **Stay sheathed after damage** under
  F1 → Movement; disabled by default.
- Mid-mission savestates use a new format for the sheathing option. Recreate
  older mid-mission saves; campaign progress is unchanged.
- Add selectable Tenchu 2 background music to the scenery sandbox: eight named
  menu, battle and mission-editor themes read from the user's disc, including
  songs repeated by game logic rather than the audio driver's loop flag.
  Stage ambience is the default; the themes are optional overrides. Playback uses
  the existing volume/pause controls and saved music playhead.
- Fix OpenGL ES startup rejecting GPUs with four color attachments, including
  the reported Mali-G76, by requesting only the attachments the renderer needs.
- Android startup reports include detailed renderer checkpoints and, on Android
  12+, the available native crash trace to help diagnose failures before the
  settings menu opens.

## 0.20.1 — 2026-11-07

- Support a separate `tenchu2-hd.tar.zst` artwork pack for imported Tenchu 2
  areas and character models. It can be installed alongside the Gaisen pack;
  Android has a separate import button. Replacement artwork toggles both packs,
  with original disc textures retained as the fallback.
- Publish the optional Tenchu 2 artwork pack independently: replacement paintings
  cover the sandbox's 23 areas, static props and 81 character bodies/costumes.
  Original cutout masks are reconstructed from the user's Tenchu 2 disc.

## 0.20.0 — 2026-11-07

- Add Tenchu 2's 81 character models and alternate costumes to the searchable
  player-model browser when its disc is connected, with animated idle previews.
  Sandbox guards can wear the source level's character models while retaining
  the selected Gaisen guard AI and combat. Imported bodies use their own textures
  and keep polygons attached across animated joints.
- Choose a Tenchu 2 disc, area and patrol layout from the title/quick-launch
  menu. The disc path is remembered; Android can import its CUE/BIN folder
  from the launcher or the in-game picker. Sandbox play preserves Gaisen
  campaign progress.
- Correct Tatsumaru's imported attack mapping: his normal combo now uses all
  five forward strikes, while left/right second-strike variants stay separate.
  Restore the correct crouching strike and remove the artificial kick-rotation
  workaround. Existing imported movesets work without importing the disc again.
- Add an Android launcher graphics-backend selector with an OpenGL ES
  compatibility path, and a copyable startup/crash report that works even
  when the game cannot reach F1. Vulkan now requests the mobile GPU limits
  actually needed by the renderer rather than desktop defaults.
- Add an experimental native Tenchu 2 scenery sandbox, reading the user's
  Europe disc alongside Gaisen. `play-t2` explores all 23 nonempty maps with
  either Gaisen hero; optional Gaisen guards use imported placements and patrol
  points. `inspect-t2` lists maps/layouts and `render-t2` saves a preview.
  Tenchu 2 missions, story, AI, scripted objects and water mechanics are not
  implemented. See [the sandbox guide](docs/tenchu2-sandbox.md).
- Mid-mission savestates use a new format for imported terrain and textures.
  Recreate older mid-mission saves; campaign progress is unchanged.

## 0.19.0 — 2026-11-06

- Bandages can be selected and used in the normal carried-item row, including
  Android touch controls. Their icon, count and selection survive saved states
  and rewind; the quick-use binding and configurable starting supply remain.

- Reduce CPU work in the shop and other HD menus by reusing artwork identities
  instead of hashing the full replacement images every frame. Lighting and
  artwork quality remain unchanged; live pack reloads still refresh the images.

- Fix Android touch-stick navigation skipping many quick-launch menu entries
  during one drag. Held touch buttons now stay suppressed across menu transitions,
  and stick direction thresholds resist finger jitter.

- Add independent Off / Original / Original HD / Modern styles for death gushes
  and severed-part bleeding in F1 → Persistent effects. Ordinary wound jets keep
  following Wound drips; all ground stains retain their separately selected style.
- Mid-mission savestates use a new format for the additional settings. Older
  mid-mission files must be recreated; campaign progress is unchanged.

## 0.18.0 — 2026-11-06

- Mid-mission savestates use a new format for the additional effect state.
  Older mid-mission files cannot be loaded; create new saves. Campaign progress
  saves are unchanged.

- Fix browser startup with saved sheathing/unarmed controls: prepare their
  motion data before opening the menu, including when refreshing an older export.

- Rainstorm and Snowstorm add optional branching sky bolts and a Natural thunder
  sound with irregular cracks and receding rumbles. F1 → Weather keeps bolt
  visibility, flash strength, interval, sound style and volume adjustable;
  Modern High/Ultra and the storm demos select Natural thunder. Fix the interval
  slider displaying zero instead of its current value.

- High-detail heroes and replacement player models can retain body blood stains;
  dense meshes no longer lose entire stains to the ground-decal size limit.

- Weapon-hit blood now coats striking weapons rather than scabbard/handle slots,
  covers both sides of flat blades, and preserves cutout texture silhouettes.
  Add an optional metal-only restriction; colored blades can now be fully stained.

- Retained original ground blood can follow terrain and slopes, preserving the
  selected pixel artwork rather than hovering as camera-facing sprites. F1 →
  Persistent effects can restore sprite placement independently of blood style.

- Remove the final bounce offset that could leave detached heads/arms hovering.
  F1 → Persistent effects adds face-up, left-side, right-side, varied and tumble
  resting poses for severed heads; each pose rests on the actual mesh bounds.

- Add “Tatsumaru forward combo kicks” in F1 → Movement, adapting the two combo
  kicks to face forward on either hero. Disable it to use the raw imported poses.

- Optional R1 guard stance now keeps sheathed weapons sheathed. F1 → Movement
  offers “Guard stance draws weapon” to restore automatic drawing.

- Burning bodies now use positional sound as in retail, independently of the
  global lightning-item sound. F1 → General adds local playback, volume and
  hearing-range controls, defaulting to quieter crackles near the body.

## 0.17.0 — 2026-11-06

- Add an independent **SA Kataoka execution scene** option under F1 → Persistent
  effects. Restore Rikimaru's Mission 5 execution framing and severed head while
  retaining Gaisen's localized dialogue, sound and timing. Off by default; no
  additional disc is needed.

- Add an optional Tatsumaru unarmed style for both heroes, imported locally from
  a Tenchu 2 Europe disc. F1 → Movement selects it or Onikage's existing kicks;
  export/import transfers the moves to the user's Android/browser installation.

- Remove the artificial diagonal foam bands from flat modern water. Add an
  optional Reflective water mode with stronger grazing-angle sky sheen and
  highlights from nearby lights; disabled by default in every visual preset.

- Restore draw and sheathe sounds for both heroes when optional weapon sheathing
  is enabled, using their matching ninja weapon samples from the user's disc.
  Sheathed swords now retain their handles, attached to the heroes' scabbards.

- Fix the missing wave dash in Kiku's Japanese Grand Master dialogue and include
  Windows-compatible Shift-JIS characters in the embedded HD font.

- Keep severed heads and arms above terrain using their mesh bounds, and let
  arms settle flat. Add separately configurable player dismemberment, plus
  optional short-lived wound jets and bleeding from detached parts. Modern
  visual presets enable the extra bleeding; dismemberment remains off by default.

- Retain Original / Original HD ground blood with its actual retail sprite,
  size, rotation and placement, instead of replacing it with smaller projected
  marks. Hit-spurt style stays independent; only Original HD smooths the sprite.

- Add optional Stealth Assassins dismemberment using the USA Rev 1 rules and
  existing Gaisen models. Head and forearm chances are configurable in F1 →
  Persistent effects; disabled by default. No additional disc or model pack is required.
- Mid-mission savestates from older versions are incompatible with the new
  detached-body-part state. Campaign progress saves are unaffected.

## 0.16.2 — 2026-11-06

- Reduce rain-haze rendering cost on native and WebGPU by sharing shelter
  calculations in a small view volume. Roof shelter, wind and lighting remain
  responsive; WebGL2 retains its existing rendering path.

- Skip puddle noise calculations on surfaces where puddles cannot collect,
  reducing rain shading work without changing its appearance.

- Reduce rendering cost during lightning flashes by reusing terrain shelter
  calculations. Storm illumination and weather coverage are unchanged.

- Reduce CPU work for rain, snow, footprints and persistent blood surface queries,
  and skip further clipping when a stain cannot reach a triangle. Weather
  coverage and stain placement are unchanged.

## 0.16.1 — 2026-11-06

- Reduce rewind recording cost and retain more history within its memory limit
  during heavy blood accumulation. Existing saves and exported recordings remain
  compatible.

- Reduce CPU frame-time spikes while blood accumulates by sharing identical
  receiver data in the renderer. Blood appearance, retention and rewind data
  are unchanged.

- Keep doors and trapdoors visible at a distance when black fog is disabled or
  extended. F1 → Graphics → **Distant doors without fog** can restore retail
  visibility. Door collision, activation and replay behavior are unchanged.

- Reduce rain rendering cost with edge anti-aliasing by sharing lighting and
  reflection shadow samples on terrain. Shadow detail, weather coverage and
  texture quality stay unchanged; compatible native/WebGPU configurations use
  the faster path automatically.

## 0.16.0 — 2026-11-06

- Make the accepted rendering improvements automatic: adaptive local shadow detail, half-resolution ambient occlusion, cached modern terrain blood, and shared wet/snow shadow visibility. Remove the Rendering trials toggles and comparison demo; existing settings/presets upgrade automatically, with compatibility fallbacks retained. Original graphics and gameplay stay unchanged.

- Publish a signed Android ARM64 APK alongside desktop/browser downloads for each version and rolling HEAD. APK updates retain imported discs, artwork and saves; downloads include checked build identities and checksums.

- Keep Android responsive while graphics effects compile: prepare shaders away from the input/lifecycle loop, show a progress dialog, and avoid recompiling unchanged window sizes. Returning from graphics changes no longer leaves input waiting behind shader preparation.

- Fix Android disc imports when Firefox replaces commas in BIN filenames with underscores. Match renamed tracks before copying, offer a file choice for other name changes, and make import errors copyable. Original downloads and previously imported discs remain intact if import fails.

- Add a native Android preview with ARM64 APK packaging through Nix, verified CUE/BIN folder import, optional HD archive import, private persistent saves/preferences and Android document import/export. Opening and ending movies play directly from the disc. Backgrounding releases the rendering surface and suspends gameplay/audio; returning restores the session.

- Add a multitouch controller with movement/action holds, optional camera stick, size/opacity/handedness controls, and always-accessible Settings/Pause/Back buttons. Phone menus support touch scrolling and Android text input; the overlay is also available on touch-capable desktops and the browser without changing desktop defaults.

- Add a portable disc-movie decoder for Android opening/training/ending playback, including captions and XA sound, without an external FFmpeg executable. Desktop decoding remains unchanged.

- Skip unnecessary terrain weather sampling on faces pointing away from precipitation, reducing snow rendering cost without changing coverage.

- Make narrated briefing calligraphy clearer with **High-definition text**, sharpening strokes from the user's disc while keeping the original lettering, scroll and narration. Works with or without the HD pack and includes a matched comparison demo.

- Add optional **Player bleeding** under F1 → Bleeding, with configurable hit chance, duration, health loss and bandage supply. Rebindable quick-use bandages stop blood loss without healing; medicine can also cure it. Includes a HUD status, a feature demo and saved-state/rewind support. Disabled by default and independent of cosmetic blood.

- Export a selected rewind interval as a portable `.treplay` bug recording, then import it from F1 → General on desktop or in the browser. Keeps complete recorded states, inputs, settings and visual effects without discarding the current buffer. Adds forward timeline playback and a recorded-graphics/camera toggle; recordings contain game data and should be shared privately.

- Support MSAA with **Cached terrain blood** and prevent isolated uncached marks from disabling the whole cache. Dense blood accumulation has substantially lower GPU spikes; cache preparation also reuses immutable receiver metadata. Conservative fallbacks remain for unsupported surfaces.

- Add optional **Enemy behavior** profiles in F1: cowardly, reckless, cautious, flanking and adaptive guards, with seeded mixing, per-guard overrides, patrol/lookout choices and optional mission progression. Story actors stay protected; original AI remains the default. Includes matched combat demos, saved-state/rewind support and bounded reinforcement calls.

- Add optional **Forward melee assist** under F1 → Simulation. Prefer visible enemies ahead and retain a valid target through a combo, with smoother turning during the original wind-up. Hitboxes, damage, attack timing, stealth kills and enemy combat stay unchanged; original targeting remains the default.

- Add optional **Unarmed attacks while sheathed** under F1 → Movement. Both heroes can use Onikage's kicks and grounded combos with the original limb hitboxes and timing, then draw their own weapons for blade attacks. Stealth kills still equip blades automatically. Includes demos for both heroes; disabled by default.

- Add optional player weapon sheathing under F1 → Movement, using ninja draw/stow animations for both heroes. Rebind the action in Controls (default keyboard H); attacks draw first and stealth kills equip immediately. Separate speed, visibility and vulnerability controls have neutral defaults. Includes demos for both heroes; original controls remain the default.

- Add optional analog/modifier walking under F1 → Movement. Light stick tilt or a rebindable Walk modifier uses NinjaA/Kunoichi walking cycles for Rikimaru/Ayame; full tilt retains running. Includes an adjustable threshold and demos for both heroes. Off by default, with original weapons and combat retained.

- Add adjustable **Flame heat shimmer** and **Flame light / shadow motion** under F1 → Lighting. Heat distorts backgrounds above fires and lanterns without disturbing foreground objects or the interface; subtle flicker and dancing shadow edges reuse cached shadow maps. Modern High/Ultra enable gentle amounts, with a dedicated comparison demo. Original and existing custom settings remain unchanged.

- Add optional Onikage-inspired **Death gush strength/duration** under F1 → Blood. Repeated upward bursts follow dying characters after their original blood cue, including alternate player deaths. Clear blood stops them; cinematic blood and gameplay are unchanged. Includes a death-gush demo; disabled by default.

- Add optional **R1 guard / dash / roll** controls under F1 → Movement. Hold the rebindable R1 action to block frontal melee attacks while standing; press a direction for one dash, or hold crouch for a roll. Original recoil and committed actions still apply. Includes a guard-control demo; existing controls remain the default.

- Add optional enemy damage escalation under F1 → Simulation. A guard’s first direct sighting does normal damage; repeated encounters after fully calming down add a configurable bonus, with a configurable cap. Shared alarms and brief sight loss do not raise damage. Disabled by default.

- Show wind-driven rain and snow outside the item-shop window when **Shop window and lighting** is enabled. It follows the weather controls, including light original snowfall on snowy missions; Clear removes it. The shop demo now includes weather as well as the day/night lighting cycle.

- Add an optional English **Shuriken** shop title under F1 → General, matching the throwing-star icon. The disc's Crimson Blade title remains the default; the description still comes from the disc or texture pack.

- Add weapon-blood coverage and flow controls under F1 → Blood. Wet streaks follow gravity and drip from the lowest edge; dry traces remain and swings still shed blood. Modern presets enable the effect, while saved custom settings keep their previous coatings.

- Add adjustable cosmetic wound spurts under F1 → Blood, with jets that follow animated wounds and taper over the bleeding duration. Modern High/Ultra enable them; a sparring demo compares them with drips. Existing custom settings and Original stay unchanged.

- Add selectable rolling thunder with layered rumbles, stereo reverberation and overlapping tails, plus an optional retro 8-bit/11 kHz sound. Modern presets and storm demos use Rolling; the previous sound remains available.

- Add **Blizzard** weather: dense wind-driven snow with adjustable howling-wind ambience and no lightning/thunder. Snowstorm remains available separately. Includes a Blizzard feature demo.

- Add continuous stereo rain ambience with its own F1 weather volume. It follows rain intensity, muffles smoothly under cover, pauses with the game and is included in recordings. Modern presets enable it when Rain or Rainstorm is selected; Original stays unchanged.

- Add optional **Strict corpse visibility** under F1 → Gameplay. Guards must have a clear eye-to-body terrain ray before discovering a corpse; visible bodies still raise shared alerts. Original behavior remains the default.
- Update the mid-mission savestate format for the new gameplay options, bleeding/bandage state, per-guard encounter memory and wound/weapon-flow/death-gush data. Older snapshots require the build that created them; campaign saves are unchanged.

- Let tinted and non-metallic weapons receive blood when no silver blade surface is identified, fixing the Mission 9 Kunoichi's clean weapons after successful hits.

- Keep the selected savestate slot when rewinding across model/scene rebuilds or restoring a state.

- Make packaged README and build information writable by their owner, avoiding permission errors when updating an extracted installation.

- Keep shared terrain lighting when rain reflections are disabled, and use it for accumulated snow to reduce rendering cost.

## 0.15.6 — 2026-11-05

- Avoid repeating GPU character poses on the CPU solely to calculate shadow
  bounds. Conservative bounds preserve moving characters and their shadows;
  custom skins and WebGL2 retain CPU transforms.

- Improve animated-character frame times on native and WebGPU by caching model
  geometry and transferring part transforms instead of complete posed meshes.
  Model detail, secondary motion and the WebGL2 fallback are preserved.

- Further improve soft-shadow frame times in reflective rain scenes by reusing
  depth summaries for smaller groups of samples, preserving shadow detail.

- Reduce water rendering cost in reflective rain scenes by reusing the existing
  material and lighting passes, preserving waves, foam and sky reflections.

- Speed up animated vegetation shadows by sampling compact opacity data instead
  of full-color replacement textures. Cutout shapes and lantern transmission
  remain unchanged.

- Reduce soft-shadow filtering work in reflective rain scenes using conservative
  GPU depth summaries. Shadow resolution, samples and appearance are unchanged;
  other graphics configurations keep their existing rendering.

- Improve frame times for reflective wet terrain with soft shadows by sharing
  lighting between surface shading and rain reflections. The optimisation uses
  HDR without edge anti-aliasing on native/WebGPU backends; other configurations
  retain the existing rendering path.

- Small soft-shadow rendering performance improvements with weather enabled;
  shadow resolution and sample count are unchanged.

- Reduce GPU load from overlapping modern blood stains, especially with rain or
  snow, by sharing shading on the same flat surface. Sparse stains, slopes,
  foliage and mixed surfaces retain their existing rendering. This optimisation
  uses HDR with edge anti-aliasing disabled and a compatible graphics backend.
  Retained stains now blend in stable creation order.

- Update the mid-mission savestate format for retained blood surface data.
  Older snapshots require the build that created them; campaign saves are unchanged.

- Exclude character-only meshes from rain/snow shelter updates so they do not
  invalidate cached shelter. Moving doors and other scenery still update it.

- Improve frame times around animated textures by preserving cached shadows
  when only water or other noncaster artwork changes. Animated cutouts, lantern
  transmission and replacement-artwork changes still refresh their shadows.

- Reduce shadow-map GPU cost around buildings and trees by drawing solid scenery
  before foliage and nearer casters first on large maps, preserving animated
  leaves and their shadows.

- Reduce GPU work for opaque HD scenery with nearest or bilinear texture
  filtering, skipping unnecessary texture-relief calculations in the depth pass.

- With **Keep all enemies active**, stealth kills no longer make distant guards
  turn toward the player or wake sleeping guards across the map. Nearby guards
  retain the original game's reactions.

- Reduce shadow-bound preparation in crowded scenes by scanning shared model
  vertices once per actor, preserving all geometry and shadow casters.

- Reduce animated-geometry CPU copies by repacking material attributes only
  when they change. Positions, normals and changed materials still update each
  frame as required.

- Reduce CPU work for blood and lantern lighting in crowded scenes by requesting
  poses only for affected or light-emitting model parts. Attached stains, wounds,
  bloody weapons and moving lights keep their existing behavior.

- Reduce model-interpolation CPU work in crowded scenes by matching ordered
  pose snapshots in one pass. Poses, camera cuts and saved states are unchanged.

- Reduce GPU work for overlapping blood stains on snow by reusing conservative
  shelter-height bounds. Roof edges, sloped surfaces and moving blockers retain
  the existing shelter filtering and appearance.

- Reduce rewind recording spikes when new blood pages and footprints are added,
  by retaining encoded data for unchanged effects.

- Reduce frame-time spikes and CPU work with many snow footprints by assembling
  only tracks inside the camera view and avoiding repeated geometry allocations.
  Distant tracks, wind movement, fading and rewind history remain intact.

- Reduce GPU work for bump-mapped surfaces by omitting unused parallax code,
  particularly when rain and many blood stains overlap. Surface-depth modes
  retain their existing appearance.

- Speed up refined model transforms with portable vector math, reducing actor
  geometry CPU work while preserving poses, normals and secondary motion.

- Reduce moving-light selection work by rejecting lights that cannot enter a
  region's configured light budget. Light choices and tie ordering are unchanged.

- Reduce rain and snow geometry CPU work by caching particle depth for sorting
  and skipping fully faded streaks before constructing them. Particle counts,
  motion, visibility and blending order are unchanged.

- Stop weather shelter queries at the first blocking surface, reducing CPU work
  especially when wind redirects existing snow. Rain impacts, roof runoff and
  shelter coverage retain their existing behavior.

- Reduce CPU work when creating blood stains, death pools and snow footprints
  by preparing each mark once and skipping unused opacity calculations. Shapes,
  surface clipping, textures and retained-effect limits are unchanged.

- Reduce CPU allocation and texture uploads when fire, sparks and other lights
  move. Unchanged light-table rows are reused without changing light selection,
  brightness or shadow settings.

- Reduce rewind recording work by sharing unchanged animation and weapon-model
  resources between captures. Edited wall poses, imported movesets and weapon
  geometry remain part of the saved state.

- Reduce CPU work in visibility and logical drawing calculations by building
  the fixed reciprocal lookup table at compile time. Original projection
  rounding, clipping and gameplay behavior are unchanged.

- Speed up terrain queries used by movement, AI and effects, especially with
  **Keep all enemies active** and crowded levels. Terrain edits and original
  collision behavior are preserved.

- Reduce GPU shading work in rain and snow by sharing daylight-shadow checks
  on opaque surfaces and simplifying surface-variation interpolation. Retain
  the existing shadow-sampling paths for dry scenes and blood.

- Reduce CPU work for camera and shadow visibility checks, reusing moving
  casters' visibility when determining which shadow-map regions need refreshing.
  Shadow coverage, wind animation and rendering quality are unchanged.

## 0.15.5 — 2026-11-03

- Fix guards repeatedly drawing and lowering their weapons at the alarm-range
  boundary with **Keep all enemies active** enabled. Guards remember an alarm
  they have heard until it ends; distant patrols still ignore unheard alarms.

- Allow validated unfinished PS1 replay scenarios to be recorded with
  `prepare-retail --scenario`. `record-retail` now accepts explicit
  `TENCHU_SETTINGS` presentation settings for comparisons.

## 0.15.4 — 2026-11-03

- Improve rendering performance without reducing visual quality, light or shadow
  counts, retained effects, or gameplay activity. Four moving 4K Modern High
  benchmarks with HD artwork on a GTX 1080 Ti / Ryzen 9 9950X3D improved from
  45.6–54.6 FPS (31.8 FPS in the garden) to 62.8–92.0 FPS. Heavy rain and extreme
  blood accumulation can still fall below 60 FPS. See the
  [measurements and limits](https://github.com/Fuuzetsu/tenchu-shinobi-gaisen-pc/blob/v0.15.4/docs/performance.md#november-optimisation-loop-cumulative-result).

- Reduce the cost of terrain lighting, soft shadows, accumulated snow, rain
  reflections and overlapping blood. Avoid expensive shading of hidden scenery
  and reuse visibility checks for unchanged scenery and lights. Performance
  charts now show the scenery visibility pass separately.

- Reduce CPU work and GPU transfers for refined/replacement character models,
  animated blood and dense effects. Reuse buffers and unchanged model data,
  avoid large repeated copies, and skip redundant particle drawing passes.

- Speed up wind-blown rain and snow terrain checks. Avoid building and uploading
  off-screen precipitation, leaves, petals, contact particles, splash rings and
  body stains, while keeping their simulation, accumulation and lights active.

- Keep rewind responsive with many blood stains, snow tracks and wet splash
  marks by sharing unchanged geometry between snapshots. Avoid recording spikes
  when old blood expires, and count shared storage once toward the history budget.
  The first capture of a large existing collection still takes additional time.

- Reduce the CPU cost of projecting new blood stains, death pools and footprints
  onto scenery, preserving their shapes, overlap order, textures and fading.

## 0.15.3 — 2026-11-02

- Diagnostic reports now include the active controller, driver-reported vibration
  support, mapping and recent vibration errors to help investigate controller
  problems across platforms.

- Keep distant lamps lit as the player and camera move. **Lights per region**
  now limits overlapping lights locally instead of switching all but the nearest
  lamps off across the map. Cached world light lists bound shading work; the
  separate shadow budget still prioritizes nearby sources with gradual handovers.

- Active enemies now leave snow footprints regardless of camera distance,
  including distant patrols with all enemies active and fog disabled. Applies
  to accumulated snow and tracks on the original snowy terrain.

## 0.15.2 — 2026-11-02

- Bloody weapons now wait for actual blood contact during stealth kills instead
  of following earlier vibration cues. Rikimaru's neck break keeps clean blades;
  delayed stab animations no longer shed weapon droplets before drawing blood.

- Restore modern wound stains and dripping after stealth kills. They now start
  with the victim's blood spray even when the kill reduced health earlier in the
  animation, and retain the configured bleeding duration.

## 0.15.1 — 2026-11-02

- Enable system clipboard copy, cut and paste in desktop text fields, including
  model folders, searches and shared randomizer settings.

- Keep **Follow Actor** attached to the selected actor after the player dies.
  Following and orbiting also work while waiting on a frozen death scene;
  player-control camera restrictions no longer interrupt the debug camera.

## 0.15.0 — 2026-11-02

- Add optional **Call aid after witnessed kills** under F1 → Simulation.
  With all enemies active, the nearest eligible guard who sees a non-stealth
  guard kill retreats to seek reinforcements. It respects sight, cover, call
  counts and population limits; summoned guards cannot call again (#33).

- Rework high-detail hero smoothing to round silhouettes without puffing out
  faces, limbs and clothing. Preserve limb lengths and open seams so separate
  animated parts stay joined. Applies to Rikimaru and both Ayame outfits with
  the existing HD pack.

- Choose a moveset independently of the player model in F1 → Player model.
  Ayame and Rikimaru can keep their normal appearance while using any available
  actor's moves, with a searchable source selector. Existing model-following,
  player-movement and idle-taunt options remain available (#46).

- With all enemies active, reject call-aid spawn locations outside the map or
  without a valid floor. Missing terrain no longer qualifies as hidden ground;
  cover is checked at the new guard's floor height. Failed attempts preserve the
  caller and its ability to recruit later.

## 0.14.0 — 2026-11-01

- Add a rewind timeline with backward/forward seeking, single-frame steps and
  jumps to the oldest/latest recorded state. The timeline appears while rewinding
  and under F1 → Simulation. Seeking keeps the complete buffer; resuming play
  discards only the recorded future after the selected point.

## 0.13.1 — 2026-11-01

- Fix ground-item icons trembling as the gameplay camera moves. Pickups now use
  the displayed camera's subpixel projection, including model interpolation,
  while retaining their original depth offset, size and gameplay behavior (#47).

## 0.13.0 — 2026-11-01

- Substantially reduce rewind recording overhead by sharing unchanged mission
  assets and blood geometry, copying texture words in bulk and reusing buffers.
  Backward playback no longer rebuilds periodic keyframes. Keep every logic update
  and all visual effects, with bounded history and unchanged savestate files.
  The performance chart and diagnostic reports now show rewind CPU time separately.

- Custom player-model folders support optional four-joint skin weights for
  smooth bending, including interpolated poses, shadows and gallery previews.
  Asset-pack PNGs can be up to 2048 pixels per side, within the existing decoded
  image budget and the GPU's atlas limits.

## 0.12.0 — 2026-11-01

- Add optional high-detail hero geometry with rounded surfaces and finger
  creases for Rikimaru and both Ayame outfits, using the existing HD artwork.
  Modern High/Ultra enable it; original rigs, motions and gameplay are preserved.
  Includes three hero comparison demos and auto-optimisation support.

- Add optional blood coatings to player/enemy blades, with small tip drips and
  stronger shedding on swings, plus adjustable sky/light reflections on weapon
  metal. Modern High/Ultra enable both; Original stays unchanged. Includes a
  weapon-finishes demo, savestate/rewind support and bounded effect storage.

- Play rewind continuously backward, with configurable 0.25×–8× speed (default
  2×), including model interpolation, hair/cloth motion and accumulated effects.
  Ctrl+F12 starts/stops; F3 resumes forward. Unchanged scene resources stay cached;
  per-update compressed history remains optional and bounded to 96 MiB.

- Synchronize alternate player death pools and blood-impact sounds with the
  visible animation. Each variant uses its own authored ground movement and
  stops after settling; gameplay timing, other actors' sounds and Original/Retro
  presentation remain unchanged.

- Make flying grapple/weapon sparks and burning characters illuminate their
  surroundings. Replace the soft yellow weapon-impact orb with a short, sharp
  burst. Burning bodies no longer block all of their own flame light; walls
  still cast shadows. Uses the existing spark and fire-light options.

- Fix HIME/Kiku using unrelated terrain textures in cross-stage model swaps and
  imports. The model library now includes Ayame-specific story resources.

## 0.11.0 — 2026-11-01

- Fix small camera shakes caused by rounding interpolated views far from the
  map origin. Orbit/follow cameras now match the model cadence when interpolation
  is disabled, including Retro mode.

- Extend **F1 → Contact effects → Modern impact sparks** to weapon blocks,
  clashes and metal impacts, with smooth hot trails and short block/clash lights.
  Modern presets enable it; spark amount remains adjustable. Add a weapon-sparks
  comparison to the demo library.

- Add optional **F1 → Simulation → Rewind history**, up to 30 seconds in
  one-second steps. **Ctrl+F12** shows the previous checkpoint and pauses;
  **F3** resumes from there, replacing the abandoned future. Restores gameplay,
  RNG, live items, blood and weather effects. Off by default, with bounded memory;
  retries, mission changes and file loads clear the history.

- Add five persistent mid-mission savestate slots under **F1 → Simulation**.
  F11 saves and F12 loads; loading pauses until F3. Restore enemies, RNG, items,
  cutscenes and accumulated visual effects, including randomized and edited
  missions. Slots survive restarts, stay separate from campaign saves and check
  the game version and file integrity. Browser slots persist in site storage.

- Add **F1 → Teleport / actor → Place / edit mission actors**: search all disc
  models, place extra actors with their own AI, motions and voices, or move/remove
  ordinary actors. Pick a floor point or enter coordinates and facing. Edits last
  until retry; story actors remain protected and TRIAL records are disabled.

- Add **F1 → Camera → Follow selected actor**. Track another actor with a
  wall-aware orbit camera while retaining player control; right-drag/right stick
  rotates, middle click/R3 recenters and F2 returns. Aiming/cutscenes retain their
  cameras, and following never changes enemy activation or AI.

## 0.10.0 — 2026-11-01

- Make the shared training input tapes directly replayable with their correct
  character, seed and equipment; document input timing and button masks for
  other hosts, and identify which public examples currently complete.

- Add optional **Quick shuriken evasion** under F1 → Simulation. Armed enemies
  can sidestep a visible shuriken aim promptly using their own dodge animations,
  with a one-second cooldown. Off by default; existing attacks, damage reactions
  and scripted scenes remain uninterrupted.

- Add **Rainstorm / Snowstorm** under F1 → Weather: denser precipitation,
  sheltered cloud flashes and delayed thunder. Lightning strength, interval and
  thunder volume are adjustable; `rainstorm` and `snowstorm` demos include audio
  when recording with `--sound`. Gameplay and its RNG remain unchanged.

- Add **Tracks on existing snow** in F1 → Weather for Missions 5/10 and TRIAL
  terrain using their snowy materials. It works without extra snow or weather
  overrides, respects bare parts of each texture, and is enabled in modern presets.

- Fix camera-relative directional attacks turning the player before choosing
  the slash. Document the guard/side-slash modifier in Movement and Controls:
  hold Left Ctrl or R1/RB, then back to guard or left/right + attack to slash.

- Add **Multi-target player attacks** under F1 → Simulation. Each melee weapon
  can hit several enemies once per swing, with normal damage, blocking and wall
  checks. Off by default; items and enemy attacks retain their original rules.

## 0.9.10 — 2026-11-01

- Share all four ordinary player/ninja death motions between Ayame and Rikimaru,
  including each other's original collapse. **Alternate player deaths** remains
  optional and does not change gameplay or retry timing.
- Make death blood spurts follow the chosen animation's torso and duration,
  including their flight, ground stains and original/HD/modern appearances.
  Short collapses no longer keep spraying from the original standing pose.

## 0.9.9 — 2026-11-01

- **Alternate player deaths** now chooses among all three ninja death motions,
  excluding the hero's existing animation. Completed alternate corpses stop
  drifting with the original animation, and longer variants play to their end.
  Failure timing and game RNG remain unchanged.
- Make the settled player corpse non-solid during **Keep world running after
  death**, so guards cannot push or turn it. Player blood-pool settings still
  control its pool independently of enemy corpses.

## 0.9.8 — 2026-11-01

- Keep mission music playing while watching after death, and restore it after a
  scripted death cutscene. Boss failures now retain the complete scene and let
  **Keep world running after death** continue updating it, instead of losing
  particles and freezing after the cutscene. Confirmation and retries retain
  their original behavior.

- Add **F1 → Player model → Alternate player deaths**, a configurable chance of
  using the male/female ninja collapse for Rikimaru/Ayame. Defaults to 0%; try
  50% for variety. Visual only, with weapons and blood pools following the pose;
  original death timing, game RNG and retries are preserved. Special deaths and
  swapped movesets retain their animations.

## 0.9.7 — 2026-11-01

- Add **F1 → General → Keep world running after death**. After the campaign
  death scene, guards return to patrol and effects keep running until you confirm.
  Optional and off by default; the frozen view remains available. Watching longer
  does not change retry RNG, inventory or progress.

## 0.9.6 — 2026-11-01

- Add **F1 → Simulation → Independent enemy attacks**: enemies use individual
  attack cooldowns so several guards can press their attacks together. Disabled
  by default; retains individual attack speed and works with either activation
  mode. This gameplay option ends input recording and disables TRIAL records.

## 0.9.5 — 2026-11-01

- Stop recursive reinforcement waves with **Keep all enemies active**: each placed
  guard can call once per alert, and summoned guards cannot recruit more guards.
  F1 → Simulation adds a fixed recruits-per-call count (default 1, 0 disables)
  and a random 1–N option. Group calls respect the optional population limit;
  original activation/AI rules remain unchanged.

- Blend rain wetness and puddles beneath roof edges, and smooth rain haze when
  looking between exposed and sheltered areas. Enclosed interiors stay dry and
  clear; the same shelter handling applies to campaign and TRIAL maps.

- Let snow settle mainly on upward-facing surfaces. Windward walls receive a
  light, uneven dusting instead of a broad white coat; sheltered faces and
  undersides remain clear.

## 0.9.4 — 2026-11-01

- Add **Original HD** blood under F1 → Persistent effects: smoother retail spatter,
  stars and patterned pools, independently selectable for hits, drips, death pools
  and ground spots. Uses the user's disc and cached textures, needs no HD pack,
  and preserves gameplay and the existing Original/Modern choices.

## 0.9.3 — 2026-10-31

- Link the separate HD artwork download and installation/update guide from
  **F1 → Visual assets**, with clearer instructions when no pack is loaded.

- Add **F1 → General → Circle confirms in menus** to choose Japanese or Western
  controller confirmation, with matching button prompts. Menu buttons remain
  independent of gameplay rebinding; Enter/Esc and START-to-retry are unchanged.

- Fix white outlines around original blood sprites with MSAA, including filtered
  textures and free-camera views.

- F1 → General adds **Music while paused** for pausing and frame stepping during
  missions. Gameplay sounds, frontend movies and narration still pause normally.

- Restore the distinct retail pause and resume sounds. The pause chime finishes
  while gameplay audio is suspended; frame stepping does not repeat it.

- START on the mission results screen retries the current mission, matching
  retail, instead of advancing. Space does the same on the keyboard.

- Restore the retail character-selection sounds in Options → Records. Pressing
  toward the already selected character stays silent.

## 0.9.2 — 2026-10-31

- Reduce shadow-map work during active gameplay, especially in crowded TRIAL
  missions: keep distant casters in separate batches and refresh only the regions
  touched by moving characters or wind. Shadow detail and animation are unchanged.

- Prevent an intermittent browser crash when changing TRIAL missions or editor
  views by retaining interface textures until their GPU work has been submitted.

- Reduce CPU overhead from performance charts and refined character meshes,
  preserving all chart samples, animation detail and shadow geometry.

- Give Linux playback a stable “Tenchu: Shinobi Gaisen” name in PulseAudio/PipeWire
  mixers and let the server restore the game’s volume, mute and output device
  across launches.

- Expand performance charts with GPU timings for terrain/static props, characters,
  blood decals, particles, sky and MSAA resolve work. Detailed timings are also
  included in diagnostic reports and benchmark exports on supported adapters.

- Reduce GPU work in heavily lit scenes, including TRIAL's second built-in mission,
  while preserving shadow resolution, light counts and rendered detail.
- Reduce contact-shading cost with MSAA and redundant HD texture reads without
  changing the image or graphics settings.
- Speed up refined character animation and mesh bounds preparation, including
  scenes with many active enemies.
- Skip point-light shadow-map faces that cannot affect the current view, while
  retaining off-camera objects that cast visible shadows.
- Reuse unchanged shadow maps during play and camera movement. Moving casters,
  animated foliage, light changes and texture updates refresh affected maps
  without reducing shadow quality.
- Reduce terrain shading cost by reusing texture and height-map lookups within
  filtering loops and specializing shaders for the selected filtering modes.
  Texture detail, lighting and graphics settings remain unchanged.
- Speed up texture and height-map preparation during loading and texture updates,
  preserving mip coverage, transparency and surface detail.

## 0.9.1 — not published

Superseded by 0.9.2 before publication after a release-automation date error.

## 0.9.0 — 2026-10-31

- HD artwork v3 adds terrain and ornament replacements for all 12 TRIAL themes
  and all 16 built-in missions. TRIAL lanterns, braziers and cave lights now emit
  dynamic light and cast shadows; mine carts no longer count as lanterns.
- Add optional blood runoff down walls and slopes under F1 → Persistent effects,
  enabled by Modern presets. Trails follow surfaces, stop at edges or level ground,
  and use the selected retained blood style without changing gameplay.
- F1 → Movement adds **Start aiming toward camera** for camera-relative controls.
  Grapple, item aim and look mode turn the player toward the view and begin at
  its pitch; ongoing aim and classic controls keep their existing behavior.
- Display Japanese mission names and text throughout the TRIAL editor, including
  editable fields and records. Free-camera keys no longer trigger paused gameplay
  menu bindings, so Shift boosts 3D preview movement without leaving the preview.

## 0.8.1 — 2026-10-31

- Fix thin white borders on rotated original blood sprites, including when texture
  filtering is enabled. Extra death pools now wait for the finished death pose and
  landing; F1 → Persistent effects adds a 10–200% size control for original stars
  and modern pools beneath both players and enemies.
- Keep the final complete scene, including effects and formed blood pools, while
  waiting after death. Ignored navigation keys no longer play hidden menu sounds;
  confirming still finishes the retail failure sequence and preserves the retry seed.
- With all enemies active, reinforcements require terrain cover from the player
  instead of relying on distance alone. F1 → Simulation adds a configurable
  reinforcement population limit, defaulting to Unlimited in all-active mode;
  queued calls respect a chosen limit. Larger crowds no longer exhaust the old
  actor/collision pools or fail during weapon clashes. Original enemy settings
  keep the retail rules.

## 0.8.0 — 2026-10-31

- Port TRIAL.EXE: play all 16 original challenges as either ninja, or build custom
  missions across 12 themes with terrain, ornaments, traps, characters and patrols.
  Five objectives, optional stealth constraints, original time bonuses/penalties,
  result scenes and best-time records use the shared gameplay engine.
- Open the mission editor from the title or F10 in menus. Mouse painting, undo,
  3D preview and immediate playtesting work on desktop and in the browser. Save
  missions separately from campaign progress; import/export .msn files or share
  codes. Trial art, geometry, missions and sound come from the user's verified disc.

## 0.7.0 — 2026-10-31

- F1 → General can relight the item shop: the window follows the game's sky and
  fog colors, and directional light projects soft window shadows into the painted
  room. Modern presets enable it; Original retains the untouched backdrop. A new
  `shop-lighting` demo shows the day/night changes.

- Keep the frontend Randomizer shortcut on one line instead of wrapping it into
  a narrow vertical column.

- Independently choose Off, Original or Modern blood for hit spray, wound drips,
  death stars/pools and ground spots. Original splats and death stars can remain
  persistently; player death pools and body stains have separate toggles. Existing
  blood preferences migrate automatically, and changing one category preserves
  the others' stains. Original blood uses disc artwork even with the HD pack enabled.

- F1 → General can hold the finished death scene until a new button press before
  opening mission failure. The default retains retail's automatic transition.

- Match retail menu music: the shop and main options screen are quiet. Volume
  previews the last sound-test selection (initially character-selection music),
  and leaving Volume, Sound Test or Records stops their music.

- Experimental camera-relative controls, available in F1 → Movement: continuous
  left-stick direction, camera-relative keyboard/D-pad movement, right-stick or
  held-right-mouse orbit, adjustable sensitivity/deadzone/distance and camera
  recentering. The follow camera avoids walls; classic controls remain the default.

## 0.6.0 — 2026-10-30

- Modern presets enable soft blood spray and persistent stains, with much higher
  retention defaults and a configurable maximum of 65,535 stains. Cached ground
  stains and compact soft-edged geometry reduce CPU work and repeated GPU uploads.
- Wound bleeding now defaults to three seconds; changing its duration also affects
  existing wounds. Extra wound drips and hit bursts use soft modern particles.
- Ignore discarded overflow effects when drawing modern particles and lights,
  preventing stuck blood or flashes after the game's effect slots fill up.
- Replace legacy corpse pools with soft pools that follow the ground, including
  a new pool beneath the player on death. Pools grow briefly and remain with other
  retained blood; Original preserves its existing presentation.
- Add optional modern gunfire for Echigoya, with short muzzle flashes and light,
  drifting smoke and impact sparks. Modern presets enable it; the gunfire demo
  compares both styles without changing attack timing, damage or gameplay RNG.
- Randomizing unprotected story actors now includes dormant bosses such as Hanbe
  and Echigoya. Their rolled models keep the original cutscene choreography and
  scripted activation, then use their randomized combat moves and AI.

## 0.5.1 — 2026-10-30

- Align shop quantities with their own item slots in both the stock grid and
  carried-item row.
- Keep item quantities above their icons in the carried-item row and gameplay
  inventory, matching retail drawing order.
- Support replacement artwork for narrated mission briefings on desktop and in
  the browser, and include all restored mission screens in the interface export.
- HD artwork v2 adds paintings for all ten narrated briefings and sharp shop,
  item-help, mission-results and training artwork in English, Japanese, French
  and Italian. The separate pack also refreshes final results typography and
  preserves the original scrolling brush lettering through disc-backed recipes.

## 0.5.0 — 2026-10-30

- Restore narrated mission briefings and the original item-shop grid in all four
  languages. The shop replaces the placeholder equipment screen, with item help,
  stock/carry limits, mouse controls and cancellation; retries skip the briefing
  and training starts with its fixed equipment.
- Show the retail mission results after ordinary missions, including elapsed
  time, score breakdown, best scores, rank and the correct mission reward icon.
  Training uses its separate leaderboard; final results still follow the ending.
- Correct browser mouse/touch targeting when the displayed canvas and drawing
  buffer have different scales, including shop buttons near the window edges.

## 0.4.0 — 2026-10-30

- Add optional soft blood spray and modern Mei-Oh lightning with branching arcs,
  impact sparks and brief blue lights. Modern presets enable them; Original keeps
  its existing effects. Persistent blood's F1 help now explains its non-fading,
  bounded retention, and wound drips face the free camera correctly.

- Fix distant actors wrapping into nearby detection/target ranges with “Keep all
  enemies active”. Remote patrols no longer hear every local alarm or keep the
  player's radar alerted across the map; default PS1 activation is unchanged.

- Correct stage-end actor control after player death, including guards sheathing
  their weapons. Reference replays now restore equipped armour correctly.

- Restore explosions, smoke, fire, lightning, weapon trails and grapple lines in
  showcase/free-camera views, including effects outside the gameplay camera.
  Preserve randomized movesets during demos so imported attacks actually launch;
  keep the blood demo's camera on the moving combatants.

- F1 → General can save a portable diagnostic report with build/platform/GPU
  details, active settings and controls, recent timings/inputs and gameplay/AI
  state. Desktop saves JSON; browsers download it. Personal paths are redacted;
  reports contain no game assets and can be inspected on any platform.

- Add a short randomizer showcase catalog and optional synchronized game audio
  for offline 4K/60 demo exports (`--sound`).

- Add an optional randomizer with full-disc player/enemy models and movesets,
  configurable HP, equipment, pickups, stages and guard behavior. F7, the title
  screen and F1 open its searchable pools, blacklists, presets and seed sharing.
  Retries reproduce the same roll; runs are remembered separately from campaign saves.

## 0.3.2 — 2026-10-29

### Fixed

- Restore missing stealth-kill effects and other sounds in mission sound banks
  with gaps between tone slots. Training worked because its relevant sounds
  appeared before the incorrect cutoff.

## 0.3.1 — 2026-10-29

### Fixed

- Honour disabled VSync on focused Wayland windows instead of also waiting for
  compositor frame callbacks.
- Reduce frame-time spikes by reusing animated geometry buffers and avoiding
  repeated shadow sorting. Always-active enemies and the free camera also share
  actor geometry between the scene and shadow passes, reducing GPU uploads.
- Align performance-chart intervals with the work they measure and show time
  spent outside the timed phases, including event-loop/compositor waits.

## 0.3.0 — 2026-10-29

### Added

- F1 player-model gallery with 58 disc character, boss, animal and outfit models
  available across missions, name/resource search and animated previews for
  visible tiles. Custom folders remain supported; selected models use their own
  textures and keep weapons attached to the replacement body.
- Optional **Use model's moveset** checkbox for actor animations, attacks and
  weapon profiles with normal player controls. Missing actions retain player
  fallbacks; appearance-only remains the default.
- Model-moveset options to use the protagonist's movement animations/speeds while
  keeping the selected actor's attacks, and to disable random idle/combat taunts
  that interrupt player control. Both are optional and saved across launches.

### Fixed

- Model-gallery search and help text stay within the settings window instead
  of gradually expanding it to the edge of the screen.
- Avoid recurring gameplay stutters when an effect or HUD texture first appears
  by uploading only its atlas regions instead of rebuilding the entire atlas.

## 0.2.0 — 2026-10-28

### Added

- F1 → Vibration controls with a global intensity slider and separate sliders
  for all 17 vibration actions, including hits, blocks, stealth kills, landings,
  ledge grabs and water entry. Settings persist, scale both motors and share the
  original menu's enable switch; graphics presets leave them unchanged.
- Keyboard and controller remapping in F1 → General → Controls, including both
  sticks, alternate bindings, conflict reassignment and per-device reset. Bindings
  persist across launches on desktop and in the browser.
- Desktop startup remembers the last verified disc path. Launching without a
  path reuses it when available; missing or invalid discs return to the picker.
  An explicitly supplied path always takes priority.

### Changed

- Smaller dependency-source download, limited to the copyleft libraries bundled
  with Linux and their build recipes. The Linux archive now lists its included
  shared libraries and matching source entries.

## 0.1.0 — 2026-10-28

### Added

- Separately downloadable campaign HD artwork is discovered automatically.
  Native loading and browser preparation accept `.tar.zst` archives or editable
  unpacked directories, with cached extraction and original-art toggles.
- Disc-backed HD texture recipes run in native Rust and WASM at asset load,
  preserving the existing artwork without shipping original colour/mask data
  in those textures or requiring Python.
- Play all ten missions and training as Rikimaru or Ayame, with the original
  menus, equipment selection, saves, cutscenes and endings. English, Japanese,
  French and Italian use the supported Shinobi Gaisen disc.
- Native Linux and Windows builds, plus a browser version with WebGPU and
  WebGL2 renderers. Gameplay keeps its original update rate independently of
  display frame rate, with optional visual interpolation.
- An F1 settings overlay with mouse support, controller configuration, a quick
  launcher, free camera, teleporting, inventory tools and gameplay modifiers.
- Original, Low, Medium, High and Ultra graphics choices; named user presets;
  a graphics-only retro toggle; and benchmarks that tune an Auto-optimised
  preset to a chosen frame-rate target.
- Optional dynamic lights and shadows, sun/moon lighting, texture filtering
  and relief, anti-aliasing, model smoothing, hair motion, improved vegetation,
  water, waterfalls, grapple effects and persistent blood.
- Optional wind-driven rain and snow, wet surfaces, roof runoff, footprints,
  falling leaves/petals and a time-of-day cycle.
- Replacement texture/model packs, live player-model selection and clear
  outline fonts. Replacement artwork is supplied separately.
- Feature demos, performance charts, input recording/replay and deterministic
  video export, including captured retail-run playback.
- A disc picker and validation of the supported disc's executable/artwork
  hashes at startup. No disc image, BIOS or extracted game assets are included.
- Permanent versioned downloads and a rolling HEAD development download, with
  checksums, build identity and dependency notices/sources.
- MIT licensing for the project's original code and resources.
