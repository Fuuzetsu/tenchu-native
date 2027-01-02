# Shinobi Taizen HD artwork

Use [Tenchu Native v0.94.0](https://github.com/Fuuzetsu/tenchu-native/releases/tag/v0.94.0)
or newer and your Japanese PSP disc (ULJS-00018, ISO or CHD).
Open **F1 → Visual assets → Shinobi Taizen HD artwork → Download and install**
and enable **Replacement artwork**. For manual installation, place
[tenchu-taizen-hd.tar.zst](https://github.com/Fuuzetsu/tenchu-native/releases/tag/taizen-artwork-v1)
beside the executable or Linux launcher. On Android, use the Shinobi Taizen
artwork import button in the launcher.

Version 1 covers **1,864 unique textures** across 2,471 uses in the Japanese
model, equipment and 13 stage texture tables. Each output has two or four
times the original width and height.

- 134 character and equipment textures blend paintings with the disc colors.
  The built-in OpenAI image generator painted 94 new pages from PSP layouts.
  Another 40 use generated paintings from Kurenai artwork v1 where the PSP
  layout and colors closely match.
- 1,546 scenery textures combine disc colors and baked shading with fine
  detail from generated materials. These include grass, gravel, autumn leaves
  and pavement made for Taizen, plus materials from Return from Darkness
  artwork v5.
- 184 textures use only bicubic reconstruction from the disc. These include
  small inscriptions, markings and surfaces without a suitable material.

Every recipe takes its transparency mask from your disc. The original
meshes, UVs, lighting, animation, interface, movies and sound are unchanged.
Generated details can differ from the original designs. The pack does not
add gameplay support. The PSP reference images and original game data are
excluded from the download.

Switch **Replacement artwork** off for a texture-only comparison. **F8**
temporarily restores the original presentation. Modern High and Ultra
retain your artwork preference. The Taizen benchmark uses the active pack.

To edit a pack, extract it into `assets/hd-taizen/` or point
`TENCHU_TAIZEN_ASSET_PACK` at the directory containing `pack.json`.
Set that variable to an empty value to disable automatic pack discovery.
On desktop, use **F1 → Visual assets → Texture replacements → Use folder…**
for individual PNG overrides. The same texture ID takes priority over the
pack. Unmatched IDs use the original disc. See the
[Taizen guide](https://github.com/Fuuzetsu/tenchu-native/blob/master/docs/taizen.md#hd-artwork)
for export and reload instructions.

The download includes the generated RGB images. Git tracks the recipes,
instructions, release checksum and provenance. The provenance records each
page's uses, source and output dimensions, generated atlas prompts and
hashes, crop cells, material sources and shipped image hashes.

Original contributions use the project's MIT License without warranty to
the extent the authors hold rights. Tenchu designs, characters and original
artwork remain outside that grant.
