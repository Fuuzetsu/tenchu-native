# GGRS disconnect corrections

Source: GGRS 0.13.0 from crates.io, upstream commit
`d8e2cf1e16abe5c761ee6b01bab2888084c5e74c` at
https://github.com/gschup/ggrs. Original MIT and Apache-2.0 licenses are included.

The four-client co-op lifecycle fixture found a panic in `InputQueue::input`
when the first client left a room with 200 ms RTT, jitter and message loss.
The remaining peers can learn different last-input frames before agreeing on
the departing peer's disconnect boundary.

Local changes record the corrected last-input frame, retain the earliest pending
disconnect correction, and retain inputs for the complete saved-state window.
This prevents repeated corrections to a stale boundary and allows replay of a
recently confirmed state when a delayed peer reports an earlier disconnect.
Only already simulated frames need that correction. A departure during initial
synchronization must not request loading frame zero while still at frame zero;
the next normal tick already receives the disconnected input status. A regular
test in `crates/tenchu-pc/src/netplay/tests.rs` covers this startup boundary.

Regression coverage lives in
`crates/tenchu-pc/src/window/tests/multiplayer.rs`: four peers, neutral input while
unfocused/in menus, shared restart, host departure, a second restart by the new
leader, and matching confirmed state checksums afterward.

The local manifest omits upstream example/integration-test targets and their
development dependencies, as for the other vendored runtime patches. Runtime
source, documentation and original licensing are retained.

The expanded CTF browser check found another disconnect boundary: a checksum
could already have been sent before a late departure correction replayed that
frame. Reports now include the ordered `(handle, last_input_frame)` disconnect
signature. Peers compare only reports with their current signature, invalidate
local checksum history when that signature changes, and send corrected state
reports after pending rollback is applied. Confirmation is held at a departure
boundary until surviving endpoints agree, preserving the saved-state window.
This changes the embedded GGRS wire message; the application protocol version is
bumped accordingly. Detection remains active for divergent states with matching
membership, rather than suppressing desync checks after any disconnect.

The peer-status merge also used `max(last_frame)` after a disconnect, so an older
connected report could overwrite a corrected, earlier disconnect boundary.
Disconnected boundaries now merge by minimum and cannot be raised by delayed
connected reports. A protocol unit test sends these reports out of order. A
checksum unit test verifies both rejection of obsolete membership reports and
continued detection of genuine checksum disagreement. The lifecycle fixtures
now compare surviving clients before the subsequent restart as well as after it.
