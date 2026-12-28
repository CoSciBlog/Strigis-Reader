import json
import os
import unittest
import struct
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest.mock import patch
from zipfile import ZipFile
import distribute
from distribute import certificate_pin, verify_signer
from distribute import notice_bytes, notice_files, purl, verify_elf, verify_windows_revision, sbom
from frontend import fingerprint
import inventory
from version import advance, check, order, ROOT


class ReleaseTests(unittest.TestCase):
    def test_signed_release_stages_only_downloads_and_their_checksums(self):
        version = check()["version"]
        prefix = f"Strigis-Reader-{version}-"
        with (TemporaryDirectory() as tmp,
              patch.dict(os.environ, STRIGIS_RELEASE_ROOT=tmp),
              patch("distribute.covered_sources", return_value=[]),
              patch("distribute.verify_windows_revision"),
              patch("distribute.verify_mobile"),
              patch("distribute.notice_files", return_value={"NOTICES.txt": ROOT / "LICENSE"}),
              patch("builtins.print")):
            local = Path(tmp) / version
            local.mkdir()
            github = Path(tmp) / "github" / version
            names = {prefix + suffix for suffix in ("windows-x64-setup.exe", "windows-x64-portable.zip",
                                                     "android-arm64-signed.apk", "notices.zip")}
            (local / (prefix + "windows-x64-setup.exe")).write_bytes(b"setup")
            (local / (prefix + "android-arm64-signed.apk")).write_bytes(b"apk")
            with ZipFile(local / (prefix + "windows-x64-portable.zip"), "w") as archive:
                archive.writestr("Strigis-Reader.exe", b"portable")
                distribute.add_notices(archive)
            with patch("sys.argv", ["distribute.py", "finish"]):
                distribute.main()
            self.assertEqual(len(list(local.iterdir())), 8)
            self.assertEqual(len((local / "SHA256SUMS.txt").read_text().splitlines()), 7)
            self.assertEqual({p.name for p in github.iterdir()}, names | {"SHA256SUMS.txt"})
            manifest = github / "SHA256SUMS.txt"
            expected = "".join(f"{distribute.sha(local / name)}  {name}\n" for name in sorted(names))
            self.assertEqual(manifest.read_bytes(), expected.encode())
            with patch("sys.argv", ["distribute.py", "verify"]):
                distribute.main()
                manifest.write_bytes(b"wrong")
                with self.assertRaisesRegex(ValueError, "GitHub checksum"):
                    distribute.main()
                manifest.write_bytes(expected.encode())
                (github / (prefix + "notices.zip")).write_bytes(b"changed")
                with self.assertRaisesRegex(ValueError, "GitHub asset mismatch"):
                    distribute.main()
            with patch("sys.argv", ["distribute.py", "github"]):
                distribute.main()
                (github / "build.json").write_bytes(b"unexpected")
                with self.assertRaisesRegex(ValueError, "Unexpected GitHub"):
                    distribute.main()
                (local / "SHA256SUMS.txt").write_bytes(b"stale")
                with self.assertRaisesRegex(ValueError, "Checksum mismatch"):
                    distribute.main()

    def test_unsigned_github_staging_is_rejected(self):
        with (patch("sys.argv", ["distribute.py", "github", "--unsigned"]),
              self.assertRaisesRegex(ValueError, "Unsigned builds")):
            distribute.main()

    def test_release_frontend_includes_asset_names_and_bytes(self):
        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            with self.assertRaises(ValueError):
                fingerprint(root)
            (root / "index.html").write_bytes(b"index")
            folder = root / "assets"
            folder.mkdir()
            asset = folder / "first.js"
            asset.write_bytes(b"first")
            before = fingerprint(root)
            self.assertEqual(before, fingerprint(root))
            asset.write_bytes(b"other")
            self.assertNotEqual(before, fingerprint(root))
            asset.write_bytes(b"first")
            asset.rename(folder / "second.js")
            self.assertNotEqual(before, fingerprint(root))

    def test_local_inventory_rejects_stale_or_duplicate_components(self):
        rows = ("Registry,Component,Version\nMaven,org.example:app,1\n"
                "npm,@app/client,2\ncrates.io,library,3\n")
        with (patch.object(inventory, "android_coordinates", return_value={("org.example", "app", "1")}),
              patch.object(inventory, "npm_specs", return_value=["@app/client@2"]),
              patch.object(inventory, "cargo_packages", return_value=[("crates.io", "library", "3")]) as cargo,
              patch.object(inventory, "request", side_effect=AssertionError("Unexpected network access"))):
            with patch.object(Path, "open", unittest.mock.mock_open(read_data=rows)):
                inventory.check_local()
                cargo.assert_called_once_with(offline=True)
            for stale in (rows.replace("library,3", "library,4"), rows + "npm,@app/client,2\n"):
                with (patch.object(Path, "open", unittest.mock.mock_open(read_data=stale)),
                      self.assertRaises(ValueError)):
                    inventory.check_local()

    def test_release_identity(self):
        pin = certificate_pin()
        report = ("Verified using v3 scheme (APK Signature Scheme v3): true\n"
                  f"Number of signers: 1\nV3 Signer: certificate SHA-256 digest: {pin}")
        verify_signer(report)
        for bad in ["", report.replace(pin, "0" * 64), report.replace("true", "false"),
                    report.replace("signers: 1", "signers: 2"), report + "\ncertificate SHA-256 digest: 123"]:
            with self.assertRaises(ValueError):
                verify_signer(bad)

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

    def test_windows_revision(self):
        revision = "0123456789ab"
        inline = b"\x48\xb901234567\x48\x89\x08\xc7\x40\x0889ab"
        verify_windows_revision(b"commit0123456789ab", revision)
        verify_windows_revision(inline, revision)
        for stale in (inline[:-1] + b"c", b"01234567unrelated89ab",
                      inline.replace(b"\x40\x08", b"\x40\x09")):
            with self.assertRaises(ValueError):
                verify_windows_revision(stale, revision)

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

    def test_project_license(self):
        files = notice_files()
        license_text = notice_bytes("LICENSE", files)
        self.assertIn(b"SPDX-License-Identifier: MIT", license_text)
        self.assertIn(b"Copyright (c) 2026 Strigis Reader contributors", license_text)
        self.assertEqual(json.loads((ROOT / "package.json").read_text(encoding="utf-8"))["license"], "MIT")
        self.assertIn(b"](LICENSE)", notice_bytes("CREDITS.md", files))
        self.assertIn(b"](CREDITS.md)", notice_bytes("THIRD_PARTY_NOTICES.md", files))

    def test_archive_credits(self):
        files = notice_files()
        credits = notice_bytes("CREDITS.md", files)
        self.assertIn(b"](THIRD_PARTY_NOTICES.md)", credits)
        self.assertIn(b"assets/design/logo-01.png", credits)
        self.assertNotIn(b"](assets/design/", credits)
        notices = notice_bytes("THIRD_PARTY_NOTICES.md", files)
        self.assertIn(b"](docs/licenses/", notices)
        self.assertNotIn(b"](docs/security_best_practices_report.md)", notices)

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
