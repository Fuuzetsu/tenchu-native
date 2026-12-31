# Tenchu Kurenai HD artwork

Download `tenchu-kurenai-hd.tar.zst` from
[kurenai-artwork-v1](https://github.com/Fuuzetsu/tenchu-native/releases/tag/kurenai-artwork-v1).
Use **Tenchu Native v0.86.0 or newer** with your Japanese **SLPS-25384** disc.
In Kurenai, open **F1 → Visual assets → Tenchu Kurenai HD artwork** and choose
**Download and install**, then enable **Replacement artwork**. You can also put the archive beside the
executable or Linux launcher. This is a Tenchu Native pack, not an emulator
texture-dump pack.

Version 1 covers all **1,981 unique mission texture identities** in the private
disc export, representing 4,066 uses: 1,763 scenery, 159 cast, 36 props and
23 sky/effect identities. It combines **190 generated character, animal and
prop paintings**, **1,282 scenery recipes with generated material detail** and
**509 disc-backed reconstructions**. Each output has two or four times the
source dimensions. Painted detail depends on the source and generated atlas
resolution; this does not mean every texture was independently repainted.

The pack preserves the disc's alpha/cutout masks and uses the original meshes,
UVs, lighting and animation. HUD, menus, fonts, movies and audio remain original.
It does not change gameplay or extend the port's gameplay support. Other regions
are not audited. **F8** or disabling Replacement artwork restores original
artwork. Visual presets, including Modern High and Ultra, retain the replacement-artwork
preference; the Kurenai demo/benchmark viewer uses the active pack as well.

Character and prop pages were painted in related UV atlases with the built-in
OpenAI image tool, then cropped into individual replacements. Scenery recipes
combine resized disc RGB with high-frequency detail from generated wood, stone,
fabric, foliage and other material tiles. Those tiles reuse the generated
material sheets documented in `rfd-artwork-v5`. Unassigned surfaces, three palette-sensitive character variants, a handwritten
document and fragile effects use disc-backed resizing. Source alpha is reconstructed from the disc
for every entry. No original texture exports, reference atlases, models, fonts,
disc files or audio are included.

Recipe inputs remain compressed until needed by the renderer; finished images
are uploaded and cached for the current scene. To edit, unpack into
`assets/hd-kurenai/` or set `TENCHU_KURENAI_ASSET_PACK` to a directory containing
`pack.json` (an empty value disables the pack). Change a painting or recipe and
use **Reload asset pack**. Remove an entry to restore that texture's disc image.
See the [Kurenai artwork guide](https://github.com/Fuuzetsu/tenchu-native/blob/master/docs/kurenai-artwork.md)
for the format and local overrides.

Git tracks only the manifest, provenance, instructions and release checksum.
The separate download contains the images. `provenance.json` records source
usages, output dimensions, generated atlas prompts and hashes, crop cells,
material origins, and every shipped image's hash.

Original contributions use the project's MIT License without warranty, to the
extent the authors hold rights. Original Tenchu designs, characters and artwork
remain outside that grant; reference use is not a claim of independent design.
