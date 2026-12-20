"""Check the reviewed pack inventory and hashes; this is not a provenance classifier."""

import argparse
import hashlib
import json
from pathlib import Path, PurePosixPath
import re
import struct


def check(root, metadata_only=False):
    manifest_bytes = (root / "pack.json").read_bytes()
    manifest = json.loads(manifest_bytes)
    provenance = json.loads((root / "provenance.json").read_text())
    if hashlib.sha256(manifest_bytes).hexdigest() != provenance["manifest_sha256"]:
        raise ValueError("pack.json changed without updating provenance")
    textures = manifest.get("textures", {})
    recipes = manifest.get("recipes", {})
    if textures.keys() & recipes.keys():
        raise ValueError("Texture declared as both PNG and recipe")
    files = set(textures.values()) | set(manifest.get("models", {}).values())
    sheets = set()
    ids = textures.keys() | recipes.keys()
    reconstruction = manifest.get("rfd_reconstruction", {})
    for key, mode in reconstruction.items():
        if key in ids or not re.fullmatch("[a-f0-9]{32}", key) or mode not in ("ink", "smooth"):
            raise ValueError(f"Invalid or repeated RFD reconstruction {key}")
        if provenance["entries"].get(key) != f"disc/{mode}":
            raise ValueError(f"Wrong RFD reconstruction for {key}")
        ids.add(key)
    layers = manifest.get("rfd_layers", {})
    if len(layers) > 32:
        raise ValueError("Too many RFD material layers")
    for layer, rule in layers.items():
        if (not rule["textures"] or rule["cell"] not in ([0,0], [1,0], [0,1], [1,1])
                or not 1 <= rule["strength"] <= 100 or not rule["image"].endswith(".png")):
            raise ValueError(f"Invalid RFD layer {layer}")
        x, y, right, bottom = rule.get("region", [0, 0, 100, 100])
        if not (0 <= x < right <= 100 and 0 <= y < bottom <= 100):
            raise ValueError(f"Invalid RFD region {layer}")
        if "world_tile" in rule and ("region" in rule or not 16 <= rule["world_tile"] <= 4096):
            raise ValueError(f"Invalid RFD repeat length {layer}")
        sheets.add(rule["image"])
        for key in rule["textures"]:
            if key in ids or not re.fullmatch("[a-f0-9]{32}", key):
                raise ValueError(f"Invalid or repeated RFD texture {key}")
            if provenance["entries"].get(key) != layer:
                raise ValueError(f"Wrong RFD layer for {key}")
            ids.add(key)
    files.update(sheets)
    paintings = manifest.get("rfd_paintings", {})
    if len(paintings) > 64:
        raise ValueError("Too many RFD painting sheets")
    for name, sheet in paintings.items():
        grid = sheet["grid"]
        if (not name.endswith(".png") or not 1 <= grid <= 8
                or len(sheet["textures"]) != grid * grid or not any(sheet["textures"])
                or not 1 <= sheet["strength"] <= 100):
            raise ValueError(f"Invalid RFD painting grid or strength in {name}")
        for index, key in enumerate(sheet["textures"]):
            if key is None:
                continue
            if key in ids or not re.fullmatch("[a-f0-9]{32}", key):
                raise ValueError(f"Invalid or repeated RFD painting {key}")
            if provenance["entries"].get(key) != f"{name}#{index}":
                raise ValueError(f"Wrong RFD painting cell for {key}")
            ids.add(key)
    files.update(paintings)
    painting_pixels = 0
    if ids != provenance["entries"].keys():
        raise ValueError("Texture provenance does not match manifest")
    files.update(s["height"] for s in manifest.get("surfaces", {}).values() if s.get("height"))
    for body in manifest.get("player_models", {}).values():
        files.update(part[key] for part in body["parts"] for key in ("file", "skin") if part.get(key))
    skins = {part["skin"] for body in manifest.get("player_models", {}).values()
             for part in body["parts"] if part.get("skin")}
    for recipe in recipes.values():
        if isinstance(recipe.get("base"), dict):
            files.add(recipe["base"]["file"])
        for step in recipe["steps"]:
            files.update(step[key] for key in ("image", "smooth") if key in step)
            source = step.get("mask", {}).get("source")
            if isinstance(source, dict):
                files.add(source["file"])
    if files != provenance["files"].keys():
        raise ValueError("Referenced files do not match provenance")
    total = 0
    for name in sorted(files):
        path = PurePosixPath(name)
        if path.is_absolute() or any(p in ("", ".", "..") for p in name.split("/")) or "\\" in name:
            raise ValueError(f"Invalid pack path: {name}")
        if metadata_only:
            continue
        if (root / name).is_symlink() or not (root / name).resolve().is_relative_to(root.resolve()):
            raise ValueError(f"Pack path escapes: {name}")
        data = (root / name).read_bytes()
        if hashlib.sha256(data).hexdigest() != provenance["files"][name]:
            raise ValueError(f"File changed without provenance update: {name}")
        if path.suffix == ".png":
            if data[:8] != b"\x89PNG\r\n\x1a\n" or data[12:16] != b"IHDR":
                raise ValueError(f"Invalid PNG: {name}")
            width, height = struct.unpack(">II", data[16:24])
            if name in paintings:
                painting_pixels += width * height
                if width != height or width < 32 * paintings[name]["grid"] or painting_pixels > 96 * 1024 ** 2:
                    raise ValueError(f"Invalid or oversized RFD paintings at {name}")
            if name in sheets and (width != height or width < 64 or width % 2):
                raise ValueError(f"Invalid RFD sheet: {name}")
            if not all(0 < size <= 2048 for size in (width, height)):
                raise ValueError(f"Oversized texture: {name}")
        elif name not in skins and path.suffix != ".obj":
            raise ValueError(f"Unexpected shipped format: {name}")
        total += len(data)
    summary = f"{len(ids)} textures, {len(recipes)} recipes, {len(layers)} RFD layers, {len(paintings)} painting sheets, {len(reconstruction)} RFD reconstructions, {len(files)} inputs"
    if metadata_only:
        print(f"HD metadata: {summary}")
        return
    actual = {p.relative_to(root).as_posix() for p in root.rglob("*") if p.is_file()}
    if actual != files | {"pack.json", "provenance.json", "README.md", "LICENSE"}:
        raise ValueError("Unreferenced or missing files in pack")
    print(f"HD pack: {summary}, {total / 1048576:.1f} MiB")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("--metadata-only", action="store_true")
    args = parser.parse_args()
    check(args.root, args.metadata_only)
