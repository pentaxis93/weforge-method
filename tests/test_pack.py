"""The Gas City pack shares the root with the Method's hand-session packages."""

from pathlib import Path
import tomllib
import unittest


ROOT = Path(__file__).resolve().parents[1]
# gc 1.5.1: internal/config/revision.go (conventionDiscoveryDirNames),
# internal/config/pack.go (overlay), and docs/reference/specs/pack-spec.md
# section 1.1 (reserved directories, including private assets).
PACK_DIRECTORIES = {
    "agents", "assets", "commands", "doctor", "formulas", "orders",
    "skills", "mcp", "template-fragments", "overlay",
}


class PackTest(unittest.TestCase):
    def read_pack(self):
        path = ROOT / "pack.toml"
        self.assertTrue(path.is_file(), "pack.toml is missing")
        with path.open("rb") as stream:
            return tomllib.load(stream)

    def test_the_pack_is_named_for_its_repository(self):
        self.assertEqual(self.read_pack()["pack"],
                         {"name": "weforge-method", "schema": 2})

    def test_the_pack_imports_superpowers_pinned(self):
        self.assertEqual(self.read_pack()["imports"], {
            "superpowers": {
                "source": "https://github.com/gastownhall/gascity-packs/tree/main/superpowers",
                "version": "sha:0b0d96250f661a1e4f22bd9c89227dcbe58e4adc",
            },
        })

    def test_no_pack_directory_shadows_a_method_directory(self):
        owned = {"assets", "commands", "formulas", "orders", "template-fragments"}
        for directory in ROOT.iterdir():
            if directory.is_dir() and directory.name in PACK_DIRECTORIES:
                with self.subTest(directory=directory.name):
                    self.assertIn(directory.name, owned)


if __name__ == "__main__":
    unittest.main()
