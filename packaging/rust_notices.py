"""Render stable crate and license groups for reproducible release archives."""

import json
import sys
from collections import defaultdict
from html import escape
from pathlib import Path


def render(licenses):
    groups = defaultdict(set)
    for license in licenses:
        for user in license["used_by"]:
            crate = user["crate"]
            label = f"{crate['name']} {crate['version']}"
            if crate["repository"]:
                label += f" — {crate['repository']}"
            texts = {license["text"]}
            # cargo-about can select either of rfd's MIT notices depending on
            # directory order. Keep both, including the nested portal code.
            if crate["name"] == "rfd" and license["id"] == "MIT":
                root = Path(crate["manifest_path"]).parent
                texts.add((root / "LICENSE").read_text())
                texts.add((root / "src/backend/xdg_desktop_portal/window_identifier/LICENSE").read_text())
            # miniz_oxide ships both LICENSE and LICENSE-MIT.md. They
            # differ only by a blank line, so consistently use the latter.
            if crate["name"] == "miniz_oxide" and license["id"] == "MIT":
                canonical = Path(crate["manifest_path"]).with_name("LICENSE-MIT.md").read_text()
                if canonical.split() != license["text"].split():
                    raise ValueError("Check the miniz_oxide MIT notices")
                texts = {canonical}
            for text in texts:
                groups[license["name"], text].add(label)

    yield """<!doctype html>
<html lang="en">
<meta charset="utf-8">
<title>Tenchu Native — Rust dependency notices</title>
<style>body{font:16px sans-serif;max-width:70em;margin:2em auto;padding:0 1em}pre{white-space:pre-wrap}section{border-top:1px solid #888}</style>
<h1>Rust dependency notices</h1>
<p>These notices cover the Rust dependencies, including embedded egui fonts.
The port's fonts and native libraries have separate notices beside this file.
This list includes build dependencies and dependencies for other platforms.</p>"""
    for (name, text), labels in sorted(groups.items()):
        yield f"<section>\n<h2>{escape(name)}</h2>\n<ul>"
        for label in sorted(labels):
            yield f"<li>{escape(label)}</li>"
        yield f"</ul>\n<pre>{escape(text)}</pre>\n</section>"
    yield "</html>"


if __name__ == "__main__":
    data = json.loads(Path(sys.argv[1]).read_text())
    for line in render(data["licenses"]):
        print(line)
