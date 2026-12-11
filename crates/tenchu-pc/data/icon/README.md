# Application icon

`cut-seal.png` is the selected **Cut seal** candidate (A), generated with
OpenAI's built-in image generation tool on 2026-12-11 and selected by the
project maintainer. It is original project branding, not an extracted game
asset. The source PNG retains its original pixels and alpha channel.
Tenchu names and trademarks remain the property of their respective owners;
this icon does not imply official affiliation.

Source SHA-256: 022032c340e4553f0e54d1746205933fe7461f0cae3f8edd2bb96dd0267748c7

The design brief was a compact vermilion seal with warm-white 天誅 stacked
vertically, an irregular printed edge and one diagonal cut at the lower-right
corner, isolated on transparency. The reference was another generated concept,
not retail artwork.

`packaging/icons.py`, run by the pinned Nix `icons` package, produces the
Windows multi-resolution ICO, desktop PNG, web favicons and Android density
resources. Generated platform files stay in build outputs. Resampling uses
Pillow's alpha-aware Lanczos filter, retaining the lettering and cut.

Desktop and web icons have transparent padding. Android's adaptive foreground
fits inside its 66 dp circular safe zone on a 108 dp canvas; the launcher
supplies a warm-white background layer and applies its own mask. Legacy
Android mipmaps retain transparency.

Build or inspect the generated resources with:

```sh
nix build .#icons
```
