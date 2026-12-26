import tempfile
import unittest
from pathlib import Path

from rust_notices import render


class RustNotices(unittest.TestCase):
    def test_either_rfd_notice_and_reversed_input_give_identical_complete_output(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            nested = root / "src/backend/xdg_desktop_portal/window_identifier"
            nested.mkdir(parents=True)
            (root / "LICENSE").write_text("top & other")
            (nested / "LICENSE").write_text("portal")
            crate = {"name": "rfd", "version": "1", "repository": None, "manifest_path": str(root / "Cargo.toml")}
            entry = {"name": "MIT", "id": "MIT", "used_by": [{"crate": crate}], "text": "top & other"}
            shared = dict(entry, used_by=[{"crate": dict(crate, name="another")}])
            first = list(render([entry, shared]))
            second = list(render([shared, dict(entry, text="portal")]))
            self.assertEqual(first, second)
            html = "\n".join(first)
            self.assertEqual(html.count("top &amp; other"), 1)
            self.assertEqual(html.count("portal"), 1)
            self.assertEqual(html.count("<li>rfd 1</li>"), 2)
