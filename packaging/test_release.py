import hashlib
import io
import json
import os
import shutil
import struct
import subprocess
import sys
import tarfile
import tempfile
import unittest
import zipfile
from pathlib import Path
from unittest.mock import patch

import release


class ReleaseTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        (self.root / "Cargo.toml").write_text('[workspace.package]\nversion = "0.1.0"\n')
        (self.root / "artwork").mkdir()
        (self.root / "artwork/release.json").write_text('{"tag":"artwork-v1"}')

    def notes(self, changelog, ref="refs/tags/v0.1.0"):
        (self.root / "CHANGELOG.md").write_text(changelog)
        return release.release_notes(self.root, ref)

    def test_tagged_notes_exclude_unreleased_and_other_versions(self):
        notes = self.notes("## Unreleased\n- Future.\n## 0.1.0 — 2026-01-01\n- Current.\n## 0.0.1 — 2025-01-01\n- Old.\n")
        self.assertIn("Current.", notes)
        self.assertNotIn("Future.", notes)
        self.assertNotIn("Old.", notes)

    def test_unprepared_tags_fail(self):
        for changelog, ref in [
            ("## Unreleased\n- Feature.\n", "refs/tags/v0.1.0"),
            ("## Unreleased\n## 0.1.0 — 2026-01-01\n", "refs/tags/v0.1.0"),
            ("## Unreleased\n", "refs/tags/v1.0.0"),
            ("## Unreleased\n", "refs/tags/v0.1.0;echo"),
            ("## Unreleased\n## Unreleased\n", "refs/heads/master"),
            ("## Unreleased\n## 0.1.0 — 9999-01-01\n- Future.\n", "refs/tags/v0.1.0"),
        ]:
            with self.subTest(ref=ref, changelog=changelog), self.assertRaises(ValueError):
                self.notes(changelog, ref)

    def test_head_after_tag_can_have_empty_unreleased(self):
        self.assertIn("No user-facing changes", self.notes("## Unreleased\n", "refs/heads/master"))

    @patch.dict(os.environ, {"GH_REPO": "owner/project"})
    def test_release_guides_point_to_the_matching_source(self):
        link = "[Xbox game](docs/rfd.md#start-the-xbox-game)"
        log = f"## Unreleased\n- {link}\n## 0.1.0 — 2026-01-01\n- {link}\n"
        for ref, revision in [("refs/tags/v0.1.0", "v0.1.0"), ("refs/heads/master", "master")]:
            with self.subTest(ref=ref):
                notes = self.notes(log, ref)
                self.assertIn(f"(https://github.com/owner/project/blob/{revision}/docs/rfd.md#start-the-xbox-game)", notes)
                self.assertIn("(https://github.com/owner/project/releases/tag/artwork-v1)", notes)
                self.assertIn(f"(https://github.com/owner/project/blob/{revision}/docs/taizen.md)", notes)
                self.assertIn(f"(https://github.com/owner/project/blob/{revision}/docs/kurenai.md)", notes)
                self.assertIn(f"(https://github.com/owner/project/blob/{revision}/docs/vita.md)", notes)
                self.assertIn(f"(https://github.com/owner/project/blob/{revision}/docs/ps2.md)", notes)
                self.assertIn(f"(https://github.com/owner/project/blob/{revision}/docs/ps4.md)", notes)
                self.assertIn(f"(https://github.com/owner/project/blob/{revision}/docs/ps5.md)", notes)

    def test_separate_tenchu2_pack_is_linked_and_validated(self):
        directory = self.root / "artwork/tenchu2"
        directory.mkdir()
        metadata = directory / "release.json"
        metadata.write_text('{"tag":"tenchu2-artwork-v1"}')
        notes = self.notes("## Unreleased\n", "refs/heads/master")
        self.assertIn("tenchu2-hd.tar.zst", notes)
        self.assertIn("artwork-v1", notes)
        self.assertIn("Europe disc is still required", notes)
        metadata.write_text('{"tag":"artwork-v1"}')
        with self.assertRaises(ValueError):
            self.notes("## Unreleased\n", "refs/heads/master")

    def test_rfd_artwork_has_its_own_download_and_tag(self):
        for game, version in (("tenchu2", 2), ("rfd", 3)):
            directory = self.root / "artwork" / game
            directory.mkdir()
            path = directory / "release.json"
            path.write_text(json.dumps({"tag": f"{game}-artwork-v{version}"}))
        notes = self.notes("## Unreleased\n", "refs/heads/master")
        self.assertIn("tenchu-rfd-hd.tar.zst", notes)
        self.assertIn("rfd-artwork-v3", notes)
        self.assertIn("tenchu2-artwork-v2", notes)
        self.assertIn("tenchu2-hd.tar.zst", notes)
        path.write_text('{"tag":"tenchu2-artwork-v2"}')
        with self.assertRaises(ValueError):
            self.notes("## Unreleased\n", "refs/heads/master")

    def test_taizen_artwork_keeps_all_five_downloads(self):
        for game in ("tenchu2", "rfd", "kurenai", "taizen"):
            directory = self.root / "artwork" / game
            directory.mkdir()
            (directory / "release.json").write_text(json.dumps({"tag": f"{game}-artwork-v1"}))
        notes = self.notes("## Unreleased\n", "refs/heads/master")
        for archive in ("tenchu-hd", "tenchu2-hd", "tenchu-rfd-hd", "tenchu-kurenai-hd", "tenchu-taizen-hd"):
            self.assertIn(f"{archive}.tar.zst", notes)
        self.assertIn("taizen-artwork-v1", notes)
        self.assertIn("kurenai-artwork-v1", notes)
        self.assertIn("SLPS-25384", notes)

    def archives(self, omit_source=False, unshipped_source=False):
        for i, name in enumerate(release.ARCHIVES):
            directory = self.root / "artifacts" / str(i)
            directory.mkdir(parents=True)
            path = directory / name
            info = json.dumps({"revision": "commit", "version": "0.1.0", "nixpkgsRevision": "pinned"}).encode()
            if name.endswith((".zip", ".apk", ".vpk")):
                with zipfile.ZipFile(path, "w") as archive:
                    if name == "tenchu-ps5.zip":
                        core = bytearray(64)
                        core[:8] = b"\x7fELF\2\1\1\x09"
                        struct.pack_into("<HHI", core, 16, 3, 62, 1)
                        core.extend(b"libkernel_web.sprx\0retro_run\0retro_load_game\0retro_get_memory_data\0")
                        archive.writestr("cores/tenchu_libretro.so", core)
                        archive.writestr("info/tenchu_libretro.info", b'supported_extensions = "gaisen"\n')
                        archive.writestr("tenchu/build-info.json", info)
                        for file in (release.CONSOLE_FILES - {"tenchu/build-info.json"}) | {"tenchu/licenses/libretro-MIT"}:
                            archive.writestr(file, b"notice")
                    elif name == "tenchu-ps4.zip":
                        content = b"IV0000-TNCH00004_00-TENCHUNATIVE0000"
                        program = bytearray(128)
                        program[:4] = b"\x4f\x15\x3d\x1d"
                        struct.pack_into("<QH", program, 16, len(program), 1)
                        program[64:72] = b"\x7fELF\2\1\1\x09"
                        struct.pack_into("<HHI", program, 80, 0xfe10, 62, 1)
                        members = {
                            "tenchu/build-info.json": info,
                            "tenchu/TNCH00004/eboot.bin": program,
                            "tenchu/tenchu.pkg": b"\x7fCNT" + bytes(60) + content,
                            "tenchu/TNCH00004/sce_sys/param.sfo": b"\0PSF...TNCH00004\0" + content + b"\0",
                        }
                        for file in release.PS4_FILES:
                            archive.writestr(file, members.get(file, b"notice"))
                    elif name == "tenchu-ps2.zip":
                        archive.writestr("tenchu/build-info.json", info)
                        elf = bytearray(128)
                        elf[:7] = b"\x7fELF\1\1\1"
                        struct.pack_into("<HH5I3H", elf, 16, 2, 8, 1, 0x100000, 52, 0, 0x20920025, 52, 32, 1)
                        struct.pack_into("<8I", elf, 52, 1, 96, 0x100000, 0x100000, 32, 2048, 7, 16)
                        archive.writestr("tenchu/tenchu.elf", elf)
                        for file in release.PS2_FILES - {"tenchu/build-info.json", "tenchu/tenchu.elf"}:
                            archive.writestr(file, b"notice")
                    else:
                        archive.writestr("bundle/build-info.json" if name.endswith(".zip") else "assets/build-info.json", info)
                    if name.endswith(".vpk"):
                        archive.writestr("eboot.bin", b"SCE\0")
                        archive.writestr("sce_sys/param.sfo", b"\0PSF...TNCH00001\0")
                        archive.writestr("sce_sys/icon0.png", b"icon")
                        for resource in ("template.xml", "bg.png", "startup.png"):
                            archive.writestr("sce_sys/livearea/contents/" + resource, b"resource")
                        archive.writestr("licenses/pthread-embedded.tar.gz", b"source")
            else:
                with tarfile.open(path, "w:gz") as archive:
                    def add(name, data):
                        member = tarfile.TarInfo(f"bundle/{name}")
                        member.size = len(data)
                        archive.addfile(member, io.BytesIO(data))
                    add("build-info.json", info)
                    if name.startswith("tenchu-linux-"):
                        add("bundled-libraries.json", json.dumps({"lib/libexample.so": {
                            "component": "example", "source_archive": "upstream/example",
                        }}).encode())
                    if name == "tenchu-dependency-sources.tar.gz":
                        components = [{"name": "example", "source": "upstream/example",
                                       "recipe": "recipes/example.nix", "patches": []}]
                        if unshipped_source:
                            components.append({"name": "unshipped", "source": "upstream/unshipped",
                                               "recipe": "recipes/unshipped.nix", "patches": []})
                        add("source-packages.json", json.dumps({"components": components}).encode())
                        if not omit_source:
                            add("upstream/example", b"library source")
                        add("recipes/example.nix", b"build recipe")
            digest = hashlib.sha256(path.read_bytes()).hexdigest()
            (directory / "SHA256SUMS").write_text(f"{digest}  {name}\n")

    def test_complete_set_has_combined_checksums(self):
        self.archives()
        release.collect(self.root / "artifacts", self.root / "dist", "commit", "0.1.0")
        self.assertEqual(len((self.root / "dist/SHA256SUMS").read_text().splitlines()), len(release.ARCHIVES))

    def test_missing_corrupt_or_wrong_commit_never_creates_distribution(self):
        self.archives()
        with self.assertRaises(ValueError):
            release.collect(self.root / "artifacts", self.root / "dist", "other", "0.1.0")
        path = self.root / "artifacts/0" / release.ARCHIVES[0]
        path.write_bytes(b"corrupted")
        with self.assertRaises(ValueError):
            release.collect(self.root / "artifacts", self.root / "dist", "commit", "0.1.0")
        path.unlink()
        with self.assertRaises(ValueError):
            release.collect(self.root / "artifacts", self.root / "dist", "commit", "0.1.0")
        self.assertFalse((self.root / "dist").exists())

    def test_vita_rejects_disc_data_and_missing_executable(self):
        self.archives()
        path = next(self.root.glob("artifacts/*/tenchu-vita.vpk"))
        with zipfile.ZipFile(path, "a") as archive:
            archive.writestr("data/gaisen.bin", b"disc")
        with self.assertRaisesRegex(ValueError, "disc data"):
            release.metadata(path, "build-info.json")
        with zipfile.ZipFile(path, "w") as archive:
            archive.writestr("assets/build-info.json", "{}")
        with self.assertRaisesRegex(ValueError, "Incomplete"):
            release.metadata(path, "build-info.json")

    def test_ps4_rejects_mismatched_packages_and_private_files(self):
        self.archives()
        path = next(self.root.glob("artifacts/*/tenchu-ps4.zip"))
        with zipfile.ZipFile(path) as archive:
            files = {name: archive.read(name) for name in archive.namelist()}
        program = "tenchu/TNCH00004/eboot.bin"
        pkg = "tenchu/tenchu.pkg"
        for key, value, message in [
            (pkg, files[pkg].replace(b"TNCH00004", b"TNCH00001"), "content ID"),
            (program, files[program][:-1], "SELF"),
            (program, files[program].replace(b"ELF", b"bad"), "x86-64"),
            ("tenchu/TNCH00004/sce_sys/param.sfo", b"bad", "SFO"),
            ("tenchu/gaisen.bin", b"disc", "unexpected PS4"),
            ("tenchu/progress.sav", b"save", "unexpected PS4"),
        ]:
            with self.subTest(key=key):
                with zipfile.ZipFile(path, "w") as archive:
                    for name, data in (files | {key: value}).items():
                        archive.writestr(name, data)
                with self.assertRaisesRegex(ValueError, message):
                    release.metadata(path, "build-info.json")

    def test_ps5_rejects_host_core_or_user_files(self):
        self.archives()
        path = next(self.root.glob("artifacts/*/tenchu-ps5.zip"))
        with zipfile.ZipFile(path) as archive:
            files = {name: archive.read(name) for name in archive.namelist()}
        for key, value, message in [
            ("cores/tenchu_libretro.so", b"\x7fELF\2\1\1\0" + bytes(128), "FreeBSD"),
            ("info/tenchu_libretro.info", b"", "association"),
            ("content/tenchu.gaisen", b"disc", "unexpected PS5"),
            ("savefiles/tenchu.srm", b"save", "unexpected PS5"),
        ]:
            with self.subTest(key=key):
                with zipfile.ZipFile(path, "w") as archive:
                    for name, data in (files | {key: value}).items():
                        archive.writestr(name, data)
                with self.assertRaisesRegex(ValueError, message):
                    release.metadata(path, "build-info.json")

    def test_ps2_rejects_unbootable_programs_and_unexpected_data(self):
        self.archives()
        path = next(self.root.glob("artifacts/*/tenchu-ps2.zip"))
        with zipfile.ZipFile(path) as archive:
            files = {name: archive.read(name) for name in archive.namelist()}
        for field, value, message in [
            (18, 62, "MIPS"), (36, 0, "R5900"), (24, 0x100100, "entry point"),
            (52 + 16, 4096, "load segment"), (52 + 20, 0x2000000, "load segment"),
        ]:
            with self.subTest(field=field):
                elf = bytearray(files["tenchu/tenchu.elf"])
                struct.pack_into("<I", elf, field, value)
                with zipfile.ZipFile(path, "w") as archive:
                    for name, data in files.items():
                        archive.writestr(name, elf if name.endswith(".elf") else data)
                with self.assertRaisesRegex(ValueError, message):
                    release.metadata(path, "build-info.json")
        with zipfile.ZipFile(path, "a") as archive:
            archive.writestr("tenchu/gaisen.bin", b"disc")
        with self.assertRaisesRegex(ValueError, "unexpected PS2"):
            release.metadata(path, "build-info.json")

    def test_missing_library_source_prevents_publication(self):
        self.archives(omit_source=True)
        with self.assertRaisesRegex(ValueError, "Missing dependency source"):
            release.collect(self.root / "artifacts", self.root / "dist", "commit", "0.1.0")
        self.assertFalse((self.root / "dist").exists())

    def test_unshipped_library_source_prevents_publication(self):
        self.archives(unshipped_source=True)
        with self.assertRaisesRegex(ValueError, "Sources for libraries absent"):
            release.collect(self.root / "artifacts", self.root / "dist", "commit", "0.1.0")
        self.assertFalse((self.root / "dist").exists())

    def test_public_downloads_require_complete_matching_bytes_and_identity(self):
        self.archives()
        destination = self.root / "dist"
        release.collect(self.root / "artifacts", destination, "commit", "0.1.0")
        assets = [{"name": p.name, "size": p.stat().st_size,
                   "digest": "sha256:" + hashlib.sha256(p.read_bytes()).hexdigest()}
                  for p in destination.iterdir()]
        release.verify_downloads(destination, assets, "commit", "0.1.0", "pinned")
        with self.assertRaisesRegex(ValueError, "download set"):
            release.verify_downloads(destination, assets[:-1], "commit", "0.1.0", "pinned")
        for revision, version, nixpkgs in [("other", "0.1.0", "pinned"), ("commit", "0.2.0", "pinned"), ("commit", "0.1.0", "other")]:
            with self.subTest(revision=revision, version=version, nixpkgs=nixpkgs), self.assertRaisesRegex(ValueError, "Build identity"):
                release.verify_downloads(destination, assets, revision, version, nixpkgs)
        path = destination / release.ARCHIVES[0]
        path.write_bytes(path.read_bytes() + b"corruption")
        with self.assertRaisesRegex(ValueError, "size/digest mismatch"):
            release.verify_downloads(destination, assets, "commit", "0.1.0", "pinned")

    def test_public_checksum_file_cannot_omit_or_duplicate_an_archive(self):
        self.archives()
        destination = self.root / "dist"
        release.collect(self.root / "artifacts", destination, "commit", "0.1.0")
        checksums = destination / "SHA256SUMS"
        lines = checksums.read_text().splitlines()
        assets = [{"name": name} for name in (*release.ARCHIVES, "SHA256SUMS")]
        for altered in [lines[:-1], lines + lines[:1]]:
            checksums.write_text("\n".join(altered) + "\n")
            with self.assertRaisesRegex(ValueError, "checksum list"):
                release.verify_downloads(destination, assets, "commit", "0.1.0", "pinned")

    def publish(self, ref="refs/heads/master", **environment):
        self.archives()
        (self.root / "CHANGELOG.md").write_text("## Unreleased\n- New.\n## 0.1.0 — 2026-01-01\n- First.\n")
        scripts = self.root / "packaging"
        scripts.mkdir()
        for name in ("release.py", "publish.sh"):
            shutil.copyfile(Path(__file__).with_name(name), scripts / name)
        gh = self.root / "gh"
        gh.write_text(f"#!{sys.executable}\n" + '''
import json, os, sys
args = sys.argv[1:]
with open("calls.jsonl", "a") as log:
    log.write(json.dumps(args) + "\\n")
if args[:2] == ["release", "upload"] and os.environ.get("FAIL_UPLOAD"):
    sys.exit(1)
if any("releases?" in a for a in args):
    if os.environ.get("FAIL_NETWORK"):
        sys.exit(1)
    print(os.environ.get("EXISTING", ""))
elif any("git/ref/heads/" in a for a in args):
    print(os.environ.get("CURRENT", "commit"))
elif args[:2] == ["release", "view"]:
    print("1")
''')
        gh.chmod(0o755)
        result = subprocess.run(
            ["bash", "packaging/publish.sh"], cwd=self.root, capture_output=True, text=True,
            env={**os.environ, "PATH": f"{self.root}:{os.environ['PATH']}", "GH_REPO": "test/test",
                 "GITHUB_SHA": "commit", "GITHUB_REF": ref, "DEFAULT_BRANCH": "master", **environment},
        )
        self.assertTrue((self.root / "calls.jsonl").exists(), result.stderr)
        calls = [json.loads(line) for line in (self.root / "calls.jsonl").read_text().splitlines()]
        return result, calls

    def test_stale_head_cannot_mutate_releases(self):
        result, calls = self.publish(CURRENT="newer-commit")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(len(calls), 1)
        self.assertNotIn("--method", calls[0])

    def test_published_version_cannot_be_overwritten(self):
        result, calls = self.publish("refs/tags/v0.1.0", EXISTING="1\tfalse\tfalse")
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(len(calls), 1)

    def test_network_error_is_not_treated_as_missing_release(self):
        result, calls = self.publish("refs/tags/v0.1.0", FAIL_NETWORK="1")
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(len(calls), 1)

    def test_failed_upload_leaves_draft(self):
        result, calls = self.publish(FAIL_UPLOAD="1")
        self.assertNotEqual(result.returncode, 0)
        self.assertTrue(any(c[:2] == ["release", "create"] and "--draft" in c for c in calls))
        self.assertFalse(any("draft=false" in c for c in calls))

    def test_head_is_prerelease_and_published_only_after_upload(self):
        result, calls = self.publish()
        self.assertEqual(result.returncode, 0, result.stderr)
        create = next(c for c in calls if c[:2] == ["release", "create"])
        self.assertIn("--prerelease=true", create)
        self.assertIn("make_latest=false", calls[-1])
        upload = next(i for i, c in enumerate(calls) if c[:2] == ["release", "upload"])
        self.assertGreater(next(i for i, c in enumerate(calls) if "draft=false" in c), upload)


if __name__ == "__main__":
    unittest.main()
