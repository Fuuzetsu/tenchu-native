# Releasing

The workflow builds Linux x86-64, Linux ARM64, Windows x86-64, WASM, Android
ARM64, PlayStation Vita, PlayStation 2, PlayStation 4 and PlayStation 5. Releases contain four desktop
and browser archives, `tenchu-android-arm64.apk`, `tenchu-vita.vpk`,
`tenchu-ps2.zip`, `tenchu-ps4.zip`, `tenchu-ps5.zip`, a dependency-source archive
and `SHA256SUMS`. Each package has `build-info.json` (under `assets/` in
the APK and VPK) identifying its version, commit and Nixpkgs
revision; native `tenchu-native --version` also identifies its build.

The canonical repository is `Fuuzetsu/tenchu-native`. Keep the former
`Fuuzetsu/tenchu-shinobi-gaisen-pc` name unused so GitHub's redirects survive.
Do not rename files on published releases or retag them for a branding change.

## Development downloads

Keep `master` as the repository's default branch. Pushes to `master` build and
test all targets. Successful builds update the `head` tag and **HEAD (development)**
prerelease. HEAD does not replace the latest stable release. Other branches and
pull requests only produce temporary Actions artifacts.

All Nix build jobs use [Hestia](https://github.com/Mic92/hestia) with GitHub Actions
storage. It reuses store paths across builds, groups uploads and skips paths
already available from cache.nixos.org. No additional account or cache secret is
required. GitHub's branch/PR cache isolation applies. The first run populates the
cache; misses build normally, and changed derivations still need rebuilding.
This cache is for CI only. Both the action and its downloaded binary are pinned.

The pinned Crane build separates Rust dependencies from the final game.
The Linux jobs run the same `checks.<system>.tests` as `nix flake check`
before packaging. To fit the desktop test harness on hosted runners, the
`ci` profile keeps release arithmetic, disables link-time optimization
and compiles `tenchu-pc` without optimization. The final test build uses
one Cargo job. The shipped binaries still use the optimized release profile.
The game, tests, Clippy, Windows, browser and portable core each cache
their own dependencies.
The Android shell runs Cargo through the Android build script. The pinned
NDK also builds the standalone FFmpeg decoder in `packaging/taizen-media.nix`.
Check for `lib/arm64-v8a/libtenchu_media.so` and the FFmpeg source archive,
recipe and notices in `assets/licenses/ffmpeg/` in the signed APK.

The **Nix cache cleanup** workflow removes unused cache data daily on `master`.
It can also be run manually; leave **dry-run** enabled to inspect its plan.
Only cleanup needs `actions: write`; build jobs use read access to detect evicted
entries. GitHub can evict cache data when it is old or exceeds the storage quota.

Publication is serialized, waits for all targets and the Windows smoke test,
and verifies checksums and build identities. A rerun for an old branch commit
cannot overwrite a newer HEAD. New pushes do not cancel an ongoing publication.
HEAD is temporarily a draft during replacement;
failed uploads leave a draft instead of a partially updated public download.
Rerun the failed job to finish it. Keep normal version tags protected against
updates/deletion; exclude `head` from that rule.

The HEAD release must stay mutable. If you want GitHub's release immutability
for versioned releases, let this workflow create HEAD **before** enabling it;
GitHub applies that setting to future releases. The publisher refuses to replace
an immutable HEAD or overwrite any published versioned release, including prereleases.
See [GitHub's release immutability documentation](https://docs.github.com/en/code-security/how-tos/secure-your-supply-chain/establish-provenance-and-integrity/prevent-release-changes).

## PlayStation Vita

The x86-64 Linux job builds `nix build .#vita` with the pinned VitaSDK and
cross-compiles the Rust standard library from the flake's Rust sources.
Keep title ID `TNCH00001` for in-place updates. The SFO displays major and
minor, while the launcher and build metadata carry the full release version.
The publisher checks the executable, SFO, LiveArea resources and bundled
pthread source. When changing SDK versions, update the matching sources
and license files using the SDK's `version_info.txt`.

For [disc-backed tests and installation](vita.md), keep the track outside
Git. Test the packaged application with a missing track and a valid track,
check equipment, a mission, pause and save reload. Report emulator and
hardware coverage separately.

## PlayStation 2

The x86-64 Linux job runs `nix build .#ps2`. The publisher checks the
ZIP file list, R5900 ELF header, entry point and load ranges. Keep the
player's BIN, saves, firmware and comparison recordings outside the ZIP.
Rebuild the same commit with `nix build .#ps2 --rebuild` to check reproducibility.

Follow the [PS2 guide](ps2.md) to boot the unpacked ELF. Test missing
track recovery, equipment, a mission, pause and save reload. Compare
existing Gaisen retail captures when changing the target, engine or
timing. Record game ticks and presentation rate separately. Identify the
emulator and storage backend used and report physical USB tests separately.

## PlayStation 4

On x86-64 Linux, run `nix build .#ps4` and `nix build .#ps4 --rebuild`.
Keep title ID `TNCH00004` and the PKG content ID stable. The build
compares the packaged and unpacked executable. The publisher checks
the ZIP file list, PKG content ID, SFO and x86-64 SELF header.

Follow the [PS4 guide](ps4.md) to boot the unpacked build in shadPS4.
Check missing-track retry, equipment, play, pause, audio and a cold
save reload. Use the retail recordings for gameplay changes. Report
physical PS4 tests and PS5 compatibility separately from emulator tests.

## PlayStation 5

On x86-64 Linux, `nix build .#ps5` links a PS5 RetroArch shared core,
runs the pinned frontend ABI checker and loads it with the upstream
loader built for the host. The probe checks video, audio, save RAM and
teardown with invalid content. The publisher checks the archive file
list, core format and file association. Keep game data, captures, save
RAM and the frontend out of the package.

Rebuild with `nix build .#ps5 --rebuild`. Follow the [PS5 guide](ps5.md)
to test a real disc, equipment, launch, pause, sound and save reload.
Use the existing Gaisen retail comparisons for gameplay changes. Record
the host and frontend version and distinguish host tests from physical
console results.

## Android signing

The Android job uses the pinned `.#android` Nix shell and the same build script as
local builds. Tags and `master` use the repository secrets
`ANDROID_SIGNING_KEYSTORE` (base64 PKCS#12 keystore) and
`ANDROID_SIGNING_PASSWORD`. Pull requests build with a disposable development
key and never receive the release signing key. The published APK is not debuggable.
The public certificate hash in `android/signing-certificate.sha256` is verified
before upload; checksums and embedded build identity are verified with other targets.

Back up the signing key securely: losing it prevents in-place APK updates.
The signing certificate remains the same. The Tenchu Native rename changes
the package from `org.tenchu.port` to `org.tenchu.nativeport`, so it installs
as a separate app with separate private data. Subsequent updates within the
new package preserve its imported discs, artwork and saves.
Do not commit a keystore or password. Maintainer copies are outside tracked source
under `private/android/`; CI decodes the key only into its temporary directory and
removes that copy after signing. Rotate the password by updating both secrets;
changing the signing certificate requires an Android signing-key migration.

Android version codes encode the base Cargo version as
`major * 1,000,000 + minor * 1,000 + patch + 1`. HEAD/prereleases for the same
base version share that code and can replace one another; their visible version
name includes the commit. Version tags use the plain release version. This is
APK distribution, not a Google Play publishing workflow.

## Versioned releases

Keep user-facing changes under `Unreleased` in `CHANGELOG.md` as work lands.
Commit your work on `master`, finish the relevant gameplay checks, then run:

```sh
./release.sh 0.3.3
```

Use the next intended version. Nix supplies the release tools, including Cargo,
Python and `gh`. Git must be able to push to `origin`; authenticate with GitHub
once using `./dev.sh gh auth login` if needed.

The command promotes the Unreleased notes to a section dated in UTC, updates the
Cargo version and lockfile, runs `nix flake check` and evaluates all supported systems.
It then commits the preparation, creates an annotated tag and pushes `master`
and the tag together. GitHub builds Linux x86-64/ARM64, Windows, WASM, the signed Android APK,
the Vita VPK, PS2, PS4 and PS5 ZIPs and the dependency-source archive and performs the portable startup checks. The script
waits for both the tagged and HEAD workflows, downloads the release, and verifies
its checksums, GitHub digests, build identities and library/source inventories.
It checks each referenced HD pack is already published with the expected hash;
unchanged artwork is reused, not uploaded again.

Leave this one command running through publication and download verification;
there is no need to watch separate Actions runs. It monitors the tagged and HEAD
workflows together and prints job status only when it changes. A failure in
either workflow is reported immediately, with the job names and run link.
`private/releases/vVERSION/status.json` records the current phase and both builds,
then a final `succeeded`, `failed` or `interrupted` result (`prepared` when using
`--prepare-only`). The successful download-verification receipt remains
`verified.json` alongside it. These local records stay outside Git.

To prepare and review locally before publishing:

```sh
./release.sh 0.3.3 --prepare-only
# Review the commit and play-test, then publish:
./release.sh 0.3.3
```

Preparation requires a clean checkout and performs network preflight checks,
but `--prepare-only` neither tags nor pushes. Failed local checks restore the
version/changelog/lockfile edits. After an interruption or hosted failure, rerun
the same command: it keeps the existing commit/tag and retries failed workflow
jobs. Conflicting tags are never moved. Downloads use temporary storage and are
removed after verification; the small verification report remains in
`private/releases/vVERSION/verified.json`.

Tags must be `vMAJOR.MINOR.PATCH`, optionally `-alpha.N`, `-beta.N` or `-rc.N`.
The version must match Cargo and have dated, nonempty changelog notes. Prerelease
tags produce GitHub prereleases. Stable tags use GitHub's version/date ordering
for Latest. Builds upload to a draft and publish only after every asset arrives.
Failed draft releases can be retried; fixes to a published version need a new tag.
Do not move a published tag or silently replace its binaries.

No retail disc is required by the script or hosted CI. They check native unit
tests, Clippy, formatting, WASM builds, workflow/scripts,
Linux startup/library loading without `/nix`, and Windows executable startup.
They cannot validate gameplay/GPU drivers without a disc and suitable hardware;
perform a brief disc-backed gameplay check for the changes before publication.

## Artwork releases

Shinobi Taizen uses `artwork/taizen/`, `taizen-artwork-vN` and
`tenchu-taizen-hd.tar.zst` from v0.94.0. Use `export-taizen-artwork` to review
the private catalog. Set `TENCHU_TAIZEN_DISC` to the Japanese PSP disc and
`TENCHU_TAIZEN_ASSET_PACK` to the unpacked directory, then repeat with the
packaged archive. Set `TENCHU_ASSASSINS_DISC` to check all five European
languages as well. Save comparison frames outside Git with `TAIZEN_VISUALS`.
For material changes, review mixed texture pages against the disc export.
In Mission 16, check the striped and plain plaster walls on ST14 pages
784 and 827 against a copy of the recipes with the grain steps removed.
Verify that the plaster stays smooth while the timber keeps its grain.

```sh
./dev.sh cargo test --release -p tenchu-pc --lib -- --ignored --test-threads=1 \
  taizen_pack_covers_disc_catalog mission_tools_render_and_branch_from_rewind \
  hardware_frames_match_the_portable_rasterizer
```

Tenchu Kurenai uses `artwork/kurenai/`, `kurenai-artwork-vN` and
`tenchu-kurenai-hd.tar.zst`. Its recipe-based pack requires v0.86.0 or newer.
Run the catalog check with `TENCHU_KURENAI_CATALOG` pointing to the private
`export-kurenai-artwork` output and `TENCHU_KURENAI_ASSET_PACK` pointing to
the reviewed pack. Repeat with the packaged archive:

```sh
./dev.sh cargo test -p tenchu-pc --lib kurenai_pack_covers_disc_catalog -- --ignored
```

Use `TENCHU_KURENAI_DISC` for the Kurenai disc artwork tests, including both
cameras, and compare fixed `render-kurenai` views with pack on/off and F8.
Keep references and comparison screenshots outside Git. The demo/benchmark
viewer uses the active local pack and reports its replacement count. Publish
the artwork independently with Latest disabled before a game release links it.

Host the HD pack in this same repository's GitHub Releases, independently of
code releases. The compatible tag, archive name, size and checksum are recorded
in `artwork/release.json`; game release notes link that tag. `artwork-v1` does
not match the `v*` workflow trigger and does not become a game release. Keep
`master` as the default branch.

The separate Tenchu 2 pack uses `artwork/tenchu2/` for its metadata,
`tenchu2-artwork-vN` release tags and `tenchu2-hd.tar.zst` archives. Pass that
archive name as the packaging script's optional third argument. Publish and
verify each pack independently.

Return from Darkness uses `artwork/rfd/`, `rfd-artwork-vN` and
`tenchu-rfd-hd.tar.zst`. Check the material sheets, painting grids
and texture assignments. On a machine with the Xbox disc and a GPU, run the
following tests with `TENCHU_RFD_DISC` set. Repeat with `TENCHU_RFD_ASSET_PACK`
pointing to the unpacked folder. Set `TENCHU_RFD_FRAMES` to a private
directory to compare the generated frames. The browser cannot run RFD.

```sh
TENCHU_RFD_ASSET_PACK=/path/to/tenchu-rfd-hd.tar.zst \
  ./dev.sh cargo test -p tenchu-pc --lib rfd_hd_ -- --ignored --test-threads=1
```

For a full RFD pack, compare every assignment with the private reference
export as well. Use the same disc that supplied the artwork IDs.

```sh
TENCHU_RFD_CATALOG=/path/to/export-rfd-artwork-directory \
TENCHU_RFD_ASSET_PACK=/path/to/tenchu-rfd-hd.tar.zst \
  ./dev.sh cargo test --release -p tenchu-pc --lib rfd_pack_covers_disc_catalog -- --ignored
```

1. Keep the editable pack outside tracked source. Update the reviewed
   `artwork/pack.json` and `artwork/provenance.json` when its inputs change.
   Original disc exports and precomposited source pixels stay out of the pack.
2. Package the reviewed directory using pinned tools:

   ```sh
   ./dev.sh bash tools/package-artwork.sh /path/to/reviewed-pack /path/to/new-output
   ```

   This checks all referenced inputs and hashes, writes a deterministic
   `tenchu-hd.tar.zst` with `pack.json` at its root, and produces `SHA256SUMS`.
   Use ordinary files/directories, no symlinks; extraction accepts at most
   8,192 entries, 512 MiB total, 64 MiB per file and a 4 MiB manifest.
3. Record the resulting checksum/size and the new `artwork-vN` tag in
   `artwork/release.json`. Verify packed and unpacked loading and browser export.
   Commit metadata, instructions and provenance, never the archive or PNG/OBJ blobs.
4. After the public repository exists, create a draft release at that commit,
   titled **HD artwork vN**, tag `artwork-vN`. Upload the tarball and checksum,
   explain compatibility and the disc requirement, then publish with **Set as
   latest release** disabled. Publish this before game releases that link it.
   Do not replace published artwork: make `artwork-v2` for changed contents.

The game extracts the archive with pure Rust into a content-addressed user cache,
without external tools. Unpacked folders remain editable. Browser preparation
copies the same referenced files into menu/background prefetch groups; generated
recipes execute from local disc textures in WASM. Native and browser binaries
build independently of the artwork download. There is no automatic network
fetch during gameplay.

## Public history

The full audit through the separation commit (270 reachable commits,
4,545 unique blobs) found 1,710 unique PNG blobs, all introduced under `assets/hd/`
in the recent HD import, plus the two documented OFL font binaries. It found no
disc/retail executables, BIOS, RAM captures, screenshots or recording files,
and no matches for the checked credential patterns.

Before publication, `assets/hd/` was removed from this repository's entire
history using `git filter-repo`. The cleanup retained all 272 existing commits
and left the current source tree unchanged. A fresh history audit found only
the two documented OFL font binaries, no HD PNG/OBJ inputs, no suspect resource
paths and no matches for the checked credential patterns. Git's integrity check
passed with no unreachable objects; the old asset blobs were pruned.

Continue development and publish from a current checkout of `master`. The temporary
`private/public-repository` checkout was removed; there is only one repository
to maintain. The editable HD pack and its release tarball remain outside Git.
Rebuild release artifacts from the rewritten history because commit IDs changed.
Do not merge or push any older, unfiltered history back into this repository.

## Publication review (2026-10-28)

- **MIT license for original project code/resources.** [COPYING.md](../COPYING.md)
  distinguishes the project's license from third-party notices. The
  reverse-engineering provenance in [SOURCES.md](../SOURCES.md) does
  not grant rights to the original game or claim clean-room development.
- **v0.1.0 and artwork-v1 are published.** Both initial hosted game workflows
  completed successfully; Linux x86-64/ARM64, Windows, WASM, source downloads
  and checksums are public. `master` is the hosted default branch in
  `Fuuzetsu/tenchu-native`. The v0.2.0 release reuses `artwork-v1` and
  adds input remapping, vibration controls, remembered discs and smaller sources.
- **Keep private:** disc images, extracted browser `data/`, BIOS, RAM/trace
  captures and recordings/reference screenshots.
  Full-history findings and the completed history cleanup are above.
  Generated composites and original reference assets remain ignored. A
  filename/content scan is not a legal certification of the code.
- **Publish with the binaries:** changelog, concise run instructions, checksums,
  build identity, font/Rust/native-library notices and corresponding dependency
  sources. The Linux bundle contains copyleft libraries; preserve the source
  archive alongside redistribution. It includes their upstream sources, applied
  patches, relevant pinned Nixpkgs recipes and this port's packaging code.
  `bundled-libraries.json` maps the shipped libraries to `source-packages.json`;
  publication checks that every required source and recipe is present and that
  no source component is unrelated to the Linux bundles. Windows/browser
  downloads retain notices but do not need this Linux source archive.
- **HD artwork is a separate download.** The pack contains 1,418 direct generated PNG
  replacements and 301 disc-backed recipes (1,719 texture identities), generated
  technical layers and two authored weapon meshes: 142.7 MiB of referenced inputs.
  Native packages discover the pack automatically; browser preparation exports its
  recipe dependencies for prefetch. Mixed RGB, sampled colours, cutouts, snow
  coverage and interface blend masks are reconstructed from the user's disc in
  Rust. No Python interpreter or online generator is used by the game.
  All 301 recipes match the accepted artwork byte for byte. Actual disc-backed
  loading also matches the previous pack for both characters in training/all ten
  missions and all four menu languages. `packaging/check-artwork.py` checks the
  manifest/provenance metadata in CI and every input hash when packaging.
  [Artwork provenance](../artwork/README.md) explicitly records use of original
  references; reconstruction removes embedded source pixels, not the underlying
  original character/environment designs. The MIT grant covers original
  contributions and is not a legal clearance for Tenchu's intellectual property.
- **Platform limits:** local Linux gameplay and browser tests exist; Windows has
  Wine coverage and CI startup checks. Physical Windows/ARM GPU gameplay and a
  real Apple Silicon build/runtime still need testing. No macOS binary is offered.
  Windows downloads are unsigned; there is no installer or automatic updater.
- **External dependency**. The portable downloads include a pipe-only FFmpeg
  player for PSP streams. Gaisen has a built-in movie decoder. Video export and
  browser preparation still need FFmpeg installed (or `TENCHU_FFMPEG` set); Nix
  supplies it for source builds. Browser preparation also needs the native tool
  and user's disc.
- **Game scope:** the `TRIAL.EXE` challenges and mission editor are included from
  v0.8.0. The supported retail disc is SLPS-019.01 only. Unknown
  action/asset variants still produce diagnostics instead of silently guessing;
  campaign/replay validation does not prove every possible gameplay path.
- **Dependency review:** `cargo audit` against the current RustSec database found
  no known vulnerabilities. It reported unmaintained `paste 1.0.15` and
  `ttf-parser 0.25.1` transitively. Track upstream replacements; this does not
  justify an untested renderer/font upgrade immediately before release. This is
  a Rust dependency scan, not an audit of every bundled native library or driver.

The ordinary game remains independent of sibling research repositories; optional
retail/oracle tests need private fixtures and are explicitly ignored by normal CI.
Hosted checks must pass before the workflow publishes the versioned download.

Local preparation checks passed: 137 ordinary workspace tests, native/WASM
Clippy, formatting, all-system Nix evaluation, actionlint/shellcheck and ten
release-policy tests. Linux x86-64, Windows x86-64, WASM and dependency-source
archives built and passed checksum/build-identity checks. Linux starts and loads
its dynamic libraries with `/nix` hidden; the extracted bundle rendered Mission 1
on NVIDIA Vulkan. Windows `--version` passed under Wine/X11 (Wine's Wayland
initialisation failed independently of the game). The browser archive serves its
module with the proper WASM MIME type and isolation headers. These are local
packaging checks. The later v0.1.0 hosted workflows passed too; neither result
validates physical Windows/ARM/macOS GPU gameplay.

HD-distribution verification passed: 143 ordinary workspace tests, focused
archive safety tests on Linux and Windows/Wine, native/Windows/WASM strict Clippy,
formatting, all-system Nix evaluation and release-policy checks. Both platforms
load the archive with pixel-identical results for both characters in training,
all ten missions and all four menu languages. Release-mode native scene/menu
loads take about 60–200 ms with a warm filesystem cache on the test desktop;
this is asset-load work, not a per-frame cost.

Updated archives have verified checksums/build identity, complete notices and
no HD PNG/OBJ inputs: Linux x86-64 26.6 MiB, Windows x86-64 17.7 MiB, WASM 6.5 MiB.
The separate artwork download is 141.8 MiB. The v0.1.0 dependency-source archive
was 817.8 MiB; the follow-up on `master` reduces it to about 149.3 MiB by keeping
only copyleft libraries shipped with Linux. Shared upstream inputs are deduplicated,
and patches for both x86-64 and ARM are included. Rust compiler/Cargo sources,
permissive-library sources and unrelated Nixpkgs packages are omitted; all
required license notices remain. The source inventory matches the actual x86-64
bundle, and its launcher starts with `/nix` hidden. Formatting, strict native
Clippy, all-system Nix evaluation and 12 release-policy tests pass. The final
two-architecture inventory check also runs before hosted publication.
Linux library loading passes with `/nix` hidden. Windows/Wine automatically finds
the neighbouring archive and exports all 1,722 inputs with matching hashes.
The browser shows its menu before mission artwork finishes downloading, loads
all ten missions offline, and preserves paused state and image restoration
across artwork toggles, with no reported WebGL2/page errors. These checks do
not replace physical Windows/ARM GPU or Mac testing.
