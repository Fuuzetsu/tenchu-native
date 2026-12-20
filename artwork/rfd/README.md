# Return from Darkness HD artwork v2

Use Tenchu Native **v0.61.0 or newer** and your own supported Xbox game
partition. Open **F1 → Visual assets → Return from Darkness HD artwork**,
choose **Download and install** and enable **Replacement artwork**. This
also updates a managed v1 install. You can keep v1 with game v0.60.x.

For manual installation, place `tenchu-rfd-hd.tar.zst` beside the executable
or Linux launcher, or select **Import Return from Darkness HD artwork** on
Android. To edit a private copy, unpack it and set `TENCHU_RFD_ASSET_PACK`
to the directory containing `pack.json`.

Version 2 covers 2,969 texture IDs from the reference disc.

- 514 individual paintings cover all 237 embedded model textures in the
  catalog, including all three heroes, alternate costumes, opponents and
  animals. They also cover selected stage details, props, weapons, the
  red title background, character selection and the ending sky.
- 19 shared material layers add grain to 2,455 more textures, including
  wood, stone, plaster and foliage. The pack retains every v1 match.

The renderer uses the disc's colors, lighting and transparency. Movies,
live cameras and other unmatched images keep their original sources.
**High-definition text** controls lettering separately. On other discs,
only textures with matching IDs receive the new artwork.

Pause with **F3** and toggle **Replacement artwork** to compare the same
frame. Look at Rikimaru's sleeves and wooden buildings in Echigoya, then
Ayame's hair and the bamboo in Bamboo Forest. **F8** compares other
display settings too. Presets preserve your artwork choice.

The artwork release contains the new PNGs. See `provenance.json` for
the generation prompts, hashes and texture assignments. No retail
textures, executable, models or audio are included.

[Installation and customization](https://github.com/Fuuzetsu/tenchu-native/blob/master/docs/rfd-artwork.md)
