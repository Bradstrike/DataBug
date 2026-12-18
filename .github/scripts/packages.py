"""Point the package manager manifests at a new release.

    packages.py VERSION DATE COMMIT SHA256SUMS.txt

VERSION is the release (0.36.0), DATE its day (2026-12-20), COMMIT the
tagged commit, and SHA256SUMS.txt the release's checksum file. Updates, in
place: the Homebrew cask and formula (Casks/, Formula/), the Scoop manifest
(bucket/), the WinGet manifests, the AUR PKGBUILD and .SRCINFO, and the
Flatpak manifest and metainfo (packaging/).
"""

import json
import re
import sys
from pathlib import Path


def sums(path):
    out = {}
    for line in Path(path).read_text().splitlines():
        if line.strip():
            digest, name = line.split(maxsplit=1)
            out[name.lstrip("*")] = digest.lower()
    return out


def sub(path, pairs):
    p = Path(path)
    text = p.read_text()
    for pattern, repl in pairs:
        text, n = re.subn(pattern, repl, text, flags=re.M)
        if n == 0:
            sys.exit(f"{path}: no match for {pattern!r}")
    p.write_text(text)


def main(version, date, commit, sums_file):
    if not re.fullmatch(r"\d+\.\d+\.\d+", version):
        sys.exit(f"not a version: {version}")
    s = sums(sums_file)
    dmg, linux = s["DataBug-macos-universal.dmg"], s["DataBug-linux-x86_64.tar.gz"]
    zip_, setup = s["DataBug-windows-x86_64.zip"], s["DataBug-windows-x86_64-setup.exe"]
    tag = f"v{version}"

    sub("Casks/databug.rb", [(r'^  version ".*"', f'  version "{version}"'), (r'^  sha256 ".*"', f'  sha256 "{dmg}"')])
    sub("Formula/databug.rb", [
        (r"download/v\d+\.\d+\.\d+/", f"download/{tag}/"),
        (r'^  version ".*"', f'  version "{version}"'),
        (r'^  sha256 ".*"', f'  sha256 "{linux}"'),
    ])

    bucket = Path("bucket/databug.json")
    m = json.loads(bucket.read_text())
    m["version"] = version
    m["architecture"]["64bit"]["url"] = f"https://github.com/hayes-roach/DataBug/releases/download/{tag}/DataBug-windows-x86_64.zip"
    m["architecture"]["64bit"]["hash"] = zip_
    bucket.write_text(json.dumps(m, indent=4) + "\n")

    for f in Path("packaging/winget").glob("*.yaml"):
        sub(f, [(r"^PackageVersion: .*", f"PackageVersion: {version}")])
    sub("packaging/winget/HayesRoach.DataBug.installer.yaml", [
        (r"download/v\d+\.\d+\.\d+/", f"download/{tag}/"),
        (r"InstallerSha256: .*", f"InstallerSha256: {setup.upper()}"),
        (r"^ReleaseDate: .*", f"ReleaseDate: {date}"),
    ])
    sub("packaging/winget/HayesRoach.DataBug.locale.en-US.yaml", [(r"releases/tag/v\d+\.\d+\.\d+", f"releases/tag/{tag}")])

    sub("packaging/aur/PKGBUILD", [(r"^pkgver=.*", f"pkgver={version}"), (r"^pkgrel=.*", "pkgrel=1"), (r"^sha256sums=\('.*'\)", f"sha256sums=('{linux}')")])
    sub("packaging/aur/.SRCINFO", [
        (r"^\tpkgver = .*", f"\tpkgver = {version}"),
        (r"^\tpkgrel = .*", "\tpkgrel = 1"),
        (r"DataBug-linux-x86_64-\d+\.\d+\.\d+\.tar\.gz", f"DataBug-linux-x86_64-{version}.tar.gz"),
        (r"download/v\d+\.\d+\.\d+/", f"download/{tag}/"),
        (r"^\tsha256sums = .*", f"\tsha256sums = {linux}"),
    ])

    sub("packaging/flatpak/io.github.hayes_roach.DataBug.yml", [(r"^        tag: .*", f"        tag: {tag}"), (r"^        commit: .*", f"        commit: {commit}")])
    meta = "packaging/flatpak/io.github.hayes_roach.DataBug.metainfo.xml"
    if f'version="{version}"' not in Path(meta).read_text():
        sub(meta, [(r"^  <releases>\n", f'  <releases>\n    <release version="{version}" date="{date}">\n      <url type="details">https://github.com/hayes-roach/DataBug/releases/tag/{tag}</url>\n    </release>\n')])


if __name__ == "__main__":
    if len(sys.argv) != 5:
        sys.exit(__doc__)
    main(*sys.argv[1:])
