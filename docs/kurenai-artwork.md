# Local artwork for Tenchu Kurenai

Use a local PNG pack with the Japanese PS2 release, SLPS-25384. The
desktop game reads your disc for every texture without a replacement.
You can change the artwork while paused.

## Find a texture

Run the exporter with a new or empty directory. Keep the extracted
images private.

```sh
tenchu-native export-kurenai-artwork "Tenchu Kurenai (Japan).iso" my-kurenai-art
```

Open `my-kurenai-art/catalog.json` and search for an asset name. For
example, `ARC/CHARA.BIN/0/Rin/costume-0/slot-0` identifies one of Rin's
starting outfit pages. `ARC/GTEX.BIN/episode-3/moon/page-32/id-901`
identifies a moon sprite. Episode and slot numbers start at zero.

Find the matching 32-character ID and open `textures/<ID>.png`.
The ID depends on the original dimensions and decoded RGBA pixels.
All catalog entries sharing an ID use the same override. Distinct
palettes can have separate IDs.

## Try an edit

1. Copy the original PNG inside your pack, for example to `rin.png`.
   Preserve the proportions, atlas layout, borders and transparency.
   Each side can be 1–2048 pixels. The pack can contain up to
   16,777,216 decoded pixels across the PNGs it uses.
2. Edit the starter `pack.json`. Replace the example key below with
   the original ID from your catalog. Use paths relative to
   `pack.json` with forward slashes. Add only the edited images.
3. Set `TENCHU_KURENAI_ASSET_PACK` to the pack directory and run
   `tenchu-native play-kurenai "Tenchu Kurenai (Japan).iso"`.
4. Turn on **F1 → Visual assets → Replacement artwork**. Choose
   **Reload asset pack** after each edit. A failed reload keeps the
   previous working pack.

```json
{
  "version": 1,
  "textures": {
    "0123456789abcdef0123456789abcdef": "rin.png"
  }
}
```

You can also place the pack at `assets/hd-kurenai/` or use
`tenchu-kurenai-hd.tar.zst` next to the executable or in the working
directory. Keep `pack.json` and the referenced PNGs together. An explicit
environment path takes priority. An empty variable disables discovery.

Toggle **Replacement artwork** to compare only the pack. **F8**
temporarily restores the original artwork along with the other retro
display settings. Changing graphics presets keeps your pack choice.

## Texture reconstruction

**Scale2x** and **Scale4x** smooth edges on scene textures without
changing files. The game first looks for your replacement PNG by the
original image ID. It reconstructs the disc texture only when there is
no matching replacement. Disabling the pack keeps the selected scale.
**F8** disables both. On devices with a smaller texture limit, a large
image can fall back to Scale2x or its original size.

## Coverage

The Japanese disc export lists 4,066 entries for 1,981 distinct textures.

| Catalog source | Scene draws |
| --- | --- |
| SMP | Static scenery and animated surfaces |
| SSP | Cloth and stage props |
| CHARA.BIN | Character palettes, costumes, 3D menu actors, weapons and objects |
| CMDL.BIN | In-engine cutscene props |
| GTEX.BIN | Cloud domes, landscape strips, moons and particle atlases |

For water animations and blade highlights, edit the source image.
The game still performs the animated copy at its original resolution
and timing. Reflections and other live screen captures follow what
the camera sees.

HUD and dialogue, menu backgrounds, portrait overlays and movies
keep their disc images. A shared sprite page can change a particle
while the HUD continues using the original page. The pack affects both
local cameras and stays on your own machine in network play.
