# Return from Darkness artwork

The desktop port loads optional PNGs over static textures from your
Xbox disc. You still need the disc image to play. Movies and live
camera images keep their original sources.

## Find the images

Run this command with your Xbox game partition and a new or empty
directory. Keep the exported game files private.

```sh
tenchu-native export-rfd-artwork "Game.iso" my-rfd-art
```

Open `catalog.json` to look up a name from `T.CON`, such as
`title_e.con/title.dds`. Each 32-character ID is the filename of a
PNG under `textures/`. The ID depends on the original dimensions and
decoded RGBA pixels. All names under the same ID share one replacement.

## Edit a texture

1. Copy the PNG to a new name inside the pack. Keep the layout and
   transparency of the original, including any borders around sprites.
   You can increase the resolution up to 2048 pixels per side.
2. In `pack.json`, add the original ID and the path to your edited
   PNG under `textures`. Use forward slashes in paths. Replace the
   example ID with the one from your catalog.

```json
{
  "version": 1,
  "textures": {
    "0123456789abcdef0123456789abcdef": "my-title.png"
  }
}
```

The starter pack has an empty texture list. Add just the edited PNGs.
The loader allows up to 16,777,216 distinct decoded pixels in a pack.
Each missing override uses the original disc image. Texture reconstruction
applies to those original images.

## Try the pack

Point `TENCHU_RFD_ASSET_PACK` at the folder containing `pack.json`.

```sh
TENCHU_RFD_ASSET_PACK="$PWD/my-rfd-art" tenchu-native play-rfd "Game.iso"
```

For automatic discovery, use `assets/hd-rfd` beside the executable or
in the working directory. Installed builds also search
`share/tenchu-native/hd-rfd`. You can use a `tenchu-rfd-hd.tar.zst`
archive with `pack.json` at its root. Setting the environment variable
to an empty string disables discovery.

Under **F1 → Visual assets**, turn on **Replacement artwork**.
**Reload asset pack** applies further edits, even while paused.
If a PNG or manifest fails to load, the last working pack remains active.
Use **Replacement artwork** to compare just the textures. **F8** toggles
the complete retro comparison.

## Secondary motion

**F1 → Secondary motion** controls hair, loose cloth and equipment
separately. Try a sharp turn with Ayame and watch the ends of her
hair and the sash at her waist. **Motion strength** limits travel,
**Spring stiffness** controls how quickly the surface settles, and
**Breeze** adds a gentle push. Modern High and Ultra enable these
effects. Original keeps them off.

The built-in regions are in
[`rfd-motion.json`](../crates/tenchu-pc/data/rfd-motion.json).
An artwork pack can replace a group by adding its key under
`motion` in `pack.json`. An empty list disables that group. The key
`rfd/<texture>/<row>` uses the original S4 texture name and the
first shader constant row of the joint, starting at 18 in steps of
three. The optional `materials` list uses S4 material names. Joint
weights blend the displacement into the surrounding surface.

Positions and lengths use millimetres in the unposed mesh, with Y
up. `anchor` is the joint-relative point whose movement drives the
spring, expressed in that same mesh space. For hair, cloth and
equipment, a vertex starts to move at `start` along the unit
`axis` and reaches full weight at `end`.

**Body motion** needs an explicit ellipsoid. For example, this
pack adds a small region on Ayame’s upper back. Turn on both
**Replacement artwork** and **Body motion** to see it.

```json
{
  "version": 1,
  "textures": {},
  "motion": {
    "rfd/m_02/21": [
      {
        "kind": "body",
        "materials": ["Main"],
        "axis": [0, 1, 0],
        "start": 1150,
        "end": 1400,
        "anchor": [0, 1300, 96],
        "limit": 6,
        "region": {
          "center": [0, 1300, 96],
          "radii": [130, 120, 60]
        }
      }
    ]
  }
}
```

Body regions use the ellipsoid in place of the axis for weighting.
They ignore Breeze. Set `limit` to at most 10 mm and at most one
quarter of the smallest radius. All rules require a valid axis
and a span of at least four times the displacement limit. Each
group accepts up to four rules.
