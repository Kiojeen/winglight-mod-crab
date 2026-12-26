#!/usr/bin/env python3
"""Packs a mod for the app.

    pack.py <folder with mod.json> <built library> [-o file.skymod]

The package holds mod.json, the library, and the assets folder if there is one.
"""

import argparse
import json
import re
import sys
import zipfile
from pathlib import Path

ID = re.compile(r"[a-z0-9][a-z0-9._-]{1,63}")


def check(manifest: dict, library: Path) -> None:
    if not ID.fullmatch(manifest.get("id", "")) or ".." in manifest["id"]:
        sys.exit("mod.json: id must be 2 to 64 characters from a-z, 0-9, dot, dash and underscore")
    if not manifest.get("name", "").strip():
        sys.exit("mod.json: name is missing")
    if "/" in manifest.get("library", "/"):
        sys.exit("mod.json: library must be a file name")
    header = library.read_bytes()[:20]
    if header[:5] != b"\x7fELF\x02" or header[18] != 183:
        sys.exit(f"{library} is not an arm64 library")
    if b"skymod_entry" not in library.read_bytes():
        sys.exit(f"{library} does not export skymod_entry")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("folder", type=Path)
    parser.add_argument("library", type=Path)
    parser.add_argument("-o", "--output", type=Path)
    arguments = parser.parse_args()

    manifest = json.loads((arguments.folder / "mod.json").read_text(encoding="utf-8"))
    check(manifest, arguments.library)
    assets = sorted(path for path in (arguments.folder / "assets").rglob("*") if path.is_file())
    icon = manifest.get("icon")
    if icon and arguments.folder / icon not in assets:
        sys.exit(f"mod.json: {icon} is not in assets")

    output = arguments.output or Path(f"{manifest['id']}-{manifest.get('version', '0')}.skymod")
    with zipfile.ZipFile(output, "w", zipfile.ZIP_DEFLATED) as package:
        package.write(arguments.folder / "mod.json", "mod.json")
        package.write(arguments.library, manifest["library"])
        for path in assets:
            package.write(path, path.relative_to(arguments.folder).as_posix())
    print(output)


if __name__ == "__main__":
    main()
