# Outline interface font

`TenchuUISans-Regular.ttf` is a static, renamed subset of Noto Sans JP,
distributed under the SIL Open Font License 1.1 in `OFL-1.1.txt`.
It contains 7,646 Unicode mappings: Shift-JIS and Windows-compatible CP932,
half-width katakana, Latin characters and punctuation for the supported languages.
The original game bitmap font remains available; this font is presentation only.

Upstream: [Google Fonts, pinned revision](https://github.com/google/fonts/tree/66a36c8c94b1a5d992ee4e7f392fccfe4945767c/ofl/notosansjp).
Source file: `NotoSansJP[wght].ttf`, SHA-256
`c2f3b4d463500a2ddcd3849cded1fceeb9fd6d1c32e6cbecd568453ba50fc68f`.
The source is instantiated at weight 400, subset and renamed using FontTools
from the repository's pinned Nix development shell. No font service or system
font installation is required at runtime, including in the browser.

Regenerate from the downloaded source at the repository root:

```sh
./dev.sh python tools/make_hd_font.py '/path/to/NotoSansJP[wght].ttf' \
  crates/tenchu-pc/data/hd-font/TenchuUISans-Regular.ttf
```

Retain the upstream OFL copyright and license text beside the font.

## Multiplayer Unicode fallback

`TenchuUICJK-Regular.otf` adds the 37,164 Unicode mappings absent from the
original UI subset, including simplified/traditional Chinese and Hangul. It is a
static CFF1 weight-400 subset of Noto Sans CJK 2.004, Japanese face of
`NotoSansCJK-VF.otf.ttc`, supplied by the pinned Nix development environment.
Source SHA-256: `d3d8256cdec8dbcb3552284bc6b20c734dd60c2ee9df83b5758e34807c4bac32`.
Copyright 2014–2021 Adobe; the same OFL-1.1 license applies. The renamed fallback
is packaged on desktop, Android and WASM, without a runtime font download.
Regenerate with `./dev.sh python tools/make_chat_font.py SOURCE OUTPUT`.
Native text editors retain Unicode that falls outside the installed glyph set.
