# Return from Darkness HD artwork v3

Use Tenchu Native **v0.62.0 or newer** and your own supported Return from
Darkness Xbox disc. Open **F1 → Visual assets → Return from Darkness HD
artwork**, choose **Download and install** and enable **Replacement artwork**.
This also updates a managed v1 or v2 installation. Users of v0.61.x can
keep v2 and users of v0.60.x can keep v1.

For manual installation, place `tenchu-rfd-hd.tar.zst` beside the executable
or Linux launcher, or select **Import Return from Darkness HD artwork** on
Android. The game decodes archived paintings as they are needed. For an
editable copy, unpack the archive and point `TENCHU_RFD_ASSET_PACK` at the
folder containing `pack.json`. The game reads a complete snapshot of an
editable folder on reload.

## Coverage

All 3,902 unique static textures in the reference export have a treatment.
Every v2 assignment is retained.

- 828 individual paintings include all 237 embedded model textures,
  alternate costumes, equipment, scenery, menu portraits, mission
  backgrounds, skies and the multiplayer selection artwork.
- 19 shared materials add surface detail to 2,455 textures, including
  wood, stone, plaster and foliage.
- 619 textures are rebuilt at twice the width and height from your disc.
  The game sharpens lettering, maps and symbols and uses smoother
  interpolation for translucent effects, lighting and shadows. Blank
  areas stay blank.

The pack matches each image by dimensions and pixel content. Other disc
versions may have different IDs. Unknown images, movies and live camera
views keep their own sources. **High-definition text** remains a separate
display setting.

Pause with **F3** and toggle **Replacement artwork** to compare the same
frame. Try the multiplayer menus, Rikimaru's sleeves and wooden buildings
in Echigoya, or the bamboo in Bamboo Forest. **F8** changes other display
settings too. Presets preserve your artwork choice.

The artwork download includes generated images, assignments, generation
prompts and hashes. No retail textures, fonts, models, audio or game code
are included. See `provenance.json` and the
[installation and customization guide](https://github.com/Fuuzetsu/tenchu-native/blob/master/docs/rfd-artwork.md).
