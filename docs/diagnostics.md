# Diagnostic reports

## If the game closes unexpectedly

On desktop, look for a **Tenchu Native — crash report** window. It shows the
path to a `tenchu-crash-…json.gz` file. Please send the file to the developer
with the steps you took, which game and mission you were playing and what you
saw. **Nothing is sent automatically.** Review the contents first. Custom
names, controller test notes, error messages and stack frames may include
personal information. You can delete the file after sharing it.

Open the gzip file with an archive utility to read the JSON, or use the same
command as for F1 reports. No disc is necessary.

```sh
tenchu-native inspect-report path/to/tenchu-crash-1234567890000-1234.json.gz
```

Desktop reports are stored in the game's data directory by default.

| System | Folder |
| --- | --- |
| Windows | `%APPDATA%\tenchu-native\crash-reports` |
| Linux | `$XDG_DATA_HOME/tenchu-native/crash-reports` or `~/.local/share/tenchu-native/crash-reports` |
| macOS | `~/Library/Application Support/tenchu-native/crash-reports` |

Existing installations may use `tenchu-shinobi-gaisen-pc` in place of
`tenchu-native`. Set `TENCHU_CRASH_DIR` to choose another folder or
`TENCHU_CRASH_REPORTS=0` to disable automatic desktop recording and the helper.

The desktop game starts a second copy of its own executable that waits on a
file lock held by this game session. A clean exit removes the temporary
snapshot. If the game dies, the operating system releases the lock and the
helper assembles the report. If both processes stop, the next launch checks
for unfinished reports. A forced quit can also trigger recovery.

- A Rust panic records its message, location, thread and a best-effort
  backtrace before unwinding. If the game loop returns an error or unwinds
  with game state available, the game also tries the full F1 export.
  For returned errors the stack shows where the error reached the game loop.
- During play, the game samples a smaller snapshot every five seconds and
  after scene changes, at least 200 ms apart. On native builds a background
  thread serializes, compresses and replaces the snapshot. If the writer is
  busy, the game skips the sample. An abrupt exit can leave only this older
  snapshot, or just startup information if the first frame never ran. An
  operating system kill or native fault may leave no Rust stack.
- On [Android](android.md) return to the launcher to save a copy. The startup
  report may also have a native trace. In a browser, a Rust panic offers a
  download from the last in-memory sample. Closing the tab or losing the
  browser process loses that sample.

## Manual reports

When a bug happens, open **F1 → General → Save diagnostic report…**. Desktop
builds ask where to save; browsers download a `.json` file. Attach that file to
the bug report with a short description of what happened and what you expected.
For performance problems, enable **Performance charts** before reproducing the
issue to include GPU timestamps when the adapter supports them.

The report includes:

- Version, source revision (including local tracked changes), build target and
  compiler; OS/browser, GPU, driver, renderer, resolution and presentation mode.
- Current settings and controller/keyboard bindings, effective renderer settings,
  gameplay/debug overrides, model selection and loaded artwork counts/errors.
- Controller backend and up to eight attempts from this process, selected/active
  device, vendor/product IDs, mapping GUID/string, wired/battery status, live
  normalized buttons/sticks/triggers, observed presses/releases and axis ranges,
  focus/poll counts and gaps, initialization errors, bounded backend warnings,
  test notes, driver-reported vibration support and the last effect-start error. These are capabilities reported by the input backend,
  not confirmation that the physical motors work.
- Mission, character, difficulty, layout, randomizer seed/configuration if active,
  RNG, actors, AI/alert/radar, inventory, active items, camera and mission counters.
- Up to 600 recent gameplay inputs and their preceding player/alert state, plus
  the performance chart's most recent 300 frames. Retries clear input history.

It is UTF-8 JSON with `format: "tenchu-diagnostic-report"` and `schema_version: 1`.
Positions use the original game's integer coordinates; durations have explicit
units. IDs are game indices, never process pointers. Windows, Linux, macOS and
browser reports use the same structure. A report can be opened in a text editor
or inspected **without a disc** on any native platform:

```sh
tenchu-native inspect-report tenchu-report-0.3.2-m3-tick1234.json
```

The command validates the format and prints a short summary; the JSON retains
all settings and actor details. Unknown future schema versions are rejected
explicitly rather than interpreted as the current format.

This is diagnostic context, not a complete savestate or replay. It includes no
disc assets, textures, raw process memory, campaign save, username/hostname query,
or environment dump. Model directory values and known personal path roots in
errors are redacted. Review custom names and error text before sharing. Saving
does not upload anything, modify settings, or change the simulation.

For controller problems, use [the controller comparison checklist](controllers.md).
The Controls input-test panel can save the same report. Each backend attempt
retains up to 96 input/selection/focus events, plus cumulative activity; keyboard
entries contain only bound action masks, not text. Steam/mapping environment
flags record presence only; they do not prove the overlay or Steam Input is active.
No controller serial number, device path, Steam account ID or full environment
is queried. Input test notes are included verbatim: avoid personal information.

See [gameplay validation](validation.md) for the current emulator comparisons and
the separate audit of optional enemy simulation settings.
