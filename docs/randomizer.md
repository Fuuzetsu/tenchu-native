# Randomizer

Open **Randomizer** from the title / quick-launch screen, **F1 → General**, or
press **F7**. Choose a seed phrase and rules, inspect **Preview**, then start.
This is an opt-in mode; normal play is unchanged.

- **Setup:** Balanced, Wild, Boss patrols and Scavenger starting points; language,
  difficulty, layout, guard detection and always-active enemies.
- **Player:** Rikimaru/Ayame or any disc model, maximum HP, native model movesets,
  player movement overrides and idle-taunt suppression.
- **Enemies:** independent rolls or one type per mission, HP range, facing,
  optional civilian replacement. Models, motions, weapons, textures and voices
  come from the full disc, including bosses and animals. In T1, called
  reinforcements follow the same enemy pool and HP rules.
- **Stages:** a chosen mission, random missions, or a shuffled tour without repeats.
  Training can be included too.
- **Items:** number of item types, quantities, unlimited supplies, a guaranteed
  grapple, armour and randomized ordinary ground pickups.

The Player and Enemies tabs have separate class selections and searchable model
blacklists. Uncheck entries to exclude them. Stages and items have their own
blacklists. Searching only filters the list; it never changes eligibility.
Empty pools and contradictory rules produce an explanation before launch.

## Kurenai on the Japanese PS2 disc

With Kurenai open, press **F7** or choose **F1 → General → Randomizer**.
Pick a seed and rules, then check **Preview**. Starting a roll suspends your
current game, including local co-op and rewind. Each attempt starts an
**All Missions** episode with a fresh in-memory save and the current
player count. For two players, choose a co-op setup in F6 before starting
a roll. The normal campaign and its inventory stay on hold.

- Choose one of the 18 episode variants across the 12 missions, draw a
  random one, or shuffle all allowed variants into a tour. A tour visits each
  allowed variant once before reshuffling. Choose a difficulty and one of the
  three authored layouts, or let the seed choose each.
- Choose Ayame or Rin, or draw from the enabled heroes. Use the costume
  checkboxes to narrow the pool or fix one outfit. Rin has two choices and
  Ayame has four. Maximum HP can stay original or roll from 1 to 999.
- Ordinary patrols can keep their native profiles, roll independently or
  share one profile. Only guards already present in the selected layout and
  difficulty supply replacements. An empty local pool keeps the original
  profiles. HP scaling and initial facing apply independently to eligible
  guards. Bosses, civilians, animals, grouped actors, special patrol scripts,
  reinforcements and carriers of loot keep their roles. Routes and positions
  stay in place.
- The grappling hook stays equipped. Up to five other hero-compatible
  supplies can roll with 1–25 uses each. Turning off starting equipment
  leaves the hook. Pickup rolls change loose healing potions, bombs,
  flash bombs and smoke bombs. Bundles, progression items and unique gear
  stay in place.

Use **F7** to retry, move to **Next roll**, or choose **End randomizer**
to resume the suspended game. Leaving gameplay brings the editor back.
Closing it at that point also resumes the suspended game. End the run
before switching campaigns. Kurenai seeds use only the Kurenai disc.

In co-op the lead follows the solo roll and the other player takes the
second hero. Both use the same health roll. Each gets a bag from the
same item order, skipping supplies their hero cannot use. The partner
uses an allowed outfit, or the original outfit if all their outfits
were excluded. Expand **Co-op partner** in **Preview** to see the outfit
and supplies. Use the same player count when resuming a practice state.

To play over the network, start the roll first, then host through
**F1 → General → Network multiplayer**. Use **Next roll together** in the
room. Leaving the room restores your offline roll. See
[randomized co-op](network-multiplayer.md#randomized-co-op).

**Share seed** exports the version-one `tenchu-kurenai-jp-randomizer`
document with its roll number. Setup and the latest run are kept in
`kurenai-randomizer.json`. Set `TENCHU_KURENAI_RANDOMIZER` to use a
different path. The five practice state slots are separate files beside
this JSON. Start the matching seed, rules and roll before loading a
practice state or rewind recording. The seed determines the starting setup.
As in regular play, timing and player actions affect subsequent game RNG.

## Choose games for each pool

Open **F6** and connect the discs on each device. Start in Gaisen (T1) or
Japanese Tenchu 2 (T2). This game runs the simulation. Open **F7** and choose
games separately on **Stages**, **Enemies** and **Items**. A number beside
each game shows how many entries it supplies before exclusions.

For example, to play a tour of T2 and T3 maps with guards from all three
games and T1 equipment, choose **Shuffled tour (no repeats)**, check **T2**
and **T3** on Stages and clear **T1**. On Enemies, select independent rolls,
check all three games and leave Guards enabled. On Items, leave only **T1**
checked. Check the preview, then start. **Reset sources** restores just the
current tab's original game choices. Existing seed documents keep their
original pools. Exclusions still apply within each selected pool.

| Pool | What changes |
| --- | --- |
| Stages | T1 can import T2 Japanese or European areas. Native T2 can import T1 missions. Both can use maps from the active T3 disc, Return from Darkness or Wrath of Heaven. T2 areas in T1 and T3 maps in either game are free-play sandboxes. Use **Next roll** to leave them. |
| Enemies | Select which games supply replacement bodies. T1 and T2 use the existing actor importers. T3 humanoid guards use disc models with compatible guard behavior and animations in the host game. Original enemies and protected story slots keep their existing rules. |
| Items | Each game contributes the actions its inventory shares with the host. For example, T2 items in T1 allow sleeping gas and exclude the ninja dog. Shared items appear once. The host supplies the visuals, effects, controls and limits. Items unique to one game require that host. The same filter covers randomized ordinary pickups. |

Native T2 uses Gaisen as the bridge for T3 imports. Connect both discs for
those combinations. Browser play has no secondary disc imports. The dedicated
RFD campaign uses its own missions. Its **Enemy games** choices add compatible
T1/T2 humanoid bodies from connected discs to ordinary RFD patrols. RFD still
supplies their AI, attacks, weapons, routes and loot; bosses, scripted actors,
civilians and animals keep their roles. Native guard replacements use profiles
already present in that layout and difficulty. Original graphics keeps the
seed's enemy selection. RFD can also filter items by game. For mixed maps, open
F7 in T1 or native T2.

To play a roll with friends, [host a co-op room from an active run](network-multiplayer.md#randomized-co-op).

## Sharing and retrying

**Share seed → Export setup / copy** produces a JSON document containing the seed,
all rules and exclusions, the algorithm version and the zero-based roll index.
Paste it into the same tab and click **Import**, or use the native file buttons.
The text box also works when browser clipboard access is unavailable. During a
run, **Copy current run** exports the active rules, even if the editor has changed.
The short fingerprint identifies the complete seed/rules combination.

Retrying recreates the same start, including enemies, equipment and mission RNG.
Changing one randomization category does not reshuffle the others. Completing a
mission advances to the next roll; **F7** also offers retry, next and end controls.
The latest run is remembered in a separate `randomizer.json`; **Resume mission
from start** recreates that roll after restarting the game. This is not a mid-mission
save state. Normal campaign progress, records, stock and saved games are untouched.
For isolated experiments, `TENCHU_RANDOMIZER` overrides this file's native path.

While playing native T2 JP or T1 stages with T2 rules, **F1 → General →
Randomizer** and **F7** open the native editor. It has all three story campaigns
and adds T1 stages and models when that disc is connected. Native missions keep
their authored story hero and area order; the selected player body and moveset
are independent. The dialogue-language and layout choices apply to imported T1
stages. Starting NPC replacements keep their authored slots, patrols and mission
roles. T2 reinforcement calls retain the caller's selected body and native rules.
Ground-pickup rolls cover starting loose pickups on imported stages; native item
drops and corpse loot retain their source rules.

Native seeds use the version-one `tenchu2-jp-randomizer` format, distinct from
T1's `tenchu-randomizer`. Their setup/current run is stored in
`tenchu2-randomizer.json` (`TENCHU_T2_RANDOMIZER` overrides the path). T2 uses its
own item numbering, including resurrection leaves; its unused slot is excluded.
Spent supplies and rolled health up to 999 persist across areas, including when
the grapple is excluded. Savestates and rewind retain the roll and continuation.
Start a native randomized run before loading a randomized state. End the run
before loading a normal campaign state. **End randomizer** returns to the normal
session that was active when the run began.

Story actors and mission objectives are protected by default. Disabling that
protection is experimental and can prevent completion. Positions and patrol
routes stay authored; large bodies can have trouble in small spaces. Resource-only
models without authored AI, such as the crow, borrow animal behavior. Player
swaps keep a protagonist's story identity and retain fallback actions for moves
the selected model lacks. Strange body/animation combinations are intentional.

Graphics remain independently configurable. Randomized player bodies take
precedence over the normal model-swapper selection until the run ends; that
selection is kept. Ordinary input-tape recording is disabled during randomized
runs because its format does not describe these changes. Share the game version
alongside the seed document when comparing gameplay, since future logic fixes can
change input replays. Unsupported seed-format versions are rejected.

The browser seed-sharing check runs against a prepared, served build:
`TENCHU_WEB_URL=http://127.0.0.1:8000 TENCHU_HEADLESS=1 ./dev.sh node tools/test-web-randomizer.mjs`.
It uses an isolated browser profile and checks clipboard import/export, invalid
imports, language loading, resume and campaign save isolation.
