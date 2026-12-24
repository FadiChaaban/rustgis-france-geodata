#!/usr/bin/env python3
"""Smoke-tests the packaged .rgplugin in rustgis-cli on the World Atlas sample.

    python scripts/smoke.py
    python scripts/smoke.py --cli path/to/rustgis-cli
"""

from __future__ import annotations

import argparse
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DIST = ROOT / "dist"


def run_cli(cli: str, package: Path, cmds: list[str]) -> subprocess.CompletedProcess:
    args = [cli, "run", "--no-plugins", "--plugin", str(package), "--sample"]
    for c in cmds:
        args += ["--cmd", c]
    return subprocess.run(args, capture_output=True, text=True, timeout=180)


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--cli", default=os.environ.get("RUSTGIS_CLI") or shutil.which("rustgis-cli") or "rustgis-cli")
    args = ap.parse_args()

    manifest = json.loads((ROOT / "plugin.json").read_text(encoding="utf-8"))
    pid, version = manifest["id"], manifest["version"]
    package = DIST / f"{pid}-{version}.rgplugin"
    if not package.is_file():
        print(f"error: {package} not found; run `python scripts/package.py` first", file=sys.stderr)
        return 1

    # 1. Verify plugin loads and exposes all commands
    listed = run_cli(args.cli, package, ["info.commands"])
    if listed.returncode != 0:
        print(f"error: rustgis-cli failed to load {package}:\n{listed.stderr}", file=sys.stderr)
        return 1

    ids = {c["id"] for c in json.loads(listed.stdout)}
    for cmd in manifest.get("commands", []):
        cid = f"plugin:{pid}/{cmd['id']}"
        if cid not in ids:
            print(f"error: command {cid} not listed by rustgis-cli", file=sys.stderr)
            return 1
    print(f"ok: all {len(manifest.get('commands', []))} commands registered in rustgis-cli")

    # 2. Run pure-WASM tool on World Atlas Countries layer
    gp_cmd = "gp.run=" + json.dumps(
        {
            "tool": f"plugin:{pid}/parcel-summary",
            "params": {"input": "Countries", "include_bbox": True},
        }
    )
    tool_run = run_cli(args.cli, package, [gp_cmd])
    if tool_run.returncode != 0:
        print(f"error: parcel-summary tool failed:\n{tool_run.stderr}", file=sys.stderr)
        return 1
    print("ok: parcel-summary pure-WASM tool succeeded on World Atlas Countries")

    # 3. Exercise panel-state, place preset, and clear-overlays commands
    for cid in ("panel-state", "place-paris", "clear-overlays"):
        r = run_cli(args.cli, package, [f"plugin:{pid}/{cid}"])
        if r.returncode != 0:
            print(f"error: command {cid} failed:\n{r.stderr}", file=sys.stderr)
            return 1
        print(f"ok: command plugin:{pid}/{cid}")

    return 0


if __name__ == "__main__":
    sys.exit(main())
