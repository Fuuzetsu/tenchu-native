"""Validate release notes and assemble checked, complete download sets."""

import argparse
import datetime
import hashlib
import json
import os
import re
import shutil
import struct
import tarfile
import tomllib
import zipfile
from pathlib import Path


ARCHIVES = (
    "tenchu-linux-x86_64.tar.gz",
    "tenchu-linux-aarch64.tar.gz",
    "tenchu-windows-x86_64.zip",
    "tenchu-wasm32.tar.gz",
    "tenchu-android-arm64.apk",
    "tenchu-vita.vpk",
    "tenchu-ps2.zip",
    "tenchu-ps4.zip",
    "tenchu-ps5.zip",
    "tenchu-dependency-sources.tar.gz",
)
VERSION = r"(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(?:-(?:alpha|beta|rc)\.[1-9][0-9]*)?"


def artwork_releases(root):
    releases = [json.loads((root / "artwork/release.json").read_text())]
    for game in ("tenchu2", "rfd", "kurenai", "taizen"):
        path = root / "artwork" / game / "release.json"
        if path.is_file():
            releases.append(json.loads(path.read_text()))
    for artwork, prefix in zip(releases, ("", "tenchu2-", "rfd-", "kurenai-", "taizen-")):
        if not re.fullmatch(prefix + r"artwork-v[1-9][0-9]*", artwork["tag"]):
            raise ValueError("Invalid artwork release tag")
    return releases


def release_notes(root, ref):
    version = tomllib.loads((root / "Cargo.toml").read_text())["workspace"]["package"]["version"]
    sections = re.split(r"^## (.+)$", (root / "CHANGELOG.md").read_text(), flags=re.M)
    headings = sections[1::2]
    if len(set(headings)) != len(headings):
        raise ValueError("Duplicate changelog headings")
    changes = dict(zip(headings, sections[2::2]))
    if "Unreleased" not in changes:
        raise ValueError("CHANGELOG.md needs an Unreleased section")
    if ref.startswith("refs/tags/"):
        tag = ref.removeprefix("refs/tags/")
        if not re.fullmatch("v" + VERSION, tag):
            raise ValueError("Use vMAJOR.MINOR.PATCH, optionally followed by -alpha.N, -beta.N or -rc.N")
        if tag != f"v{version}":
            raise ValueError(f"Tag {tag} does not match Cargo.toml version {version}")
        matching = [h for h in headings if h.startswith(f"{version} — ")]
        if len(matching) != 1:
            raise ValueError(f"Add exactly one '## {version} — YYYY-MM-DD' changelog section")
        date = datetime.date.fromisoformat(matching[0].split(" — ")[1])
        if date > datetime.datetime.now(datetime.UTC).date():
            raise ValueError("Release date is in the future")
        body = changes[matching[0]].strip()
        if not re.search(r"^- \S", body, flags=re.M):
            raise ValueError("A versioned release needs user-facing changelog entries")
    else:
        body = "Development build of the default branch. It may contain unfinished changes.\n\n"
        body += changes["Unreleased"].strip() or "No user-facing changes recorded since the last tagged release."
    artwork = artwork_releases(root)
    repository = os.environ.get("GH_REPO", os.environ.get("GITHUB_REPOSITORY", ""))
    github = ""
    if re.fullmatch(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+", repository):
        github = f"https://github.com/{repository}"
        revision = ref.removeprefix("refs/tags/") if ref.startswith("refs/tags/") else "master"

    def label(pack):
        tag = pack["tag"]
        return f"[{tag}]({github}/releases/tag/{tag})" if github else tag

    body += (
        "\n\nBring your own disc. No original game assets are included.\n\n"
        "- [**Shinobi Taizen**](docs/taizen.md) uses the Japanese PSP ISO or CHD (`ULJS-00018`). "
        "Add the European Time of the Assassins disc (`ULES-00277`) for English, French, German, Italian and Spanish. "
        "The Linux, Windows and Android downloads include the movie and music decoder.\n"
        "- [**Tenchu Kurenai**](docs/kurenai.md) uses the Japanese PS2 ISO (`SLPS-25384`) "
        "on desktop and in the Android preview.\n"
        "- **Return from Darkness** runs on its own with your full Xbox ISO or XISO (`41560026`). "
        "Start the story from the Xbox title or use F6 for practice. Xbox Live is offline.\n"
        "- **Shinobi Gaisen** uses the SLPS-019.01 CUE and BIN files on desktop and Android. "
        "Connect a Japanese Tenchu 2 disc for its campaign.\n\n"
        "Extract the complete desktop archive and launch `tenchu-native` (`tenchu-native.exe` on Windows). "
        "`tenchu-pc` remains available for existing shortcuts. "
        "On Android 9+ ARM64, install `tenchu-android-arm64.apk`, then select **Play Shinobi Taizen**, "
        "**Play Tenchu Kurenai**, "
        "**Play Return from Darkness** "
        "or **Import disc folder** for Gaisen. "
        "The browser archive requires assets prepared with the matching native build and cannot load Xbox or PS2 discs. "
        "Video export and browser preparation need FFmpeg.\n\n"
        "On **PlayStation Vita** (experimental, Gaisen only), install `tenchu-vita.vpk` and copy "
        "your raw Track 1 BIN to `ux0:data/tenchu/gaisen.bin`. [Vita setup and controls](docs/vita.md).\n\n"
        "For **PlayStation 2** homebrew (experimental, Gaisen only), extract `tenchu-ps2.zip` "
        "to a FAT32 USB drive and put your raw Track 1 BIN in `tenchu/gaisen.bin`. "
        "[PS2 setup, emulator paths and controls](docs/ps2.md).\n\n"
        "For **PlayStation 4** homebrew (experimental, Gaisen only), extract `tenchu-ps4.zip`. "
        "Use the standalone PKG or the included shadPS4 folder. Supply your own Track 1 BIN. "
        "[PS4 setup and controls](docs/ps4.md).\n\n"
        "For **PlayStation 5** homebrew, use the experimental Shinobi Gaisen core in "
        "`tenchu-ps5.zip` with PS5 RetroArch. Copy your raw Track 1 as `tenchu.gaisen`. "
        "Tested with the PS5 loader on Linux. Hardware testing is pending. "
        "[PS5 setup and controls](docs/ps5.md).\n\n"
        "SHA256SUMS verifies the downloads. Dependency sources are an optional separate download.\n"
        f"\nFor optional Gaisen artwork, download `tenchu-hd.tar.zst` from the separate {label(artwork[0])} release "
        "and place it beside the executable/launcher. Reuse it across game updates; "
        "unpacked custom packs are supported too.\n"
    )
    if len(artwork) >= 2:
        body += (
            f"\nOptional Tenchu 2 artwork: `tenchu2-hd.tar.zst` from {label(artwork[1])} "
            "installs alongside the Gaisen pack. Android has a separate Tenchu 2 artwork import button. "
            "The Tenchu 2 Europe disc is still required for its experimental sandbox and character models.\n"
        )
    if len(artwork) >= 3:
        body += (
            f"\nReturn from Darkness HD artwork from {label(artwork[2])} "
            "is available through **F1 → Visual assets** or as `tenchu-rfd-hd.tar.zst`. "
            "You still need your Xbox game disc.\n"
        )
    if len(artwork) >= 4:
        body += (
            f"\nTenchu Kurenai HD artwork from {label(artwork[3])} "
            "is available through **F1 → Visual assets** or as `tenchu-kurenai-hd.tar.zst`. "
            "You still need your Japanese PS2 game disc (SLPS-25384).\n"
        )
    if len(artwork) >= 5:
        body += (
            f"\nShinobi Taizen HD artwork from {label(artwork[4])} "
            "is available through **F1 → Visual assets** or as `tenchu-taizen-hd.tar.zst`. "
            "Keep your Japanese PSP disc (ULJS-00018) connected. "
            "See the [artwork guide](docs/taizen.md#hd-artwork) for local overrides.\n"
        )
    if github:
        body = body.replace("](docs/", f"]({github}/blob/{revision}/docs/")
    return body


def verify_vita(bundle):
    required = {
        "eboot.bin", "sce_sys/param.sfo", "sce_sys/icon0.png",
        "sce_sys/livearea/contents/template.xml", "sce_sys/livearea/contents/bg.png",
        "sce_sys/livearea/contents/startup.png", "licenses/pthread-embedded.tar.gz",
        "assets/build-info.json",
    }
    files = bundle.namelist()
    if not required.issubset(files) or len(files) != len(set(files)):
        raise ValueError("Incomplete or ambiguous Vita package")
    if any(p != "eboot.bin" and p.lower().endswith((".bin", ".cue", ".iso")) for p in files):
        raise ValueError("Unexpected disc data in Vita package")
    sfo = bundle.read("sce_sys/param.sfo")
    if not sfo.startswith(b"\0PSF") or b"TNCH00001\0" not in sfo:
        raise ValueError("Wrong Vita application ID or SFO")
    with bundle.open("eboot.bin") as program:
        if program.read(4) != b"SCE\0":
            raise ValueError("Invalid Vita executable")


CONSOLE_FILES = {
    "tenchu/README.md", "tenchu/build-info.json",
    *(f"tenchu/licenses/{file}" for file in (
        "LICENSE", "COPYING.md", "rust.html", "dlmalloc-MIT",
        "hd-font/OFL-1.1.txt", "hd-font/README.md", "japanese-font/OFL-1.1.txt", "japanese-font/README.md",
    )),
}
PS2_FILES = CONSOLE_FILES | {
    "tenchu/tenchu.elf", "tenchu/licenses/PS2SDK", "tenchu/licenses/AUTHORS2004.md",
    "tenchu/licenses/COPYING.NEWLIB", "tenchu/licenses/COPYING.LIBGLOSS",
}
PS4_FILES = CONSOLE_FILES | {
    "tenchu/tenchu.pkg", "tenchu/TNCH00004/eboot.bin", "tenchu/TNCH00004/sce_sys/param.sfo",
    "tenchu/TNCH00004/sce_sys/icon0.png", "tenchu/licenses/musl-COPYRIGHT",
}
PS5_FILES = CONSOLE_FILES | {
    "cores/tenchu_libretro.so", "info/tenchu_libretro.info", "tenchu/licenses/libretro-MIT",
}


def verify_ps4(bundle):
    files = bundle.namelist()
    if set(files) != PS4_FILES or len(files) != len(PS4_FILES):
        raise ValueError("Incomplete or unexpected PS4 package contents")
    content = b"IV0000-TNCH00004_00-TENCHUNATIVE0000"
    with bundle.open("tenchu/tenchu.pkg") as file:
        header = file.read(0x80)
    if not header.startswith(b"\x7fCNT") or header[0x40:0x40 + len(content)] != content:
        raise ValueError("Wrong PS4 PKG or content ID")
    sfo = bundle.read("tenchu/TNCH00004/sce_sys/param.sfo")
    if not sfo.startswith(b"\0PSF") or content + b"\0" not in sfo or b"TNCH00004\0" not in sfo:
        raise ValueError("Wrong PS4 title ID or SFO")
    # The SELF header and segment descriptors precede the executable ELF.
    program = bundle.read("tenchu/TNCH00004/eboot.bin")
    if (len(program) < 32 or program[:4] != b"\x4f\x15\x3d\x1d"
            or struct.unpack_from("<Q", program, 16)[0] != len(program)):
        raise ValueError("Invalid PS4 SELF or size")
    offset = 32 + 32 * struct.unpack_from("<H", program, 24)[0]
    if (offset + 64 > len(program) or program[offset:offset + 8] != b"\x7fELF\2\1\1\x09"
            or struct.unpack_from("<HHI", program, offset + 16) != (0xfe10, 62, 1)):
        raise ValueError("Expected a PS4 x86-64 executable")


def verify_ps5(bundle):
    files = bundle.namelist()
    if set(files) != PS5_FILES or len(files) != len(PS5_FILES):
        raise ValueError("Incomplete or unexpected PS5 package contents")
    info = bundle.read("info/tenchu_libretro.info")
    if b'supported_extensions = "gaisen"' not in info.splitlines():
        raise ValueError("Missing PS5 Gaisen association")
    # The Nix build runs the frontend's complete ABI checker and core loader.
    # Catch a desktop library or unrelated module substituted during assembly.
    elf = bundle.read("cores/tenchu_libretro.so")
    if (len(elf) < 64 or elf[:8] != b"\x7fELF\2\1\1\x09"
            or struct.unpack_from("<HHI", elf, 16) != (3, 62, 1)):
        raise ValueError("Expected a PS5 FreeBSD x86-64 shared core")
    for symbol in (b"libkernel_web.sprx", b"retro_load_game", b"retro_run", b"retro_get_memory_data"):
        if symbol + b"\0" not in elf:
            raise ValueError(f"Missing PS5 core binding {symbol!r}")


def verify_ps2(bundle):
    files = bundle.namelist()
    if set(files) != PS2_FILES or len(files) != len(PS2_FILES):
        raise ValueError("Incomplete or unexpected PS2 package contents")
    elf = bundle.read("tenchu/tenchu.elf")
    if (len(elf) < 52 or elf[:7] != b"\x7fELF\1\1\1"
            or struct.unpack_from("<HHI", elf, 16) != (2, 8, 1)):
        raise ValueError("Expected a little-endian MIPS ELF32 executable for PS2")
    entry, table, _, flags, _, size, count = struct.unpack_from("<4I3H", elf, 24)
    if flags & 0x00FF0000 != 0x00920000 or size != 32 or table + size * count > len(elf):
        raise ValueError("Invalid R5900 ELF header")
    executable = False
    for index in range(count):
        kind, offset, address, _, length, memory, flags, _ = struct.unpack_from("<8I", elf, table + index * size)
        if kind != 1:  # PT_LOAD
            continue
        # Leave space for the SDK's stack at the top of EE memory.
        if (address < 0x100000 or address + memory > 0x1E80000
                or length > memory or offset + length > len(elf)):
            raise ValueError("Invalid PS2 load segment")
        if flags & 1 and address <= entry < address + length:
            executable = True
    if not executable:
        raise ValueError("Missing PS2 executable entry point")


def metadata(archive, filename):
    if archive.suffix in (".zip", ".apk", ".vpk"):
        with zipfile.ZipFile(archive) as bundle:
            if archive.suffix == ".vpk":
                verify_vita(bundle)
            elif archive.name == "tenchu-ps2.zip":
                verify_ps2(bundle)
            elif archive.name == "tenchu-ps4.zip":
                verify_ps4(bundle)
            elif archive.name == "tenchu-ps5.zip":
                verify_ps5(bundle)
            paths = [n for n in bundle.namelist() if n.count("/") == 1 and n.endswith(f"/{filename}")]
            if len(paths) != 1:
                raise ValueError(f"Missing or ambiguous {filename} in {archive.name}")
            return json.loads(bundle.read(paths[0]))
    with tarfile.open(archive) as bundle:
        paths = [m for m in bundle if m.name.count("/") == 1 and m.name.endswith(f"/{filename}")]
        if len(paths) != 1:
            raise ValueError(f"Missing or ambiguous {filename} in {archive.name}")
        return json.load(bundle.extractfile(paths[0]))


def verify_library_sources(archives):
    source = archives["tenchu-dependency-sources.tar.gz"]
    components = metadata(source, "source-packages.json")["components"]
    indexed = {c["name"]: c for c in components}
    if len(indexed) != len(components):
        raise ValueError("Duplicate dependency source components")
    with tarfile.open(source) as bundle:
        members = {m.name.partition("/")[2]: m for m in bundle}
    required = set()
    for name in ("tenchu-linux-x86_64.tar.gz", "tenchu-linux-aarch64.tar.gz"):
        for library in metadata(archives[name], "bundled-libraries.json").values():
            path = library["source_archive"]
            if path is None:
                continue
            component = indexed.get(library["component"])
            if component is None or component["source"] != path:
                raise ValueError(f"Missing matching source for {library['component']} in {name}")
            member = members.get(path)
            if member is None or not (member.isfile() or member.isdir()):
                raise ValueError(f"Missing dependency source: {path}")
            for file in [component["recipe"], *component["patches"]]:
                if file not in members or not members[file].isfile():
                    raise ValueError(f"Missing dependency build file: {file}")
            required.add(component["name"])
    if required != set(indexed):
        raise ValueError(f"Sources for libraries absent from Linux bundles: {sorted(set(indexed) - required)}")


def collect(source, destination, revision, version):
    verified = []
    for name in ARCHIVES:
        paths = list(source.glob(f"*/{name}"))
        if len(paths) != 1:
            raise ValueError(f"Expected exactly one {name}, found {len(paths)}")
        archive = paths[0]
        with archive.open("rb") as file:
            digest = hashlib.file_digest(file, "sha256").hexdigest()
        checksums = (archive.parent / "SHA256SUMS").read_text().splitlines()
        if f"{digest}  {name}" not in checksums:
            raise ValueError(f"Checksum mismatch for {name}")
        info = metadata(archive, "build-info.json")
        if info["revision"] != revision or info["version"] != version:
            raise ValueError(f"Build identity mismatch for {name}")
        verified.append((archive, digest))
    verify_library_sources({archive.name: archive for archive, _ in verified})
    destination.mkdir(parents=True, exist_ok=False)
    for archive, _ in verified:
        shutil.copyfile(archive, destination / archive.name)
    (destination / "SHA256SUMS").write_text("".join(f"{digest}  {archive.name}\n" for archive, digest in verified))


def verify_downloads(directory, assets, revision, version, nixpkgs_revision):
    indexed = {asset["name"]: asset for asset in assets}
    expected = set(ARCHIVES) | {"SHA256SUMS"}
    if len(indexed) != len(assets) or set(indexed) != expected:
        raise ValueError("Published release has an incomplete or unexpected download set")
    lines = (directory / "SHA256SUMS").read_text().splitlines()
    checksums = dict(line.split()[::-1] for line in lines)
    if len(checksums) != len(lines) or set(checksums) != set(ARCHIVES):
        raise ValueError("Published checksum list does not match the release archives")
    for name in sorted(expected):
        path = directory / name
        with path.open("rb") as file:
            digest = hashlib.file_digest(file, "sha256").hexdigest()
        asset = indexed[name]
        if path.stat().st_size != asset["size"] or asset["digest"] != f"sha256:{digest}":
            raise ValueError(f"GitHub size/digest mismatch for {name}")
        if name in checksums:
            if digest != checksums[name]:
                raise ValueError(f"Checksum mismatch for {name}")
            info = metadata(path, "build-info.json")
            if (info["revision"], info["version"], info["nixpkgsRevision"]) != (revision, version, nixpkgs_revision):
                raise ValueError(f"Build identity mismatch for {name}")
    verify_library_sources({name: directory / name for name in ARCHIVES})


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    notes = commands.add_parser("notes")
    notes.add_argument("ref")
    notes.add_argument("output", type=Path)
    collect_args = commands.add_parser("collect")
    collect_args.add_argument("source", type=Path)
    collect_args.add_argument("destination", type=Path)
    collect_args.add_argument("revision")
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    try:
        if args.command == "notes":
            args.output.write_text(release_notes(root, args.ref))
        else:
            version = tomllib.loads((root / "Cargo.toml").read_text())["workspace"]["package"]["version"]
            collect(args.source, args.destination, args.revision, version)
    except (ValueError, KeyError, OSError) as error:
        parser.exit(1, f"Release validation failed: {error}\n")


if __name__ == "__main__":
    main()
