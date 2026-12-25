# Sound packs

Open **F1 → General → Custom audio… → Recent sounds / packs**. Trigger a sound in
the game, reopen the panel, select it and audition **Play original**. Add your
files, label the sound and save its settings. **Export pack…** creates a ZIP with
only the effective library's supplied files, labels and choices. It never exports
original disc audio, recent previews, game assets or absolute local paths. The
older **Combat / music shortcuts** retain their separate local preferences.

For one track across Return from Darkness missions, use
[**Mission music**](rfd.md#mission-music). This local setting takes priority
over replacements for looping mission cues. Exported packs exclude it.

In Return from Darkness, **RFD combat / music** lists the blocked strike,
weapon clash and sustained clash recordings along with the 66 music cues.
These shortcuts use the same library and packs as recent sounds. Use **Play
original** to hear music from the running Xbox disc. You can cancel while
the track loads. A shorter replacement loops until the game stops the cue.
Effects and voices keep their original timing and position. **Restore
original sound** resumes the disc recording at the current point in play.

RFD effects and voices use `stream:` IDs. Music uses `rfd:music:00` through
`rfd:music:65` in game script order. Cues 01 and 63 share a recording and
can have different replacements. The IDs contain no audio.

The exported ZIP can be imported on desktop, Android and browser. On desktop it
can also be unpacked and selected with **Link pack directory…**. Changes to linked
files take effect with **Reload packs**. `TENCHU_SOUND_PACK=/path/to/pack` selects a
directory or ZIP at startup. Linked paths are local preferences; distribute the
directory contents or a ZIP with its manifest at the root.

## Directory format

```text
my-sound-pack/
  sound-pack.json
  audio/
    rain-a.ogg
    rain-b.wav
```

```json
{
  "version": 1,
  "name": "My sound pack",
  "sounds": {
    "generated:rain": {
      "label": "Rain on the courtyard",
      "enabled": true,
      "muted": false,
      "gain": 0.8,
      "selection": "random",
      "files": ["audio/rain-a.ogg", "audio/rain-b.wav"]
    }
  }
}
```

Use **Copy sound ID** for the key of any sound. Sample IDs start with `sample:`
and streamed recordings with `stream:`, followed by a 64-digit SHA-256 identifier.
They identify decoded source content; samples also include loop points, authored
pitch and envelope parameters. Bank numbers and runtime addresses are not part
of the identity. The same recording/tuning reused by multiple characters or
events shares a global override. Regional recordings or differently authored tones can
have different IDs. This lets original and imported versions of a sound share
one pack entry without relying on exhaustive hand-authored names.

T1 items, grappling, shuriken, weapon drawing and sheathing, stealth kills,
crouching rolls, feints and step-ups also appear as named action rows. **Actions only** filters the list. Select one of
these rows to replace that recording only in that action. The shared recording
remains available beside it and through **Edit shared recording**. Action IDs
use `action:<context>:sample:<hash>`; copy the ID from the panel instead of
inventing one. ZIPs and linked directories retain these entries without copying
any original audio. An action entry wins over the shared recording; without one,
the shared entry applies. **Restore original sound** or **Mute this sound** on an
action explicitly bypasses the shared replacement for that use. Older packs keep
their existing global behavior until an author adds action entries.

These labels describe emission sites; one action can have several recordings.
The T1 disguise/camouflage cast has no authored repeat at expiry in the source
item lifecycle. This option does not remove unrelated authored weapon or voice
cues. T2 emissions and unclassified T1 sounds retain shared-recording scope.

Generated sounds have stable IDs: `generated:rain`, `generated:wind`, and
`generated:thunder:simple`, `generated:thunder:rolling`, `generated:thunder:retro`
or `generated:thunder:natural`. Each appears in Recent sounds when activated.

Only `version`, `name` and `sounds` are required at the top level. Entry defaults
are an empty label, `enabled: true`, `muted: false`, `gain: 1.0`,
`selection: "random"` and no files. Supported selection modes are `random`
(no immediate repeat with multiple variants), `cycle` and `first`. Gain ranges
from 0 to 4. An enabled muted entry silences the source. A disabled entry restores
the source, including when a lower-priority pack or legacy shortcut replaces it.
An entry without files and without mute also selects the source.

The optional `names` array supplies display filenames in the same order as
`files`; omit it to use the filenames from the paths. Export preserves these
friendly names even though the archived files use content-derived paths. Labels,
source descriptions, IDs and filenames are searchable. Paths must be relative
within the pack; absolute paths, `..`, backslashes and symlinks escaping the pack
are rejected. Unknown manifest fields are rejected so typos do not silently drop
an intended setting.

## Playback and limits

Files may be WAV, Ogg/Vorbis, MP3 or FLAC, mono/stereo at 8–96 kHz. Each file is
limited to 32 MiB encoded and 64 MiB decoded. A library supports 4096 entries,
32 variants per entry and 16 installed packs. The combined active library is
limited to 128 MiB of supplied files and 256 MiB decoded; shared files count once.
Installed embedded packs and personal imports also obey these storage limits.
ZIPs are limited to 132 MiB, 8192 files, and a 1 MiB manifest.

Enable/disable or remove packs in **Installed packs**. Later enabled packs replace
earlier entries with the same ID; personal edits take priority over packs.
**Restore original sound** clears that personal entry's files and retains its
label with the replacement disabled. **Enable sound library** switches all
general overrides off temporarily; the older shortcuts remain independent.

Effects retain the original channel allocation, spatial levels and runtime pitch.
A replacement for a looping sample repeats while its original channel remains
active. Non-looping streamed cues retain the source duration, including movie
soundtracks and spoken dialogue. Short replacements repeat inside that interval;
longer replacements stop at its endpoint. Source seeks and interruptions still
apply. A movie's already mixed music/dialogue is one replaceable recording.

General preferences are stored in `sound-library.json`. They are separate from
game saves, graphics presets and gameplay RNG. Original previews remain in
memory only. Video export snapshots the current preferences and uses independent
audio variant state, leaving the live recent list and variant sequence alone.

New browser asset exports include the original identities of compressed music and
movie soundtracks, so native sound packs also match those browser recordings.
Older asset exports still work, but their transcoded recordings have separate
IDs; regenerate the browser assets to share those overrides with native builds.
Browser movies now send decoded audio through the same mixer as gameplay, with
video buffering/pause/seek synchronization. Browser storage quotas may be lower
than the library limits; an unsuccessful save leaves the previous selection intact.
