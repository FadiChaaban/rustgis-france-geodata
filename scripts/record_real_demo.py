#!/usr/bin/env python3
"""Records a 100% real, live browser walkthrough of installing and running
`france-geodata-0.1.0.rgplugin` inside https://web.rustgis.app via Playwright.

Outputs:
    scratch/raw_recording/*.webm  (raw real screen capture)
    scratch/raw_recording/shot_*.png  (keyframe verification shots)
"""

from __future__ import annotations

import shutil
from pathlib import Path
from playwright.sync_api import sync_playwright

SCRATCH = Path(r"C:\Users\ASUS\.gemini\antigravity\brain\293a1200-5dec-494b-9482-8f108381d958\scratch")
PROFILE = SCRATCH / "pw_profile"
REC_DIR = SCRATCH / "raw_recording"
PKG = r"c:\Users\ASUS\Desktop\fou\fffdddd\rustGIS\dist\france-geodata-0.1.0.rgplugin"


def smooth_move(page, x: float, y: float, steps: int = 12) -> None:
    page.mouse.move(x, y, steps=steps)
    page.wait_for_timeout(120)


def smooth_click(page, x: float, y: float, wait_ms: int = 800) -> None:
    smooth_move(page, x, y, steps=10)
    page.mouse.click(x, y)
    page.wait_for_timeout(wait_ms)


def main() -> None:
    shutil.rmtree(REC_DIR, ignore_errors=True)
    REC_DIR.mkdir(parents=True, exist_ok=True)

    # First, clear any previously installed plugin from IndexedDB/localStorage while
    # preserving Chromium's HTTP cache so web.rustgis.app loads in ~3s cleanly!
    with sync_playwright() as p:
        ctx = p.chromium.launch_persistent_context(
            str(PROFILE),
            headless=True,
            viewport={"width": 1280, "height": 720},
            args=["--enable-webgl", "--ignore-gpu-blocklist"],
        )
        page = ctx.pages[0]
        page.goto("https://web.rustgis.app", wait_until="domcontentloaded", timeout=60000)
        page.evaluate(
            """async () => {
                localStorage.clear();
                sessionStorage.clear();
                if (indexedDB.databases) {
                    const dbs = await indexedDB.databases();
                    for (const db of dbs) {
                        if (db.name) indexedDB.deleteDatabase(db.name);
                    }
                }
            }"""
        )
        page.wait_for_timeout(500)
        ctx.close()

    # Now launch with video recording enabled!
    with sync_playwright() as p:
        ctx = p.chromium.launch_persistent_context(
            str(PROFILE),
            headless=True,
            viewport={"width": 1280, "height": 720},
            record_video_dir=str(REC_DIR),
            record_video_size={"width": 1280, "height": 720},
            args=["--enable-webgl", "--ignore-gpu-blocklist"],
        )
        page = ctx.pages[0]
        page.on("filechooser", lambda fc: fc.set_files(PKG))

        page.goto("https://web.rustgis.app", wait_until="domcontentloaded", timeout=60000)
        for i in range(45):
            page.wait_for_timeout(1000)
            if "Loading RustGIS" not in (page.evaluate("() => document.body.innerText || ''")) and i >= 2:
                print(f"Loaded in {i + 1}s")
                break
        page.wait_for_timeout(1500)

        # 1. Install plugin from file
        smooth_click(page, 574, 52, wait_ms=900)   # Plugins tab
        smooth_click(page, 125, 82, wait_ms=2200)  # Install From File -> triggers filechooser
        page.screenshot(path=str(REC_DIR / "shot_01_perm.png"))
        smooth_click(page, 805, 478, wait_ms=1800) # Click green Install
        smooth_click(page, 903, 117, wait_ms=900)  # Close Plugin Manager

        # 2. Open France tab & hide World Atlas Countries so IGN maps shine clearly
        smooth_click(page, 755, 52, wait_ms=1400)  # France tab
        page.screenshot(path=str(REC_DIR / "shot_02_france_tab.png"))
        smooth_click(page, 33, 520, wait_ms=300)   # Uncheck Countries
        smooth_click(page, 33, 326, wait_ms=300)   # Uncheck Cities
        smooth_click(page, 33, 458, wait_ms=200)   # Uncheck Rivers
        smooth_click(page, 33, 488, wait_ms=300)   # Uncheck Lakes

        # 3. Places -> Paris — Eiffel Tower, then Basemaps -> Plan IGN v2 -> BD ORTHO 20 cm
        smooth_click(page, 544, 108, wait_ms=700)  # Go To dropdown
        smooth_click(page, 544, 152, wait_ms=1500) # Paris — Eiffel Tower
        smooth_click(page, 132, 108, wait_ms=700)  # Basemaps dropdown
        smooth_click(page, 132, 152, wait_ms=4500) # Plan IGN v2
        page.screenshot(path=str(REC_DIR / "shot_03_plan_ign.png"))

        smooth_click(page, 132, 108, wait_ms=700)  # Basemaps dropdown
        smooth_click(page, 132, 206, wait_ms=3500) # IGN BD ORTHO 20 cm
        page.screenshot(path=str(REC_DIR / "shot_04_bd_ortho.png"))

        # 4. Stackable Overlays -> Cadastral Parcels + Relief Hillshade
        smooth_click(page, 218, 108, wait_ms=700)  # Overlays dropdown
        smooth_click(page, 218, 152, wait_ms=2600) # IGN Cadastral Parcels
        smooth_click(page, 218, 108, wait_ms=700)  # Overlays dropdown
        smooth_click(page, 218, 206, wait_ms=2600) # IGN Relief Hillshade
        page.screenshot(path=str(REC_DIR / "shot_05_overlays.png"))

        # 5. Open Interactive Side Panel + Pick AOI box + Fetch live WFS Cadastral Parcels
        smooth_click(page, 42, 108, wait_ms=1200)  # France Open Data panel
        smooth_click(page, 1030, 476, wait_ms=700) # Pick AOI on map
        # Draw a neat box on Paris map canvas (x: 470..640, y: 310..450)
        smooth_move(page, 470, 310, steps=10)
        page.mouse.down()
        smooth_move(page, 640, 450, steps=18)
        page.mouse.up()
        page.wait_for_timeout(1400)
        page.screenshot(path=str(REC_DIR / "shot_06_aoi_picked.png"))

        # Fetch WFS Cadastral Parcels inside the picked AOI
        smooth_click(page, 370, 108, wait_ms=700)  # WFS Layers dropdown
        smooth_click(page, 370, 152, wait_ms=5500) # IGN Cadastral Parcels (WFS)
        page.screenshot(path=str(REC_DIR / "shot_07_wfs_loaded.png"))

        # 6. Open Pure-WASM Parcel Area Summary tool & click Run (1220, 480)!
        smooth_click(page, 456, 108, wait_ms=1400)  # Parcel Area Summary
        smooth_click(page, 1220, 480, wait_ms=3000) # Click green Run button!
        page.screenshot(path=str(REC_DIR / "shot_08_gp_result.png"))

        # 7. Zoom to Mont-Saint-Michel (5th item in Go To dropdown)
        smooth_click(page, 544, 108, wait_ms=700)   # Go To dropdown
        smooth_click(page, 544, 248, wait_ms=4000)  # Mont-Saint-Michel
        page.screenshot(path=str(REC_DIR / "shot_09_msm.png"))

        video_path = page.video.path() if page.video else None
        ctx.close()
        print("Recorded video:", video_path)


if __name__ == "__main__":
    main()
