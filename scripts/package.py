#!/usr/bin/env python3
"""Builds the plugin, validates it against RustGIS registry rules, and packages it.

    python scripts/package.py                 # build, check, package into dist/
    python scripts/package.py --tag v0.1.0    # also verify tag matches plugin.json version
    python scripts/package.py --no-build      # package an already-built WASM module
    python scripts/package.py --offline       # run built-in WASM & manifest checks only

Writes:
    dist/<id>/                    unpacked plugin folder for local testing
    dist/<id>-<version>.rgplugin  reproducible zip package for GitHub Releases
    dist/<id>.json                ready-to-submit opengeos/rustgis-plugins registry entry
"""

from __future__ import annotations

import argparse
import hashlib
import importlib.util
import io
import json
import os
import re
import shutil
import subprocess
import sys
import tomllib
import urllib.request
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DIST = ROOT / "dist"
TARGET = ROOT / "target" / "wasm32-unknown-unknown" / "release"
BUILD_PY = "https://raw.githubusercontent.com/opengeos/rustgis-plugins/main/scripts/build.py"
ZIP_TIME = (2026, 1, 1, 0, 0, 0)
CATEGORIES = ["Basemaps", "Data", "Imagery", "Cartography"]
ALLOWED_IMPORTS = {"rustgis.call", "rustgis.result", "rustgis.log"}
REQUIRED_EXPORTS = {"memory", "rustgis_alloc", "rustgis_call"}
PLACEHOLDER_RE = re.compile(r"\{[A-Za-z0-9_]+\}")


def leb(data: bytes, i: int) -> tuple[int, int]:
    result = shift = 0
    while True:
        b = data[i]
        i += 1
        result |= (b & 0x7F) << shift
        shift += 7
        if not b & 0x80:
            return result, i


def wasm_interface(data: bytes) -> tuple[set[str], list[str]]:
    if data[:4] != b"\0asm":
        raise ValueError("not a WebAssembly module")
    i, exports, imports = 8, set(), []

    def name(idx: int) -> tuple[str, int]:
        n, idx = leb(data, idx)
        return data[idx : idx + n].decode("utf-8", "replace"), idx + n

    while i < len(data):
        sid = data[i]
        size, i = leb(data, i + 1)
        end = i + size
        if sid == 2:
            count, j = leb(data, i)
            for _ in range(count):
                mod, j = name(j)
                nm, j = name(j)
                kind = data[j]
                j += 1
                imports.append(f"{mod}.{nm}")
                if kind == 0:
                    _, j = leb(data, j)
                elif kind == 1:
                    j += 1
                    flags, j = leb(data, j)
                    _, j = leb(data, j)
                    if flags & 1:
                        _, j = leb(data, j)
                elif kind == 2:
                    flags, j = leb(data, j)
                    _, j = leb(data, j)
                    if flags & 1:
                        _, j = leb(data, j)
                elif kind == 3:
                    j += 2
                else:
                    break
        elif sid == 7:
            count, j = leb(data, i)
            for _ in range(count):
                nm, j = name(j)
                j += 1
                _, j = leb(data, j)
                exports.add(nm)
        i = end
    return exports, imports


def check_i18n_placeholders(manifest: dict) -> list[str]:
    errs: list[str] = []
    tables = manifest.get("i18n")
    if not isinstance(tables, dict):
        return errs
    for lang, table in tables.items():
        if not isinstance(table, dict):
            continue
        for src, dst in table.items():
            if not isinstance(dst, str):
                errs.append(f"i18n.{lang}[{src!r}] must be a string")
                continue
            src_ph = sorted(PLACEHOLDER_RE.findall(src))
            dst_ph = sorted(PLACEHOLDER_RE.findall(dst))
            if src_ph != dst_ph:
                errs.append(f"i18n.{lang}[{src!r}] placeholder mismatch: expected {src_ph}, got {dst_ph}")
    return errs


def registry_checks():
    path = ROOT / "target" / "registry-build.py"
    try:
        with urllib.request.urlopen(BUILD_PY, timeout=30) as r:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(r.read())
    except OSError as e:
        if not path.is_file():
            print(f"warning: could not download registry build.py ({e}); running local checks only", file=sys.stderr)
            return None
    spec = importlib.util.spec_from_file_location("registry_build", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def build_zip(manifest: bytes, wasm: bytes, entry: str) -> bytes:
    buf = io.BytesIO()
    with zipfile.ZipFile(buf, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
        for name, data in (("plugin.json", manifest), (entry, wasm)):
            info = zipfile.ZipInfo(name, ZIP_TIME)
            info.compress_type = zipfile.ZIP_DEFLATED
            info.external_attr = 0o644 << 16
            z.writestr(info, data)
    return buf.getvalue()


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--no-build", action="store_true", help="skip cargo build and use existing wasm")
    ap.add_argument("--tag", help="release tag (v1.2.3) that must match plugin.json version")
    ap.add_argument("--url", help="override package download URL in dist/<id>.json")
    ap.add_argument("--offline", action="store_true", help="skip downloading opengeos/rustgis-plugins build.py")
    args = ap.parse_args()

    manifest_bytes = (ROOT / "plugin.json").read_bytes()
    manifest = json.loads(manifest_bytes)
    plugin_id, version = manifest.get("id", ""), manifest.get("version", "")
    problems: list[str] = []

    if args.tag and args.tag.removeprefix("v") != version:
        problems.append(f"tag {args.tag} does not match plugin.json version {version}")

    cargo = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    if cargo["package"]["version"] != version:
        problems.append(f"Cargo.toml version {cargo['package']['version']} != plugin.json version {version}")

    if not args.no_build:
        subprocess.run(["cargo", "build", "--release", "--target", "wasm32-unknown-unknown"], cwd=ROOT, check=True)

    module = TARGET / (cargo["package"]["name"].replace("-", "_") + ".wasm")
    if not module.is_file():
        print(f"error: no module at {module}", file=sys.stderr)
        return 1

    wasm = module.read_bytes()
    exports, imports = wasm_interface(wasm)
    missing_exports = sorted(REQUIRED_EXPORTS - exports)
    extra_imports = sorted(set(imports) - ALLOWED_IMPORTS)
    if missing_exports:
        problems.append(f"missing required WASM exports: {missing_exports}")
    if extra_imports:
        problems.append(f"forbidden WASM imports (must only import rustgis::{{call,result,log}}): {extra_imports}")

    problems.extend(check_i18n_placeholders(manifest))

    entry = manifest.get("entry", "plugin.wasm")
    data = build_zip(manifest_bytes, wasm, entry)

    if len(wasm) > 48 * 1024 * 1024:
        problems.append(f"wasm size {len(wasm):,} exceeds 48 MB limit")
    if len(data) > 64 * 1024 * 1024:
        problems.append(f"package size {len(data):,} exceeds 64 MB limit")

    checks = None if args.offline else registry_checks()
    if checks:
        where = f"{plugin_id} {version}"
        read = checks.read_package(data, where)
        if read:
            checks.check_manifest(read[0], where)
            for fn_name in ("check_tab", "check_panel"):
                if hasattr(checks, fn_name):
                    getattr(checks, fn_name)(read[0], where)
            checks.check_module(read[1], where)
        problems.extend(checks.problems)
        checks.problems.clear()

    if problems:
        for p in problems:
            print(f"error: {p}", file=sys.stderr)
        return 1

    DIST.mkdir(exist_ok=True)
    folder = DIST / plugin_id
    shutil.rmtree(folder, ignore_errors=True)
    folder.mkdir()
    (folder / "plugin.json").write_bytes(manifest_bytes)
    (folder / entry).write_bytes(wasm)

    pkg_name = f"{plugin_id}-{version}.rgplugin"
    (DIST / pkg_name).write_bytes(data)
    sha = hashlib.sha256(data).hexdigest()

    repo = os.environ.get("GITHUB_REPOSITORY")
    if not repo and re.match(r"^https://github\.com/[^/]+/[^/]+$", manifest.get("homepage", "")):
        repo = manifest["homepage"].removeprefix("https://github.com/")
    url = args.url or (
        f"https://github.com/{repo}/releases/download/v{version}/{pkg_name}"
        if repo
        else f"https://github.com/<you>/rustgis-france-geodata/releases/download/v{version}/{pkg_name}"
    )

    registry_entry = {
        "id": plugin_id,
        "source": {"url": url, "sha256": sha},
        "categories": CATEGORIES,
    }
    (DIST / f"{plugin_id}.json").write_text(json.dumps(registry_entry, indent=2) + "\n", encoding="utf-8")

    print(f"WASM imports : {sorted(set(imports))}")
    print(f"WASM exports : {sorted(exports)}")
    print(f"WASM size    : {len(wasm):,} bytes")
    print(f"Package      : dist/{pkg_name} ({len(data):,} bytes)")
    print(f"SHA-256      : {sha}")
    print(f"Registry JSON: dist/{plugin_id}.json")
    return 0


if __name__ == "__main__":
    sys.exit(main())
