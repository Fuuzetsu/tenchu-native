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
