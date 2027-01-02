# Shinobi Taizen HD artwork

Version 2 removes the rippled wood grain from the plaster walls in Mission 16.
Wood, roof tiles and stone now get their own detail where they share a texture.
Smooth panels, screens and painted doors keep their original surface finish.
The pack also reduces bright speckles on paths and keeps 17 character and
equipment paintings closer to the lighting on the disc.

## Install or update

Use your Japanese PSP disc (ULJS-00018, ISO or CHD). In **F1 → Visual assets**
or **Settings → Visual assets**, find **Shinobi Taizen HD artwork**.
If it lists `taizen-artwork-v2`, choose **Download and install** even if you
already have v1. Enable **Replacement artwork** and leave Retro comparison off.

For manual installation with [Tenchu Native v0.94.0](https://github.com/Fuuzetsu/tenchu-native/releases/tag/v0.94.0)
or newer, put [tenchu-taizen-hd.tar.zst](https://github.com/Fuuzetsu/tenchu-native/releases/tag/taizen-artwork-v2)
beside the executable or Linux launcher. On Android, use **Import Shinobi
Taizen HD artwork** in the launcher. An in-game download takes priority.
Choose **Use local pack** to switch to the manual copy.

## Coverage

The pack covers **1,864 unique textures** across 2,471 uses in the Japanese
model, equipment and 13 stage texture tables. Each output has two or four
times the original width and height.

- 134 character and equipment textures blend generated paintings with disc
  colors. The built-in OpenAI image generator painted 94 pages from PSP
  layouts for v1. Another 40 use paintings from Kurenai artwork v1 where
  the PSP layout and colors closely match.
- 1,262 scenery textures add fine detail to the original colors and baked
  shadows. On 357 of these, detail is limited to selected areas. The materials
  come from Taizen artwork v1, including tiles from Return from Darkness v5.
- 468 textures use only bicubic resizing from the disc. These include
  inscriptions, decorated panels and surfaces without a suitable material.

Every recipe takes its transparency mask from your disc. The original
meshes, UVs, lighting, animation, interface, movies and sound are unchanged.
Generated details can differ from the original designs. The pack does not
add gameplay support. The PSP reference images and original game data are
excluded from the download.

Switch **Replacement artwork** off for a texture-only comparison. **F8**
temporarily restores the original presentation. Modern High and Ultra
retain your artwork preference. The Taizen benchmark uses the active pack.

## Editing

To edit a pack, extract it into `assets/hd-taizen/` or point
`TENCHU_TAIZEN_ASSET_PACK` at the directory containing `pack.json`.
Set that variable to an empty value to disable automatic pack discovery.
On desktop, use **F1 → Visual assets → Texture replacements → Use folder…**
for individual PNG overrides. The same texture ID takes priority over the
pack. Unmatched IDs use the original disc. See the
[Taizen guide](https://github.com/Fuuzetsu/tenchu-native/blob/master/docs/taizen.md#hd-artwork)
for export and reload instructions.

The archive includes the paintings and grayscale detail maps. Git tracks
the recipes, instructions, release checksum and provenance. The provenance
records page uses, source and output dimensions, atlas prompts, crop cells,
material regions and directions, intensity limits and image hashes.

Original contributions use the project's MIT License without warranty to
the extent the authors hold rights. Tenchu designs, characters and original
artwork remain outside that grant.
