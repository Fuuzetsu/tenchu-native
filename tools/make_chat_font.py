"""Build the portable chat fallback from the pinned Noto Sans CJK 2.004 font."""

import argparse
import hashlib
from pathlib import Path

from fontTools import subset
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont, downgradeCFF2ToCFF


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    digest = hashlib.sha256(args.source.read_bytes()).hexdigest()
    if digest != "d3d8256cdec8dbcb3552284bc6b20c734dd60c2ee9df83b5758e34807c4bac32":
        parser.error("source does not match pinned Noto Sans CJK 2.004")
    font = TTFont(args.source, fontNumber=0, recalcTimestamp=False)
    font = instantiateVariableFont(font, {"wght": 400}, inplace=True)
    existing = TTFont("crates/tenchu-pc/data/hd-font/TenchuUISans-Regular.ttf")
    points = set(font.getBestCmap()) - set(existing.getBestCmap())
    options = subset.Options()
    options.name_IDs = [0, 1, 2, 3, 4, 5, 6, 13, 14]
    options.name_languages = [0x409]
    options.recalc_timestamp = False
    subsetter = subset.Subsetter(options=options)
    subsetter.populate(unicodes=points)
    subsetter.subset(font)
    names = {1: "Tenchu UI CJK", 2: "Regular", 3: "Tenchu UI CJK Regular",
             4: "Tenchu UI CJK Regular", 6: "TenchuUICJK-Regular"}
    for name, value in names.items():
        font["name"].setName(value, name, 3, 1, 0x409)
    font = downgradeCFF2ToCFF(font)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    font.save(args.output)
    print(f"Saved {len(font.getBestCmap())} Unicode mappings, {args.output.stat().st_size:,} bytes")


if __name__ == "__main__":
    main()
