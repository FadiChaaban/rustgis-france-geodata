# Publishing `france-geodata` to `opengeos/rustgis-plugins`

This checklist walks through releasing `france-geodata` on GitHub and opening a clean, CI-passing pull request against [`opengeos/rustgis-plugins`](https://github.com/opengeos/rustgis-plugins).

## 1. Pre-Release Repository Setup

1. Update `"homepage"` in `plugin.json` and `repository` in `Cargo.toml` to point to your actual GitHub repository URL (`https://github.com/FadiChaaban/rustgis-france-geodata`).
2. Update `"author"` in `plugin.json` with your name or GitHub handle.
3. Run the full local verification suite:
   ```sh
   cargo fmt --check
   cargo clippy --all-targets -- -D warnings
   cargo clippy --target wasm32-unknown-unknown -- -D warnings
   cargo test
   python scripts/package.py
   python scripts/smoke.py
   ```

## 2. Cut a GitHub Release

1. Push your `main` branch and verify `.github/workflows/ci.yml` passes.
2. Create and push a version tag matching `plugin.json`'s `"version"`:
   ```sh
   git tag v0.1.0
   git push origin v0.1.0
   ```
3. `.github/workflows/release.yml` will automatically:
   - Build `wasm32-unknown-unknown` in release mode
   - Validate the manifest, tab, panel, and WASM imports/exports against `opengeos/rustgis-plugins/scripts/build.py`
   - Run `scripts/smoke.py` in `rustgis-cli`
   - Publish a GitHub Release attaching `france-geodata-0.1.0.rgplugin` and `france-geodata.json` with its exact SHA-256 checksum.

## 3. Open the Pull Request on `opengeos/rustgis-plugins`

1. Fork [`opengeos/rustgis-plugins`](https://github.com/opengeos/rustgis-plugins) and create a branch `add-france-geodata`.
2. Add **only one file**: `registry/france-geodata.json` (copy from your GitHub Release's `france-geodata.json` asset):
   ```json
   {
     "id": "france-geodata",
     "source": {
       "url": "https://github.com/FadiChaaban/rustgis-france-geodata/releases/download/v0.1.0/france-geodata-0.1.0.rgplugin",
       "sha256": "<exact-64-char-sha256-from-release>"
     },
     "categories": [
       "Basemaps",
       "Data",
       "Imagery",
       "Cartography"
     ]
   }
   ```
   > **Important:** Never commit plugin source code to `opengeos/rustgis-plugins` — only `registry/france-geodata.json`.
3. Open the PR with a brief summary of:
   - Permissions requested (`edit`, `network`) and why
   - All data sources (`https://data.geopf.fr` — Etalab 2.0, keyless, no `SCAN` / `/private/` layers)
   - How you verified WMTS, WFS, and `parcel-summary` locally and in `web.rustgis.app`.

## 4. Test via the Cloudflare Pages Preview

Once CI runs on your PR `#<N>`, a bot posts an **Open in RustGIS** preview link:

```text
https://pr-<N>.rustgis-plugins-preview.pages.dev
```

1. Open the preview link in your browser (`web.rustgis.app/?registry=...`).
2. Install **France Open Data** from **Browse** and confirm the permission prompt shows only `edit` and `network`.
3. Run the 2-minute live browser check:
   - Open the **France** tab → click **Panel** → verify the searchable catalog tree loads.
   - Load **Plan IGN v2** and **BD ORTHO 20 cm** → verify tiles render smoothly and replace each other cleanly.
   - Stack **IGN Cadastral Parcels** + **IGN Relief Hillshade** overlays, then test **Clear Overlays**.
   - Zoom to **Paris — Eiffel Tower** → click **Pick AOI on map** → draw a small box (~0.5 km²) → load **IGN Cadastral Parcels (WFS)** → confirm GeoJSON polygons load with no CORS errors.
   - Test the area guard by drawing a huge box over half of France → confirm the polite error toast appears.
   - Run **Geoprocessing › Parcel Area Summary** on the fetched parcels → confirm the summary table and extent polygon layer are generated.
   - Switch RustGIS UI language to **Français (`fr`)** → confirm all ribbon labels, panel widgets, and notifications translate cleanly.
