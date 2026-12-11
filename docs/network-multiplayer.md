# Network co-op

This optional mode shares a Tenchu 1 mission between devices. Each participant
has one character, camera, HUD, inventory and controls. Use another game process
for a second player on the same computer. There is no split-screen view.

All participants need the same game build and their own Shinobi Gaisen data.
Desktop, Android and browser clients use the same simulation and wire protocol.
Original single-player mode is unchanged.

## Start a room

Run the relay on a reachable desktop or server:

```sh
tenchu-native net-relay --bind 0.0.0.0:9099
```

Open **F1 / Settings > General > Network co-op** on each device. Enter the same
relay address, such as `ws://192.168.1.50:9099`, and room code. Set your player name and choose **Create lobby** or **Join lobby**. Capacity is
an upper bound; any member can select a mission and start with the players
currently present, including alone after others leave. Everyone uses the room's
character, equipment and gameplay settings. Each launch waits for all devices
to load and verify identical initial state. Rooms stay connected between stages;
additional members can join while the group is in its lobby.

For an HTTPS browser build, expose the relay through a TLS reverse proxy and
enter its `wss://` address. The relay speaks ordinary WebSockets, so it works
through the same proxy used for other web applications. A browser on localhost
can use `ws://` for local testing. Each client connects outward to the relay;
players do not need to forward ports individually. The room code controls which
session a client joins; this initial relay is intended for a trusted group.

Desktop launch shortcuts:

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
  up to 100 entries locally. Messages are limited to 240 characters.
- Any player can retry, advance a stage or return everyone to the lobby. **F5**
  also restarts the current mission. The creator has no special authority, so
  their departure does not end play or prevent further stage launches. The
  separately running relay must remain reachable.
- **Leave room** restores the offline screen and world that preceded the room.
- Android leaves the room when the OS suspends the activity. A background
  service, reconnect and joining a mission already in progress are not included.

The room runs original T1 combat and items, with optional co-op changes to enemy
activation and target ownership. Any living connected player can satisfy shared
mission objectives; the team loses when all connected players have finished dying.
Campaign cinematics and persistent unlock/save progression are omitted. There is
no automatic co-op respawn; retry or advance the stage to restore the team.

Melee, projectiles, explosives and status effects each have a separate teammate
friendly-fire switch, off by default. Self damage and player body collision are
separate switches, on by default. The supported gameplay settings, equipment,
seed and timing configuration are shared and frozen for each mission. Use **Use
my gameplay settings** in the lobby to copy your device's supported rules.
Graphics, audio, input bindings and camera preferences remain local. Custom
character/weapon replacements, imported movesets, debug edits, manual savestates
and local rewind are unavailable in rooms.

## Timing and capacity

The simulation runs at 30 ticks per second independently of render cadence.
Clients exchange player commands, predict missing commands and replay corrected
ticks from local checkpoints. Game assets and snapshots are not sent over the
network. The initial world fingerprint and periodic confirmed-state checksums
detect differing content or simulation results.

The initial settings use one tick (33 ms) of input delay and a twelve-tick
(400 ms) prediction window. The room UI reports peer round-trip time. Large or sustained delays can
exhaust prediction and briefly stall the room; WebSocket/TCP retransmission can
cause such stalls even when average ping is good. A disconnected player becomes
neutral while the others continue.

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

`tools/test-web-network.mjs` uses the existing browser image probe and a real
desktop client. It checks shared confirmed hashes, independent controls, menus
and a 65-second background interval with browser focus emulation disabled.
Set `TENCHU_WEB_URL`, `TENCHU_NETWORK_RELAY`, `TENCHU_DISC`, and optionally
`TENCHU_WEBGL=1`. `TENCHU_NETWORK_ANDROID=emulator-5580` includes an Android
participant instead of two of the browser clients; supply `ADB` and enter the
printed room code in the Android UI.

For diagnostics, `TENCHU_NETWORK_STATUS=/absolute/path/status.json` writes a
desktop connection/state report once per second. Android writes the equivalent
`files/network-status.json` in its private application directory. The browser's
existing `snapshot()` diagnostic includes the same connection information.

## Verified scope — December 11, 2026

The persistent-lobby follow-up additionally passes ten core co-op fixtures,
six regular protocol/relay tests (including chat/history), and two application
lifecycle tests covering nondefault shared settings, stage changes, loading
cancellation, names, departure and rejoin. Four/eight-client fault tests still
agree with offline replay. These are optional-mode fixtures, not retail mission
playthroughs. The mixed-platform measurements below describe the initial
network implementation; the expanded lobby UI is being rechecked separately.

- 408 regular workspace tests, strict workspace/all-target Clippy and formatting.
- Six disc-backed co-op fixtures: independent four/eight-player controls and
  views, target handoff and activation, save/restore determinism, all eleven
  stages with four players for both heroes, simultaneous stealth pairs and
  independently aimed shuriken. Original activation/combat C oracles and both
  heroes' original stealth-pair fixtures also pass.
- Real WebSocket rooms with four and eight clients at nominal 200 ms RTT,
  ±40 ms delivery jitter and 2% dropped application messages agree with offline
  replay. Some prediction stalls occur under these faults; this is not a
  guarantee of uninterrupted play on every 200 ms connection.
- A four-client, 1100-tick lifecycle fixture verifies neutral input on defocus
  and menus, synchronized restart, host departure, restart by the next connected
  slot, shared checksums afterward and exact restoration of each offline world.
  A separate startup regression covers a departure before the first tick.
  A two-client Android/desktop UI check also verifies continued solo play after
  the only remote participant leaves.
- Four clients also agree with offline replay under actual TCP packet loss:
  isolated loopback `netem delay 50ms 15ms loss 0.2%`, applied to all four
  client/relay transits in a peer round trip.
- One Linux desktop plus three Chromium/WASM WebGL clients: independent controls,
  visible scenes, room menus, and matching confirmed checksums. All browser game
  tabs stayed hidden for 65 seconds while the desktop was unfocused. Browser
  clients advanced 1949–1950 ticks with zero prediction stalls in that interval;
  sampled peer RTT was 220–271 ms at the end.
- A mixed room with Linux desktop, Chromium/WebGL and Android API 35 x86_64
  emulator clients agrees through Android touch movement and the same 65-second
  hidden-browser/unfocused-desktop interval (1918–1926 ticks, zero stalls in that
  interval). Suspending Android cleanly disconnects it; desktop and browser
  continue with matching checksums. Android used OpenGL ES through the emulator's
  llvmpipe backend and ADB TCP forwarding; the relay still injected the same
  100 ms ±40 ms delay and 2% message loss.
- Native, WASM, Android x86_64 and Android arm64 release builds compile and both
  Android APKs package successfully. Physical Android hardware is not tested.

WebGL is the verified browser renderer on this machine. WebGPU renders a black
scene in both the co-op check and the existing single-player navigation check;
its simulation still advances. This has not been established as a pre-existing
issue. WebGPU, other browsers and mobile browser background throttling need
separate verification. An OS may freeze a background process entirely; such a
participant eventually disconnects, and the remaining clients continue.
