import json
import unittest
import struct
from distribute import purl, verify_elf, sbom
from version import advance, check, order, ROOT


class ReleaseTests(unittest.TestCase):
    def test_versions_increase(self):
        old = {"version": "0.1.0-beta.9", "androidCode": 9}
        self.assertEqual(advance(old, "0.1.0-beta.10")["androidCode"], 10)
        self.assertEqual(advance(old, "0.1.0", 25)["androidCode"], 25)
        for bad in ["0.0.9", "0.1.0-beta.9", "0.1.0-alpha", "0.1.0-beta.02",
                    "0.01.0", "0.1", "0.1.0/secret", "65536.0.0"]:
            with self.assertRaises(ValueError):
                advance(old, bad)
        for code in [0, 9, 2_100_000_001]:
            with self.assertRaises(ValueError):
                advance(old, "0.1.0", code)
        self.assertLess(order("0.1.0-rc.1"), order("0.1.0"))

    def test_native_alignment(self):
        elf = bytearray(120)
        elf[:5] = b"\x7fELF\x02"
        struct.pack_into("<H", elf, 18, 183)
        struct.pack_into("<Q", elf, 32, 64)
        struct.pack_into("<HH", elf, 54, 56, 1)
        struct.pack_into("<I", elf, 64, 1)
        struct.pack_into("<Q", elf, 112, 4096)
        with self.assertRaises(ValueError):
            verify_elf(elf)
        struct.pack_into("<Q", elf, 112, 16384)
        verify_elf(elf)

    def test_inventory(self):
        components = sbom("1.0.0")["components"]
        self.assertGreater(len(components), 500)
        self.assertEqual(len({c["bom-ref"] for c in components}), len(components))
        self.assertEqual(purl({"Registry": "npm", "Component": "@a/b", "Version": "1.0.0"}),
                         "pkg:npm/%40a/b@1.0.0")

    def test_projections_and_tag(self):
        record = json.loads((ROOT / "release.json").read_text())
        self.assertEqual(check(tag="v" + record["version"]), record)
        with self.assertRaises(ValueError):
            check(tag="v9.9.9-wrong")


if __name__ == "__main__":
    unittest.main()
