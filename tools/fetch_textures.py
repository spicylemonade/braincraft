#!/usr/bin/env python3
from __future__ import annotations

import shutil
import tempfile
import urllib.request
import zipfile
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
TEXTURE_DIR = ROOT / "assets" / "textures"
SOURCE_URL = "https://lpc.opengameart.org/sites/default/files/voxel-pack-updated.zip"

TEXTURE_MAP = {
    "grass_top.png": "PNG/Tiles/grass_top.png",
    "grass_side.png": "PNG/Tiles/dirt_grass.png",
    "dirt.png": "PNG/Tiles/dirt.png",
    "stone.png": "PNG/Tiles/stone.png",
    "sand.png": "PNG/Tiles/sand.png",
    "gravel.png": "PNG/Tiles/gravel_stone.png",
    "log_side.png": "PNG/Tiles/trunk_side.png",
    "log_top.png": "PNG/Tiles/trunk_top.png",
    "leaves.png": "PNG/Tiles/leaves_transparent.png",
}


def extract_member(archive: zipfile.ZipFile, member: str, destination: Path) -> None:
    with archive.open(member) as src, destination.open("wb") as dst:
        shutil.copyfileobj(src, dst)


def main() -> None:
    TEXTURE_DIR.mkdir(parents=True, exist_ok=True)

    with tempfile.TemporaryDirectory(prefix="braincraft-textures-") as tmpdir:
        zip_path = Path(tmpdir) / "kenney_voxel_pack.zip"
        print(f"downloading {SOURCE_URL}")
        urllib.request.urlretrieve(SOURCE_URL, zip_path)

        with zipfile.ZipFile(zip_path) as archive:
            members = set(archive.namelist())
            for destination_name, source_name in TEXTURE_MAP.items():
                if source_name not in members:
                    raise SystemExit(f"missing {source_name} in archive")
                destination = TEXTURE_DIR / destination_name
                extract_member(archive, source_name, destination)
                print(f"wrote {destination.relative_to(ROOT)}")

            license_name = "License.txt"
            if license_name in members:
                extract_member(archive, license_name, TEXTURE_DIR / "LICENSE-kenney-voxel-pack.txt")
                print(f"wrote {(TEXTURE_DIR / 'LICENSE-kenney-voxel-pack.txt').relative_to(ROOT)}")


if __name__ == "__main__":
    main()
