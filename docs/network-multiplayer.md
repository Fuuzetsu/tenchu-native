# Network multiplayer

Open the same game on each device, then go to **F1 → General → Network
multiplayer**. Each player needs the same Tenchu Native build and their own
copy of the game data. The room sends controller inputs, chat and state
checks. Each device runs the game locally.

| Game | Online play | Devices |
| --- | --- | --- |
| Shinobi Gaisen | Shared missions and arena games with a camera per player | Desktop, Android and browser |
| Japanese Tenchu 2 | Two-player co-op in a mission area with a camera per player | Desktop and Android |
| [Return from Darkness](rfd.md) | Two-player Co-op or Versus with a separate full-screen camera on each device | Desktop and Android |
| [Tenchu Kurenai](kurenai.md#network-co-op) | Story missions, Boss Practice, Survival and Training | Desktop and Android preview |

Use one player per device or game process. Rooms reject players who open a
different game or build. Version 0.76.0 uses protocol 10. Upgrade a standalone
relay along with the clients, including for Gaisen rooms.

## Play with friends

Pick a name in the network panel.

1. On desktop or Android, choose **Host online** for internet play or
   **Host on LAN** for the same Wi-Fi or virtual LAN. Leave the game running.
   In Gaisen you can change the player limit before hosting.
2. Click **Copy code** beside the appropriate invite and send it privately.
   Friends on the same network should use the LAN invite. **Show QR code**
   lets a phone camera read the same text.
3. Guests can click **Paste & join** on desktop or paste the text into
   **Join a friend** and choose **Join by code**. On Android, tap the invite
   field, paste into the native editor and tap **Apply**, then **Join by code**.
   Only the host needs to accept incoming TCP connections.
4. In Tenchu 2, RFD or Kurenai, wait for both players and select **Start together**.
   In Gaisen, pick a mission or arena mode and select **Start mission for
   everyone**. Anyone in the room can start the game.

The host runs a private room server. Reuse the invite between matches while
the room is open. Leaving as host ends the room for everyone. Hosting again
creates a new invite.

**Keep invites private.** Both the text and the QR code contain the host's
IPv4 address, TCP port and a random room key. Anyone with the code can
join an open lobby. Direct connections use unencrypted WebSockets. Play
with people you trust.

### If a friend cannot connect

- **Host on LAN** skips router setup and public address lookup. To use a
  virtual LAN, choose its IPv4 address under **Host network and port**.
- **Host online** asks the router for temporary UPnP forwarding on one
  TCP port (default 9099). It checks the router's reply, renews the
  ten-minute lease while hosting and requests removal when the room ends.
  An existing rule is left alone. The game may use Cloudflare or Google
  STUN to find the public IPv4 address. That lookup cannot confirm that a
  guest can connect.
- If forwarding fails, LAN play still works. If you already forward the
  selected TCP port to the host, use **Internet invite for manual
  forwarding**. Check that the host firewall allows the game. With carrier
  NAT or double NAT, try a virtual LAN, a different host or a separate relay.
- Browsers can join by code where the page permits plain WebSockets.
  An HTTPS page requires a secure relay. Android leaves when the system
  suspends the game, so a desktop is a better host if you need to switch apps.

## Use a separate relay

For a room that survives its creator leaving, run the relay on a reachable
desktop or server.

```sh
tenchu-native net-relay --bind 0.0.0.0:9099
```

In **Network multiplayer → Use a separate relay**, enter the same address
(such as `ws://192.168.1.50:9099`) and room code on every device. Choose
**Create lobby** or **Join lobby**. For an HTTPS browser build, expose the
relay through a TLS reverse proxy and use its `wss://` address. Each client
connects outward to the relay. Use a private room code and trusted players.

## Randomized co-op

1. On each machine, connect the same game discs in F6, including the same
   editions for imported maps and guards. Open the same game on each
   device. Gaisen, Japanese T2 and Japanese Kurenai support shared rolls.
2. The host starts a [randomizer run](randomizer.md#choose-games-for-each-pool)
   in F7 and creates a room through **F1 → General → Network multiplayer**.
   Guests join normally. The room shows the seed, roll number and fingerprint.
3. Start together. Each device rebuilds the roll locally and checks the
   starting state with the other players. The room shares rules, seed and
   exclusions. Disc data and offline saves stay on each device.
4. Use **Retry mission together** (T1) or **Restart together** (T2 or Kurenai) to replay
   the same start. **Next roll together** advances the shared roll, including
   on imported maps with no mission ending. Leaving restores the offline game.

Gaisen uses co-op mission rules. T2 shares one area at a time. For a regular
room, end the offline randomizer before hosting. RFD's own split-screen
multiplayer still follows its original menu.

## Tenchu Kurenai

Both players need the Japanese SLPS-25384 disc. Choose a mission or
extra mode in the room. For episodes 0 to 17, choose a layout and difficulty. Under **Player 1**, choose
**Story** to use the episode’s usual hero or select Rin or Ayame. Changing
the lead to the other hero uses the All Missions cutscene skips. Player two
takes the other hero. Player one controls pause and story choices.
Each device shows its own camera during gameplay. Story scenes use one
camera for both players.

Select outfits for Rin and Ayame below **Player 1**. The room starts
with your F6 selections if you host from a quick launch. Changing the lead
keeps each hero’s outfit. Armor reduces damage. F7 rooms use the outfits
from the roll.

For missions, either player can expand **Starting items** and use **Add
supply** to fill both bags. Each hero carries a grappling hook and up to
seven items of five types. The list shows supplies that fit in that hero’s
bag, including the rope snare for Rin and fire arrows for Ayame. Use **−**
and **+** to adjust counts. Changing the lead keeps each hero’s choices.
When you host from F6 practice, the room starts with that mission’s
original bag choices. Retry restores both bags. Room stock is separate
from your campaign.

The extra modes follow the [same stage numbers as F6](kurenai.md).
Pick Rin or Ayame for player one. Boss Practice lets you set the difficulty.
Survival and Training use Normal. Each player receives the supplies for
that stage or lesson. In Training, player one chooses the lesson. Both
players see the same instruction pages before their cameras separate.
Timed rounds share their clock and end when either hero is defeated.

Host from [an active F7 run](randomizer.md#kurenai-on-the-japanese-ps2-disc)
to share a seeded episode. Player one gets the rolled hero. Player two
takes the other hero with a separate bag. Guests can join directly from
the game without importing a seed.

Kurenai waits for confirmed controls and shares the host’s timer samples
so both machines make the same random draws. The default input delay is
four ticks at 60 Hz. Open F1 during play to restart together or leave the
room. Your offline session resumes when you leave. Room progress stays
out of campaign saves.

## Tenchu 2 and Return from Darkness

**Tenchu 2** uses the Japanese game's native campaign areas. Select a hero's
mission area and difficulty in the lobby. Both players start as that area's
hero with separate cameras, controls and inventories. Both can grapple at
once, each with their own aim and rope. Pickups, markers and return points
belong to the player using them. The two ninjas share enemies, alarms and
objectives. Either can reach an exit. If either dies, both lose. When
detection ends a stealth mission, both cameras show the guard facing the
player they spotted.
A win ends the area. Return to the lobby to choose another of the 54 areas.
Training and single-player campaign progression stay offline.

**RFD** offers three room types before hosting:

- **Two-player Co-op / Versus** gives each player a full-screen view on their
  own device, including during introductions, round changes and results.
  Under **Start at**, choose any of the six co-op missions before hosting or
  in the lobby. Both players choose characters, then confirm or change the
  highlighted mission together. The usual two-player objectives, scoring and
  retries apply. No offline unlock is needed. The default **Original mode
  select** opens the game's usual Co-op or Versus menu.
  Press **Y** on the character screen to browse extra fighters. Each pad
  can switch independently. **Left / Right** moves one place, **Up / Down**
  moves five and **A** confirms. Co-op requires different profiles.
  For a [custom wave mission](rfd.md#custom-waves), the host chooses
  **F6 → Custom waves → Set up online** before creating a room. You can
  also choose **Use custom waves** in the two-player host panel. Both
  devices receive the lineup and verify the same rules before play.
  Use the same build on both devices and update any standalone relay.
  Older relays can reject missions with newer opponents.
  Confirm Co-op 6 after picking fighters. To keep the mission, use
  **Copy mission code** in the lobby and import it in F6.
- **Versus arena** supports two to nine players and starts an elimination round on the RFD village
  versus stage. Choose room capacity before hosting, then select each player's
  fighter in the lobby. All slots must be occupied to start.
  Choose from 40 fighting styles. Duplicates are allowed. The last
  survivor wins, with a draw if everyone falls on the same tick. Use **Restart
  together** for a new round. There are no respawns or campaign objectives.
- **Story co-op** supports two to nine players and loads an ordinary story mission with its native
  guards and events. Choose Rikimaru, Ayame or Tesshu's campaign, mission,
  layout and difficulty. Player 1 uses that mission's hero. The other players
  can choose any of the 40 fighting styles. Any living player can open sliding
  doors, use keys they carry, enter crawlspaces, start the castle lift and
  trigger traps or story regions. A revolving wall carries one player
  at a time. The next player can enter when the turn finishes. Each
  player's hot spring timer runs independently. The Cemetery hands hold one
  player at a time. Disturbed beehives can target any nearby player, even
  when Player 1 is elsewhere. Each player's camera can reveal nearby items
  and keys. Partners can detonate explosive pinwheels away from the leader,
  and a partner who startles a cat can alert nearby guards.
  Shared map changes and closing Cemetery seals bring the living party
  together. When two players reach different passages on the same tick, the
  lower player number takes priority. Story co-op uses the campaign clock,
  including mission-specific countdowns, with no competitive time limit.
  Player 1's defeat ends the attempt. Defeated partners wait until the
  next attempt. Victory returns everyone to the room, where the host can select
  another mission. Offline campaign records and unlocks are kept separate.
  Story co-op includes the regular campaign stages, not the prologue, training
  or bonus mission. Use matching builds on all devices. The shared trigger
  fixes and hazards described here require v0.70.2 or later.

Each device uses its first controller or keyboard for the assigned player.
Each device presents its player's camera across the whole game view, with a
wider lens and a compact health/item display. Local multiplayer retains the
original split screen. Network play uses Tenchu Native's network service;
no Xbox Live account is involved.

- Press **F1** during play for room chat, **Restart together**, **Return
  everyone to lobby** and **Leave room**. While the panel is open or the game
  loses focus, your character receives neutral input. Other players can
  continue. Leave the room and close the panel to resume the original game.
  Network matches use fresh state and keep campaign saves separate.
- Each tick waits for every player's confirmed input. The default input delay
  is two ticks in T2 at 30 Hz and four in RFD at 60 Hz. Increase it in the
  lobby if play keeps stopping while waiting for inputs. A higher value adds
  control latency. The allowed range is 0–12 ticks.
- Both games check the starting state and compare game state every 30 ticks.
  If a check fails, verify the build and disc versions on all devices.
  Losing a player ends the match. A surviving room can accept replacements before another round.
- Linux loopback tests cover both RFD modes, independent T2 controls and
  cameras, a T2 host and guest on Vulkan, and returning to separate offline
  sessions. Nine RFD clients also cover independent controls, matching state,
  restarts, lobby returns and active-match disconnects with simulated latency,
  jitter and packet loss. Story-stage rooms also cover independent cameras, guards targeting extra
  players, checkpoint replay and the same relay lifecycle. These checks use
  staged optional-mode fixtures.
  With 200 ms simulated round-trip latency, 40 ms of jitter and
  2% packet loss, both T2 clients agreed on button inputs and game state
  for 180 ticks. The 54 T2 areas have disc-backed partner and objective checks.
  These checks do not cover full playthroughs, public internet matches or
  mobile hardware.

## Gaisen launch shortcuts

The remaining sections cover Gaisen's launch options, shared missions,
arenas, rollback and recordings.

On desktop, the following commands create and join a room.

```sh
# Create a four-player room in Mission 1.
tenchu-native play GAME.cue --relay ws://127.0.0.1:9099 --room ninja-party --players 4 --name Rikimaru

# Join it from another process or computer.
tenchu-native play GAME.cue --relay ws://127.0.0.1:9099 --room ninja-party --name Ayame
```

A prepared browser build also accepts `?relay=ws%3A%2F%2F127.0.0.1%3A9099&room=ninja-party`.
Click Play or Quick launcher to initialize browser graphics and audio. Adding
`&players=4` creates a room and automatically starts when all four join.
`&name=Ayame` sets a name. CLI `--players` uses the same automatic-start shortcut;
the in-game Create lobby button waits for an explicit Start.

## During play

- **F1, Escape, Pause or controller Start** opens the room panel. The world
  continues; that player's controls become neutral while the panel is open.
- Switching focus away clears input without pausing the other players.
- **Enter** opens room chat. Names, join/leave messages and chat remain available
  between missions. New arrivals receive the latest 48 entries; clients retain
  up to 100 entries locally. Messages accept up to 1,024 UTF-8 bytes (ASCII uses
  one byte; most CJK characters use three). The relay stamps UTC milliseconds;
  every client displays local time. IME confirmation does not send a message.
  Browser and Android text fields open a native editor; Apply returns text to
  the room panel, then Send sends it. Chinese, Japanese and Korean glyphs are
  bundled; arbitrary Unicode remains intact even for unavailable glyphs.
- Any player can retry, advance a stage or return everyone to the lobby. **F5**
  also restarts the current mission. The device running the room server
  must stay connected. With a separate relay, the creator can leave while
  everyone else keeps playing.
- **Leave room** restores the offline screen and world that preceded the room.
- Android leaves the room when the OS suspends the activity. A background
  service, reconnect and joining a mission already in progress are not included.

The room runs original T1 combat and items, with optional co-op changes to enemy
activation and target ownership. Doors, pitfalls and item pickups stay active
near any living, connected player. When body dragging is enabled, release a
body before another player takes over. Any living, connected player can satisfy
shared mission objectives. The team loses when all connected players finish dying.
Campaign cinematics and persistent unlock/save progression are omitted. There is
no automatic co-op respawn; retry or advance the stage to restore the team.

Melee, projectiles, explosives and status effects each have a separate teammate
friendly-fire switch, off by default. Auto-aim skips teammates protected
from that item. Lightning follows the explosives switch, while poisoned
rice follows the status effects switch. The **Player body collision (all teams)**
checkbox is independent of damage: turn it off to prevent players blocking one
another, including opponents in CTF and other arenas. Flag pickups, tag touches,
hill occupancy, terrain collision and weapon damage retain their own rules.
Self damage and player body collision are
separate switches, on by default. The supported gameplay settings, equipment,
seed and timing configuration are shared and frozen for each mission. Use **Use
my gameplay settings** in the lobby to copy your device's supported rules.
Graphics, audio, input bindings and camera preferences remain local. Custom
character/weapon replacements, imported movesets, debug edits, manual savestates
and local rewind are unavailable in rooms.

## Arena modes

Choose the mode alongside the mission in the lobby. During a mission, open
**Switch mission / mode now**, choose the next setup and select **Switch everyone
now**. The same group loads the new mission together without reconnecting.
**Tab** opens the room and scoreboard on desktop; F1, Escape and the touch menu
also work. This is a gameplay mode, independent of graphical presets.

| Mode | Scoring |
| --- | --- |
| Deathmatch | Opponent kills give one point; suicides cost one. |
| Team deathmatch | Red versus blue; team kills and suicides cost a point. |
| Capture the flag | Carry the enemy flag to your base while your flag is home. Touch your dropped flag to return it; unattended flags return after 20 seconds. |
| Tag | Choose touch, sword hit or any damaging hit (including projectiles) to transfer It, with a two-second cooldown. Living runners earn one point per second; players retain their health. |
| King of the hill | An uncontested occupant earns one point per second. |
| Team king of the hill | An uncontested team earns one point per second, regardless of occupant count. Both teams see both progress counters. |
| Escort | Stay within 3,000 units of the courier to advance. Both teams present stops it; defenders alone reverse it at one-third speed. Delivery wins for the escorting team; timeout wins for defenders. |

Team members choose Red or Blue in the lobby. Arenas remove mission NPCs; escort
adds a courier with no attack or body colliders, immune to damage, items and
blocking. Two deterministic routes per stage follow connected, dry retail
collision terrain, with headroom and step-height checks. Routes can be reversed;
the escorting team is selectable. Escort always uses respawns.

CTF flags use the original ten-tick pickup pose. Enemy damage knocks a flag loose;
entering water drops it immediately on nearby dry ground. Select the carried flag
with the usual item controls and use it to drop it intentionally. Unsafe drops
recover at the nearest connected walkable terrain sample, refined to 25-unit
spacing; they do not warp to the base. Normal friendly returns and the 20-second
unattended return still apply. **Reset flags to bases** in the running CTF menu
returns both flags, even if carried, without restarting or changing scores. This
trusted-room safety action is available to every player and synchronized through
the same rollback inputs.

Flag bases are connected, at comparable elevation and have matched clear space;
spawns are reachable on foot from each base. Retail maps remain asymmetric, so
**Swap red / blue starting sides** supports a fairer rematch. Other arenas use
authored actor positions. Beacons and screen-edge labels always identify flags
and carriers. Mission goals and cutscenes do not end arena rounds.

Enemy names and health have independent shared switches. Enemy labels require
both the camera and local player's unobstructed view through stage geometry.
Teammates remain labeled and have small names on the expanded map. CTF carrier
beacons intentionally remain visible regardless of the enemy-label setting.

Choose a score limit and optional time limit. **Respawns** restores a player and
the starting loadout after the configured delay; spawn protection blocks attacks
in both directions and prevents objective scoring. Turn respawns off for
elimination: the last connected player or team standing wins. A tied time limit
or simultaneous elimination draws the round. **Spectate after death** allows a
dead player to follow living players (teammates in team modes); choose a view in
the room panel. Spectators send neutral gameplay input. Original resurrection
items can still prevent death if included in the loadout.

CLI creators can use `--mode coop|deathmatch|team-deathmatch|ctf|tag|hill|team-hill|escort`;
browser creators accept the same keys in `&mode=ctf`. The in-game panel exposes
all match settings. Scores reset on retry or a new mission; chat and membership
remain in the room.

## Timing and capacity

The simulation runs at 30 ticks per second independently of render cadence.
Clients exchange player commands, predict missing commands and replay corrected
ticks from local checkpoints. Game assets and snapshots are not sent over the
network. The initial world fingerprint and periodic confirmed-state checksums
detect differing content or simulation results.

The initial settings use one tick (33 ms) of input delay and a twelve-tick
(400 ms) prediction window. The room UI reports peer round-trip time. Large or sustained delays can
exhaust prediction and briefly stall the room; WebSocket/TCP retransmission can
cause such stalls even when average ping is good. When a player disconnects,
their body and weapons stop colliding with the remaining players.

The player list is dynamic, and the room capacity currently accepts 2–64 players (one remaining player can continue).
Four and eight players are the validation targets. This is not a claim that 64
players run at full speed: every client simulates the shared world, and command
traffic grows with the number of player pairs. There is no campaign or server
hosting service supplied with the game.

## Development checks

Use the pinned Nix environment. The optional fixtures require `TENCHU_DISC`.
They exercise the new mode directly; they are separate from the project's
ordinary-play BizHawk parity recordings.

```sh
./dev.sh cargo test --release -p tenchu-core coop -- --ignored
./dev.sh cargo test --release -p tenchu-core arena -- --include-ignored
./dev.sh cargo test --release -p tenchu-pc netplay::tests -- --ignored --nocapture
./dev.sh cargo test --release -p tenchu-pc window::tests::multiplayer -- --ignored --nocapture
```

The relay can inject application-message faults for repeatable tests:

```sh
tenchu-native net-relay --bind 127.0.0.1:44111 --latency-ms 100 --jitter-ms 40 --loss-percent 2
```

This delays each relay delivery by 100 ms ±40 ms and drops 2% of GGRS messages.
It is distinct from actual TCP packet loss. Kernel `netem` checks run in an
isolated user/network namespace, never on the workstation's interfaces.

Keep test infrastructure isolated from the workstation. Prefer the relay's
application-level delay/loss controls. Any kernel packet-loss test must run in
a disposable VM or an explicitly separate network namespace; do not alter host
routes, DNS, firewall rules or interface queues.

An Android Emulator 36.6.11 run with `-gpu host` crashed in gfxstream cleanup
on December 11 after emulator shutdown and Xvfb termination were requested
without waiting between them. The workstation subsequently lost router
reachability; a causal link to the crash is unproven. Do not repeat that setup
on this workstation. Further emulator testing belongs in an isolated VM with
software graphics. Always wait for the emulator process to exit before stopping
its display server; the acknowledgement from `adb emu kill` is not an exit wait.
If shutdown times out, preserve the display and investigate rather than tearing
down dependencies underneath a running emulator.

`tools/test-web-network.mjs` uses the existing browser image probe and a real
desktop client. It checks shared confirmed hashes, independent controls, menus
chat, creator departure and a 65-second background interval with browser focus
emulation disabled.
Set `TENCHU_WEB_URL`, `TENCHU_NETWORK_RELAY`, `TENCHU_DISC`, and optionally
`TENCHU_WEBGL=1`. `TENCHU_NETWORK_ANDROID=emulator-5580` includes an Android
participant instead of two of the browser clients; supply `ADB` and enter the
printed room code in the Android UI. The Android touch probe expects the
verification AVD's 1280×720 landscape display. `TENCHU_NETWORK_MODE=ctf` selects
an arena for the run.

For diagnostics, `TENCHU_NETWORK_STATUS=/absolute/path/status.json` writes a
desktop connection/state report once per second. Android writes the equivalent
`files/network-status.json` in its private application directory. The browser's
existing `snapshot()` diagnostic includes the same connection information.

## Verified scope — December 11, 2026

These checks cover the current persistent lobby, chat and arena implementation.
They are optional-mode tests, not retail mission playthroughs or proof of a
complete game.

- 425 regular workspace tests, 66 GGRS unit tests, strict workspace/all-target
  Clippy and formatting pass. Disconnect regressions check both corrected
  departure boundaries and detection of genuine state mismatches afterward.
- Thirteen disc-backed co-op fixtures cover four/eight-player controls and views,
  AI ownership/activation, simultaneous combat/items, friendly-fire categories
  and mission objectives, including actual sword and released-shuriken tag hits.
  Ten arena checks cover scoring, flag pickup/capture/hit/manual/water drops,
  nearby-ground recovery, carried-flag reset, contested hills, elimination,
  PvP protection and respawn/save/replay. Terrain checks cover all eleven maps,
  both heroes and all three layouts; escort checks replay both routes on every
  stage and verify courier immunity and collision removal. Original
  activation/combat C oracles and both heroes' original stealth-pair fixtures
  also pass.
- Five application fixtures verify shared nondefault gameplay settings,
  equipment, names/chat, loading cancellation, departure/rejoin, all eight mode
  choices, direct mission switches, synchronized flag resets, nondefault new
  arena rules and spectator input neutrality. Co-op and
  CTF each pass a four-client, 1100-tick focus/menu/restart/creator-departure
  sequence, with surviving clients compared before and after another restart.
- Four/eight-client real WebSocket rooms at nominal 200 ms RTT, ±40 ms delivery
  jitter and 2% dropped application messages agree with offline replay. Four
  clients also agree under actual TCP loss: isolated loopback
  `netem delay 50ms 15ms loss 0.2%`. Some prediction stalls occur under these
  faults; average ping alone does not guarantee uninterrupted play.
- Linux desktop plus three Chromium/WASM WebGL clients agree in CTF through
  independent controls, Japanese IME composition, a multilingual message longer
  than 600 bytes, and actual browser backgrounding for 65 seconds while the
  desktop is unfocused. They advance 1950–1953 ticks with zero new prediction
  stalls during that interval (sampled peer RTT 208–257 ms).
  The three browsers remain synchronized after the creator leaves.
- Linux desktop, Chromium/WebGL and Android API 35 x86_64 emulator clients agree
  through Android touch movement and chat, then the same background interval
  (1947–1962 ticks, zero new stalls during that interval, sampled RTT 221–295 ms).
  Android suspension leaves desktop/browser synchronized; creator departure
  leaves the browser playing. An earlier UI run also selects team hill,
  switches directly into it, advances a stage and returns to the lobby using
  the room UI. Android uses OpenGL ES with the emulator's llvmpipe backend and
  ADB TCP forwarding through the same fault-injecting relay.
- Native, WASM, Android x86_64 and Android arm64 release builds compile; both
  Android APKs package successfully. Final browser and Android captures verify
  CJK glyph rendering; the live browser CTF safety button reaches the shared
  simulation. Physical Android hardware is not tested.
- Confirmed inputs from the three-platform session replay through the existing
  4K/60 exporter with matching recorded state fingerprints. The promotional reel
  identifies this replay separately from staged optional-mode feature scenes.
- Offline egui text-bound checks cover hill/escort score rows, room status and
  chat at 3840×2160, 1280×720, 853×480 and 640×360. Objective counters use
  logical-pixel spacing rather than proportional screen positions.
- Arena loading, respawn and saved-state replay also pass on all eleven stages
  with both heroes in debug builds with overflow checks enabled.

WebGL is the verified browser renderer on this machine. WebGPU renders a black
scene in both the co-op check and the existing single-player navigation check;
its simulation still advances. This has not been established as a pre-existing
issue. WebGPU, other browsers and mobile browser background throttling need
separate verification. An OS may freeze a background process entirely; such a
participant eventually disconnects, and the remaining clients continue.

## Confirmed network recordings

Set `TENCHU_NETWORK_RECORDING=/absolute/private/directory` on a desktop client to
save up to five minutes of confirmed inputs per mission, with configuration,
player names and state fingerprints. Files are replaced atomically at confirmed
one-second checkpoints; speculative inputs are excluded. They contain no game
assets.

A demo catalog clip with a `multiplayer` feature and `wide` shot may reference
one of these JSON files using `recording: {"path":"network-….json",
"start_tick":300}`. The existing exporter replays and verifies recorded
checkpoints before/during rendering. An incompatible simulation fails clearly.
Use an authored camera path to show the shared action. Output is rendered at
3840×2160/60 without depending on real-time capture speed; it is a replay of the
network session, not evidence that a particular device rendered live at 60 fps.
