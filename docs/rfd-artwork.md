# Return from Darkness artwork

On desktop and Android, open **F1 → Visual assets → Return from Darkness
HD artwork** and choose **Download and install**. Turn on **Replacement
artwork**. You still need a supported Xbox disc image.

Use game **v0.70.0 or later** to download
[rfd-artwork-v5](https://github.com/Fuuzetsu/tenchu-native/releases/tag/rfd-artwork-v5).
The same download button updates earlier packs. Manual import also works in
v0.62.0 or later. For offline installation, put
`tenchu-rfd-hd.tar.zst` beside the executable or Linux launcher, or use
**Import Return from Darkness HD artwork** on Android. For v0.61.x use
[v2](https://github.com/Fuuzetsu/tenchu-native/releases/tag/rfd-artwork-v2)
and for v0.60.x use
[v1](https://github.com/Fuuzetsu/tenchu-native/releases/tag/rfd-artwork-v1).
The Gaisen and Tenchu 2 downloads are independent.

Pause at the beginning of Echigoya to compare Rikimaru’s armor, lanterns
and wooden buildings, or try Ayame’s costume and the bamboo in Bamboo
Forest. Toggle **Replacement artwork** to compare only the pack.
**F8** also resets other display effects temporarily. Presets keep your
artwork choice.

The [pack manifest and provenance](../artwork/rfd/) cover all 3,902
unique static texture IDs in the reference disc export.

- 828 individual paintings cover all 237 embedded model textures and add
  detail to scenery, skies, portraits, results screens and mission artwork.
- 2,455 textures use shared materials such as wood, plaster and stone.
- A high-resolution health HUD atlas preserves the original abstract spinning
  emblem and warm brown frame, without inventing representational details.
  Other HUD symbols and item icons retain disc reconstruction.
- The game reconstructs 618 textures from your disc at double resolution
  on each axis. One filter keeps lettering and symbols sharp. Another
  smooths gradients in lighting, shadows and effects. Blank areas stay blank.

Other disc editions may have different IDs. Unrecognized textures, movies
and live cameras keep their original sources. **High-definition text**
remains a separate setting.

## Find the images

Run this command with your Xbox ISO or XISO and a new or empty
directory. Keep the exported game files private.

```sh
tenchu-native export-rfd-artwork "Game.iso" my-rfd-art
```

Open `catalog.json` to look up a name from `T.CON`, such as
`title_e.con/title.dds`. Each 32-character ID is the filename of a
PNG under `textures/`. The ID depends on the original dimensions and
decoded RGBA pixels. All names under the same ID share one replacement.
The catalog also lists embedded Xbox character textures under
`M.CON/<model>/slot-<number>`, including alternate costumes. Slots start
at zero.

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
Direct PNGs and material sheets share a budget of 16,777,216 decoded pixels.
Each missing override uses the original disc image. Texture reconstruction
applies to those original images.

## Add fine detail to disc textures

Use `rfd_layers` to share a material across many images. Each square PNG
contains four equally sized swatches. Choose a cell with a zero-based
column and row. For example, the upper left is `[0, 0]`.

```json
{
  "version": 1,
  "rfd_layers": {
    "timber": {
      "image": "materials.png",
      "cell": [0, 0],
      "vertical": true,
      "strength": 70,
      "textures": ["0123456789abcdef0123456789abcdef"]
    }
  }
}
```

The renderer takes the central area of the selected swatch, up to
512 × 512 pixels, and extracts local brightness variation. It fades the
edges to neutral and generates mipmaps for the shared tile. Use an
even sheet size from 64 to 2048 pixels. Strength runs from 1 to 100.
Set `vertical` to rotate a horizontal grain onto a post.

For a texture containing different materials, `"region": [25, 0, 100, 100]`
limits the effect to the right three quarters of the image. Values are
left, top, right and bottom percentages. For a static surface with stretched
mapping, `"world_tile": 136` repeats the detail every 136 stage units,
projected onto the nearest principal plane. Choose either a region or a
world repeat length (16–4096). Omit both for the original mapping.

A pack can have up to 32 shared material layers. Each ID can occur in
only one layer, painting or direct PNG replacement.

## Paint individual textures

With game v0.61.0 or later, use `rfd_paintings` for detailed artwork
that follows the UV layout of a particular texture. Paint a square RGB
sheet with equal cells in reading order. Fit each entire texture into
its square, including all unused areas. Avoid borders, gaps and captions.
The in-game renderer maps each cell back to the original aspect ratio.

```json
{
  "version": 1,
  "rfd_paintings": {
    "paintings/costume.png": {
      "grid": 2,
      "strength": 95,
      "textures": [
        "4d44c312bcf40cecbc4474da7d48bf82",
        "9b2cb0b5693a602294bf095c3fa3070c",
        "17d06c4ad8a0444bc5c0253881676825",
        "4b9374d2c6fb27edb8e55a9256316ebb"
      ]
    }
  }
}
```

Here the first two IDs occupy the top row. Use a grid from 1 to 8 cells
per side, with one ID per cell. Set strength from 1 to 100. Each sheet
must measure at most 2048 pixels per side, with at least 32 pixels per
cell. In v0.62.0 and later use `null` in the texture list for an unused
cell. Each sheet needs at least one assignment. Up to 64 sheets share a
budget of 96 × 1024 × 1024 pixels in total (48 × 1024 × 1024 in v0.61.x).
That budget includes unused cells. A texture ID can only appear once in
the pack.

The game checks the dimensions of all archived sheets on opening the pack
and decodes each sheet the first time a texture needs it. Other cells on
the same sheet share those pixels until the pack is reloaded or the game
closes. Grouping related textures together reduces the work at stage load.
For an editable folder the game still reads the whole pack on reload, so
you can safely edit the images while playing.

Paintings supply RGB detail. The game dampens differences where colors
clash with the disc and keeps the disc's transparency, even for hair and
leaves. For best results align eyes, stitches and seams with the original.
Use a direct replacement when changing the silhouette.

## Reconstruct text and effects

In v0.62.0 and later, add a `rfd_reconstruction` object to `pack.json`.
Each entry names a disc texture and the filter to apply at upload. No
image file is needed. Use `ink` for thin strokes like lettering or map
symbols and `smooth` for soft gradients like light, smoke and shadow.

```json
{
  "version": 1,
  "rfd_reconstruction": {
    "000c04e45755f69bfa16f62602fe6698": "ink"
  }
}
```

Both filters double the width and height. They interpolate each channel,
including transparency, within the range of its immediate neighbors.
This preserves empty space between sprites. The ink filter gives more
weight to the nearer texel to keep fine strokes legible. These rules
apply to static images up to 2048 pixels per side when the result fits
the device. Unknown textures continue to use the normal display settings.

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
