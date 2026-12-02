# winit 0.30.13: Android native input handler

Source: the published `winit-0.30.13.crate` from
https://crates.io/crates/winit/0.30.13, upstream revision
`e9809ef54b18499bb4f2cac945719ecc2a61061b`.
Published archive SHA-256:
`a6755fa58a9f8350bd1e472d4c3fcc25f824ec358933bba33306d0b63df5978d`.
Apache-2.0; the upstream LICENSE and source notices are retained.

The only runtime changes are in `src/platform/android.rs` and
`src/platform_impl/android/mod.rs`. A builder-supplied function can consume an
Android `InputEvent` before Winit's existing translation. Returning false retains
that translation unchanged. The callback is optional and defaults to absent;
other platforms have no new path. The private Android builder attributes no
longer derive PartialEq because handler function identity is not meaningful.

Winit 0.30.13 otherwise translates every joystick ACTION_MOVE as touch, consumes
it and provides no public native-input callback. Android's native input queue
runs before the Java view/Activity dispatch path, so a Java generic-motion
override cannot recover these consumed events. Tenchu uses the hook only for
standard controller keys and joystick motion; Winit still owns the event loop,
input queue, completion, keyboard/touch translation and window lifecycle.
No event-loop copy or replacement activity glue is introduced.

The local manifest omits examples, integration tests and their development
packages. The published runtime source, docs and build script are retained;
registry bookkeeping and the independent lockfile are omitted. Remove this
patch when a reviewed upstream release supplies an equivalent native input hook.
