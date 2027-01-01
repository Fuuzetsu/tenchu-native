# HD artwork for Tenchu Kurenai

Use Tenchu Native **v0.86.0 or newer** with the Japanese PS2 release,
**SLPS-25384**. Open **F1 → Visual assets → Tenchu Kurenai HD artwork →
Download and install**, then enable **Replacement artwork**. The game
checks the download's size and SHA-256 before activating it.

On Android, **Settings** opens the same menu. For offline installation,
select **Import Tenchu Kurenai HD artwork (.tar.zst)…** in the [launcher](android.md#play-tenchu-kurenai).

For manual installation on desktop, download `tenchu-kurenai-hd.tar.zst` from
[kurenai-artwork-v1](https://github.com/Fuuzetsu/tenchu-native/releases/tag/kurenai-artwork-v1)
and put it beside the executable or Linux launcher. You can also unpack it
into a folder and set `TENCHU_KURENAI_ASSET_PACK` to that folder.

The pack combines generated paintings, material detail and disc-backed
reconstruction. Output textures are two to four times their source dimensions;
painted detail varies with the source. Original colors, cutouts and delicate
effects are reconstructed from your own disc where needed. See the
[pack inventory and provenance](../artwork/kurenai/README.md).

HUD, dialogue, menu backgrounds, portrait overlays and movies keep their
disc images. This is a scene-artwork pack, independent of **High-definition
text**. It applies to both local cameras and remains local in network play.
Graphics presets, including Modern High and Ultra, retain your artwork choice.
Pause with **F3** and toggle **Replacement artwork** to compare the same view;
**F8** temporarily restores original artwork with the other retro settings.

## Author a local pack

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

Version 0.86.0 also accepts the shared [texture recipes](guide.md), which can
combine a generated PNG with the original disc image at upload time. Recipes
retain up to 512 MiB of compressed inputs, validate their PNGs on reload and
decode only the images needed for an upload. Up to 4,096 recipe identities are
allowed. Direct PNG entries keep their existing 16-megapixel decoded budget.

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

## Secondary motion

A pack can also add movement to part of a costume. To try it, save
this example as `pack.json` in a new pack folder. Turn on **F1 →
Visual assets → Replacement artwork** and **F1 → Secondary motion →
Body motion**. Run or turn quickly in Rin’s starting outfit and watch
the cloth at her waist. No replacement PNGs are needed.

```json
{
  "version": 1,
  "textures": {},
  "motion": {
    "kurenai/0/20": [
      {
        "kind": "body",
        "axis": [0, 1, 0],
        "start": -1100,
        "end": -800,
        "anchor": [0, -970, 0],
        "limit": 8,
        "region": {
          "center": [0, -970, 0],
          "radii": [210, 175, 185]
        }
      }
    ]
  }
}
```

The key is `kurenai/<CHARA.BIN archive>/<bone>`. Use the number after
`CHARA.BIN/` in the catalog for the current outfit. Rin starts with
archive 0 and Ayame with 5. The bone number is the index used by the
mesh, from 0 to 28. Each vertex follows the weights of its bones.
To restrict movement to a texture slot across all palettes, add
`"materials": ["slot-0"]` to the rule. Up to four rules can share a key.

Use millimetres in the unposed mesh. Negative Y points up. The animated
position of `anchor` drives the spring. For `hair`, `cloth` and
`equipment`, leave out `region`. Weight increases from `start` to `end`
along the unit `axis`. With `"absolute": true` it increases on both sides
of the origin. The interval must span at least four times `limit`.

For `body`, the ellipsoid gives full weight at its centre, fading to
zero at its edges. Supply a valid axis and interval as above. Keep
`limit` at or below 10 mm and one quarter of the smallest radius.
**Motion strength** scales the displacement. **Breeze** has no effect
on body rules.

These rules affect the main character meshes in gameplay, including
both co-op players and guards. Separate cloth strips and attachments
keep their built-in controls. Rules stay local in a network game.
