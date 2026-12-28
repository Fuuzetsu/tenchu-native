# December 28 bug intake

The intake was checked against v0.84.0 (`9cb7ebb1`). Only reproduced failures
were changed. These checks use owned discs and existing isolated fixtures;
they are not a new ordinary-play retail replay comparison.

| Report | Result |
| --- | --- |
| [#195 — castle floor starts](https://github.com/Fuuzetsu/tenchu-native/issues/195) | Fixed. Generic retail terrain incorrectly enabled the imported-stage void threshold. Both reported hero/stage pairs now survive a jump on all layouts, fresh and after a local co-op match. |
| [#196 — repeated solo-wave falls](https://github.com/Fuuzetsu/tenchu-native/issues/196) | Fixed by the same terrain correction. The failure reproduced in a fresh process. Custom-wave damage/retry, the five-round objective and all solo multiplayer maps pass. This does not establish a fix for the earlier online crash. |
| [#197 — online crash/connectivity](https://github.com/Fuuzetsu/tenchu-native/issues/197) | Open. The supplied diagnostic records startup and task removal, without the reported crash. The reporter's device, peer build, room configuration and network route are unavailable. Local relay checks cannot establish the internet/Android failure. |
| [#198 — immune custom Headless Giant](https://github.com/Fuuzetsu/tenchu-native/issues/198) | Fixed for ordinary melee in custom waves. Registered opponents bypass the story-only enchanted-weapon requirement. Native damage, defeat and wave completion pass; immunity remains without custom-wave ownership. Item/projectile resistance is unchanged. |
| [#199 — persistent orange patch near fire](https://github.com/Fuuzetsu/tenchu-native/issues/199) | Fixed on follow-up. Advancing normal display interpolation reproduces a large persistent patch at the first waterway. A source eye-glow batch sits at the native camera origin; substituting an interpolated camera brings it across the near plane. Retaining that batch's authored camera removes the patch, including with heat shimmer disabled. |
| [#200 — PS2 Mission 2 freeze](https://github.com/Fuuzetsu/tenchu-native/issues/200) | Open. No physical console or corresponding EE/IOP failure log is available. Existing emulator evidence does not identify the hardware failure. |
| [#201 — PS2 performance](https://github.com/Fuuzetsu/tenchu-native/issues/201) | Open. Physical device/storage timings are unavailable. The [existing measurement procedure](ps2.md#reporting-slowdowns) remains applicable; gameplay timing was not changed. |
| [#202 — Android Back](https://github.com/Fuuzetsu/tenchu-native/issues/202) | Open. The current emulator APK builds, but installation/disc staging on the available API 35 emulator was blocked by storage capacity. No API 33 reporter device is attached. The exact Back control and title state remain unidentified. |
| [#203 — dark standing lamp](https://github.com/Fuuzetsu/tenchu-native/issues/203) | Open. The screenshot was inspected, but its location/layout/settings and corresponding source illumination were not established. The optional light catalog alone does not prove this prop should be lit. |
| [#204 — missing story introductions](https://github.com/Fuuzetsu/tenchu-native/issues/204) | Fixed. The room loader issued skip inputs and returned after 150 gameplay ticks. It now begins at mission loading and plays the introduction through synchronized inputs, then places the partners. The original report did not identify a mission; the concrete playback check uses Rikimaru's first mission. |
| [#228 — SA/RNK HUD selection](https://github.com/Fuuzetsu/tenchu-native/issues/228) | Open, not reproduced with matching resource discs. Connected regional selections render distinct artwork across all 24 health/sharp-text combinations. Disconnected selections intentionally retain Gaisen artwork. The reporter's connected-disc state is unknown. |

The synchronized story check observes 4,354 opening-scene ticks on each of two
relay clients, then compares their gameplay states at frame 5,748. Both rounds,
return to lobby, disconnect and offline restoration pass. The separate roster
matrix covers all 32 campaign hero/stage starts with varying layouts and
difficulties. Focused checks retain leader-owned completion/failure, enemy
detection and extra-player combat. The isolated arena helper still skips scenes
when a fixture explicitly requests gameplay setup.

Verification logs, exploratory patches and screenshots are retained outside
Git in `private/bugs-20261228/`. Castle before/after captures identify their
build and settings in that directory's README. No GitHub browser/attachment
surface was available in this session.

The follow-up video supplied for "running in place" is byte-identical to
#196's original 13-second Android recording. It shows Five rounds / Nasu and
Tajima, a falling pose after retry, and another failure. Its SHA256 is
`c96e6795e8bc292774627eafc064d3dec1fb77e344e5b5a23a675110133a2ab9`.
The reported v0.83 → v0.84 regression matches the terrain change corrected in
`0bc3916f` / v0.84.1. A further fixture measures about 649 horizontal units of
movement before and after rematch on the proper floor. Separate probes cover
all 40 arena fighters, 2/3/9-player story starts and two relay clients with
latency, jitter, packet loss and asymmetric update rates. These checks do not
establish a fix for #197's preceding internet/Android crash.

Fire follow-up evidence lives in `private/rfd-fire-network-20261228/`.
At diagnostic tick 40, the saved-settings comparison drops from 54,452 to 155
orange pixels out of 307,200; Modern High drops from 18,588 to 192. Original
captures remain byte-identical. The initial probes missed this because they
did not populate display-pose history and looked for a whole-view flash.
